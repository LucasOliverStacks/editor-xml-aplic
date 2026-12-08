//! Fixed classic appearance using native Windows resources.
use super::{H, W, L, Rect, wide, GetSysColor, SendMessageW, GetStockObject, IsWindowEnabled, icons};
use std::{ffi::c_void, ptr::{null,null_mut}};
#[derive(Clone,Copy)] pub(super) struct Palette { pub bg:u32,pub alt:u32,pub panel:u32,pub ink:u32,pub muted:u32,pub border:u32,pub accent:u32,pub selected:u32 }
const fn rgb(r:u32,g:u32,b:u32)->u32{r|(g<<8)|(b<<16)}
#[link(name="gdi32")] extern "system" {
 fn CreateSolidBrush(color:u32)->H; fn DeleteObject(h:H)->i32;
 fn SetDCBrushColor(dc:H,color:u32)->u32;fn SetTextColor(dc:H,color:u32)->u32; fn SetBkColor(dc:H,color:u32)->u32;fn SetBkMode(dc:H,mode:i32)->i32;
 fn SelectObject(dc:H,obj:H)->H;
 fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;fn CreatePen(style:i32,width:i32,color:u32)->H;
}
#[link(name="user32")] extern "system" {
 fn FillRect(dc:H,r:*const Rect,brush:H)->i32;fn DrawTextW(dc:H,s:*const u16,count:i32,r:*mut Rect,fmt:u32)->i32;
 fn DrawFrameControl(dc:H,r:*mut Rect,kind:u32,state:u32)->i32;fn DrawFocusRect(dc:H,r:*const Rect)->i32;fn GetDpiForWindow(h:H)->u32;
 fn SystemParametersInfoW(action:u32,param:u32,p:*mut c_void,flags:u32)->i32;
}
#[link(name="dwmapi")] extern "system" {fn DwmSetWindowAttribute(h:H,attr:u32,data:*const c_void,size:u32)->i32;}
#[link(name="uxtheme")] extern "system" {fn SetWindowTheme(h:H,app:*const u16,id:*const u16)->i32;}
#[repr(C)] struct HighContrast{size:u32,flags:u32,scheme:*mut u16}
#[repr(C)] pub(super) struct DrawItem{kind:u32,id:u32,item:u32,action:u32,state:u32,pub hwnd:H,dc:H,rect:Rect,data:W}
pub(super) struct Theme{pub high_contrast:bool,pub colors:Palette,pub bg_brush:H,pub panel_brush:H}
pub(super) unsafe fn high_contrast_enabled()->bool {let mut hc=HighContrast{size:std::mem::size_of::<HighContrast>() as u32,flags:0,scheme:null_mut()};SystemParametersInfoW(0x42,hc.size,&mut hc as *mut _ as *mut c_void,0)!=0&&hc.flags&1!=0}
impl Theme{
 pub unsafe fn new(_h:H)->Self{let high_contrast=high_contrast_enabled();
 let colors=Palette{bg:GetSysColor(5),alt:GetSysColor(5),panel:GetSysColor(15),ink:GetSysColor(8),muted:GetSysColor(8),border:GetSysColor(16),accent:GetSysColor(13),selected:GetSysColor(14)};
 Self{high_contrast,colors,bg_brush:CreateSolidBrush(colors.bg),panel_brush:CreateSolidBrush(colors.panel)}}
 pub fn custom_buttons(&self)->bool{!self.high_contrast}
 pub unsafe fn title(&self,h:H){let v=0i32;let p=&v as *const _ as *const c_void;if DwmSetWindowAttribute(h,20,p,4)<0{DwmSetWindowAttribute(h,19,p,4);}}
 pub unsafe fn control(&self,h:H){let font=GetStockObject(17);SendMessageW(h,0x30,font as W,1); }
 pub unsafe fn grid_theme(&self,h:H){let name=wide("Explorer");let no_theme=wide("");SetWindowTheme(h,no_theme.as_ptr(),no_theme.as_ptr());let head=SendMessageW(h,0x101f,0,0) as H;if !head.is_null(){SetWindowTheme(head,name.as_ptr(),null());self.control(head);}SendMessageW(h,0x1001,0,self.colors.bg as L);SendMessageW(h,0x1024,0,self.colors.ink as L);SendMessageW(h,0x1026,0,self.colors.bg as L);SendMessageW(h,0x1036,1,1);}
 pub fn marked_colors(&self)->(u32,u32){if self.high_contrast{(self.colors.selected,self.colors.accent)}else{(self.colors.ink,rgb(185,216,250))}}
 pub fn inserted_colors(&self)->(u32,u32){if self.high_contrast{(self.colors.ink,self.colors.panel)}else{(self.colors.ink,rgb(217,242,217))}}
 pub fn changed_colors(&self)->(u32,u32){if self.high_contrast{unsafe{(GetSysColor(23),GetSysColor(24))}}else{(self.colors.ink,rgb(255,239,189))}}
 pub unsafe fn draw_cell(&self,dc:H,r:&Rect,value:&str,fg:u32,bg:u32,outlined:bool){let old_brush=SetDCBrushColor(dc,bg);let fill=Rect{left:r.left,top:r.top,right:r.right,bottom:r.bottom};FillRect(dc,&fill,GetStockObject(18));SetDCBrushColor(dc,0x00b8b8b8);let right=Rect{left:(r.right-1).max(r.left),top:r.top,right:r.right,bottom:r.bottom};let bottom=Rect{left:r.left,top:(r.bottom-1).max(r.top),right:r.right,bottom:r.bottom};FillRect(dc,&right,GetStockObject(18));FillRect(dc,&bottom,GetStockObject(18));if outlined{SetDCBrushColor(dc,if self.high_contrast&&bg==self.colors.accent{self.colors.selected}else{self.colors.accent});let x=(r.left+2).min(r.right);let y=(r.top+2).min(r.bottom);let rr=(r.right-2).max(r.left);let bb=(r.bottom-2).max(r.top);for edge in [Rect{left:r.left,top:r.top,right:r.right,bottom:y},Rect{left:r.left,top:bb,right:r.right,bottom:r.bottom},Rect{left:r.left,top:r.top,right:x,bottom:r.bottom},Rect{left:rr,top:r.top,right:r.right,bottom:r.bottom}]{FillRect(dc,&edge,GetStockObject(18));}}SetDCBrushColor(dc,old_brush);let old_color=SetTextColor(dc,fg);let old_mode=SetBkMode(dc,1);let mut area=Rect{left:r.left+5,top:r.top,right:(r.right-3).max(r.left+5),bottom:r.bottom};DrawTextW(dc,wide(value).as_ptr(),-1,&mut area,0x4|0x20|0x800|0x8000);SetTextColor(dc,old_color);SetBkMode(dc,old_mode);}
 pub unsafe fn draw_checkbox(&self,dc:H,r:&Rect,fg:u32,bg:u32,marked:bool,outlined:bool){
  self.draw_cell(dc,r,"",fg,bg,outlined);
  let size=13.min((r.right-r.left-4).max(0)).min((r.bottom-r.top-4).max(0));
  if size>0{let x=r.left+(r.right-r.left-size)/2;let y=r.top+(r.bottom-r.top-size)/2;
   let mut check=Rect{left:x,top:y,right:x+size,bottom:y+size};
   DrawFrameControl(dc,&mut check,4,if marked{0x0400}else{0});
  }
 }
 pub unsafe fn paint_bg(&self,dc:H,r:&Rect){FillRect(dc,r,self.panel_brush);}
 pub unsafe fn ctl_color(&self,dc:H,input:bool)->L{SetTextColor(dc,self.colors.ink);SetBkColor(dc,if input{self.colors.bg}else{self.colors.panel});if input{self.bg_brush as L}else{self.panel_brush as L}}
 pub unsafe fn button(&self,d:&DrawItem,label:&str,primary:bool)->bool{if d.kind!=4{return false}let disabled=IsWindowEnabled(d.hwnd)==0;let down=d.state&1!=0;let p=self.colors;let fill=if !disabled&&(down||primary){p.accent}else if disabled{p.panel}else{p.bg};FillRect(d.dc,&d.rect,self.panel_brush);let brush=CreateSolidBrush(fill);let pen=CreatePen(0,1,p.border);let old_b=SelectObject(d.dc,brush);let old_p=SelectObject(d.dc,pen);let radius=1;RoundRect(d.dc,d.rect.left,d.rect.top,d.rect.right,d.rect.bottom,radius,radius);SelectObject(d.dc,old_b);SelectObject(d.dc,old_p);DeleteObject(brush);DeleteObject(pen);let notice=matches!(d.id,3..=6);let font=if notice{SendMessageW(d.hwnd,0x31,0,0) as H}else{null_mut()};let old_f=SelectObject(d.dc,if font.is_null(){GetStockObject(17)}else{font});SetBkMode(d.dc,1);SetTextColor(d.dc,if disabled{rgb(151,159,170)}else if down||primary{p.selected}else{p.ink});let mut r=Rect{left:d.rect.left+3,top:d.rect.top,right:d.rect.right-3,bottom:d.rect.bottom};
 let size=16;let size=(size*GetDpiForWindow(d.hwnd).max(96) as i32/96).min((r.bottom-r.top-4).max(1));
 let prefix=if notice{0}else{0x800};let label=wide(label);let mut measure=Rect{left:0,top:0,right:0,bottom:0};DrawTextW(d.dc,label.as_ptr(),-1,&mut measure,0x400|0x20|prefix);
 if !icons::paths(d.id).is_empty() && r.right-r.left>=size+5+measure.right {
  let x=r.left+(r.right-r.left-size-5-measure.right)/2;
  let color=if disabled{rgb(151,159,170)}else if down||primary{p.selected}else{match d.id{101|132=>rgb(150,106,20),102=>p.accent,103|212|222=>rgb(32,125,74),105|109|210|211|213=>rgb(173,55,55),_=>p.ink}};
  icons::draw(d.dc,d.id,x,r.top+(r.bottom-r.top-size)/2,size,color);r.left=x+size+5;DrawTextW(d.dc,label.as_ptr(),-1,&mut r,0x4|0x20|prefix);
 }else{DrawTextW(d.dc,label.as_ptr(),-1,&mut r,0x1|0x4|0x20|prefix);}
 if !old_f.is_null(){SelectObject(d.dc,old_f);}if d.state&0x10!=0{let focus=Rect{left:d.rect.left+3,top:d.rect.top+3,right:d.rect.right-3,bottom:d.rect.bottom-3};DrawFocusRect(d.dc,&focus);}true}
}
impl Drop for Theme{fn drop(&mut self){unsafe{for h in [self.bg_brush,self.panel_brush]{if !h.is_null(){DeleteObject(h);}}}}}
