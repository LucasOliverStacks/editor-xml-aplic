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
    fn GetDpiForWindow(h:H)->u32;
    fn AdjustWindowRectExForDpi(r:*mut Rect,style:u32,menu:i32,ex:u32,dpi:u32)->i32;
    fn MonitorFromWindow(h:H,flags:u32)->H;
    fn GetMonitorInfoW(h:H,info:*mut MonitorInfo)->i32;
}
#[repr(C)] struct MonitorInfo{size:u32,monitor:Rect,work:Rect,flags:u32}
#[link(name="gdi32")] extern "system" {
    fn CreateFontW(height:i32,width:i32,esc:i32,orientation:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H;
    fn DeleteObject(h:H)->i32;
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
fn query()->Result<Option<String>,()> {
    let (status,location)=head("/LucasOliverStacks/editor-xml-aplic/releases/latest",true)?;
    if !matches!(status,301|302|303|307|308){return Err(())}
    let version=updater::latest_tag(&location).ok_or(())?;
    if !updater::newer("0.11.0",version){return Ok(None)}
    let url=updater::download(version,arch()).ok_or(())?;
    let (status,_)=head(url.strip_prefix("https://github.com").ok_or(())?,false)?;
    if !matches!(status,200|302|303|307){return Err(())}
    Ok(Some(version.to_owned()))
}
fn prefs()->Option<PathBuf>{std::env::var_os("LOCALAPPDATA").map(|p|PathBuf::from(p).join("EditorXMLAPLIC").join("updates-homologacao-visual.txt"))}
pub(super) struct Updates {
    enabled:bool, ignored:String, shown:String, pending:Option<String>,
    rx:Option<Receiver<Result<Option<String>,()>>>, manual:bool, next:Instant,
    pub(super) window:H, version:String, owner:H, fonts:[H;2],
}
impl Updates {
    pub(super) fn new(owner:H)->Self{
        let saved=prefs().and_then(|p|std::fs::read_to_string(p).ok()).unwrap_or_default();
        let mut lines=saved.lines();let enabled=lines.next()!=Some("off");
        let ignored=lines.next().filter(|s|updater::stable(s).is_some()).unwrap_or("").to_owned();
        Self{enabled,ignored,shown:String::new(),pending:None,rx:None,manual:false,next:Instant::now()+Duration::from_secs(10),window:null_mut(),version:String::new(),owner,fonts:[null_mut();2]}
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
        self.next=Instant::now()+Duration::from_secs(3600);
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
        let class=Class{style:0,proc:Some(notice_proc),cls:0,extra:0,instance:inst,icon:LoadIconW(inst,1 as *const u16),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:16 as H,menu:null(),name:name.as_ptr()};
        RegisterClassW(&class);
        // Scale geometry from the owner's DPI; use native system colours and fonts.
        let dpi=GetDpiForWindow(self.owner).max(96);
        let scale=|n:i32| ((n as i64*dpi as i64+48)/96) as i32;
        let style=0x80c80000;let ex=0x80|0x10000;
        let mut bounds=Rect{left:0,top:0,right:scale(520),bottom:scale(334)};
        if AdjustWindowRectExForDpi(&mut bounds,style,0,ex,dpi)==0{return}
        let width=bounds.right-bounds.left;let height=bounds.bottom-bounds.top;
        let mut rect:Rect=std::mem::zeroed();GetWindowRect(self.owner,&mut rect);
        let mut x=rect.right-width-scale(24);let mut y=rect.top+scale(80);
        let mut monitor:MonitorInfo=std::mem::zeroed();monitor.size=std::mem::size_of::<MonitorInfo>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(self.owner,2),&mut monitor)!=0{
            x=x.max(monitor.work.left).min((monitor.work.right-width).max(monitor.work.left));
            y=y.max(monitor.work.top).min((monitor.work.bottom-height).max(monitor.work.top));
        }
        let h=CreateWindowExW(ex,name.as_ptr(),wide("HOMOLOGAÇÃO — Atualizações").as_ptr(),style,x,y,width,height,self.owner,null_mut(),inst,null_mut());
        if h.is_null(){return}
        let body=CreateFontW(-scale(14),0,0,0,400,0,0,0,1,0,0,0,0,wide("Segoe UI").as_ptr());
        let heading=CreateFontW(-scale(23),0,0,0,600,0,0,0,1,0,0,0,0,wide("Segoe UI").as_ptr());
        self.fonts=[body,heading];
        let place=|cl:&str,t:&str,id:usize,style:u32,x:i32,y:i32,w:i32,hh:i32|{
            let c=control(h,cl,t,id,style,0);
            if !body.is_null(){SendMessageW(c,0x30,body as W,1);}
            MoveWindow(c,scale(x),scale(y),scale(w),scale(hh),1);c
        };
        let icon=place("STATIC","",10,3,20,18,40,40);
        SendMessageW(icon,0x170,LoadIconW(inst,1 as *const u16) as W,0);
        let title=place("STATIC","Nova versão disponível",11,0,72,16,428,32);
        if !heading.is_null(){SendMessageW(title,0x30,heading as W,1);}
        place("STATIC","Mantenha seu Editor XML APLIC atualizado.",12,0,72,50,428,23);
        place("BUTTON","Informações da atualização",13,7,20,82,480,98);
        place("STATIC","Versão instalada",14,0,36,104,138,20);
        place("STATIC","Nova versão",15,0,186,104,138,20);
        place("STATIC","Arquitetura",16,0,336,104,148,20);
        place("STATIC","0.11.0",17,0,36,130,138,24);
        let latest=place("STATIC",v,18,0,186,127,138,30);
        if !heading.is_null(){SendMessageW(latest,0x30,heading as W,1);}
        place("STATIC",if arch()=="x64"{"64 bits (x64)"}else{"32 bits (x86)"},19,0,336,130,148,24);
        place("STATIC","O download será aberto no navegador. Você pode continuar trabalhando; o executável atual não será substituído.",20,0,20,192,480,42);
        let button_style=if theme::high_contrast_enabled(){0}else{11};
        let download=place("BUTTON","&Baixar nova versão",5,TAB|if button_style==0{1}else{button_style},20,246,172,34);
        let notes=place("BUTTON","&Consultar novidades",3,TAB|button_style,200,246,160,34);
        let later=place("BUTTON","&Mais tarde",6,TAB|button_style,368,246,132,34);
        // Keep the existing explicit ignore action rather than silently saving a checkbox.
        // A separate row avoids crowding the primary actions.
        let ignore=place("BUTTON","&Não avisar novamente sobre esta versão",4,TAB|button_style,20,286,480,28);
        // The client height includes the preference row.
        if [icon,title,latest,download,notes,later,ignore].iter().any(|c|c.is_null()){DestroyWindow(h);self.release_fonts();return}
        self.window=h;self.shown=v.to_owned();
        ShowWindow(h,4);
    }
    unsafe fn release_fonts(&mut self){for font in &mut self.fonts{if !font.is_null(){DeleteObject(*font);*font=null_mut();}}}
    unsafe fn hide(&mut self){if !self.window.is_null(){DestroyWindow(self.window);self.window=null_mut();}self.release_fonts();}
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
impl Drop for Updates{fn drop(&mut self){unsafe{KillTimer(self.owner,924);self.release_fonts();}}}
unsafe extern "system" fn notice_proc(h:H,m:u32,w:W,l:L)->R{
    if m==0x111||m==0x10{let id=if m==0x10||w&0xffff==2{6}else{w&0xffff};if matches!(id,3..=6)&& (m==0x10||w>>16==0){PostMessageW(GetWindow(h,4),0x111,320+id,0);}return 0}
    if m==0x2b && matches!(w,3..=6) && l!=0{
        let d=&*(l as *const theme::DrawItem);
        let t=Theme::new(h);
        if t.button(d,&get(d.hwnd),w==5){return 1}
    }
    // IsDialogMessage uses these messages on a custom modeless window.
    if m==0x400{return 0x534b0005;} // DM_GETDEFID: DC_HASDEFID, download
    if m==0x401{return 1;} // DM_SETDEFID
    DefWindowProcW(h,m,w,l)
}
