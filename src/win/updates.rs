//! WinHTTP worker and non-activating, modeless notification. No XML data leaves the process.
use super::*;
use editor_xml::updater::{self, REPO};
use std::{sync::mpsc::{self, Receiver}, time::{Duration, Instant}};
#[link(name="winhttp")]
extern "system" {
    fn WinHttpOpen(agent:*const u16, access:u32, proxy:*const u16, bypass:*const u16, flags:u32)->H;
    fn WinHttpConnect(session:H, server:*const u16, port:u16, reserved:u32)->H;
    fn WinHttpOpenRequest(connect:H, verb:*const u16, path:*const u16, version:*const u16, referer:*const u16, accept:*const *const u16, flags:u32)->H;
    fn WinHttpSetTimeouts(h:H, resolve:i32, connect:i32, send:i32, receive:i32)->i32;
    fn WinHttpSetOption(h:H, option:u32, value:*const c_void, size:u32)->i32;
    fn WinHttpSendRequest(h:H, headers:*const u16, len:u32, optional:H, optional_len:u32,total:u32,context:usize)->i32;
    fn WinHttpReceiveResponse(h:H,reserved:H)->i32;
    fn WinHttpQueryHeaders(h:H,level:u32,name:*const u16,buffer:H,len:*mut u32,index:*mut u32)->i32;
    fn WinHttpCloseHandle(h:H)->i32;
}
#[link(name="user32")] extern "system" {
    fn SetTimer(h:H,id:usize,ms:u32,callback:H)->usize;
    fn KillTimer(h:H,id:usize)->i32;
    fn GetForegroundWindow()->H;
    fn IsIconic(h:H)->i32;
}
struct Http(H);
impl Drop for Http { fn drop(&mut self){unsafe{WinHttpCloseHandle(self.0);}} }
impl Http { fn new(h:H)->Result<Self,()>{if h.is_null(){Err(())}else{Ok(Self(h))}} }
fn head(path:&str, location:bool)->Result<(u32,String),()> { unsafe {
    let session=Http::new(WinHttpOpen(wide("EditorXML-UpdateCheck").as_ptr(),4,null(),null(),0))?;
    if WinHttpSetTimeouts(session.0,5000,5000,5000,5000)==0{return Err(())}
    let connect=Http::new(WinHttpConnect(session.0,wide("github.com").as_ptr(),443,0))?;
    let request=Http::new(WinHttpOpenRequest(connect.0,wide("HEAD").as_ptr(),wide(path).as_ptr(),null(),null(),null(),0x00800000))?;
    let never=0u32; // WINHTTP_OPTION_REDIRECT_POLICY_NEVER
    if WinHttpSetOption(request.0,88,&never as *const _ as *const c_void,4)==0{return Err(())}
    if WinHttpSendRequest(request.0,null(),0,null_mut(),0,0,0)==0||WinHttpReceiveResponse(request.0,null_mut())==0{return Err(())}
    let mut status=0u32;let mut size=4;
    if WinHttpQueryHeaders(request.0,19|0x20000000,null(),&mut status as *mut _ as H,&mut size,null_mut())==0{return Err(())}
    let mut value=String::new();
    if location && matches!(status,301|302|303|307|308){
        let mut buf=[0u16;2048];let mut bytes=(buf.len()*2) as u32;
        if WinHttpQueryHeaders(request.0,33,null(),buf.as_mut_ptr() as H,&mut bytes,null_mut())==0{return Err(())}
        value=String::from_utf16(&buf[..(bytes as usize/2).min(buf.len())]).map_err(|_|())?.trim_end_matches('\0').to_owned();
    }
    Ok((status,value))
}}
fn arch()->&'static str{if cfg!(target_pointer_width="64"){"x64"}else{"x86"}}
// TEMPORÁRIO — HOMOLOGAÇÃO #24: remover antes do merge.
const TEST_VERSION:&str="0.10.0";
fn query()->Result<Option<String>,()> {
    let (status,location)=head("/LucasOliverStacks/editor-xml-aplic/releases/latest",true)?;
    if !matches!(status,301|302|303|307|308){return Err(())}
    let version=updater::latest_tag(&location).ok_or(())?;
    if !updater::newer(TEST_VERSION,version){return Ok(None)}
    let url=updater::download(version,arch()).ok_or(())?;
    let (status,_)=head(url.strip_prefix("https://github.com").ok_or(())?,false)?;
    if !matches!(status,200|302|303|307){return Err(())}
    Ok(Some(version.to_owned()))
}
fn prefs()->Option<PathBuf>{std::env::var_os("LOCALAPPDATA").map(|p|PathBuf::from(p).join("EditorXMLAPLIC").join("updates-homologacao.txt"))}
pub(super) struct Updates {
    enabled:bool, ignored:String, shown:String, pending:Option<String>,
    rx:Option<Receiver<Result<Option<String>,()>>>, manual:bool, next:Instant,
    pub(super) window:H, version:String, owner:H,
}
impl Updates {
    pub(super) fn new(owner:H)->Self{
        let saved=prefs().and_then(|p|std::fs::read_to_string(p).ok()).unwrap_or_default();
        let mut lines=saved.lines();let enabled=lines.next()!=Some("off");
        let ignored=lines.next().filter(|s|updater::stable(s).is_some()).unwrap_or("").to_owned();
        Self{enabled,ignored,shown:String::new(),pending:None,rx:None,manual:false,next:Instant::now()+Duration::from_secs(10),window:null_mut(),version:String::new(),owner}
    }
    fn save(&self)->Result<(),()>{
        let p=prefs().ok_or(())?;std::fs::create_dir_all(p.parent().ok_or(())?).map_err(|_|())?;
        std::fs::write(p,format!("{}\n{}\n",if self.enabled{"on"}else{"off"},self.ignored)).map_err(|_|())
    }
    pub(super) unsafe fn start_timer(&self){SetTimer(self.owner,924,1000,null_mut());self.menu();}
    unsafe fn menu(&self){CheckMenuItem(GetMenu(self.owner),314,if self.enabled{8}else{0});}
    pub(super) unsafe fn toggle(&mut self){self.enabled=!self.enabled;self.menu();if !self.enabled{self.pending=None;self.hide();}else{self.next=Instant::now()+Duration::from_secs(10);}if self.save().is_err(){MessageBoxW(self.owner,wide("Preferência aplicada nesta sessão; não foi possível gravá-la.").as_ptr(),wide("Atualizações").as_ptr(),0x30);}}
    pub(super) fn start(&mut self,manual:bool){
        self.manual|=manual;
        if self.rx.is_some(){return}
        self.next=Instant::now()+Duration::from_secs(30);
        let (tx,rx)=mpsc::channel();
        if std::thread::Builder::new().name("update-check".into()).spawn(move||{let _=tx.send(query());}).is_ok(){self.rx=Some(rx);}else{self.manual=false;}
    }
    pub(super) unsafe fn tick(&mut self,safe:bool){
        if self.enabled&&self.rx.is_none()&&Instant::now()>=self.next{self.start(false);}
        if !safe{return}
        if let Some(rx)=&self.rx{
            match rx.try_recv(){
                Ok(result)=>{self.rx=None;let manual=std::mem::take(&mut self.manual);
                    match result{
                        Ok(Some(v)) if manual||(self.enabled&&v!=self.ignored&&v!=self.shown)=>{self.pending=Some(v);},
                        Ok(_) if manual=>{MessageBoxW(self.owner,wide("Você está utilizando a versão estável mais recente.").as_ptr(),wide("Atualizações").as_ptr(),0x40);},
                        Err(_) if manual=>{MessageBoxW(self.owner,wide("Não foi possível verificar atualizações. Tente novamente mais tarde.").as_ptr(),wide("Atualizações").as_ptr(),0x30);},
                        _=>{}
                    }
                },
                Err(mpsc::TryRecvError::Disconnected)=>{self.rx=None;self.manual=false;},
                Err(mpsc::TryRecvError::Empty)=>{}
            }
        }
        if let Some(v)=self.pending.take(){self.show(&v);}
    }
    unsafe fn show(&mut self,v:&str){
        self.hide();self.version=v.to_owned();
        let name=wide("AplicUpdateNotice");let inst=GetModuleHandleW(null());
        let class=Class{style:0,proc:Some(notice_proc),cls:0,extra:0,instance:inst,icon:null_mut(),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:6 as H,menu:null(),name:name.as_ptr()};
        RegisterClassW(&class);
        let mut rect:Rect=std::mem::zeroed();GetWindowRect(self.owner,&mut rect);
        let h=CreateWindowExW(0x80|0x10000,name.as_ptr(),wide("HOMOLOGAÇÃO — Nova versão disponível").as_ptr(),0x80c80000,rect.right-490,rect.top+80,470,210,self.owner,null_mut(),inst,null_mut());
        if h.is_null(){return}
        self.window=h;self.shown=v.to_owned();
        let place=|cl:&str,t:&str,id:usize,style:u32,x:i32,y:i32,w:i32,hh:i32|{let c=control(h,cl,t,id,style,0);MoveWindow(c,x,y,w,hh,1);};
        place("STATIC",&format!("Simulação: {TEST_VERSION}     Nova versão: {v} ({})",arch()),1,0,12,12,430,24);
        place("STATIC","O download não substitui o executável em uso.",2,0,12,44,430,22);
        place("BUTTON","&Consultar novidades",3,TAB,12,76,200,26);
        place("BUTTON","&Não avisar novamente sobre esta versão",4,TAB,12,108,430,25);
        place("BUTTON","&Baixar nova versão",5,TAB,12,140,210,28);
        place("BUTTON","&Mais tarde",6,TAB,230,140,210,28);
        ShowWindow(h,4);
    }
    unsafe fn hide(&mut self){if !self.window.is_null(){DestroyWindow(self.window);self.window=null_mut();}}
    pub(super) unsafe fn action(&mut self,id:usize){
        match id{
            3|5=>{let url=if id==3{format!("{REPO}/releases/tag/v{}",self.version)}else{match updater::download(&self.version,arch()){Some(u)=>u,None=>return}};
                if ShellExecuteW(self.owner,wide("open").as_ptr(),wide(&url).as_ptr(),null(),null(),1) as isize<=32{MessageBoxW(self.owner,wide("Não foi possível abrir o navegador.").as_ptr(),wide("Atualizações").as_ptr(),0x30);}
            },
            4=>{self.ignored=self.version.clone();if self.save().is_err(){MessageBoxW(self.owner,wide("Não foi possível gravar a preferência.").as_ptr(),wide("Atualizações").as_ptr(),0x30);}self.hide();},
            6=>self.hide(),_=>{}
        }
    }
    pub(super) unsafe fn safe(&self)->bool{GetForegroundWindow()==self.owner&&IsIconic(self.owner)==0&&IsWindowEnabled(self.owner)!=0}
}
impl Drop for Updates{fn drop(&mut self){unsafe{KillTimer(self.owner,924);}}}
unsafe extern "system" fn notice_proc(h:H,m:u32,w:W,l:L)->R{
    if m==0x111||m==0x10{let id=if m==0x10||w&0xffff==2{6}else{w&0xffff};PostMessageW(GetWindow(h,4),0x111,320+id,0);return 0}
    DefWindowProcW(h,m,w,l)
}
