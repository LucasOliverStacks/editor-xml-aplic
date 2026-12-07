use std::{env,fs,path::PathBuf,process::Command};
fn main(){
    println!("cargo:rerun-if-changed=assets/editor.ico");
    println!("cargo:rerun-if-changed=assets/editor.manifest");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=APP_BUILD_DATE");
    let date=env::var("APP_BUILD_DATE").unwrap_or_else(|_| {
        Command::new("date").args(["-u","+%Y-%m-%d %H:%M UTC"]).output().ok().filter(|o|o.status.success()).map(|o|String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_else(||"Não disponível".into())
    });
    println!("cargo:rustc-env=APP_BUILD_DATE={date}");
    let target=env::var("TARGET").unwrap();
    if !target.ends_with("windows-gnu"){return;}
    let prefix=match target.as_str(){"i686-pc-windows-gnu"=>"i686-w64-mingw32","x86_64-pc-windows-gnu"=>"x86_64-w64-mingw32",_=>panic!("Alvo não suportado: {target}")};
    let version=env::var("CARGO_PKG_VERSION").unwrap();
    let numeric=format!("{},{},{},0", env::var("CARGO_PKG_VERSION_MAJOR").unwrap(), env::var("CARGO_PKG_VERSION_MINOR").unwrap(), env::var("CARGO_PKG_VERSION_PATCH").unwrap());
    let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let rc=out.join("editor.rc");let obj=out.join("editor.res.o");
    fs::write(&rc,format!(r#"1 ICON "assets/editor.ico"
1 24 "assets/editor.manifest"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0
FILEOS 0x40004L
FILETYPE 1
FILESUBTYPE 0
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "041604B0"
  BEGIN
   VALUE "FileDescription", "Editor XML APLIC\0"
   VALUE "FileVersion", "{version}\0"
   VALUE "ProductName", "Editor XML APLIC\0"
   VALUE "ProductVersion", "{version}\0"
   VALUE "OriginalFilename", "EditorXML.exe\0"
   VALUE "InternalName", "editor-xml\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x0416, 1200
 END
END
"#)).unwrap();
    let status=Command::new(format!("{prefix}-windres")).args(["-I",".","-O","coff","-i"]).arg(&rc).arg("-o").arg(&obj).status().expect("windres indisponível");
    assert!(status.success(),"Falha ao gerar recursos Windows");
    println!("cargo:rustc-link-arg-bin=editor-xml={}",obj.display());
}
