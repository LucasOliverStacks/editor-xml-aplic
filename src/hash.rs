//! APLIC manifest interoperability; MD5 is a legacy checksum, not a security signature.
use std::{fs, io, path::{Path, PathBuf}, time::SystemTime};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Matched, Missing, Different }
pub const MANIFEST: &str = "HASH_ARQUIVOS_XMLS.TXT";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry { pub path: PathBuf, pub name: String, pub size: u64, modified: SystemTime }
fn invalid(s: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, s.into()) }
pub fn scan(dir: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        if !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("xml")) { continue; }
        let kind = item.file_type()?;
        if kind.is_dir() { continue; }
        if !kind.is_file() { return Err(invalid(format!("XML não é arquivo regular: {}", path.display()))); }
        let raw = item.file_name();
        let name = raw.to_str().ok_or_else(|| invalid("Nome de XML inválido"))?;
        // The legacy sample establishes ASCII only. Do not silently corrupt names.
        if !name.is_ascii() || name.bytes().any(|c| c.is_ascii_control() || c == b';') {
            return Err(invalid(format!("Nome incompatível com o manifesto APLIC: {name}")));
        }
        let meta = item.metadata()?;
        entries.push(Entry { path, name: name.to_ascii_uppercase(), size: meta.len(), modified: meta.modified()? });
    }
    entries.sort_by(|a,b| a.name.cmp(&b.name));
    if entries.windows(2).any(|p| p[0].name == p[1].name) { return Err(invalid("Nomes XML duplicados no manifesto")); }
    Ok(entries)
}
pub fn line(name: &str, digest: &[u8;16]) -> String {
    let hex: String = digest.iter().map(|b| format!("{b:02X}")).collect();
    format!("{name};{hex}\r\n")
}
/// Per-file result, independent of the strict canonical byte comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Pending, Generated, Matched, Different, Unregistered, Absent, NoManifest, Unverified }
impl Status {
    pub fn label(self)-> &'static str { match self {
        Self::Pending=>"Pendente", Self::Generated=>"Gerado", Self::Matched=>"Conferido",
        Self::Different=>"Divergente", Self::Unregistered=>"Não registrado", Self::Absent=>"Arquivo ausente",
        Self::NoManifest=>"Sem TXT", Self::Unverified=>"Não verificado",
    }}
    pub fn color_code(self)->isize { match self {Self::Pending=>0,Self::Different=>1,Self::Unregistered=>2,Self::Matched|Self::Generated=>3,Self::Absent=>4,Self::NoManifest=>5,Self::Unverified=>6} }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileResult { pub name:String, pub size:Option<u64>, pub digest:String, pub status:Status }
#[derive(Debug)]
pub struct Report { pub outcome:Outcome, pub files:Vec<FileResult> }
impl FileResult {
    pub fn from_entry(e:&Entry,status:Status,digest:String)->Self { Self{name:e.name.clone(),size:Some(e.size),digest,status} }
}
/// Accept case and line-ending variations for diagnosis, but keep the exact
/// canonical comparison as the overall verdict. Reject ambiguous manifests.
pub fn compare(entries:&[Entry],hashes:&[String],manifest:Option<&[u8]>,canonical:&[u8])->io::Result<Report> {
    use std::collections::BTreeMap;
    if entries.len()!=hashes.len(){return Err(invalid("Resultado de cálculo incompleto"));}
    let mut registered=BTreeMap::new();
    if let Some(bytes)=manifest {
        let body=std::str::from_utf8(bytes).map_err(|_|invalid("Manifesto com codificação inválida"))?;
        for (i,line) in body.lines().enumerate() {
            let bad=||invalid(format!("Manifesto inválido na linha {}. Gere novamente.",i+1));
            let (name,digest)=line.split_once(';').ok_or_else(||bad())?;
            if name.len()<=4 || !name.to_ascii_uppercase().ends_with(".XML") || !name.is_ascii() || name.bytes().any(|b|b.is_ascii_control()||matches!(b,b'/'|b'\\'|b':'|b';')) || digest.len()!=32 || !digest.bytes().all(|b|b.is_ascii_hexdigit()) {return Err(bad());}
            if registered.insert(name.to_ascii_uppercase(),digest.to_ascii_uppercase()).is_some(){return Err(invalid(format!("Nome duplicado no manifesto: {name}")));}
        }
    }
    let outcome=match manifest {None=>Outcome::Missing,Some(b) if !entries.is_empty() && b==canonical=>Outcome::Matched,Some(_)=>Outcome::Different};
    let mut files=Vec::new();
    for (e,digest) in entries.iter().zip(hashes) {
        let status=if manifest.is_none(){Status::NoManifest}else{match registered.remove(&e.name){None=>Status::Unregistered,Some(old) if old.eq_ignore_ascii_case(digest)=>Status::Matched,Some(_)=>Status::Different}};
        files.push(FileResult::from_entry(e,status,digest.clone()));
    }
    // Missing files are shown as additional rows, not passed to the filesystem.
    for (name,_) in registered {files.push(FileResult{name,size:None,digest:String::new(),status:Status::Absent});}
    files.sort_by(|a,b|a.name.cmp(&b.name));
    Ok(Report{outcome,files})
}
#[cfg(windows)]
mod native {
    use super::*;
    use std::{ffi::c_void, ptr::null_mut, os::windows::fs::OpenOptionsExt, io::{Read, Write}};
    type Handle = *mut c_void;
    #[link(name="bcrypt")]
    extern "system" {
        fn BCryptOpenAlgorithmProvider(h:*mut Handle,id:*const u16,implementation:*const u16,flags:u32)->i32;
        fn BCryptCloseAlgorithmProvider(h:Handle,flags:u32)->i32;
        fn BCryptGetProperty(h:Handle,name:*const u16,out:*mut u8,len:u32,result:*mut u32,flags:u32)->i32;
        fn BCryptCreateHash(h:Handle,hash:*mut Handle,object:*mut u8,len:u32,secret:*mut u8,secret_len:u32,flags:u32)->i32;
        fn BCryptHashData(h:Handle,data:*mut u8,len:u32,flags:u32)->i32;
        fn BCryptFinishHash(h:Handle,out:*mut u8,len:u32,flags:u32)->i32;
        fn BCryptDestroyHash(h:Handle)->i32;
    }
    fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
    fn check(code:i32)->io::Result<()> { if code<0 { Err(io::Error::new(io::ErrorKind::Other,format!("BCrypt: NTSTATUS 0x{:08X}",code as u32))) } else { Ok(()) } }
    struct Algorithm(Handle);
    impl Drop for Algorithm { fn drop(&mut self){unsafe{BCryptCloseAlgorithmProvider(self.0,0);}} }
    struct Hash(Handle);
    impl Drop for Hash { fn drop(&mut self){unsafe{BCryptDestroyHash(self.0);}} }
    pub fn md5(reader: &mut impl Read)->io::Result<[u8;16]> {
        unsafe {
            let mut alg=null_mut(); check(BCryptOpenAlgorithmProvider(&mut alg,wide("MD5").as_ptr(),std::ptr::null(),0))?;
            let alg=Algorithm(alg);
            let mut size=0u32; let mut returned=0u32;
            check(BCryptGetProperty(alg.0,wide("ObjectLength").as_ptr(),(&mut size as *mut u32).cast(),4,&mut returned,0))?;
            if returned!=4 || size==0 { return Err(invalid("BCrypt ObjectLength inválido")); }
            let mut object=vec![0u8;size as usize]; let mut hash=null_mut();
            check(BCryptCreateHash(alg.0,&mut hash,object.as_mut_ptr(),size,null_mut(),0,0))?;
            let hash=Hash(hash); // dropped before the backing object and provider
            let mut buf=vec![0u8;64*1024];
            loop { let n=reader.read(&mut buf)?; if n==0 {break} check(BCryptHashData(hash.0,buf.as_mut_ptr(),n as u32,0))?; }
            let mut digest=[0u8;16]; check(BCryptFinishHash(hash.0,digest.as_mut_ptr(),16,0))?;
            Ok(digest)
        }
    }
    // Keep read handles open, denying write/delete sharing, until publication.
    // Directory membership is checked again; this is not a distributed transaction.
    pub fn process(dir:&Path, expected:&[Entry], publish:bool)->io::Result<Report> {
        if publish && expected.is_empty(){return Err(invalid("Nenhum XML encontrado"));}
        if scan(dir)? != expected {return Err(invalid("A pasta mudou. Feche e reabra o gerador."));}
        let mut files=Vec::with_capacity(expected.len());
        for e in expected {
            let f=fs::OpenOptions::new().read(true).share_mode(1).open(&e.path)
                .map_err(|err| io::Error::new(err.kind(),format!("{}: {err}",e.name)))?;
            let meta=f.metadata()?;
            if meta.len()!=e.size || meta.modified()?!=e.modified {return Err(invalid(format!("Arquivo alterado: {}",e.name)));}
            files.push(f);
        }
        let mut result=String::new();
        let mut hashes:Vec<String>=Vec::with_capacity(expected.len());
        for (e,f) in expected.iter().zip(files.iter_mut()) {
            let digest=md5(f).map_err(|err|io::Error::new(err.kind(),format!("{}: {err}",e.name)))?;
            result.push_str(&line(&e.name,&digest));
            hashes.push(digest.iter().map(|b|format!("{b:02X}")).collect());
        }
        let dest=dir.join(MANIFEST);
        if publish {
            let mut tmp=tempfile::NamedTempFile::new_in(dir)?;
            tmp.write_all(result.as_bytes())?; tmp.as_file().sync_all()?;
            if scan(dir)?!=expected {return Err(invalid("A pasta mudou durante a geração; manifesto anterior preservado."));}
            tmp.persist(&dest).map_err(|e|e.error)?;
            drop(files);
            Ok(Report{outcome:Outcome::Matched,files:expected.iter().zip(hashes).map(|(e,d)|FileResult::from_entry(e,Status::Generated,d)).collect()})
        } else {
            let manifest=match fs::read(dest) {Ok(b)=>Some(b),Err(e) if e.kind()==io::ErrorKind::NotFound=>None,Err(e)=>return Err(e)};
            let report=compare(expected,&hashes,manifest.as_deref(),result.as_bytes())?;
            if scan(dir)?!=expected {return Err(invalid("A pasta mudou durante a verificação"));}
            Ok(report)
        }
    }
}
#[cfg(windows)] pub use native::process;
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn format_and_scan(){
        let dir=tempfile::tempdir().unwrap();
        fs::write(dir.path().join("b.Xml"),b"abc").unwrap();
        fs::write(dir.path().join("A.XML"),b"").unwrap();
        fs::write(dir.path().join("ignore.pdf"),b"abc").unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub/c.xml"),b"abc").unwrap();
        let entries=scan(dir.path()).unwrap();
        assert_eq!(entries.iter().map(|e|e.name.as_str()).collect::<Vec<_>>(),vec!["A.XML","B.XML"]);
        assert_eq!(line("B.XML",&[0x90,0x01,0x50,0x98,0x3c,0xd2,0x4f,0xb0,0xd6,0x96,0x3f,0x7d,0x28,0xe1,0x7f,0x72]),"B.XML;900150983CD24FB0D6963F7D28E17F72\r\n");
    }
    fn fixture()->(tempfile::TempDir,Vec<Entry>,Vec<String>,String){
        let dir=tempfile::tempdir().unwrap();
        for name in ["a.xml","b.xml","c.xml"]{fs::write(dir.path().join(name),b"synthetic").unwrap();}
        let entries=scan(dir.path()).unwrap();
        let hashes=vec!["A".repeat(32),"B".repeat(32),"C".repeat(32)];
        let canonical=entries.iter().zip(&hashes).map(|(e,h)|format!("{};{}\r\n",e.name,h)).collect::<Vec<_>>().concat();
        (dir,entries,hashes,canonical)
    }
    #[test] fn individual_results_and_absent_file(){
        let (_dir,entries,hashes,canonical)=fixture();
        let previous=format!("A.XML;{}\r\nB.XML;{}\r\nD.XML;{}\r\n",hashes[0],"0".repeat(32),"D".repeat(32));
        let report=compare(&entries,&hashes,Some(previous.as_bytes()),canonical.as_bytes()).unwrap();
        assert_eq!(report.outcome,Outcome::Different);
        assert_eq!(report.files.iter().map(|f|(f.name.as_str(),f.status)).collect::<Vec<_>>(),vec![("A.XML",Status::Matched),("B.XML",Status::Different),("C.XML",Status::Unregistered),("D.XML",Status::Absent)]);
        assert_eq!(report.files[1].digest,hashes[1]);
        assert_eq!(report.files[3].size,None);
        assert!(report.files[3].digest.is_empty());
    }
    #[test] fn missing_and_exact_manifest(){
        let (_dir,entries,hashes,canonical)=fixture();
        let no_manifest=compare(&entries,&hashes,None,canonical.as_bytes()).unwrap();
        assert_eq!(no_manifest.outcome,Outcome::Missing);
        assert!(no_manifest.files.iter().all(|f|f.status==Status::NoManifest));
        let exact=compare(&entries,&hashes,Some(canonical.as_bytes()),canonical.as_bytes()).unwrap();
        assert_eq!(exact.outcome,Outcome::Matched);
        assert!(exact.files.iter().all(|f|f.status==Status::Matched));
    }
    #[test] fn format_only_difference_is_not_success(){
        let (_dir,entries,hashes,canonical)=fixture();
        let noncanonical=format!("c.xml;{}\na.xml;{}\nb.xml;{}",hashes[2].to_lowercase(),hashes[0],hashes[1]);
        let result=compare(&entries,&hashes,Some(noncanonical.as_bytes()),canonical.as_bytes()).unwrap();
        assert_eq!(result.outcome,Outcome::Different);
        assert!(result.files.iter().all(|f|f.status==Status::Matched));
    }
    #[test] fn malformed_or_duplicate_manifest_rejected(){
        let (_dir,entries,hashes,canonical)=fixture();
        for input in ["invalid".into(),format!("A.XML;{}\r\na.xml;{}\r\n",hashes[0],hashes[0]),format!("../A.XML;{}",hashes[0]),format!("A.XML;{}","Z".repeat(32)),format!("A.XML;{};extra",hashes[0]),format!("\u{feff}A.XML;{}",hashes[0])]{
            assert!(compare(&entries,&hashes,Some(input.as_bytes()),canonical.as_bytes()).is_err(),"{input}");
        }
        assert!(compare(&entries,&hashes,Some(&[0xff]),canonical.as_bytes()).is_err());
        assert!(compare(&entries,&hashes[..1],None,canonical.as_bytes()).is_err());
    }
    #[test] fn empty_directory_still_reports_manifest_entries(){
        let (_dir,_entries,_hashes,canonical)=fixture();
        let result=compare(&[],&[],Some(canonical.as_bytes()),b"").unwrap();
        assert_eq!(result.outcome,Outcome::Different);
        assert_eq!(result.files.len(),3);
        assert!(result.files.iter().all(|f|f.status==Status::Absent));
        assert_eq!(compare(&[],&[],Some(b""),b"").unwrap().outcome,Outcome::Different);
    }
    #[cfg(windows)] #[test] fn native_manifest(){
        let d=tempfile::tempdir().unwrap(); fs::write(d.path().join("a.xml"),b"abc").unwrap();
        let list=scan(d.path()).unwrap(); assert_eq!(process(d.path(),&list,true).unwrap().outcome,Outcome::Matched);
        assert_eq!(fs::read(d.path().join(MANIFEST)).unwrap(),b"A.XML;900150983CD24FB0D6963F7D28E17F72\r\n");
        assert_eq!(process(d.path(),&list,false).unwrap().outcome,Outcome::Matched);
        fs::write(d.path().join("b.xml"),b"x").unwrap(); assert!(process(d.path(),&list,true).is_err());
        assert_eq!(fs::read(d.path().join(MANIFEST)).unwrap(),b"A.XML;900150983CD24FB0D6963F7D28E17F72\r\n");
    }
    #[cfg(windows)] #[test] fn verify_is_read_only_with_changed_new_and_missing_files(){
        let d=tempfile::tempdir().unwrap();
        for n in ["a.xml","b.xml","c.xml"]{fs::write(d.path().join(n),b"abc").unwrap();}
        let original=scan(d.path()).unwrap();process(d.path(),&original,true).unwrap();
        let manifest=fs::read(d.path().join(MANIFEST)).unwrap();
        fs::write(d.path().join("b.xml"),b"different").unwrap();
        fs::remove_file(d.path().join("c.xml")).unwrap();
        fs::write(d.path().join("d.xml"),b"new").unwrap();
        let current=scan(d.path()).unwrap();
        let r=process(d.path(),&current,false).unwrap();
        assert_eq!(r.outcome,Outcome::Different);
        assert_eq!(r.files.iter().map(|f|f.status).collect::<Vec<_>>(),vec![Status::Matched,Status::Different,Status::Absent,Status::Unregistered]);
        assert_eq!(fs::read(d.path().join(MANIFEST)).unwrap(),manifest);
        let generated=process(d.path(),&current,true).unwrap();
        assert!(generated.files.iter().all(|f|f.status==Status::Generated));
        assert_eq!(process(d.path(),&current,false).unwrap().outcome,Outcome::Matched);
    }
}
