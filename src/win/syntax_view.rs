//! Native read-only RichEdit preview. Stream the entire styled document as RTF.
use super::{H,L,TAB,wide,control,text,SendMessageW};
use std::ptr::{null,copy_nonoverlapping};
const WM_USER:u32=0x400;
const EM_STREAMIN:u32=WM_USER+73;
const SF_RTF:usize=2;
const EM_SETTEXTMODE:u32=WM_USER+89;
const TM_RICHTEXT:usize=2;
#[link(name="kernel32")] extern "system" {fn LoadLibraryExW(name:*const u16,file:H,flags:u32)->H;}
#[link(name="user32")] extern "system" {fn GetClassNameW(h:H,name:*mut u16,max:i32)->i32;}
#[repr(C)] struct CharRange{min:i32,max:i32}
// richedit.h uses 4-byte packing, including on Win64.
#[repr(C,packed(4))] struct EditStream{cookie:usize,error:u32,callback:unsafe extern "system" fn(usize,*mut u8,i32,*mut i32)->u32}
struct Input<'a>{bytes:&'a [u8],offset:usize}
unsafe extern "system" fn read(cookie:usize,buffer:*mut u8,count:i32,actual:*mut i32)->u32{
    if actual.is_null(){return 1;} *actual=0;
    if count<0||buffer.is_null()||cookie==0{return 1;}
    let input=&mut *(cookie as *mut Input<'_>);
    let n=(count as usize).min(input.bytes.len()-input.offset);
    copy_nonoverlapping(input.bytes.as_ptr().add(input.offset),buffer,n);
    input.offset+=n;*actual=n as i32;0
}
pub(super) unsafe fn create(parent:H)->H{
    let dll=LoadLibraryExW(wide("msftedit.dll").as_ptr(),std::ptr::null_mut(),0x800);
    let style=TAB|4|0x800|0x40|0x80|0x200000|0x100000;
    if !dll.is_null(){let h=control(parent,"RICHEDIT50W","",122,style,0x200);if !h.is_null(){SendMessageW(h,EM_SETTEXTMODE,TM_RICHTEXT,0);SendMessageW(h,0x400+53,0,0x7ffffffe);SendMessageW(h,0x400+67,0,0xffffff);return h;}}
    control(parent,"EDIT","",122,style,0x200)
}
unsafe fn is_rich(h:H)->bool{let mut name=[0u16;64];let n=GetClassNameW(h,name.as_mut_ptr(),64);n>0&&String::from_utf16_lossy(&name[..n as usize]).eq_ignore_ascii_case("RICHEDIT50W")}
pub(super) unsafe fn show(h:H,source:&str){
    if !is_rich(h){text(h,source);return;}
    let rtf=editor_xml::syntax::rtf(source);
    let mut input=Input{bytes:rtf.as_bytes(),offset:0};
    let mut stream=EditStream{cookie:&mut input as *mut _ as usize,error:0,callback:read};
    SendMessageW(h,0xB,0,0); // suspend painting
    SendMessageW(h,0x400+53,0,0x7ffffffe);
    let loaded=SendMessageW(h,EM_STREAMIN,SF_RTF,&mut stream as *mut _ as L);
    let error=std::ptr::addr_of!(stream.error).read_unaligned();
    if error!=0||input.offset!=input.bytes.len()||(loaded<=0&&!source.is_empty()) {text(h,source);}
    let r=CharRange{min:0,max:0};SendMessageW(h,0x400+55,0,&r as *const _ as L);
    SendMessageW(h,0xB7,0,0);SendMessageW(h,0xCD,0,0); // clear undo buffer
    SendMessageW(h,0xB,1,0);super::InvalidateRect(h,null(),1);
}
