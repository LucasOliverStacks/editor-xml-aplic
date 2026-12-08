#![cfg_attr(windows,windows_subsystem="windows")]
#[cfg(not(windows))] fn main(){println!("Interface disponível no Windows.");}
#[cfg(windows)] fn main(){win::run()}
#[cfg(windows)] mod win {
use editor_xml::{Xml,pretty,xml_encoding::{self,Encoding},history::{History,Action},filters::{Filters,Group,Rule,Op,cell,number}};use std::collections::BTreeSet;use std::{path::PathBuf,ptr::{null,null_mut},ffi::c_void,io::Write};
use std::os::windows::ffi::{OsStrExt,OsStringExt};
mod theme;
mod icons;
mod syntax_view;
mod hash_dialog;
mod duplicates_dialog;
mod list_values_dialog;
mod insert_row_dialog;
mod updates;
use editor_xml::duplicates::{self,Criteria,Results};
#[derive(Clone)] enum ActiveFilter { Column(String), Advanced, Duplicates, Marked }
use theme::Theme;
type H=*mut c_void; type W=usize;type L=isize;type R=isize;
#[repr(C)] struct Rect{left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)] struct Point{x:i32,y:i32}
#[repr(C)] struct MinMax{reserved:Point,max_size:Point,max_position:Point,min_track:Point,max_track:Point}
#[repr(C)] struct Msg{hwnd:H,message:u32,w:W,l:L,time:u32,pt:Point,private:u32}
#[repr(C)] struct Class{style:u32,proc:Option<unsafe extern "system" fn(H,u32,W,L)->R>,cls:i32,extra:i32,instance:H,icon:H,cursor:H,bg:H,menu:*const u16,name:*const u16}
#[repr(C)] struct Ofn{size:u32,owner:H,instance:H,filter:*const u16,custom:*mut u16,max_custom:u32,index:u32,file:*mut u16,max_file:u32,title_file:*mut u16,max_title:u32,initial:*const u16,title:*const u16,flags:u32,offset:u16,ext:u16,default_ext:*const u16,data:L,hook:H,template:*const u16,reserved:H,reserved2:u32,flags_ex:u32}
#[repr(C)] struct Col{mask:u32,fmt:i32,cx:i32,text:*mut u16,textmax:i32,sub:i32,image:i32,order:i32,min:i32,default:i32,ideal:i32}
#[repr(C)] struct Item{mask:u32,item:i32,sub:i32,state:u32,state_mask:u32,text:*mut u16,textmax:i32,image:i32,param:L,indent:i32,group:i32,columns:u32,col:*mut u32,formats:*mut i32,group_index:i32}
#[repr(C)] struct Hdr{hwnd:H,id:W,code:i32}
#[repr(C)] struct HitTest{pt:Point,flags:u32,item:i32,sub:i32,group:i32}
#[repr(C)] struct Activate{hdr:Hdr,item:i32,sub:i32,new_state:u32,old_state:u32,changed:u32,point:Point,param:L,key:u32}
#[repr(C)] struct CustomDraw{hdr:Hdr,stage:u32,dc:H,rect:Rect,item:W,state:u32,param:L}
#[repr(C)] struct ListDraw{base:CustomDraw,text_color:u32,bg_color:u32,sub:i32}
#[link(name="user32")] extern "system"{fn GetWindow(h:H,cmd:u32)->H;fn GetCursorPos(p:*mut Point)->i32;fn DestroyMenu(h:H)->i32;fn TrackPopupMenu(menu:H,flags:u32,x:i32,y:i32,reserved:i32,owner:H,rect:*const Rect)->u32;fn GetWindowRect(h:H,r:*mut Rect)->i32;fn IsDialogMessageW(h:H,m:*mut Msg)->i32;fn DrawMenuBar(h:H)->i32;fn CreateMenu()->H;fn CreatePopupMenu()->H;fn AppendMenuW(h:H,flags:u32,id:W,t:*const u16)->i32;fn SetMenu(h:H,menu:H)->i32;fn GetMenu(h:H)->H;fn EnableMenuItem(h:H,id:u32,flags:u32)->u32;fn CheckMenuItem(h:H,id:u32,flags:u32)->u32;fn LoadIconW(h:H,name:*const u16)->H;fn RegisterClassW(c:*const Class)->u16;fn CreateWindowExW(ex:u32,cl:*const u16,t:*const u16,style:u32,x:i32,y:i32,cx:i32,cy:i32,parent:H,menu:H,inst:H,param:H)->H;fn DefWindowProcW(h:H,m:u32,w:W,l:L)->R;fn ShowWindow(h:H,n:i32)->i32;fn UpdateWindow(h:H)->i32;fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->R;fn PostQuitMessage(n:i32);fn DestroyWindow(h:H)->i32;fn SendMessageW(h:H,m:u32,w:W,l:L)->R;fn SetWindowTextW(h:H,s:*const u16)->i32;fn GetWindowTextW(h:H,s:*mut u16,n:i32)->i32;fn GetWindowTextLengthW(h:H)->i32;fn MoveWindow(h:H,x:i32,y:i32,w:i32,hh:i32,repaint:i32)->i32;fn GetClientRect(h:H,r:*mut Rect)->i32;fn MapWindowPoints(from:H,to:H,p:*mut Point,count:u32)->i32;fn SetWindowPos(h:H,after:H,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;fn EnableWindow(h:H,b:i32)->i32;fn MessageBoxW(h:H,t:*const u16,c:*const u16,flags:u32)->i32;fn LoadCursorW(h:H,n:*const u16)->H;fn SetFocus(h:H)->H;fn GetFocus()->H;fn GetActiveWindow()->H;fn IsWindowVisible(h:H)->i32;fn IsWindowEnabled(h:H)->i32;fn IsChild(parent:H,child:H)->i32;fn GetKeyState(k:i32)->i16;fn PostMessageW(h:H,m:u32,w:W,l:L)->i32;fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32;fn RedrawWindow(h:H,r:*const Rect,region:H,flags:u32)->i32;fn GetSysColor(n:i32)->u32;fn OpenClipboard(h:H)->i32;fn CloseClipboard()->i32;fn EmptyClipboard()->i32;fn SetClipboardData(fmt:u32,h:H)->H;fn GetClipboardData(fmt:u32)->H;}
#[link(name="kernel32")] extern "system"{fn GetModuleHandleW(s:*const u16)->H;fn GlobalAlloc(flags:u32,size:usize)->H;fn GlobalLock(h:H)->H;fn GlobalUnlock(h:H)->i32;fn GlobalFree(h:H)->H;fn GlobalSize(h:H)->usize;}
#[link(name="gdi32")] extern "system"{fn GetStockObject(n:i32)->H;}
#[link(name="shell32")] extern "system"{fn ShellExecuteW(h:H,operation:*const u16,file:*const u16,parameters:*const u16,directory:*const u16,show:i32)->H;}
#[link(name="comdlg32")] extern "system"{fn GetOpenFileNameW(o:*mut Ofn)->i32;}
#[link(name="comctl32")] extern "system"{fn InitCommonControls();}
const APP_VERSION:&str=env!("CARGO_PKG_VERSION");
const BASE:u32=0x1000;const CHILD:u32=0x40000000;const VISIBLE:u32=0x10000000;const TAB:u32=0x10000;
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
unsafe fn text(h:H,s:&str){SetWindowTextW(h,wide(s).as_ptr());}
unsafe fn get(h:H)->String{let mut v=vec![0;GetWindowTextLengthW(h).max(0) as usize+1];let n=GetWindowTextW(h,v.as_mut_ptr(),v.len() as i32);String::from_utf16_lossy(&v[..n.max(0) as usize])}
// For nested messages (e.g. validation in the filter dialog), restore its own focus.
unsafe fn message(h:H,title:&str,s:&str,flags:u32)->i32{
 let previous=GetFocus();
 let result=MessageBoxW(h,wide(s).as_ptr(),wide(title).as_ptr(),flags);
 if GetActiveWindow()==h && !previous.is_null() && IsChild(h,previous)!=0 && IsWindowVisible(previous)!=0 && IsWindowEnabled(previous)!=0 {SetFocus(previous);}
 result
}
unsafe fn ask(h:H,s:&str,flags:u32)->i32{message(h,"Editor XML APLIC",s,flags)}
const RESTORE_VIEW_FOCUS:u32=0x8002;
const REPAINT_BUTTON:u32=0x8003;
// EnableWindow can synchronously request owner drawing while APP is detached
// or the command dispatcher is busy. Queue a fresh paint after the command.
unsafe fn button_enabled(owner:H,button:H,enabled:bool){
 if (IsWindowEnabled(button)!=0)!=enabled {
  EnableWindow(button,enabled as i32);
  InvalidateRect(button,null(),0);
  PostMessageW(owner,REPAINT_BUTTON,button as W,0);
 }
}
unsafe fn control(h:H,cl:&str,t:&str,id:usize,style:u32,ex:u32)->H{let c=CreateWindowExW(ex,wide(cl).as_ptr(),wide(t).as_ptr(),CHILD|VISIBLE|style,0,0,10,10,h,id as H,GetModuleHandleW(null()),null_mut());SendMessageW(c,0x30,GetStockObject(17) as W,1);c}
struct Panel{owner:H,dialog:H,advanced_caption:H,items:Vec<H>,group:H,logic:H,global:H,column:H,op:H,value:H,rules:H,search:H,values:H,caption:H,mode:u8,active_col:Option<String>,all_values:BTreeSet<String>,chosen:BTreeSet<String>,shown:Vec<String>,draft:Filters,list_value:String,showing_list:bool,scalar_value:String,rule_ids:Vec<(usize,usize)>}
struct App{updates:updates::Updates,only_marked:bool,marked_filter:H,duplicates_dialog:Option<duplicates_dialog::DuplicatesDialog>,duplicate_criteria:Option<Criteria>,duplicate_results:Results,hash_dialog:Option<hash_dialog::HashDialog>,hash_status:String,history:History,path_field:H,path_copy:H,path_open:H,theme:Theme,cursor:Option<(usize,usize)>,checked:BTreeSet<usize>,check_anchor:Option<usize>,h:H,grid:H,record:H,record_mode:bool,code:H,filter:H,edit:H,info:H,save:H,cancel:H,buttons:Vec<H>,xml:Option<Xml>,path:Option<PathBuf>,original:Vec<u8>,encoding:Encoding,repair:bool,visible:Vec<usize>,cols:usize,editing:Option<(usize,String)>,code_mode:bool,preview_valid:bool,filters:Filters,panel:Panel,sort:Option<(String,bool)>,active:H,active_list:H,remove_filter:H,active_keys:Vec<ActiveFilter>}
static mut APP:*mut App=null_mut();
impl App{
unsafe fn new(h:H)->Self{let mut buttons=Vec::new();for (id,t) in [(101,"Abrir…"),(102,"Salvar"),(109,"Cancelar"),(103,"Atualizar"),(104,"Tabela / XML"),(105,"Excluir linhas"),(106,"Limpar filtros"),(107,"Filtros avançados"),(110,"Desfazer"),(111,"Refazer"),(134,"Gerar Hash"),(135,"Localizar duplicados"),(144,"Inserir linha"),(145,"Duplicar linha")]{buttons.push(control(h,"BUTTON",t,id,TAB,0));}let filter=control(h,"EDIT","",120,TAB|0x80,0x200);SendMessageW(filter,0x1501,1,wide("Pesquisar em todas as colunas...").as_ptr() as L);let marked_filter=control(h,"BUTTON","Somente marcados (0)",140,TAB|3,0);let path_field=control(h,"EDIT","Nenhum arquivo aberto",130,TAB|0x80|0x800,0x200);let path_copy=control(h,"BUTTON","Copiar caminho",131,TAB,0);let path_open=control(h,"BUTTON","Abrir pasta",132,TAB,0);EnableWindow(path_copy,0);EnableWindow(path_open,0);let grid=control(h,"SysListView32","",121,TAB|1|0x04000000,0x200);// LVS_EX_DOUBLEBUFFER | LVS_EX_CHECKBOXES | LVS_EX_GRIDLINES
SendMessageW(grid,BASE+54,0,0x10005);let record=control(h,"SysListView32","",133,TAB|1|0x04000000,0x200);SendMessageW(record,BASE+54,0,0x10000);ShowWindow(record,0);let code=syntax_view::create(h);SendMessageW(code,0xC5,0x7ffffffe,0);SendMessageW(code,0x30,GetStockObject(11) as W,1);ShowWindow(code,0);let edit=control(h,"EDIT","",123,TAB|4|0x40|0x80|0x04000000,0);SendMessageW(edit,0x30,SendMessageW(grid,0x31,0,0) as W,1);SendMessageW(edit,0xC5,0x7ffffffe,0);ShowWindow(edit,0);let info=control(h,"STATIC","Abra um arquivo XML",125,0,0);let active=control(h,"STATIC","Sem filtros ativos",127,0,0);let active_list=control(h,"COMBOBOX","",128,TAB|3|0x200000,0);let remove_filter=control(h,"BUTTON","Remover filtro",129,TAB,0);let panel=Panel::new(h);Self{updates:updates::Updates::new(h),only_marked:false,marked_filter,duplicates_dialog:None,duplicate_criteria:None,duplicate_results:Results::default(),hash_dialog:None,hash_status:String::new(),history:History::default(),path_field,path_copy,path_open,theme:Theme::new(h),cursor:None,checked:BTreeSet::new(),check_anchor:None,active_list,remove_filter,active_keys:vec![],h,grid,record,record_mode:false,code,filter,edit,info,active,panel,filters:Filters::default(),sort:None,save:buttons[1],cancel:buttons[2],buttons,xml:None,path:None,original:vec![],encoding:Encoding::Utf8,repair:false,visible:vec![],cols:0,editing:None,code_mode:false,preview_valid:false}}
unsafe fn layout(&mut self){self.commit();let mut r:Rect=std::mem::zeroed();GetClientRect(self.h,&mut r);let w=r.right.max(250);let h=r.bottom.max(220);let (pad,bh,gap,search_y,search_h,filter_y,base) = (8,28,5,43,28,76,100);let mut x=pad;for (idx,ww) in [(0,82),(1,88),(2,92),(3,96),(4,116),(12,112),(13,120),(5,120),(8,96),(9,96)]{MoveWindow(self.buttons[idx],x,pad,ww,bh,1);x+=ww+gap;}let path_y=search_y;let shift=search_h+gap;let path_width=(w-2*pad-362-3*gap).max(100);MoveWindow(self.path_field,pad,path_y,path_width,search_h,1);MoveWindow(self.path_copy,pad+path_width+gap,path_y,126,search_h,1);MoveWindow(self.path_open,pad+path_width+126+2*gap,path_y,116,search_h,1);MoveWindow(self.buttons[10],pad+path_width+242+3*gap,path_y,120,search_h,1);let search_y=search_y+shift;let filter_y=filter_y+shift;let base=base+shift;let search_width=(w-2*pad-190-120-158-195-4*gap).max(100);MoveWindow(self.filter,pad,search_y,search_width,search_h,1);let mut sx=pad+search_width+gap;MoveWindow(self.marked_filter,sx,search_y,190,search_h,1);sx+=190+gap;MoveWindow(self.buttons[6],sx,search_y,120,search_h,1);sx+=120+gap;MoveWindow(self.buttons[7],sx,search_y,158,search_h,1);sx+=158+gap;MoveWindow(self.buttons[11],sx,search_y,195,search_h,1);let aw=(w/3).max(170);MoveWindow(self.active,pad,filter_y,aw,22,1);MoveWindow(self.active_list,aw+pad+4,filter_y-2,(w-aw-170).max(80),180,1);MoveWindow(self.remove_filter,w-151,filter_y-3,143,25,1);let top=if self.panel.mode==2{self.panel.layout(w,base-100);base+245}else{base};MoveWindow(self.grid,pad,top,w-2*pad,(h-top-34).max(30),1);MoveWindow(self.record,pad,top,w-2*pad,(h-top-34).max(30),1);if self.record_mode{self.record_width();}MoveWindow(self.code,pad,top,w-2*pad,(h-top-34).max(30),1);MoveWindow(self.info,pad,h-28,w-2*pad,24,1);}
unsafe fn apply_theme(&mut self,next:Option<Theme>){self.commit();let old=next.map(|t|std::mem::replace(&mut self.theme,t));let t=&self.theme;t.title(self.h);for h in [self.grid,self.record,self.filter,self.edit,self.info,self.active,self.active_list,self.remove_filter,self.path_field,self.path_copy,self.path_open,self.marked_filter].into_iter().chain(self.buttons.iter().copied()).chain(self.panel.items.iter().enumerate().filter(|(i,_)|(201..=224).contains(&(*i+200))).map(|(_,h)|*h)){t.control(h);InvalidateRect(h,null(),1);}t.grid_theme(self.grid);t.grid_theme(self.record);let custom=t.custom_buttons();for h in self.buttons.iter().copied().chain([self.remove_filter,self.path_copy,self.path_open]).chain(self.panel.items.iter().enumerate().filter(|(i,_)|matches!(*i+200,208..=214|217..=224)).map(|(_,h)|*h)){SendMessageW(h,0xf4,if custom{11}else{0},1);InvalidateRect(h,null(),1);PostMessageW(self.h,REPAINT_BUTTON,h as W,0);}InvalidateRect(self.code,null(),1);self.layout();InvalidateRect(self.h,null(),1);InvalidateRect(self.grid,null(),1);drop(old);}
fn dirty(&self)->bool{self.repair||self.edits_dirty()}
fn edits_dirty(&self)->bool{self.xml.as_ref().is_some_and(|x|x.dirty())||self.editing.as_ref().is_some_and(|(i,k)|unsafe{self.xml.as_ref().and_then(|x|x.rows[*i].cells.get(k)).is_some_and(|c|c.value!=get(self.edit))})}
unsafe fn status(&self){self.update_check_header();let d=self.dirty();let title=match &self.path{Some(p)=>format!("{}{} — Editor XML APLIC v{}",p.file_name().unwrap_or(p.as_os_str()).to_string_lossy(),if d{" *"}else{""},APP_VERSION),None=>format!("Editor XML APLIC v{}",APP_VERSION)};text(self.h,&title);button_enabled(self.h,self.save,d);let edits=self.edits_dirty();button_enabled(self.h,self.cancel,edits);button_enabled(self.h,self.buttons[8],self.history.can_undo());button_enabled(self.h,self.buttons[9],self.history.can_redo());button_enabled(self.h,self.buttons[10],self.path.is_some());button_enabled(self.h,self.buttons[11],self.xml.as_ref().is_some_and(|x|!x.columns.is_empty()));EnableWindow(self.marked_filter,(self.xml.is_some()&&!self.code_mode) as i32);SendMessageW(self.marked_filter,0xf1,self.only_marked as W,0);let marked_label=format!("Somente marcados ({})",self.checked.len());if get(self.marked_filter)!=marked_label{text(self.marked_filter,&marked_label);}let caption=if d{"Salvar *"}else{"Salvar"};if get(self.save)!=caption{text(self.save,caption);PostMessageW(self.h,REPAINT_BUTTON,self.save as W,0);}InvalidateRect(self.save,null(),0);let menu=GetMenu(self.h);if !menu.is_null(){EnableMenuItem(menu,140,if self.xml.is_some()&&!self.code_mode{0}else{1});CheckMenuItem(menu,140,if self.only_marked{8}else{0});EnableMenuItem(menu,134,if self.path.is_some(){0}else{1});EnableMenuItem(menu,135,if self.xml.as_ref().is_some_and(|x|!x.columns.is_empty()){0}else{1});for id in [136,137,139]{EnableMenuItem(menu,id,if self.duplicate_criteria.is_some()&&!self.code_mode{0}else{1});}for id in [141,142,143]{EnableMenuItem(menu,id,if !self.visible.is_empty()&&!self.code_mode{0}else{1});}EnableMenuItem(menu,138,if !self.checked.is_empty()&&!self.code_mode{0}else{1});EnableMenuItem(menu,102,if d{0}else{1});EnableMenuItem(menu,109,if edits{0}else{1});EnableMenuItem(menu,110,if self.history.can_undo(){0}else{1});EnableMenuItem(menu,111,if self.history.can_redo(){0}else{1});}self.status_info();}
unsafe fn status_info(&self){self.update_insert_actions();let (total,inserted)=self.xml.as_ref().map(|x|x.rows.iter().filter(|r|!r.removed).fold((0usize,0usize),|(n,m),r|(n+1,m+usize::from(r.is_new())))).unwrap_or((0,0));let cell_hint=if self.code_mode{"".to_string()}else if let (Some((id,col)),Some(x))=(self.cursor,self.xml.as_ref()){let row=id+1;let col_name=if col==0{"Checkbox".into()}else if col==1{"#".into()}else{x.columns.get(col-2).cloned().unwrap_or_else(||"?".into())};if self.record_mode{format!(" | Registro {}/{} (linha #{row}) | Campo: {col_name} | {} | Tab: tabela",self.visible.iter().position(|&v|v==id).map(|v|v+1).unwrap_or(0),self.visible.len(),if self.checked.contains(&id){"Marcado"}else{"Não marcado"})}else{format!(" | Célula ativa: linha {row}, coluna {col_name}")}}else{"".into()};text(self.info,&format!("{} | Inseridos: {inserted}{}{}{}",if self.code_mode{format!("XML completo: {total} registros | Filtros afetam somente a tabela")}else{format!("Exibidos: {} / {} | Marcados: {}/{}{} | Setas: navegar | Enter/F2: editar | Ctrl+S: salvar",self.visible.len(),total,self.visible.iter().filter(|&&i|self.checked.contains(&i)).count(),self.checked.len(),if self.duplicate_criteria.is_some(){format!(" | Duplicados no escopo: {} grupos, {} registros, {} excedentes",self.duplicate_results.groups.len(),self.duplicate_results.involved(),self.duplicate_results.excess())}else{String::new()})},cell_hint,if self.repair{" | Conversão UTF-8 pendente"}else{""},if self.path.is_none(){String::new()}else if self.dirty(){" | Hash: alterações pendentes".into()}else if self.hash_status.is_empty(){" | Hash: não verificado".into()}else{format!(" | Hash (última consulta): {}",self.hash_status)}));}
unsafe fn clear_edit(&mut self){self.editing=None;ShowWindow(self.edit,0);text(self.edit,"");EnableWindow(self.edit,0);}
unsafe fn commit(&mut self){if let Some((i,k))=self.editing.take(){let value=get(self.edit);let mut changed=false;if let Some(x)=self.xml.as_mut(){if let Some(c)=x.rows[i].cells.get_mut(&k){changed=c.value!=value;if changed{let abandoned=self.history.push(Action::Cell{row:i,key:k.clone(),before:std::mem::replace(&mut c.value,value.clone()),after:value.clone()});x.forget_inactive(&abandoned);}}if let (Some(row),Some(col))=(self.visible.iter().position(|&r|r==i),x.columns.iter().position(|c|c==&k)){let mut t=wide(&value);let mut item:Item=std::mem::zeroed();item.mask=1;item.item=row as i32;item.sub=col as i32+2;item.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+116,row,&item as *const _ as L);}}self.clear_edit();if let Some(row)=self.visible.iter().position(|&r|r==i){if let Some(col)=self.xml.as_ref().and_then(|x|x.columns.iter().position(|c|c==&k)){self.invalidate_cell(row,col+2);}}if changed{self.preview_valid=false;}if self.record_mode{self.populate_record();}self.status();if changed&&(self.duplicate_criteria.is_some()||self.filters.count()>0||!get(self.filter).is_empty()||self.sort.is_some()){PostMessageW(self.h,0x8001,0,0);}}}
unsafe fn cancel_edit(&mut self){self.clear_edit();SetFocus(self.focus_grid());self.status();}
unsafe fn confirm(&mut self)->bool{if !self.dirty(){return true}match self.ask_main("Existem alterações não salvas. Salvar antes de continuar?",0x23){6=>self.save_file(),7=>true,_=>false}}
unsafe fn open_dialog(&mut self){if !self.confirm(){return}let mut buf=vec![0u16;32768];let mut o:Ofn=std::mem::zeroed();o.size=std::mem::size_of::<Ofn>() as u32;o.owner=self.h;let f=wide("Arquivos XML\0*.xml\0Todos os arquivos\0*.*\0");o.filter=f.as_ptr();o.file=buf.as_mut_ptr();o.max_file=buf.len() as u32;o.flags=0x1000|0x800|0x80000|8;if GetOpenFileNameW(&mut o)!=0{let n=buf.iter().position(|&x|x==0).unwrap_or(buf.len());self.load(PathBuf::from(std::ffi::OsString::from_wide(&buf[..n])));}self.after_dialog();}
unsafe fn load(&mut self,p:PathBuf){let p=match std::path::absolute(&p){Ok(p)=>p,Err(e)=>{self.ask_main(&format!("Não foi possível resolver o caminho: {e}"),0x10);return}};let result=(||->Result<(Xml,Vec<u8>,bool,Encoding),String>{let b=std::fs::read(&p).map_err(|e|e.to_string())?;let encoding=xml_encoding::declared(&b)?.unwrap_or_default();let (mut s,mut repair)=if encoding==Encoding::Latin1{(xml_encoding::decode_latin1(&b),false)}else{match String::from_utf8(b.clone()){Ok(s)=>(s,false),Err(_)=>{if b.starts_with(&[0xff,0xfe])||b.starts_with(&[0xfe,0xff])||b.contains(&0){return Err("UTF-16 ou formato binário não suportado".into())}if self.ask_main("O arquivo contém bytes inválidos em UTF-8. Interpretar como Windows-1252 e converter para UTF-8 no próximo salvamento? Confira os caracteres antes de salvar.",0x34)!=6{return Err("Abertura cancelada".into())}let (s,_,bad)=encoding_rs::WINDOWS_1252.decode(&b);if bad{return Err("Codificação não reconhecida".into())}(s.into_owned(),true)}}};let start=if s.starts_with('\u{feff}'){3}else{0};if s[start..].starts_with("<?xml")&&s.as_bytes().get(start+5).is_some_and(|b|b.is_ascii_whitespace()){let end=s.find("?>").ok_or("Declaração XML inválida")?;let decl=&s[start..end];if xml_encoding::declared(s.as_bytes())?.is_none(){if self.ask_main("Declaração sem encoding. Adicionar encoding=\"UTF-8\" ao salvar?",0x34)==6{let pos=decl.find("standalone").map(|i|start+i).unwrap_or(end);s.insert_str(pos," encoding=\"UTF-8\" ");repair=true;}}}else if self.ask_main("XML sem declaração. Adicionar declaração UTF-8 ao salvar?",0x34)==6{s.insert_str(start,"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");repair=true;}let x=Xml::parse(s)?;Ok((x,b,repair,encoding))})();match result{Ok((x,b,r,encoding))=>{self.clear_edit();self.cursor=None;self.checked.clear();self.check_anchor=None;self.preview_valid=false;self.history.clear();self.xml=Some(x);text(self.path_field,&p.to_string_lossy());SendMessageW(self.path_field,0xb1,0,0);button_enabled(self.h,self.path_copy,true);button_enabled(self.h,self.path_open,true);self.path=Some(p);self.hash_status.clear();self.original=b;self.encoding=encoding;self.repair=r;self.code_mode=false;self.record_mode=false;ShowWindow(self.record,0);self.filters=Filters::default();self.only_marked=false;self.duplicate_criteria=None;self.duplicate_results=Results::default();self.sort=None;self.panel.hide();self.layout();ShowWindow(self.code,0);ShowWindow(self.grid,5);text(self.filter,"");self.rebuild(true);},Err(e)=>{self.ask_main(&e,0x10);}}}
unsafe fn discard_changes(&mut self){
 self.commit();if !self.edits_dirty(){return}
 let prompt=if self.repair{"Descartar todas as edições, inserções e exclusões não salvas? A conversão UTF-8 pendente será mantida."}else{"Descartar todas as alterações não salvas? Os valores originais e os registros excluídos serão restaurados; os registros novos serão descartados."};
 if self.ask_main(prompt,0x134)!=6{return}
 if let Some(x)=&mut self.xml{x.discard_changes();self.checked.retain(|&i|x.rows.get(i).is_some_and(|r|!r.removed));}self.check_anchor=None;self.history.clear();
 self.preview_valid=false;self.rebuild(false);self.after_dialog();
}
unsafe fn save_file(&mut self)->bool{self.commit();let result=(||->Result<(Xml,Vec<u8>),String>{let p=self.path.as_ref().ok_or("Nenhum arquivo aberto")?;let x=self.xml.as_ref().ok_or("Nenhum XML")?;let out=x.render()?;let next=Xml::parse(out.clone())?;let bytes=self.encoding.encode(&out)?;if std::fs::read(p).map_err(|e|e.to_string())?!=self.original{return Err("O arquivo foi alterado externamente. Salvamento bloqueado para evitar sobrescrever dados. Faça uma cópia das alterações antes de atualizar.".into())}let mut tmp=tempfile::NamedTempFile::new_in(p.parent().unwrap_or(std::path::Path::new("."))).map_err(|e|e.to_string())?;tmp.write_all(&bytes).and_then(|_|tmp.as_file().sync_all()).map_err(|e|e.to_string())?;if std::fs::read(p).map_err(|e|e.to_string())?!=self.original{return Err("Arquivo alterado externamente".into())}tmp.persist(p).map_err(|e|e.to_string())?;Ok((next,bytes))})();match result{Ok((x,b))=>{let columns_changed=self.xml.as_ref().is_some_and(|old|old.columns!=x.columns);self.cursor=None;self.only_marked=false;self.checked.clear();self.check_anchor=None;self.preview_valid=false;self.history.clear();self.xml=Some(x);self.hash_status.clear();self.original=b;self.repair=false;self.rebuild(columns_changed);true},Err(e)=>{self.ask_main(&e,0x10);self.status();false}}}
unsafe fn refresh_preview(&mut self){if self.preview_valid{return}if let Some(x)=&self.xml{match x.render().and_then(|s|pretty(&s)){Ok(s)=>{syntax_view::show(self.code,&s);self.preview_valid=true;},Err(e)=>syntax_view::show(self.code,&e)}}else{text(self.code,"");}}
unsafe fn rebuild(&mut self,columns:bool){let keep_search_focus=GetFocus()==self.filter;SendMessageW(self.grid,0xB,0,0);SendMessageW(self.grid,BASE+9,0,0);if columns{for _ in 0..self.cols{SendMessageW(self.grid,BASE+28,0,0);}self.cols=0;}if let Some(x)=&self.xml{if columns{let mut t=wide("");let mut c:Col=std::mem::zeroed();c.mask=7;c.cx=32;c.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+97,0,&c as *const _ as L);self.cols+=1;let mut t=wide("#");let mut c:Col=std::mem::zeroed();c.mask=7;c.cx=52;c.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+97,1,&c as *const _ as L);self.cols+=1;for (i,k) in x.columns.iter().enumerate(){let mut t=wide(k);let mut c:Col=std::mem::zeroed();c.mask=7;c.cx=(k.len() as i32*8+40).clamp(100,300);c.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+97,i+2,&c as *const _ as L);self.cols+=1;}}self.visible=x.filtered(&get(self.filter));self.visible.retain(|&i|self.filters.matches(&x.rows[i]));self.duplicate_results=if let Some(c)=&self.duplicate_criteria{duplicates::find(x,c,&self.visible)}else{Results::default()};if self.duplicate_criteria.is_some(){self.visible.retain(|i|self.duplicate_results.membership.contains_key(i));}if self.only_marked{self.visible.retain(|i|self.checked.contains(i));}if let Some((k,desc))=&self.sort{self.visible.sort_by(|&a,&b|{let ord=cell(&x.rows[a],k).cmp(cell(&x.rows[b],k));if *desc{ord.reverse()}else{ord}});}if self.duplicate_criteria.is_some(){let membership=&self.duplicate_results.membership;self.visible.sort_by_key(|i|membership[i]);}for (i,k) in x.columns.iter().enumerate(){let mark=if self.filters.columns.contains_key(k){" [*]"}else{""};let sort_mark=match &self.sort{Some((key,false)) if key==k=>" ↑",Some((key,true)) if key==k=>" ↓",_=>""};let mut t=wide(&format!("{k}{mark}{sort_mark}"));let mut c:Col=std::mem::zeroed();c.mask=4;c.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+96,i+2,&c as *const _ as L);}for (i,&idx) in self.visible.iter().enumerate(){let row=&x.rows[idx];let mut n=wide("");let mut first:Item=std::mem::zeroed();first.mask=1|8;first.state_mask=0xf000;first.state=if self.checked.contains(&idx){0x2000}else{0x1000};first.item=i as i32;first.text=n.as_mut_ptr();SendMessageW(self.grid,BASE+77,0,&first as *const _ as L);SendMessageW(self.grid,BASE+43,i,&first as *const _ as L);let mut num=wide(&(idx+1).to_string());let mut number:Item=std::mem::zeroed();number.mask=1;number.item=i as i32;number.sub=1;number.text=num.as_mut_ptr();SendMessageW(self.grid,BASE+116,i,&number as *const _ as L);for (j,k) in x.columns.iter().enumerate(){let mut t=wide(row.cells.get(k).map(|c|c.value.as_str()).unwrap_or(""));let mut item:Item=std::mem::zeroed();item.mask=1;item.item=i as i32;item.sub=j as i32+2;item.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+116,i,&item as *const _ as L);}}}SendMessageW(self.grid,0xB,1,0);if self.code_mode{self.refresh_preview();}else if self.record_mode{self.restore_record_with_focus(!keep_search_focus);}else{self.restore_cursor_with_focus(!keep_search_focus);}ShowWindow(self.grid,if self.code_mode||self.record_mode{0}else{5});ShowWindow(self.record,if self.record_mode&&!self.code_mode{5}else{0});InvalidateRect(self.grid,null(),0);self.status();let mut names=self.filters.columns.keys().map(|k|format!("{} ({} valores)",k,self.filters.columns[k].len())).collect::<Vec<_>>();self.active_keys=self.filters.columns.keys().cloned().map(ActiveFilter::Column).collect();if !self.filters.groups.is_empty(){let summaries=self.filters.groups.iter().flat_map(|g|g.rules.iter()).filter(|r|r.op.list()).map(|r|format!("{} — {} ({})",r.column,r.op.label(),r.summary())).collect::<Vec<_>>();names.push(if summaries.is_empty(){"Condições avançadas (editar em Filtros avançados)".into()}else{format!("Avançados: {}",summaries.join(" | "))});self.active_keys.push(ActiveFilter::Advanced);}if let Some(c)=&self.duplicate_criteria{let label=c.columns.as_ref().map(|v|v.join(" + ")).unwrap_or_else(||"Todas as colunas".into());names.push(format!("Duplicados: {label} | {} grupos / {} registros / {} excedentes",self.duplicate_results.groups.len(),self.duplicate_results.involved(),self.duplicate_results.excess()));self.active_keys.push(ActiveFilter::Duplicates);}if self.only_marked{names.push("Somente marcados".into());self.active_keys.push(ActiveFilter::Marked);}if names.is_empty(){names.push("Nenhum filtro por coluna ou avançado".into());}let refs:Vec<&str>=names.iter().map(String::as_str).collect();combo_fill(self.active_list,&refs,0);button_enabled(self.h,self.remove_filter,!self.active_keys.is_empty());text(self.active,&format!("Filtros ativos: {}{}",self.filters.count()+usize::from(self.duplicate_criteria.is_some())+usize::from(self.only_marked),if get(self.filter).trim().is_empty(){""}else{" + pesquisa"}));if keep_search_focus&&GetActiveWindow()==self.h&&GetFocus()!=self.filter{SetFocus(self.filter);}}
unsafe fn edit_cell(&mut self,i:i32,j:i32){if i<0||j<2{return}self.commit();if self.record_mode{self.select_record(i as usize,j as usize);}else{self.select_cell(i as usize,j as usize);}let idx=match self.visible.get(i as usize){Some(x)=>*x,None=>return};let (key,value)=match self.xml.as_ref().and_then(|x|x.columns.get((j-2) as usize).and_then(|k|x.rows[idx].cells.get(k).map(|c|(k.clone(),c.value.clone())))){Some(v)=>v,None=>return};
// LVM_GETSUBITEMRECT: LVIR_BOUNDS, subitem in top. Column zero bounds can span the entire row.
let target=self.focus_grid();let (vr,vc)=if self.record_mode{(j-2,1)}else{(i,j)};let mut r=Rect{left:0,top:vc,right:0,bottom:0};if SendMessageW(target,BASE+56,vr as W,&mut r as *mut _ as L)==0{return}
let mut clip:Rect=std::mem::zeroed();GetClientRect(target,&mut clip);r.left=r.left.max(clip.left);r.right=r.right.min(clip.right);r.top=r.top.max(clip.top);r.bottom=r.bottom.min(clip.bottom);if r.right-r.left<8||r.bottom-r.top<8{return}
MapWindowPoints(target,self.h,&mut r as *mut Rect as *mut Point,2);
// Use the exact visible cell rectangle. The multiline EDIT is borderless
// so its client height is not reduced by a non-client border. Keep the
// grid font and use the full client height for the formatting rectangle.
let width=r.right-r.left;let height=r.bottom-r.top;
self.editing=Some((idx,key));EnableWindow(self.edit,1);
SendMessageW(self.edit,0x30,SendMessageW(self.grid,0x31,0,0) as W,0);
SetWindowPos(self.edit,null_mut(),r.left,r.top,width,height,0x40);
let mut area:Rect=std::mem::zeroed();GetClientRect(self.edit,&mut area);
area.left+=2;area.right=(area.right-2).max(area.left+1);area.top=0;
SendMessageW(self.edit,0xB3,0,&area as *const _ as L); // EM_SETRECT (redraw)
text(self.edit,&value);SetFocus(self.edit);
// Keep the original value; put the caret at the end instead of selecting all.
let end=value.encode_utf16().count();SendMessageW(self.edit,0xB1,end,end as L);
SendMessageW(self.edit,0xB7,0,0); // EM_SCROLLCARET
UpdateWindow(self.edit);self.status();}
unsafe fn focus_grid(&self)->H{if self.record_mode{self.record}else{self.grid}}
// Restore the actual keyboard focus without resetting the logical cursor or scroll.
unsafe fn restore_view_focus(&self){
 if self.xml.is_none() || self.panel.mode==1 || self.hash_dialog.is_some() || self.duplicates_dialog.is_some() || GetActiveWindow()!=self.h{return}
 let target=if self.editing.is_some(){self.edit}else if self.code_mode{self.code}else{self.focus_grid()};
 if IsWindowVisible(target)!=0 && IsWindowEnabled(target)!=0 && GetFocus()!=target{SetFocus(target);}
}
unsafe fn after_dialog(&self){
 self.restore_view_focus();
 // Some native dialogs restore owner focus during teardown. Repeat after the
 // current command has returned and APP is attached to the message loop again.
 PostMessageW(self.h,RESTORE_VIEW_FOCUS,0,0);
}
unsafe fn ask_main(&self,s:&str,flags:u32)->i32{
 let result=ask(self.h,s,flags);self.after_dialog();result
}
unsafe fn about(&self){
 let sha=env!("APP_GIT_SHA");
 let short=if sha=="unknown"{sha}else{sha.get(..7).unwrap_or(sha)};
 let state=env!("APP_GIT_STATE");
 let arch=if cfg!(target_pointer_width="64"){"x64 (64 bits)"}else{"x86 (32 bits)"};
 let number=env!("APP_RUN_NUMBER");let attempt=env!("APP_RUN_ATTEMPT");
 let build=if number=="Não disponível"{number.to_owned()}else if attempt=="Não disponível"{number.to_owned()}else{format!("{number}.{attempt}")};
 let repo="https://github.com/LucasOliverStacks/editor-xml-aplic";
 let details=|commit:&str|format!("Editor XML APLIC\r\n\r\nVersão: {}\r\nArquitetura: {}\r\nCommit Git: {}\r\nEstado do código: {}\r\nBuild: {}\r\nCompilação (UTC): {}\r\nOrigem: {}\r\nWorkflow: {}\r\nID da execução: {}\r\nCompilador: {}\r\nLicença do código próprio: The Unlicense\r\nInterface: Win32 nativa | Distribuição: portátil\r\nCompatibilidade: Windows 10 e 11 (Intel/AMD)\r\n\r\nEditor de arquivos DATAPACKET destinados à prestação de contas. Não é um validador oficial do TCE-MT.\r\nRepositório: {}",APP_VERSION,arch,commit,state,build,env!("APP_BUILD_DATE"),env!("APP_BUILD_ORIGIN"),env!("APP_WORKFLOW"),env!("APP_RUN_ID"),env!("APP_RUSTC"),repo);
 let shown=details(short);let full=details(sha);
 let Some(d)=list_values_dialog::Modal::new(self.h,"Sobre o Editor XML APLIC",660,570)else{self.help_main("Sobre o Editor XML APLIC",&shown);return;};
 let w=d.w;let b=d.b;
 // Native system colours/fonts; group boxes and labels are not tab stops.
 let icon=d.place("STATIC","",1,3,0,18,16,40,40);
 SendMessageW(icon,0x170,LoadIconW(GetModuleHandleW(null()),1 as *const u16) as W,0);
 let heading=d.place("STATIC","Editor XML APLIC",2,0,0,72,12,w-90,25);
 let subtitle=d.place("STATIC",&format!("Versão {APP_VERSION}  |  Editor portátil de XML DATAPACKET"),3,0,0,72,40,w-90,20);
 // A larger system-style heading; owned font released after the controls.
 #[link(name="gdi32")] extern "system" {
  fn CreateFontW(height:i32,width:i32,esc:i32,orientation:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H;
  fn DeleteObject(object:H)->i32;
 }
 let font=CreateFontW(-22,0,0,0,600,0,0,0,1,0,0,0,0,wide("Segoe UI").as_ptr());
 if !font.is_null(){SendMessageW(heading,0x30,font as W,1);}
 let group=|title:&str,y:i32,height:i32|d.place("BUTTON",title,4,7,0,12,y,w-24,height);
 let row=|label:&str,value:&str,y:i32|{
  let left=d.place("STATIC",label,5,0,0,26,y,150,18);
  let right=d.place("STATIC",value,6,0x4000,0,180,y,w-208,18);
  !left.is_null()&&!right.is_null()
 };
 let app=group("Aplicação",70,103);
 let mut valid=row("Arquitetura",arch,90);
 valid &= row("Compatibilidade","Windows 10 e 11 (Intel/AMD)",108);
 valid &= row("Interface / distribuição","Win32 nativa / portátil",126);
 valid &= row("Licença do código próprio","The Unlicense",144);
 let compilation=group("Compilação",182,174);
 for (i,(label,value)) in [("Commit Git",short),("Estado do código",state),("Build",build.as_str()),("Compilação (UTC)",env!("APP_BUILD_DATE")),("Origem",env!("APP_BUILD_ORIGIN")),("Workflow",env!("APP_WORKFLOW")),("ID da execução",env!("APP_RUN_ID")),("Compilador",env!("APP_RUSTC"))].iter().enumerate(){
  valid &= row(label,value,202+i as i32*18);
 }
 let project=group("Projeto",365,86);
 let desc=d.place("STATIC","Editor de arquivos DATAPACKET destinados à prestação de contas. Não é um validador oficial do TCE-MT.",7,0,0,26,386,w-52,32);
 let repository=d.place("STATIC",repo,8,0x4000,0,26,424,w-52,18);
 let copy=d.place("BUTTON","&Copiar informações",20,TAB,0,12,b-43,180,30);
 let link=d.place("BUTTON","&Repositório oficial",21,TAB,0,200,b-43,170,30);
 let ok=d.place("BUTTON","OK",99,TAB|1,0,w-100,b-43,88,30);
 if !valid||[icon,heading,subtitle,app,compilation,project,desc,repository,copy,link,ok].iter().any(|h|h.is_null()){DestroyWindow(d.h);if !font.is_null(){DeleteObject(font);}self.help_main("Sobre o Editor XML APLIC",&shown);return;}
 d.show(ok);
 loop{match d.step(&[]){
  20=>{if copy_text_checked(d.h,&full){ask(d.h,"Informações copiadas.",0x40);}else{ask(d.h,"Não foi possível copiar as informações.",0x30);}},
  21=>{if ShellExecuteW(d.h,wide("open").as_ptr(),wide(repo).as_ptr(),null(),null(),1) as isize<=32{ask(d.h,"Não foi possível abrir o repositório.",0x30);}},
  99|100=>break,
  _=>{}
 }}
 d.close();if !font.is_null(){DeleteObject(font);}self.after_dialog();
}
unsafe fn help_main(&self,title:&str,body:&str){message(self.h,title,body,0x40);self.after_dialog();}
unsafe fn record_width(&self){let mut r:Rect=std::mem::zeroed();GetClientRect(self.record,&mut r);let first=(r.right/3).max(180);SendMessageW(self.record,BASE+30,0,first as L);SendMessageW(self.record,BASE+30,1,(r.right-first-20).max(100) as L);}
unsafe fn populate_record(&self){
 SendMessageW(self.record,0xB,0,0);SendMessageW(self.record,BASE+9,0,0);
 let header=SendMessageW(self.record,BASE+31,0,0) as H;
 if SendMessageW(header,0x1200,0,0)==0{for (j,name) in ["Campo","Valor"].iter().enumerate(){let mut t=wide(name);let mut c:Col=std::mem::zeroed();c.mask=7;c.cx=200;c.text=t.as_mut_ptr();SendMessageW(self.record,BASE+97,j,&c as *const _ as L);}}
 if let (Some((id,_)),Some(x))=(self.cursor,self.xml.as_ref()){if self.visible.contains(&id){for (j,k) in x.columns.iter().enumerate(){let mut t=wide(k);let mut it:Item=std::mem::zeroed();it.mask=1;it.item=j as i32;it.text=t.as_mut_ptr();SendMessageW(self.record,BASE+77,0,&it as *const _ as L);let mut v=wide(cell(&x.rows[id],k));it.sub=1;it.text=v.as_mut_ptr();SendMessageW(self.record,BASE+116,j,&it as *const _ as L);}}}
 self.record_width();SendMessageW(self.record,0xB,1,0);if let Some((_,c))=self.cursor{SendMessageW(self.record,BASE+19,c.saturating_sub(2),0);}InvalidateRect(self.record,null(),0);
}
unsafe fn restore_record(&mut self){self.restore_record_with_focus(true);}
unsafe fn restore_record_with_focus(&mut self,take_focus:bool){if self.visible.is_empty()||self.cols<=2{self.cursor=None;self.populate_record();return}let (id,c)=self.cursor.unwrap_or((self.visible[0],2));let id=if self.visible.contains(&id){id}else{self.visible[0]};self.cursor=Some((id,c.clamp(2,self.cols-1)));self.populate_record();if take_focus{SetFocus(self.record);}}
unsafe fn toggle_record(&mut self){if self.code_mode{return}self.commit();if self.record_mode{self.record_mode=false;ShowWindow(self.record,0);ShowWindow(self.grid,5);self.restore_cursor();InvalidateRect(self.grid,null(),0);}else{if self.visible.is_empty()||self.cols<=2{return}self.record_mode=true;ShowWindow(self.grid,0);ShowWindow(self.record,5);self.restore_record();}self.status_info();}
unsafe fn select_record(&mut self,row:usize,col:usize){if row>=self.visible.len()||col<2||col>=self.cols{return}let old=self.cursor;let id=self.visible[row];self.cursor=Some((id,col));if old.map(|v|v.0)!=Some(id){self.populate_record();}else{let top=SendMessageW(self.record,BASE+39,0,0).max(0) as usize;let page=SendMessageW(self.record,BASE+40,0,0).max(1) as usize;let field=col-2;if field<top||field>=top+page{SendMessageW(self.record,BASE+19,field,0);InvalidateRect(self.record,null(),0);}else{for c in [old.map(|v|v.1).unwrap_or(col),col]{let mut r=Rect{left:0,top:1,right:0,bottom:0};if SendMessageW(self.record,BASE+56,c.saturating_sub(2),&mut r as *mut _ as L)!=0{InvalidateRect(self.record,&r,0);}}}}SetFocus(self.record);self.status_info();}
unsafe fn mouse_record(&mut self,x:i32,y:i32,double:bool)->bool{let mut hit:HitTest=std::mem::zeroed();hit.pt=Point{x,y};hit.item=-1;if SendMessageW(self.record,BASE+57,0,&mut hit as *mut _ as L)<0||hit.item<0{return false}if let Some((id,_))=self.cursor{if let Some(row)=self.visible.iter().position(|&v|v==id){let col=hit.item as usize+2;if double&&hit.sub==1{self.edit_cell(row as i32,col as i32);}else{self.select_record(row,col);}}}true}
unsafe fn record_key(&mut self,key:W,ctrl:bool,_shift:bool)->bool{if key==9{self.toggle_record();return true}let Some((id,col))=self.cursor else{return false};let Some(mut row)=self.visible.iter().position(|&v|v==id)else{return false};let mut c=col;match key{37 if ctrl=>row=row.saturating_sub(1),39 if ctrl=>row=(row+1).min(self.visible.len()-1),38=>c=c.saturating_sub(1).max(2),40=>c=(c+1).min(self.cols-1),36=>{c=2;if ctrl{row=0}},35=>{c=self.cols-1;if ctrl{row=self.visible.len()-1}},33=>c=c.saturating_sub(SendMessageW(self.record,BASE+40,0,0).max(1) as usize).max(2),34=>c=(c+SendMessageW(self.record,BASE+40,0,0).max(1) as usize).min(self.cols-1),13|113=>{self.edit_cell(row as i32,c as i32);return true},67 if ctrl=>{if let Some(x)=&self.xml{copy_text(self.h,cell(&x.rows[id],&x.columns[c-2]));}return true},86 if ctrl=>{if let Some(v)=paste_text(self.h){self.edit_cell(row as i32,c as i32);if self.editing.is_some(){text(self.edit,&v);self.commit();SetFocus(self.record);}}return true},32=>{self.toggle_check(row,false);InvalidateRect(self.record,null(),0);return true},46=>{self.delete();return true},37|39=>return true,_=>return false}self.select_record(row,c);true}
unsafe fn next_edit_field(&mut self,shift:bool){if let Some((id,c))=self.cursor{if let Some(row)=self.visible.iter().position(|&v|v==id){if self.record_mode{self.select_record(row,if shift{c.saturating_sub(1).max(2)}else{(c+1).min(self.cols-1)});}else{let (row,c)=if shift{if c>0{(row,c-1)}else{(row.saturating_sub(1),if row>0{self.cols-1}else{0})}}else if c+1<self.cols{(row,c+1)}else if row+1<self.visible.len(){(row+1,0)}else{(row,c)};self.select_cell(row,c);}}}}
unsafe fn draw_record(&self,d:&mut ListDraw)->R{match d.base.stage{1=>0x20,0x10001=>{d.base.state&=!(1|0x10|0x40);0x20},0x30001=>{let (Some((id,c)),Some(x))=(self.cursor,self.xml.as_ref())else{return 0};let Some(k)=x.columns.get(d.base.item)else{return 0};let Some(row)=x.rows.get(id)else{return 0};let value=row.cells.get(k);let marked=self.checked.contains(&id);let changed=d.sub==1&&value.is_some_and(|v|v.original!=v.value);let p=self.theme.colors;let (mut fg,mut bg)=if d.sub==0{(p.muted,p.panel)}else if d.base.item%2==1{(p.ink,p.alt)}else{(p.ink,p.bg)};if row.is_new(){(fg,bg)=self.theme.inserted_colors();}if marked{(fg,bg)=self.theme.marked_colors();}if changed{(fg,bg)=self.theme.changed_colors();}let active=d.sub==1&&c==d.base.item+2;let outlined=active&&(marked||changed||row.is_new());if active&&!outlined{fg=p.selected;bg=p.accent;}let mut rect=Rect{left:0,top:d.sub,right:0,bottom:0};if SendMessageW(self.record,BASE+56,d.base.item,&mut rect as *mut _ as L)==0{return 0}if d.sub==0{let header=SendMessageW(self.record,BASE+31,0,0) as H;let mut h:Rect=std::mem::zeroed();if SendMessageW(header,0x1207,0,&mut h as *mut _ as L)!=0{MapWindowPoints(header,self.record,&mut h as *mut Rect as *mut Point,2);rect.left=h.left;rect.right=h.right;}}self.theme.draw_cell(d.base.dc,&rect,if d.sub==0{k.as_str()}else{value.map(|v|v.value.as_str()).unwrap_or("")},fg,bg,outlined);4},_=>0}}
unsafe fn restore_cursor(&mut self){self.restore_cursor_with_focus(true);}
unsafe fn restore_cursor_with_focus(&mut self,take_focus:bool){if self.visible.is_empty()||self.cols<2{self.cursor=None;return}let (id,col)=self.cursor.unwrap_or((self.visible[0],2.min(self.cols-1)));let row=self.visible.iter().position(|&x|x==id).unwrap_or(0);self.select_cell_with_focus(row,col.min(self.cols-1),take_focus);}
// Column zero's LVM_GETSUBITEMRECT may return the whole row. Use the
// header's actual horizontal bounds (including scroll offset) and row height.
unsafe fn cell_rect(&self,row:usize,col:usize)->Option<Rect>{
 if col>=self.cols{return None}
 let mut r=Rect{left:0,top:col as i32,right:0,bottom:0};
 if SendMessageW(self.grid,BASE+56,row,&mut r as *mut _ as L)==0{return None}
 if col==0{
  let header=SendMessageW(self.grid,BASE+31,0,0) as H;
  let mut h:Rect=std::mem::zeroed();
  if header.is_null()||SendMessageW(header,0x1207,0,&mut h as *mut _ as L)==0{return None}
  MapWindowPoints(header,self.grid,&mut h as *mut Rect as *mut Point,2);
  r.left=h.left;r.right=h.right;
 }
 Some(r)
}
// Invalidate only the two affected cells, without erasing the background.
unsafe fn invalidate_cell(&self,row:usize,col:usize){
 if let Some(r)=self.cell_rect(row,col){
  InvalidateRect(self.grid,&r,0);
 }
}
unsafe fn select_cell(&mut self,row:usize,col:usize){self.select_cell_with_focus(row,col,true);}
unsafe fn select_cell_with_focus(&mut self,row:usize,col:usize,take_focus:bool){
 if row>=self.visible.len()||col>=self.cols{return}
 let next=(self.visible[row],col);
 let old=self.cursor;
 self.cursor=Some(next);
 // The application owns cell selection; do not clear every native item on each key.
 if take_focus&&GetFocus()!=self.grid{SetFocus(self.grid);}
 let top=SendMessageW(self.grid,BASE+39,0,0).max(0) as usize;
 let page=SendMessageW(self.grid,BASE+40,0,0).max(1) as usize;
 let mut scrolled=false;
 if row<top||row>=top.saturating_add(page){SendMessageW(self.grid,BASE+19,row,0);scrolled=true;}
 let mut clip:Rect=std::mem::zeroed();GetClientRect(self.grid,&mut clip);
 if let Some(r)=self.cell_rect(row,col){
  let dx=if r.left<clip.left{r.left-clip.left}else if r.right>clip.right{if r.right-r.left>clip.right-clip.left{r.left-clip.left}else{r.right-clip.right}}else{0};
  if dx!=0{SendMessageW(self.grid,BASE+20,dx as W,0);scrolled=true;}
 }
 // A scroll can synchronously paint while APP is detached. Queue a complete
 // redraw only for this case; the normal key path uses two small rectangles.
 if scrolled{InvalidateRect(self.grid,null(),0);}else if old!=Some(next){
  if let Some((id,c))=old{if let Some(r)=self.visible.iter().position(|&i|i==id){self.invalidate_cell(r,c);}}
  self.invalidate_cell(row,col);
 }
 if old!=Some(next){self.status_info();}
}
unsafe fn clear_native_selection(&self){let mut it:Item=std::mem::zeroed();it.state_mask=3;SendMessageW(self.grid,BASE+43,usize::MAX,&it as *const _ as L);}
unsafe fn update_check_header(&self){if self.cols==0{return}let label=match editor_xml::selection::state(&self.checked,&self.visible){editor_xml::selection::State::Disabled=>"–",editor_xml::selection::State::None=>"☐",editor_xml::selection::State::All=>"☑",editor_xml::selection::State::Partial=>"▣"};let mut existing=[0u16;8];let mut c:Col=std::mem::zeroed();c.mask=4;c.text=existing.as_mut_ptr();c.textmax=existing.len() as i32;SendMessageW(self.grid,BASE+95,0,&mut c as *mut _ as L);let end=existing.iter().position(|&v|v==0).unwrap_or(existing.len());if String::from_utf16_lossy(&existing[..end])==label{return}let mut t=wide(label);c.mask=4;c.text=t.as_mut_ptr();SendMessageW(self.grid,BASE+96,0,&c as *const _ as L);}
unsafe fn bulk_mark(&mut self,action:usize){if self.code_mode||self.xml.is_none(){return}self.commit();if self.visible.is_empty(){return}editor_xml::selection::apply(&mut self.checked,&self.visible,match action{141=>editor_xml::selection::Action::Mark,142=>editor_xml::selection::Action::Unmark,143=>editor_xml::selection::Action::Invert,_=>return});self.check_anchor=None;if self.only_marked{self.rebuild(false);}else{SendMessageW(self.grid,0xB,0,0);for (r,id) in self.visible.iter().enumerate(){let mut state:Item=std::mem::zeroed();state.state_mask=0xf000;state.state=if self.checked.contains(id){0x2000}else{0x1000};SendMessageW(self.grid,BASE+43,r,&state as *const _ as L);}SendMessageW(self.grid,0xB,1,0);self.status();InvalidateRect(self.grid,null(),0);if self.record_mode{InvalidateRect(self.record,null(),0);}}}
unsafe fn toggle_check(&mut self,row:usize,shift:bool){let Some(&id)=self.visible.get(row)else{return};let mark=!self.checked.contains(&id);let anchor=if shift{self.check_anchor.and_then(|a|self.visible.iter().position(|&i|i==a)).unwrap_or(row)}else{row};for &i in &self.visible[anchor.min(row)..=anchor.max(row)]{if mark{self.checked.insert(i);}else{self.checked.remove(&i);}}self.check_anchor=Some(id);if self.only_marked{self.rebuild(false);if self.visible.is_empty(){SetFocus(self.focus_grid());}return}for r in anchor.min(row)..=anchor.max(row){let i=self.visible[r];let mut it:Item=std::mem::zeroed();it.state_mask=0xf000;it.state=if self.checked.contains(&i){0x2000}else{0x1000};SendMessageW(self.grid,BASE+43,r,&it as *const _ as L);}self.clear_native_selection();self.status();InvalidateRect(self.grid,null(),0);if self.record_mode{InvalidateRect(self.record,null(),0);}}
unsafe fn draw(&self,d:&mut ListDraw)->R{
 match d.base.stage{
  1=>0x20,
  0x10001=>{d.base.state&=!(1|0x10|0x40);if self.visible.get(d.base.item).is_some_and(|id|self.checked.contains(id)){let (fg,bg)=self.theme.marked_colors();d.text_color=fg;d.bg_color=bg;}0x20},
  0x30001=>{
   d.base.state&=!(1|0x10|0x40);
   let Some(&id)=self.visible.get(d.base.item)else{return 0};
   let p=self.theme.colors;
   let active=d.sub>=0&&self.cursor==Some((id,d.sub as usize));
   let marked=self.checked.contains(&id);
   let inserted=self.xml.as_ref().is_some_and(|x|x.rows[id].is_new());
   let cell_data=if d.sub>=2{self.xml.as_ref().and_then(|x|x.columns.get((d.sub-2) as usize).and_then(|k|x.rows[id].cells.get(k)))}else{None};
   let changed=cell_data.is_some_and(|c|c.original!=c.value);
   d.text_color=if d.sub<2{p.muted}else{p.ink};
   d.bg_color=if d.sub<2{p.panel}else if d.base.item%2==1{p.alt}else{p.bg};
   if inserted{(d.text_color,d.bg_color)=self.theme.inserted_colors();}
   if marked{(d.text_color,d.bg_color)=self.theme.marked_colors();}
   if changed{(d.text_color,d.bg_color)=self.theme.changed_colors();}
   // Preserve the semantic background even when the cell is active.
   let outlined=active&&(marked||changed||inserted||d.sub==0);
   if active&&!outlined{d.text_color=p.selected;d.bg_color=p.accent;}
   if d.sub>=0{
    if let Some(rect)=self.cell_rect(d.base.item,d.sub as usize){
     if d.sub==0{self.theme.draw_checkbox(d.base.dc,&rect,d.text_color,d.bg_color,marked,outlined);return 4;}
     let number;
     let value=if d.sub==1{number=(id+1).to_string();number.as_str()}else{cell_data.map(|c|c.value.as_str()).unwrap_or("")};
     self.theme.draw_cell(d.base.dc,&rect,value,d.text_color,d.bg_color,outlined);
     return 4;
    }
   }0
  },_=>0
 }
}
unsafe fn mouse_grid(&mut self,x:i32,y:i32,double:bool)->bool{let mut hit:HitTest=std::mem::zeroed();hit.pt=Point{x,y};hit.item=-1;let result=SendMessageW(self.grid,BASE+57,0,&mut hit as *mut _ as L);if result<0||hit.item<0{return false}let row=hit.item as usize;if hit.sub==0{self.select_cell(row,0);if !double{self.toggle_check(row,GetKeyState(0x10)<0);}}else if hit.sub==1{self.select_cell(row,1);}else if hit.sub>=2{if double{self.edit_cell(hit.item,hit.sub);}else{self.select_cell(row,hit.sub as usize);}}true}
unsafe fn grid_key(&mut self,key:W,ctrl:bool,shift:bool)->bool{if ctrl&&!shift&&matches!(key,45|68){self.insert_record(key==68);return true}if key==93||(!ctrl&&shift&&key==121){self.row_context(None);return true}if ctrl&&key==65{self.bulk_mark(if shift{142}else{141});return true}if ctrl&&(key==90||key==89){self.history_step(key==89);return true}if self.record_mode{return self.record_key(key,ctrl,shift)}if key==9&&!ctrl{self.toggle_record();return true}if self.visible.is_empty()||self.cols<2{return false}let (id,c)=self.cursor.unwrap_or((self.visible[0],2.min(self.cols-1)));let mut r=self.visible.iter().position(|&i|i==id).unwrap_or(0);let mut c=c.min(self.cols-1);let last=self.cols-1;let bottom=self.visible.len()-1;match key{37=>c=c.saturating_sub(1),39=>c=(c+1).min(last),38=>r=r.saturating_sub(1),40=>r=(r+1).min(bottom),36=>{c=0;if ctrl{r=0}},35=>{c=last;if ctrl{r=bottom}},33=>r=r.saturating_sub((SendMessageW(self.grid,BASE+40,0,0).max(1)) as usize),34=>r=(r+(SendMessageW(self.grid,BASE+40,0,0).max(1)) as usize).min(bottom),9=>{if shift{if c>0{c-=1}else if r>0{r-=1;c=last}}else if c<last{c+=1}else if r<bottom{r+=1;c=0}},13|113=>{self.edit_cell(r as i32,c as i32);return true},67 if ctrl=>{if let Some(x)=&self.xml{if c==0{return true}else if c==1{copy_text(self.h,&(self.visible[r]+1).to_string());}else{let v=cell(&x.rows[self.visible[r]],&x.columns[c-2]);copy_text(self.h,v);}}return true},86 if ctrl=>{if c<2{return true}if let Some(v)=paste_text(self.h){self.edit_cell(r as i32,c as i32);if self.editing.is_some(){text(self.edit,&v);self.commit();SetFocus(self.grid);}}return true},46=>{self.delete();return true},32=>{self.toggle_check(r,false);return true},_=>return false}self.select_cell(r,c);true}
unsafe fn delete(&mut self){if self.code_mode{self.ask_main("Volte à tabela para excluir registros.",0x40);return}self.commit();let ids:Vec<usize>=self.visible.iter().copied().filter(|i|self.checked.contains(i)).collect();if ids.is_empty(){self.ask_main("Marque os checkboxes dos registros visíveis que deseja excluir.",0x40);return}if self.ask_main(&format!("Excluir {} linha(s) marcadas e visíveis? A exclusão só será gravada ao salvar.",ids.len()),0x34)!=6{return}if let Some(x)=&mut self.xml{for &i in &ids{x.rows[i].removed=true;}}let abandoned=self.history.push(Action::Delete{rows:ids.clone()});if let Some(x)=&mut self.xml{x.forget_inactive(&abandoned);}self.preview_valid=false;for i in ids{self.checked.remove(&i);}self.check_anchor=None;self.rebuild(false);}
fn insert_available(&self)->bool{!self.code_mode&&self.xml.as_ref().is_some_and(Xml::can_insert)}
fn current_record(&self)->Option<usize>{self.cursor.map(|(i,_)|i).filter(|i|self.visible.contains(i)&&self.xml.as_ref().and_then(|x|x.rows.get(*i)).is_some_and(|r|!r.removed))}
unsafe fn update_insert_actions(&self){
 let insert=self.insert_available();let duplicate=insert&&self.current_record().is_some();
 button_enabled(self.h,self.buttons[12],insert);button_enabled(self.h,self.buttons[13],duplicate);
 let menu=GetMenu(self.h);if !menu.is_null(){EnableMenuItem(menu,144,if insert{0}else{1});EnableMenuItem(menu,145,if duplicate{0}else{1});}
}
unsafe fn insert_record(&mut self,duplicate:bool){
 self.commit();if !self.insert_available(){return}let anchor=self.current_record();if duplicate&&anchor.is_none(){return}
 let file=self.path.as_ref().and_then(|p|p.file_name()).map(|p|p.to_string_lossy().into_owned()).unwrap_or_default();
 let out=match &mut self.xml{Some(x)=>insert_row_dialog::run(self.h,&file,x,&mut self.history,anchor,duplicate),None=>return};
 if let Some(&id)=out.inserted.last(){
  self.preview_valid=false;self.cursor=Some((id,2));self.check_anchor=None;
  if self.panel.mode==2{if let (Some(x),Some(k))=(&self.xml,&self.panel.active_col){self.panel.all_values=x.rows.iter().filter(|r|!r.removed).map(|r|cell(r,k).to_owned()).collect();self.panel.refresh_values();}}
  self.rebuild(false);
  let visible:BTreeSet<_>=self.visible.iter().copied().collect();let hidden=out.inserted.iter().filter(|&&i|!visible.contains(&i)).count();
  if hidden>0{self.ask_main(&format!("{} registro(s) inserido(s); {hidden} oculto(s) pelos filtros atuais. Ajuste os filtros para visualizá-los.",out.inserted.len()),0x40);}
 }
 self.after_dialog();InvalidateRect(self.focus_grid(),null(),0);
}
unsafe fn row_context(&mut self,point:Option<Point>){
 if self.code_mode||self.xml.is_none(){return}self.commit();let target=self.focus_grid();
 let mut screen=Point{x:0,y:0};
 if let Some(p)=point{let mut hit:HitTest=std::mem::zeroed();hit.pt=Point{x:p.x,y:p.y};hit.item=-1;
  if SendMessageW(target,BASE+57,0,&mut hit as *mut _ as L)>=0&&hit.item>=0{
   if self.record_mode{if let Some(id)=self.current_record(){if let Some(row)=self.visible.iter().position(|&v|v==id){self.select_record(row,hit.item as usize+2);}}}
   else if hit.sub>=0{self.select_cell(hit.item as usize,hit.sub as usize);}
  }
  screen=p;MapWindowPoints(target,null_mut(),&mut screen,1);
 }else{
  GetCursorPos(&mut screen);
  if let Some((id,col))=self.cursor{if let Some(row)=self.visible.iter().position(|&v|v==id){
   let rect=if self.record_mode{let mut r=Rect{left:0,top:1,right:0,bottom:0};if SendMessageW(target,BASE+56,col.saturating_sub(2),&mut r as *mut _ as L)!=0{Some(r)}else{None}}else{self.cell_rect(row,col)};
   if let Some(r)=rect{screen=Point{x:r.left,y:r.bottom};MapWindowPoints(target,null_mut(),&mut screen,1);}
  }}
 }
 let menu=CreatePopupMenu();if menu.is_null(){return}let enabled=self.insert_available();
 for (id,label,ok) in [(144,"Inserir linha",enabled),(145,"Duplicar linha",enabled&&self.current_record().is_some()),(105,"Excluir linhas marcadas",self.visible.iter().any(|i|self.checked.contains(i)))]{AppendMenuW(menu,if ok{0}else{1},id,wide(label).as_ptr());}
 let id=TrackPopupMenu(menu,0x100|0x80|2,screen.x,screen.y,0,self.h,null());DestroyMenu(menu);if id!=0{self.command(id as usize,0);}
}
unsafe fn history_step(&mut self,redo:bool){
 self.commit();
 let target=self.xml.as_mut().and_then(|x|self.history.step(x,redo));
 if let Some((row,col))=target{
   if let Some(x)=&self.xml{self.checked.retain(|&i|!x.rows[i].removed);}
   self.check_anchor=None;self.preview_valid=false;self.cursor=Some((row,col));self.rebuild(false);
   if !self.code_mode && !self.visible.contains(&row){self.status();}
   self.after_dialog();
 }
}
unsafe fn open_duplicates(&mut self){
 self.commit();if self.duplicates_dialog.is_some(){return}
 let Some(x)=&self.xml else{return};if x.columns.is_empty(){return}
 let active=self.cursor.and_then(|(_,c)|c.checked_sub(2));
 self.duplicates_dialog=duplicates_dialog::DuplicatesDialog::open(self.h,&x.columns,self.duplicate_criteria.as_ref(),active);
 if self.duplicates_dialog.is_none(){self.ask_main("Não foi possível abrir a janela de duplicados.",0x10);}
}
unsafe fn apply_duplicates(&mut self){
 let Some(c)=self.duplicates_dialog.as_mut().and_then(|d|d.criteria()) else{return};
 if let Some(d)=self.duplicates_dialog.take(){d.close(self.h);}
 self.duplicate_criteria=Some(c);
 if self.code_mode{self.command(104,0);}if self.record_mode{self.toggle_record();}
 self.rebuild(false);self.after_dialog();
 if self.visible.is_empty(){self.ask_main("Nenhum registro duplicado visível para o critério selecionado. O filtro permanece ativo.",0x40);}
}
unsafe fn mark_duplicates(&mut self,safe:bool){
 self.commit();if self.duplicate_criteria.is_none()||self.code_mode{return}self.rebuild(false);
 let Some(x)=&self.xml else{return};
 let marked:BTreeSet<usize>=if safe{self.duplicate_results.safe_excess(x,&self.visible)}else{self.visible.iter().copied().collect()};
 if marked.is_empty(){self.ask_main(if safe{"Nenhum excedente integralmente igual e visível pode ser marcado com segurança. Revise os grupos manualmente."}else{"Nenhum duplicado visível."},0x40);return}
 if self.ask_main(&format!("Substituir todas as marcações atuais por {} registro(s) {}? Nenhum XML será modificado.",marked.len(),if safe{"excedentes integralmente iguais"}else{"duplicados visíveis"}),0x134)!=6{return}
 self.checked=marked;self.check_anchor=None;self.rebuild(false);self.after_dialog();
}
unsafe fn mark_criteria_excess(&mut self){
 self.commit();if self.duplicate_criteria.is_none()||self.code_mode{return}self.rebuild(false);
 let marked=self.duplicate_results.criteria_excess(&self.visible);
 if marked.is_empty(){self.ask_main("Nenhum excedente visível pelo critério de duplicidade.",0x40);return}
 if self.ask_main(&format!("Os registros podem possuir valores diferentes nas demais colunas.\n\nO primeiro registro visível de cada grupo, em ordem lógica do XML, ficará desmarcado. Substituir todas as marcações atuais (inclusive ocultas) por {} excedente(s) visível(is)?\n\nNenhum registro será excluído. Confira os dados antes de excluir.",marked.len()),0x134)!=6{return}
 self.checked=marked;self.check_anchor=None;self.rebuild(false);self.after_dialog();
}
unsafe fn open_hash(&mut self){
 self.commit();if self.hash_dialog.is_some(){return}
 if self.dirty(){if self.ask_main("Existem alterações não salvas. Salvar antes de abrir o gerador de hash?",0x134)!=6 || !self.save_file(){return}}
 let Some(dir)=self.path.as_ref().and_then(|p|p.parent()).map(|p|p.to_owned()) else{return};
 match editor_xml::hash::scan(&dir){Ok(entries)=>{self.hash_status.clear();self.hash_dialog=hash_dialog::HashDialog::open(self.h,&dir,entries);if self.hash_dialog.is_none(){self.ask_main("Não foi possível abrir o gerador de hash.",0x10);}self.status_info();},Err(e)=>{self.ask_main(&format!("Não foi possível listar XMLs: {e}"),0x10);}}
}
unsafe fn command(&mut self,id:usize,notification:usize){match id{144|145=>self.insert_record(id==145),141..=143=>self.bulk_mark(id),140=>{if self.xml.is_some()&&!self.code_mode{self.commit();self.only_marked=!self.only_marked;self.rebuild(false);if self.visible.is_empty()&&GetFocus()!=self.filter{SetFocus(self.focus_grid());}}},135=>self.open_duplicates(),136=>self.mark_duplicates(false),137=>self.mark_duplicates(true),139=>self.mark_criteria_excess(),138=>{self.commit();self.checked.clear();self.check_anchor=None;self.rebuild(false);self.after_dialog();},501 if notification==0=>self.apply_duplicates(),502 if notification==0=>{if let Some(d)=self.duplicates_dialog.take(){d.close(self.h);self.after_dialog();}},503..=507=>{if let Some(d)=&mut self.duplicates_dialog{d.command(id,notification);}},134=>self.open_hash(),401|402=>{if let Some(dialog)=&mut self.hash_dialog{self.hash_status=dialog.process(id==401).unwrap_or_default();self.status_info();}},403=>{if let Some(dialog)=self.hash_dialog.take(){dialog.close(self.h);self.after_dialog();}},110=>self.history_step(false),111=>self.history_step(true),131=>{if let Some(p)=&self.path{copy_text(self.h,&p.to_string_lossy());}},132=>{if let Some(dir)=self.path.as_ref().and_then(|p|p.parent()){let dir:Vec<u16>=dir.as_os_str().encode_wide().chain([0]).collect();let result=ShellExecuteW(self.h,wide("open").as_ptr(),dir.as_ptr(),null(),null(),1);if result as isize<=32{self.ask_main("Não foi possível abrir a pasta no Explorador de Arquivos.",0x30);}}},301=>{PostMessageW(self.h,0x10,0,0);},302=>{if self.code_mode{self.command(104,0);}if self.record_mode{self.toggle_record();}},303=>{if !self.code_mode{self.command(104,0);}},307=>{if self.code_mode{self.command(104,0);}if !self.record_mode{self.toggle_record();}},304|305|306=>{if self.editing.is_some(){if id!=306{SendMessageW(self.edit,if id==304{0x301}else{0x302},0,0);}}else if !self.code_mode&&self.cursor.is_some(){if id==306{self.grid_key(113,false,false);}else{self.grid_key(if id==304{67}else{86},true,false);}}},310=>{self.commit();self.help_main("Como utilizar",HELP);},311=>{self.commit();self.help_main("Atalhos de teclado",SHORTCUTS);},312=>{self.commit();self.about();},313=>self.updates.start(true),314=>self.updates.toggle(),323..=326=>self.updates.action(id-320),101=>self.open_dialog(),102=>{self.save_file();},109=>self.discard_changes(),103=>{if let Some(p)=self.path.clone(){if self.confirm(){self.load(p)}}},104=>{self.commit();self.code_mode=!self.code_mode;if self.code_mode{ShowWindow(self.grid,0);ShowWindow(self.record,0);self.refresh_preview();ShowWindow(self.code,5);SetFocus(self.code);}else{ShowWindow(self.code,0);if self.record_mode{ShowWindow(self.record,5);self.restore_record();}else{ShowWindow(self.grid,5);self.restore_cursor();}InvalidateRect(self.focus_grid(),null(),0);}self.status();},105=>self.delete(),106=>{self.commit();self.filters=Filters::default();self.only_marked=false;self.duplicate_criteria=None;self.panel.hide();self.layout();text(self.filter,"");self.rebuild(false)},107=>self.advanced(),129=>{let i=selected(self.active_list);if let Some(k)=self.active_keys.get(i).cloned(){match k{ActiveFilter::Column(k)=>{self.filters.columns.remove(&k);},ActiveFilter::Advanced=>{self.filters.groups.clear();},ActiveFilter::Duplicates=>{self.duplicate_criteria=None;},ActiveFilter::Marked=>{self.only_marked=false;}}self.panel.hide();self.layout();self.rebuild(false);}},200..=240=>self.panel_command(id,notification),120 if notification==0x300=>{self.commit();self.rebuild(false)},123 if notification==0x300=>self.status(),123 if notification==0x200=>self.commit(),124=>{self.commit();SetFocus(self.focus_grid());},126=>self.cancel_edit(),_=>{}}}
}
unsafe fn copy_text(owner:H,value:&str){let _=copy_text_checked(owner,value);}
unsafe fn copy_text_checked(owner:H,value:&str)->bool{if OpenClipboard(owner)==0{return false}let v=wide(value);let h=GlobalAlloc(2,v.len()*2);let mut success=false;if !h.is_null(){let p=GlobalLock(h) as *mut u16;if !p.is_null(){std::ptr::copy_nonoverlapping(v.as_ptr(),p,v.len());GlobalUnlock(h);if EmptyClipboard()!=0&&!SetClipboardData(13,h).is_null(){success=true;}else{GlobalFree(h);}}else{GlobalFree(h);}}CloseClipboard();success}
unsafe fn paste_text(owner:H)->Option<String>{if OpenClipboard(owner)==0{return None}let h=GetClipboardData(13);let mut result=None;if !h.is_null(){let p=GlobalLock(h) as *const u16;if !p.is_null(){let v=std::slice::from_raw_parts(p,GlobalSize(h)/2);if let Some(n)=v.iter().position(|&x|x==0){result=Some(String::from_utf16_lossy(&v[..n]));}GlobalUnlock(h);}}CloseClipboard();result}
unsafe fn combo_fill(h:H,values:&[&str],sel:usize){SendMessageW(h,0x14b,0,0);for v in values{SendMessageW(h,0x143,0,wide(v).as_ptr() as L);}SendMessageW(h,0x14e,sel,0);}
unsafe fn selected(h:H)->usize{let n=SendMessageW(h,0x147,0,0);if n<0{0}else{n as usize}}
impl Panel{
 unsafe fn new(h:H)->Self{
  let inst=GetModuleHandleW(null());let name=wide("AplicXmlAdvancedFilters");
  let class=Class{style:3,proc:Some(advanced_proc),cls:0,extra:0,instance:inst,icon:LoadIconW(inst,1 as *const u16),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:16 as H,menu:null(),name:name.as_ptr()};RegisterClassW(&class);
  let dialog=CreateWindowExW(0x00010001,name.as_ptr(),wide("Filtros avançados — Editor XML APLIC").as_ptr(),0x80c80000,100,100,850,335,h,null_mut(),inst,null_mut());
  let mut items=vec![];let mut make=|cl:&str,t:&str,id:usize,style:u32,ex:u32|{let parent=if id==200||(215..=223).contains(&id)||dialog.is_null(){h}else{dialog};let c=control(parent,cl,t,id,style,ex);ShowWindow(c,0);items.push(c);c};
  let caption=make("STATIC","",200,0,0);
  let global=make("COMBOBOX","",201,TAB|3|0x200000,0);
  let group=make("COMBOBOX","",202,TAB|3|0x200000,0);
  let logic=make("COMBOBOX","",203,TAB|3|0x200000,0);
  let column=make("COMBOBOX","",204,TAB|3|0x200000,0);
  let op=make("COMBOBOX","",205,TAB|3|0x200000,0);
  let value=make("EDIT","",206,TAB|0x80,0x200);
  let rules=make("LISTBOX","",207,TAB|1|0x200000|0x100000,0x200);
  make("BUTTON","+ Grupo",208,TAB,0);make("BUTTON","+ Condição",209,TAB,0);make("BUTTON","Remover condição",210,TAB,0);make("BUTTON","Remover grupo",211,TAB,0);
  make("BUTTON","Aplicar",212,TAB,0);make("BUTTON","Cancelar",213,TAB,0);make("BUTTON","Limpar avançados",214,TAB,0);
  let search=make("EDIT","",215,TAB|0x80,0x200);
  SendMessageW(search,0x1501,1,wide("Pesquisar valores da coluna...").as_ptr() as L);
  let values=make("LISTBOX","",216,TAB|1|8|0x200000|0x100000,0x200);
  make("BUTTON","Marcar resultados",217,TAB,0);make("BUTTON","Desmarcar resultados",218,TAB,0);make("BUTTON","Limpar coluna",219,TAB,0);make("BUTTON","A → Z",220,TAB,0);make("BUTTON","Z → A",221,TAB,0);make("BUTTON","Aplicar coluna",222,TAB,0);make("BUTTON","Fechar",223,TAB,0);make("BUTTON","Alterar condição",224,TAB,0);make("BUTTON","...",225,TAB,0);
  let advanced_caption=if dialog.is_null(){null_mut()}else{control(dialog,"STATIC","Filtros avançados: monte grupos e condições, depois clique em Aplicar.",250,0,0)};
  Self{owner:h,dialog,advanced_caption,items,group,logic,global,column,op,value,rules,search,values,caption,mode:0,active_col:None,all_values:BTreeSet::new(),chosen:BTreeSet::new(),shown:vec![],draft:Filters::default(),list_value:String::new(),showing_list:false,scalar_value:String::new(),rule_ids:vec![]}
 }
 unsafe fn hide(&mut self){let was_modal=self.mode==1;self.mode=0;for &h in &self.items{ShowWindow(h,0);}if was_modal&&!self.dialog.is_null(){EnableWindow(self.owner,1);ShowWindow(self.dialog,0);}}
 unsafe fn show(&mut self,mode:u8){self.hide();self.mode=mode;for (i,&h) in self.items.iter().enumerate(){let id=i+200;if (mode==1&&((201..=214).contains(&id)||matches!(id,224|225)))||(mode==2&&(id==200||(215..=223).contains(&id))){ShowWindow(h,5);}}}
 unsafe fn layout(&self,w:i32,offset:i32){let w=w.max(720);let half=(w-30)/2;let third=(w-40)/3;let place=|id:usize,x,y,cx,cy|{MoveWindow(self.items[id-200],x,y+offset,cx,cy,1);};if self.mode==1{MoveWindow(self.advanced_caption,8,100+offset,w-16,20,1);
 place(201,8,123,half,180);place(202,half+16,123,half/2,180);place(208,half+24+half/2,123,110,26);place(203,8,152,half,180);place(211,half+16,152,140,26);
 place(204,8,181,third,200);place(205,third+16,181,third,200);place(206,2*third+24,181,third-36,25);place(225,3*third-8,181,32,25);
 place(207,8,211,w-16,67);place(209,8,282,110,26);place(224,123,282,130,26);place(210,258,282,145,26);place(214,408,282,145,26);place(212,8,312,100,26);place(213,113,312,100,26);
 }else{place(200,8,100,w-16,20);place(215,8,123,w-16,25);place(216,8,153,w-16,115);place(217,8,273,150,26);place(218,163,273,165,26);place(219,333,273,125,26);place(220,463,273,75,26);place(221,543,273,75,26);place(222,8,306,130,26);place(223,143,306,100,26);}}
 unsafe fn open_modal(&self){let mut owner:Rect=std::mem::zeroed();let mut window:Rect=std::mem::zeroed();let mut client:Rect=std::mem::zeroed();GetWindowRect(self.owner,&mut owner);GetWindowRect(self.dialog,&mut window);GetClientRect(self.dialog,&mut client);self.layout(client.right,-90);let x=owner.left+((owner.right-owner.left)-(window.right-window.left))/2;let y=owner.top+((owner.bottom-owner.top)-(window.bottom-window.top))/2;SetWindowPos(self.dialog,null_mut(),x,y,0,0,0x15);EnableWindow(self.owner,0);ShowWindow(self.dialog,5);SetFocus(self.global);for (i,&button) in self.items.iter().enumerate(){if matches!(i+200,208..=214|224){PostMessageW(self.owner,REPAINT_BUTTON,button as W,0);}}}
 unsafe fn update_value(&mut self){let op=Op::ALL[selected(self.op)];let list=op.list();EnableWindow(self.items[25],list as i32);ShowWindow(self.items[25],if list{5}else{0});EnableWindow(self.value,(!list&&!matches!(op,Op::Empty|Op::NotEmpty)) as i32);if list{if !self.showing_list{self.scalar_value=get(self.value);}text(self.value,&format!("{} valores",editor_xml::list_values::parse(&self.list_value,false).len()));}else if self.showing_list{text(self.value,&self.scalar_value);}self.showing_list=list;}
 unsafe fn groups(&mut self,g:usize){let names:Vec<String>=(0..self.draft.groups.len()).map(|i|format!("Grupo {}",i+1)).collect();let refs:Vec<&str>=names.iter().map(String::as_str).collect();combo_fill(self.group,&refs,g);combo_fill(self.logic,&["Todas as condições (E)","Qualquer condição (OU)"],self.draft.groups.get(g).map(|g|g.any as usize).unwrap_or(0));self.rule_list();}
 unsafe fn rule_list(&mut self){SendMessageW(self.rules,0x184,0,0);self.rule_ids.clear();for (gi,g) in self.draft.groups.iter().enumerate(){for (ri,r) in g.rules.iter().enumerate(){let label=format!("Grupo {} [{}]: {} — {} — {}",gi+1,if g.any{"OU"}else{"E"},r.column,r.op.label(),r.summary());SendMessageW(self.rules,0x180,0,wide(&label).as_ptr() as L);self.rule_ids.push((gi,ri));}}}
 unsafe fn capture_values(&mut self){for (i,v) in self.shown.iter().enumerate(){if SendMessageW(self.values,0x187,i,0)>0{self.chosen.insert(v.clone());}else{self.chosen.remove(v);}}}
 unsafe fn refresh_values(&mut self){let q=get(self.search).to_lowercase();SendMessageW(self.values,0x184,0,0);self.shown=self.all_values.iter().filter(|v|v.to_lowercase().contains(&q)).cloned().collect();for (i,v) in self.shown.iter().enumerate(){let display=format!("{} {}",if self.chosen.contains(v){"☑"}else{"☐"},if v.is_empty(){"(vazio)"}else{v.as_str()});SendMessageW(self.values,0x180,0,wide(&display).as_ptr() as L);if self.chosen.contains(v){SendMessageW(self.values,0x185,1,i as L);}}}
}
impl App{
 unsafe fn advanced(&mut self){self.commit();if self.panel.dialog.is_null(){self.ask_main("Não foi possível criar a janela de filtros avançados.",0x10);return}let Some(x)=&self.xml else{return};self.panel.draft=self.filters.clone();if self.panel.draft.groups.is_empty(){self.panel.draft.groups.push(Group::default());}self.panel.show(1);combo_fill(self.panel.global,&["Todos os grupos (E)","Qualquer grupo (OU)"],self.panel.draft.any as usize);let cols:Vec<&str>=x.columns.iter().map(String::as_str).collect();combo_fill(self.panel.column,&cols,0);combo_fill(self.panel.op,&Op::LABELS,0);text(self.panel.value,"");self.panel.list_value.clear();self.panel.scalar_value.clear();self.panel.showing_list=false;self.panel.update_value();self.panel.groups(0);self.layout();self.panel.open_modal();}
 unsafe fn header(&mut self,j:i32){if j==0{if !self.visible.is_empty(){let action=if self.visible.iter().all(|i|self.checked.contains(i)){142}else{141};self.bulk_mark(action);}return}if j<2{return}self.commit();let Some(k)=self.xml.as_ref().and_then(|x|x.columns.get((j-2) as usize)).cloned()else{return};self.sort=editor_xml::next_sort(self.sort.as_ref(),&k);self.rebuild(false);}

 unsafe fn panel_command(&mut self,id:usize,n:usize){if self.panel.mode==0{return}let p=&mut self.panel;match id{
 201 if n==1=>p.draft.any=selected(p.global)==1,
 202 if n==1=>{let g=selected(p.group);combo_fill(p.logic,&["Todas as condições (E)","Qualquer condição (OU)"],p.draft.groups[g].any as usize);},
 203 if n==1=>{p.draft.groups[selected(p.group)].any=selected(p.logic)==1;p.rule_list();},
 204 if n==1=>{p.list_value.clear();p.update_value();},
 205 if n==1=>{p.update_value();},
 225=>{if Op::ALL[selected(p.op)].list(){if let Some(k)=self.xml.as_ref().and_then(|x|x.columns.get(selected(p.column))){if let Some(v)=list_values_dialog::edit_list(p.dialog,k,&p.list_value){p.list_value=v;p.update_value();}}}},
 207 if n==1=>{let i=SendMessageW(p.rules,0x188,0,0);if let Some(&(g,r))=p.rule_ids.get(i as usize){let rule=&p.draft.groups[g].rules[r];SendMessageW(p.group,0x14e,g,0);SendMessageW(p.logic,0x14e,p.draft.groups[g].any as usize,0);if let Some(j)=self.xml.as_ref().and_then(|x|x.columns.iter().position(|c|c==&rule.column)){SendMessageW(p.column,0x14e,j,0);}SendMessageW(p.op,0x14e,Op::ALL.iter().position(|o|*o==rule.op).unwrap(),0);p.list_value=if rule.op.list(){rule.value.clone()}else{String::new()};p.showing_list=false;p.scalar_value.clear();text(p.value,if rule.op.list(){""}else{&rule.value});p.update_value();}},
 208=>{p.draft.groups.push(Group::default());p.groups(p.draft.groups.len()-1);},
 209|224=>{let Some(column)=self.xml.as_ref().and_then(|x|x.columns.get(selected(p.column))).cloned()else{return};let op=Op::ALL[selected(p.op)];let value=if op.list(){p.list_value.clone()}else{get(p.value)};if op.list()&&editor_xml::list_values::parse(&value,false).is_empty(){ask(p.dialog,"Informe ao menos um valor usando o botão ...",0x30);return}if op.numeric()&&number(&value).is_none(){ask(p.dialog,"Informe um número válido para esta condição.",0x30);return}let rule=Rule::new(column,op,value);if id==209{p.draft.groups[selected(p.group)].rules.push(rule);}else{let i=SendMessageW(p.rules,0x188,0,0);let Some(&(g,r))=p.rule_ids.get(i as usize)else{return};p.draft.groups[g].rules[r]=rule;}p.rule_list();},
 210=>{let i=SendMessageW(p.rules,0x188,0,0);if let Some(&(g,r))=p.rule_ids.get(i as usize){p.draft.groups[g].rules.remove(r);p.rule_list();}},
 211=>{let g=selected(p.group);p.draft.groups.remove(g);if p.draft.groups.is_empty(){p.draft.groups.push(Group::default());}p.groups(0);},
 212=>{p.draft.groups.retain(|g|!g.rules.is_empty());self.filters.groups=p.draft.groups.clone();self.filters.any=p.draft.any;p.hide();self.layout();self.rebuild(false);self.after_dialog();},
 213|223=>{p.hide();self.layout();self.after_dialog();},
 214=>{p.draft.groups=vec![Group::default()];p.draft.any=false;SendMessageW(p.global,0x14e,0,0);p.groups(0);},
 215 if n==0x300=>{p.capture_values();p.refresh_values();},
 216 if n==1=>{let top=SendMessageW(p.values,0x18e,0,0);let caret=SendMessageW(p.values,0x19f,0,0);p.capture_values();p.refresh_values();if top>=0{SendMessageW(p.values,0x197,top as W,0);}if caret>=0{SendMessageW(p.values,0x19e,caret as W,0);}},
 217|218=>{p.capture_values();for v in &p.shown{if id==217{p.chosen.insert(v.clone());}else{p.chosen.remove(v);}}p.refresh_values();},
 219=>{if let Some(k)=&p.active_col{self.filters.columns.remove(k);}p.hide();self.layout();self.rebuild(false);},
 220|221=>{if let Some(k)=&p.active_col{self.sort=Some((k.clone(),id==221));}p.hide();self.layout();self.rebuild(false);},
 222=>{p.capture_values();if let Some(k)=&p.active_col{if p.chosen==p.all_values{self.filters.columns.remove(k);}else{self.filters.columns.insert(k.clone(),p.chosen.clone());}}p.hide();self.layout();self.rebuild(false);},_=>{}}}
}


const HELP:&str="ABRIR E SALVAR\nCtrl+O abre um XML DATAPACKET. O asterisco indica alterações pendentes. Ctrl+S grava; Cancelar descarta edições, inserções e exclusões pendentes sem ler o disco; F5 recarrega o arquivo.\n\nEDIÇÃO\nClique em uma célula e use as setas. Enter, F2 ou duplo clique inicia a edição; Enter confirma e Esc cancela.\n\nFILTROS\nPesquise na barra superior, clique no cabeçalho para alternar A-Z, Z-A e ordem original. Use Filtros avançados para combinar condições, incluindo Está na lista e Não está na lista; o botão ... permite extrair valores de texto. Clique no cabeçalho do checkbox para alternar a marcação dos registros visíveis. Somente marcados (Ctrl+M) restringe a tabela aos checkboxes marcados. Filtros e ordenação não modificam o XML. Use o menu Duplicidades para localizar e marcar duplicados; use Marcações para marcar, desmarcar ou inverter registros visíveis e limpar marcas globais.\n\nINSERÇÃO\nInserir linha (Ctrl+Insert) ou Duplicar linha (Ctrl+D) abre o formulário. Todos os atributos são incluídos, mesmo vazios. Escolha Início (padrão), Antes, Depois ou Final do XML. Inserir e continuar mantém a janela aberta. Novas linhas ficam verdes até salvar.\n\nEXCLUSÃO\nMarque os checkboxes à esquerda. As setas também chegam à coluna do checkbox; Espaço alterna a marcação. A coluna # é selecionável e somente leitura. Shift+clique nos checkboxes marca/desmarca um intervalo. Delete exclui somente registros marcados e visíveis, com confirmação; salve para gravar.\n\nCODIFICAÇÃO\nArquivos com UTF-8 inválido podem ser convertidos de Windows-1252 mediante confirmação. Confira os acentos e valide uma cópia no APLIC.\n\nASSOCIAÇÃO\nNo Windows: botão direito em um XML > Abrir com > Escolher outro aplicativo > selecione o EXE.\n\nAPARÊNCIA\nA interface utiliza o estilo Clássico fixo e respeita o alto contraste do Windows.\n\nTab alterna entre tabela e registro individual. Na visão individual, Ctrl+Seta esquerda/direita muda de registro. O código XML formatado é somente leitura.\n\nHASH APLIC\nGerar Hash lista os XMLs da pasta atual, calcula MD5 dos bytes no disco e gera HASH_ARQUIVOS_XMLS.TXT. Verificar compara o manifesto existente. Salve as alterações antes de gerar.";
const SHORTCUTS:&str="MENUS\nAlt+A — Arquivo\nAlt+E — Editar\nAlt+V — Visualizar\nAlt+F — Filtros\nAlt+D — Duplicidades\nAlt+M — Marcações\nAlt+J — Ajuda\n\nARQUIVO\nCtrl+O — Abrir XML\nCtrl+S — Salvar\nF5 — Atualizar\nAlt+F4 — Sair\nF1 — Ajuda\n\nNAVEGAÇÃO NA TABELA\nSetas — Mover entre células\nTab — Alternar tabela / registro individual\nTab durante edição — Confirmar e avançar campo\nCtrl+Seta esquerda/direita — Registro anterior/próximo na visão individual\nHome / End — Primeira / última coluna\nCtrl+Home / Ctrl+End — Extremos da tabela\nPage Up / Page Down — Navegar por páginas\n\nEDIÇÃO\nEnter / F2 — Iniciar edição\nEnter — Confirmar; Esc — Cancelar\nCtrl+C / Ctrl+V — Copiar / colar\nCtrl+Z / Ctrl+Y — Desfazer / refazer alterações confirmadas\nCtrl+A / Ctrl+X — Selecionar / recortar texto em edição\nShift+Enter — Quebra de linha em edição\n\nREGISTROS\nCtrl+Insert — Inserir linha\nCtrl+D — Duplicar linha atual\nShift+F10 — Menu de contexto\nColuna do checkbox — Navegar com setas; clique ou Espaço marca/desmarca\nColuna # — Selecionar e copiar número, sem editar\nShift+clique — Intervalo\nEspaço — Marcar/desmarcar registro da célula ativa\nCtrl+M — Alternar somente marcados\nCtrl+A — Marcar todos os registros visíveis na tabela/registro\nCtrl+Shift+A — Desmarcar registros visíveis\nDelete — Excluir registros marcados e visíveis com confirmação";
unsafe fn install_menu(h:H){let bar=CreateMenu();let definitions:[(&str,&[(usize,&str)]);7]=[
("&Arquivo",&[(101,"&Abrir XML\tCtrl+O"),(102,"&Salvar\tCtrl+S"),(109,"&Cancelar alterações"),(103,"A&tualizar\tF5"),(134,"Gerar &Hash da pasta"),(0,""),(301,"Sai&r\tAlt+F4")]),
("&Editar",&[(110,"&Desfazer\tCtrl+Z"),(111,"&Refazer\tCtrl+Y"),(0,""),(306,"Editar &célula\tF2 / Enter"),(304,"&Copiar\tCtrl+C"),(305,"C&olar\tCtrl+V"),(0,""),(144,"&Inserir linha\tCtrl+Insert"),(145,"&Duplicar linha\tCtrl+D"),(105,"E&xcluir linhas\tDelete")]),
("&Visualizar",&[(302,"&Tabela"),(307,"&Registro individual\tTab"),(303,"&Código XML")]),
("&Filtros",&[(107,"&Filtros avançados"),(0,""),(140,"Somente &marcados\tCtrl+M"),(0,""),(106,"&Limpar filtros")]),
("&Duplicidades",&[(135,"&Localizar duplicados"),(0,""),(136,"&Marcar todos os duplicados visíveis"),(137,"Marcar excedentes &integralmente iguais"),(139,"Marcar excedentes pelo &critério de duplicidade")]),
("&Marcações",&[(141,"&Marcar todos os registros visíveis\tCtrl+A"),(142,"&Desmarcar todos os registros visíveis\tCtrl+Shift+A"),(143,"&Inverter marcação dos registros visíveis"),(0,""),(138,"Desmarcar &todos os registros")]),
("A&juda",&[(310,"&Como utilizar\tF1"),(311,"&Atalhos de teclado"),(0,""),(313,"&Verificar atualizações..."),(314,"Verificação auto&mática de atualizações"),(0,""),(312,"&Sobre o Editor XML APLIC")])];
for (name,items) in definitions{let popup=CreatePopupMenu();for &(id,label) in items{if id==0{AppendMenuW(popup,0x800,0,null());}else{AppendMenuW(popup,0,id,wide(label).as_ptr());}}AppendMenuW(bar,0x10,popup as W,wide(name).as_ptr());}SetMenu(h,bar);}

// Separate owned window: route commands through the main dispatcher, without
// running a nested message loop or allowing main-window shortcuts while modal.
unsafe extern "system" fn advanced_proc(h:H,m:u32,w:W,l:L)->R{match m{0x2b=>{return SendMessageW(GetWindow(h,4),m,w,l);},0x111=>{let owner=GetWindow(h,4);let id=w&0xffff;if (201..=214).contains(&id)||matches!(id,224|225){SendMessageW(owner,m,w,l);}return 0;},0x10=>{SendMessageW(GetWindow(h,4),0x111,213,0);return 0;},_=>{}}DefWindowProcW(h,m,w,l)}
unsafe extern "system" fn proc(h:H,m:u32,w:W,l:L)->R{if !APP.is_null(){// Suppress synchronous notifications during mutations; the message loop owns all state.
static mut BUSY:bool=false;if !BUSY{BUSY=true;let a=&mut *APP;let mut handled=true;match m{REPAINT_BUTTON=>{let button=w as H;if IsChild(h,button)!=0||(!a.panel.dialog.is_null()&&IsChild(a.panel.dialog,button)!=0){InvalidateRect(button,null(),0);} },0x14=>{let mut r:Rect=std::mem::zeroed();GetClientRect(h,&mut r);a.theme.paint_bg(w as H,&r);BUSY=false;return 1;},0x133|0x134|0x138=>{let input=m!=0x138||l as H==a.code||l as H==a.edit||l as H==a.path_field;let result=a.theme.ctl_color(w as H,input);BUSY=false;return result;},0x2b=>{let d=&*(l as *const theme::DrawItem);if a.theme.button(d,&get(d.hwnd),d.hwnd==a.save&&a.dirty()){BUSY=false;return 1;}handled=false;},0x1a|0x31a=>{let next=Theme::new(h);a.apply_theme(Some(next));},0x24=>{let mm=&mut *(l as *mut MinMax);mm.min_track.x=1150;mm.min_track.y=555;},0x8001=>{if a.editing.is_none(){a.rebuild(false);}},0x113 if w==924=>{let safe=a.updates.safe()&&a.editing.is_none()&&a.panel.mode!=1&&a.duplicates_dialog.is_none()&&a.hash_dialog.is_none();a.updates.tick(safe);},5=>a.layout(),0x111=>a.command(w&0xffff,w>>16),0x4e=>{let hdr=&*(l as *const Hdr);if hdr.hwnd==a.grid&&hdr.code==-12{let d=&mut *(l as *mut ListDraw);let result=a.draw(d);BUSY=false;return result;}else if hdr.hwnd==a.record&&hdr.code==-12{let result=a.draw_record(&mut *(l as *mut ListDraw));BUSY=false;return result;}else if hdr.hwnd==a.grid&&hdr.code==-108{let n=&*(l as *const Activate);a.header(n.sub)}},0x10=>{if a.confirm(){DestroyWindow(h);PostQuitMessage(0);}},2=>PostQuitMessage(0),_=>handled=false}BUSY=false;if handled{return 0}}}DefWindowProcW(h,m,w,l)}
pub fn run(){unsafe{InitCommonControls();let inst=GetModuleHandleW(null());let name=wide("AplicXmlEditor");let c=Class{style:3,proc:Some(proc),cls:0,extra:0,instance:inst,icon:LoadIconW(inst,1 as *const u16),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:6 as H,menu:null(),name:name.as_ptr()};RegisterClassW(&c);let h=CreateWindowExW(0,name.as_ptr(),wide("Editor XML APLIC").as_ptr(),0x00cf0000,100,100,1150,700,null_mut(),null_mut(),inst,null_mut());if h.is_null(){return}install_menu(h);APP=Box::into_raw(Box::new(App::new(h))); // Initial setup before event loop; suppress callbacks by temporarily detaching state.
let p=APP;APP=null_mut();(*p).layout();(*p).clear_edit();if let Some(arg)=std::env::args_os().nth(1){(*p).load(PathBuf::from(arg));}(*p).status();if (*p).xml.is_none(){EnableWindow((*p).remove_filter,0);}(*p).apply_theme(None);APP=p;(*p).updates.start_timer();ShowWindow(h,3);if (*p).xml.is_some(){SetFocus((*p).grid);}// Repaint the entire client area after state is attached, including children.
RedrawWindow(h,null(),null_mut(),0x0001|0x0004|0x0080|0x0100);UpdateWindow(h);let mut msg:Msg=std::mem::zeroed();while GetMessageW(&mut msg,null_mut(),0,0)>0{if !(*APP).updates.window.is_null()&&(msg.hwnd==(*APP).updates.window||IsChild((*APP).updates.window,msg.hwnd)!=0){if msg.message==0x100&&msg.w==27{PostMessageW(h,0x111,326,0);continue}if IsDialogMessageW((*APP).updates.window,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}continue}if msg.hwnd==h&&msg.message==RESTORE_VIEW_FOCUS{let p=APP;APP=null_mut();if GetFocus()!=(*p).filter{(*p).restore_view_focus();}APP=p;continue}if let Some(dialog)=&(*APP).duplicates_dialog{let window=dialog.window;if msg.message==0x100&&msg.w==27{SendMessageW(window,0x10,0,0);continue}if IsDialogMessageW(window,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}continue}if let Some(dialog)=&(*APP).hash_dialog{let window=dialog.window;if msg.message==0x100&&msg.w==27{SendMessageW(window,0x10,0,0);continue}if IsDialogMessageW(window,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}continue}if (*APP).panel.mode==1{let dialog=(*APP).panel.dialog;if msg.message==0x100&&msg.w==27{SendMessageW(dialog,0x10,0,0);continue}if IsDialogMessageW(dialog,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}continue}if matches!(msg.message,0x201|0x204|0x207|0x20a|0x20e|0xa1|0xa4|0xa7|0x114|0x115)&&msg.hwnd!=(*APP).edit&&(*APP).editing.is_some(){let p=APP;APP=null_mut();(*p).commit();APP=p;}if (msg.hwnd==(*APP).grid||msg.hwnd==(*APP).record)&&matches!(msg.message,0x204|0x205){if msg.message==0x205{let x=(msg.l as u16 as i16) as i32;let y=((msg.l>>16) as u16 as i16) as i32;let p=APP;APP=null_mut();(*p).row_context(Some(Point{x,y}));APP=p;InvalidateRect((*p).focus_grid(),null(),0);}continue}if msg.hwnd==(*APP).record&&matches!(msg.message,0x201|0x203){let x=(msg.l as u16 as i16) as i32;let y=((msg.l>>16) as u16 as i16) as i32;let p=APP;APP=null_mut();let handled=(*p).mouse_record(x,y,msg.message==0x203);APP=p;if handled{continue}}if msg.hwnd==(*APP).grid&&matches!(msg.message,0x201|0x203){let x=(msg.l as u16 as i16) as i32;let y=((msg.l>>16) as u16 as i16) as i32;let p=APP;APP=null_mut();let handled=(*p).mouse_grid(x,y,msg.message==0x203);APP=p;if handled{continue}}if msg.message==0x100{let ctrl=GetKeyState(0x11)<0;let a=&mut *APP;if GetFocus()==a.focus_grid() && a.xml.is_some(){let p=APP;APP=null_mut();let consumed=(*p).grid_key(msg.w,ctrl,GetKeyState(0x10)<0);APP=p;if consumed{continue}}if GetFocus()==a.edit && msg.w==9{let p=APP;APP=null_mut();(*p).commit();SetFocus((*p).focus_grid());(*p).next_edit_field(GetKeyState(0x10)<0);APP=p;continue}let action=if ctrl&&GetFocus()==a.code&&(msg.w==90||msg.w==89){if msg.w==90{110}else{111}}else if msg.w==112{310}else if ctrl&&msg.w==77&&a.xml.is_some()&&!a.code_mode{140}else if ctrl&&msg.w==83{102}else if ctrl&&msg.w==79{101}else if msg.w==116{103}else if msg.w==27&&GetFocus()==a.edit{126}else if msg.w==13&&GetFocus()==a.edit&&!ctrl&&GetKeyState(0x10)>=0{124}else if msg.w==46&&GetFocus()==a.grid{105}else{0};if action!=0{let p=APP;APP=null_mut();a.command(action,0);APP=p;InvalidateRect((*p).grid,null(),0);continue}}TranslateMessage(&msg);DispatchMessageW(&msg);}let p=APP;APP=null_mut();drop(Box::from_raw(p));}}
}
