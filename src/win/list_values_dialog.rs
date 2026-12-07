//! Native owned dialogs. Local modal pump handles only these dialogs' commands;
//! main dispatcher is busy and cannot re-enter App while the draft is edited.
use super::*;
use editor_xml::list_values as lists;
use std::cell::Cell;
#[link(name="user32")] extern "system" {fn GetDlgCtrlID(h:H)->i32;}
thread_local!{static EVENT:Cell<usize>=const{Cell::new(0)};}
unsafe extern "system" fn window_proc(h:H,m:u32,w:W,l:L)->R{
 match m{0x111=>{let id=w&0xffff;let n=w>>16;if (id==11&&n==1)||(matches!(id,12|15)&&n==0x300)||(id>=20&&n==0){EVENT.with(|e|e.set(id));}return 0},0x4e=>{let hdr=&*(l as *const Hdr);if hdr.id==17{match hdr.code{-101=>EVENT.with(|e|e.set(17)),-3=>EVENT.with(|e|e.set(18)),_=>{}}}return 0},0x10=>{EVENT.with(|e|e.set(99));return 0},_=>{}}
 DefWindowProcW(h,m,w,l)
}
pub(super) struct Modal{pub(super) h:H,owner:H,focus:H,pub(super) w:i32,pub(super) b:i32}
impl Modal{
 pub(super) fn reset_event(){EVENT.with(|e|e.set(0));}
 pub(super) fn take_event()->usize{EVENT.with(|e|e.replace(0))}
 pub(super) unsafe fn new(owner:H,title:&str,width:i32,height:i32)->Option<Self>{
  let inst=GetModuleHandleW(null());let name=wide("AplicListValuesDialog");let class=Class{style:3,proc:Some(window_proc),cls:0,extra:0,instance:inst,icon:LoadIconW(inst,1 as *const u16),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:16 as H,menu:null(),name:name.as_ptr()};RegisterClassW(&class);
  let mut r:Rect=std::mem::zeroed();GetWindowRect(owner,&mut r);let focus=GetFocus();let h=CreateWindowExW(0x10001,name.as_ptr(),wide(title).as_ptr(),0x00c80000,r.left+(r.right-r.left-width)/2,r.top+(r.bottom-r.top-height)/2,width,height,owner,null_mut(),inst,null_mut());if h.is_null(){return None}GetClientRect(h,&mut r);Some(Self{h,owner,focus,w:r.right,b:r.bottom})
 }
 pub(super) unsafe fn place(&self,cl:&str,label:&str,id:usize,style:u32,ex:u32,x:i32,y:i32,w:i32,h:i32)->H{let c=control(self.h,cl,label,id,style,ex);MoveWindow(c,x,y,w,h,1);c}
 unsafe fn edit(&self,id:usize,value:&str,y:i32,height:i32,readonly:bool)->H{let h=self.place("EDIT",value,id,TAB|4|0x40|0x1000|0x200000|0x80|if readonly{0x800}else{0},0x200,12,y,self.w-24,height);SendMessageW(h,0xC5,0x7ffffffe,0);h}
 pub(super) unsafe fn show(&self,focus:H){EVENT.with(|e|e.set(0));EnableWindow(self.owner,0);ShowWindow(self.h,5);SetFocus(focus);}
 // Return after each message, so counters reflect text edits without interpreting
 // EN_CHANGE as button clicks. WM_QUIT is propagated to the outer message loop.
 pub(super) unsafe fn step(&self,edits:&[H])->usize{let mut m:Msg=std::mem::zeroed();let r=GetMessageW(&mut m,null_mut(),0,0);if r<=0{if r==0{PostQuitMessage(m.w as i32);}return 100}if m.message==0x100&&m.w==27{return 99}if m.message==0x100&&matches!(m.w,13|113)&&GetDlgCtrlID(m.hwnd)==17{return 18}if m.message==0x100&&m.w==65&&GetKeyState(0x11)<0&&edits.contains(&m.hwnd){SendMessageW(m.hwnd,0xb1,0,-1);return 0}if IsDialogMessageW(self.h,&mut m)==0{TranslateMessage(&m);DispatchMessageW(&m);}EVENT.with(|e|e.replace(0))}
 pub(super) unsafe fn close(self){EnableWindow(self.owner,1);DestroyWindow(self.h);if !self.focus.is_null()&&IsChild(self.owner,self.focus)!=0&&IsWindowEnabled(self.focus)!=0{SetFocus(self.focus);}}
}
unsafe fn extract_dialog(owner:H,field:&str,comma:bool)->Option<Vec<String>>{
 let d=Modal::new(owner,"Extrair valores de texto",700,600)?;let w=d.w;let b=d.b;
 d.place("STATIC",&format!("Campo: {field} — cole o relatório ou texto estruturado."),1,0,0,12,10,w-24,24);
 let source=d.edit(12,"",40,205,false);d.place("BUTTON","Extrair valores",20,TAB,0,12,252,140,28);
 let stats=d.place("STATIC","Aguardando extração.",2,0,0,165,256,w-180,24);
 let output=d.edit(13,"",288,(b-336).max(40),true);
 let copy=d.place("BUTTON","Copiar",21,TAB,0,12,b-40,100,28);let use_values=d.place("BUTTON","Utilizar valores",22,TAB,0,w-258,b-40,145,28);d.place("BUTTON","Cancelar",99,TAB,0,w-107,b-40,95,28);
 if [source,stats,output,copy,use_values].iter().any(|h|h.is_null()){DestroyWindow(d.h);return None}
 let mut values=Vec::new();let mut extracted_source=String::new();EnableWindow(copy,0);EnableWindow(use_values,0);d.show(source);
 let result=loop{let event=d.step(&[source,output]);if matches!(event,99|100){break None}if event==0{continue}let current=get(source);if current!=extracted_source&&!values.is_empty(){values.clear();text(output,"");text(stats,"Texto alterado; extraia novamente.");EnableWindow(copy,0);EnableWindow(use_values,0);}
  match event{20=>{let (v,n)=lists::extract(&current,field);values=v;extracted_source=current;text(output,&lists::format(&values,false).unwrap_or_default());text(stats,&format!("Ocorrências: {n} | Únicos: {} | Repetidos: {}",values.len(),n-values.len()));EnableWindow(copy,(!values.is_empty()) as i32);EnableWindow(use_values,(!values.is_empty()) as i32);if values.is_empty(){ask(d.h,"Nenhum valor encontrado para o campo selecionado.",0x40);}},21 if !values.is_empty()=>{let formatted=match lists::format(&values,comma){Some(v)=>v,None=>{ask(d.h,"A lista contém vírgulas internas; a cópia será feita por linha.",0x40);lists::format(&values,false).unwrap_or_default()}};copy_text(d.h,&formatted);},22 if !values.is_empty()=>break Some(values),_=>{}}
 };d.close();result
}
pub(super) unsafe fn edit_list(owner:H,field:&str,old:&str)->Option<String>{
 let d=Modal::new(owner,"Editar lista de valores",680,490)?;let w=d.w;let b=d.b;
 d.place("STATIC",&format!("Coluna: {field}"),1,0,0,12,10,w-24,24);
 let mode=d.place("COMBOBOX","",11,TAB|3|0x200000,0,12,38,w-24,100);combo_fill(mode,&["Um valor por linha","Separados por vírgula"],0);
 let input=d.edit(12,old,72,(b-156).max(40),false);
 let stats=d.place("STATIC","",2,0,0,12,b-78,w-140,24);d.place("BUTTON","Limpar",20,TAB,0,w-112,b-83,100,28);
 d.place("BUTTON","Extrair valores de texto",21,TAB,0,12,b-40,180,28);let confirm=d.place("BUTTON","Confirmar lista",22,TAB,0,w-258,b-40,145,28);d.place("BUTTON","Cancelar",99,TAB,0,w-107,b-40,95,28);
 if [mode,input,stats,confirm].iter().any(|h|h.is_null()){DestroyWindow(d.h);return None}
 let mut comma=false;d.show(input);let mut refresh=true;let result=loop{if refresh{let current=lists::parse(&get(input),comma);text(stats,&format!("{} valores únicos",current.len()));EnableWindow(confirm,(!current.is_empty()) as i32);refresh=false;}let event=d.step(&[input]);if event!=0{refresh=true;}match event{99|100=>break None,11=>{let next=selected(mode)==1;let v=lists::parse(&get(input),comma);if let Some(s)=lists::format(&v,next){comma=next;text(input,&s);}else{SendMessageW(mode,0x14e,comma as W,0);ask(d.h,"Existem valores contendo vírgulas. Mantenha um valor por linha.",0x30);}},20=>text(input,""),21=>{if let Some(v)=extract_dialog(d.h,field,comma){if !lists::parse(&get(input),comma).is_empty()&&ask(d.h,"Substituir a lista atual pelos valores extraídos?",0x134)!=6{continue}if lists::format(&v,comma).is_none(){comma=false;SendMessageW(mode,0x14e,0,0);ask(d.h,"Os valores contêm vírgulas; foi selecionado o formato por linha.",0x40);}text(input,&lists::format(&v,comma).unwrap_or_default());}},22=>{let v=lists::parse(&get(input),comma);if !v.is_empty(){break lists::format(&v,false)}},_=>{}}};d.close();result
}
