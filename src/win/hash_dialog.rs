//! Native owned modal. No editable fields or partial selection of XMLs.
use super::*;
use editor_xml::hash::{self, Entry, FileResult, Status};
use std::path::Path;

pub(super) struct HashDialog { pub window:H, list:H, count:H, info:H, generate:H, verify:H, dir:PathBuf, entries:Vec<Entry> }
// The main grid paints its own cells (CDRF_SKIPDEFAULT) rather than relying
// on the ListView to honor clrTextBk. Use the same strategy in this report.
unsafe fn draw_report_cell(list:H,d:&mut ListDraw)->R {
    if theme::high_contrast_enabled(){return 0;}
    match d.base.stage {
        1=>0x20, // CDRF_NOTIFYITEMDRAW
        0x10001=>0x20, // CDRF_NOTIFYSUBITEMDRAW
        0x30001=>{
            let row=d.base.item;
            let col=d.sub;
            if !(0..4).contains(&col){return 0;}
            // LVIS_SELECTED is not the same bit as CDIS_SELECTED. Read the
            // actual ListView state so ordinary rows are always colored.
            let state=SendMessageW(list,BASE+44,row,3);
            if state&2!=0{return 0;} // native selected row
            let mut item:Item=std::mem::zeroed();
            item.mask=4; // LVIF_PARAM
            item.item=row as i32;
            if SendMessageW(list,BASE+75,0,&mut item as *mut _ as L)==0{return 0;}
            let bg=match item.param {
                1=>0x00E1E1FC, // divergent
                2=>0x00FAE8D9, // unregistered
                3=>0x00D9F2D9, // matched/generated
                4=>0x00C5F5FF, // absent
                5=>0x00EEEEEE, // no manifest
                6=>0x00D6E6FF, // unverified
                _=>0x00FFFFFF, // pending
            };
            let mut rect=Rect{left:0,top:col,right:0,bottom:0};
            if SendMessageW(list,BASE+56,row,&mut rect as *mut _ as L)==0{return 0;}
            // Column zero may return the whole row. Match App::cell_rect.
            if col==0 {
                let header=SendMessageW(list,BASE+31,0,0) as H;
                let mut bounds:Rect=std::mem::zeroed();
                if header.is_null()||SendMessageW(header,0x1207,0,&mut bounds as *mut _ as L)==0{return 0;}
                MapWindowPoints(header,list,&mut bounds as *mut Rect as *mut Point,2);
                rect.left=bounds.left;rect.right=bounds.right;
            }
            if rect.right<=rect.left||rect.bottom<=rect.top{return 0;}
            let mut buf=[0u16;1024];
            item.mask=1;item.sub=col;item.text=buf.as_mut_ptr();item.textmax=buf.len() as i32;
            let n=SendMessageW(list,BASE+115,row,&mut item as *mut _ as L).max(0) as usize;
            let value=String::from_utf16_lossy(&buf[..n.min(buf.len()-1)]);
            let palette=theme::Theme::new(list);
            // Ignore hot-tracking paint for unselected rows, but keep a visible
            // focus outline if keyboard focus exists without selection.
            let focused=state&1!=0&&GetFocus()==list;
            palette.draw_cell(d.base.dc,&rect,&value,0,bg,focused);
            4 // CDRF_SKIPDEFAULT: prevent Windows from painting over our fill.
        }
        _=>0,
    }
}
unsafe extern "system" fn window_proc(h:H,m:u32,w:W,l:L)->R {
    match m {
        0x111 => { let id=w&0xffff; if (401..=403).contains(&id) && w>>16==0 {SendMessageW(GetWindow(h,4),m,w,l);} return 0; }
        0x4e if l!=0 => {
            let hdr=&*(l as *const Hdr);
            if hdr.id==413 && hdr.code == -12 {
                let list=hdr.hwnd;
                return draw_report_cell(list,&mut *(l as *mut ListDraw));
            }
        }
        0x10 => {SendMessageW(GetWindow(h,4),0x111,403,0);return 0;}
        _=>{}
    }
    DefWindowProcW(h,m,w,l)
}
impl HashDialog {
    pub unsafe fn open(owner:H,dir:&Path,entries:Vec<Entry>)->Option<Self>{
        let inst=GetModuleHandleW(null()); let name=wide("AplicHashDialog");
        let class=Class{style:3,proc:Some(window_proc),cls:0,extra:0,instance:inst,icon:LoadIconW(inst,1 as *const u16),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:16 as H,menu:null(),name:name.as_ptr()};
        RegisterClassW(&class);
        let mut owner_rect:Rect=std::mem::zeroed(); GetWindowRect(owner,&mut owner_rect);
        let (width,height)=(940,485);
        let h=CreateWindowExW(1,name.as_ptr(),wide("Gerar Hash — APLIC").as_ptr(),0x00c80000,owner_rect.left+((owner_rect.right-owner_rect.left-width)/2).max(0),owner_rect.top+((owner_rect.bottom-owner_rect.top-height)/2).max(0),width,height,owner,null_mut(),inst,null_mut());
        if h.is_null(){return None}
        let mut r:Rect=std::mem::zeroed(); GetClientRect(h,&mut r);let w=r.right;let bottom=r.bottom;
        let place=|cl:&str,label:&str,id:usize,style:u32,ex:u32,x:i32,y:i32,cx:i32,cy:i32|{let c=control(h,cl,label,id,style,ex);MoveWindow(c,x,y,cx,cy,1);c};
        place("STATIC","Pasta dos arquivos XML",410,0,0,12,10,w-24,20);
        place("EDIT",&dir.to_string_lossy(),411,TAB|0x80|0x800,0x200,12,32,w-24,25);
        let count=place("STATIC",&format!("{} arquivo(s) XML — todos serão processados",entries.len()),412,0,0,12,64,w-24,20);
        let list=place("SysListView32","",413,TAB|1|8,0x200,12,86,w-24,bottom-210);
        SendMessageW(list,BASE+54,0,0x10021); // gridlines, full-row selection, double buffer
        // Use the same classic ListView setup as the main grid; themed painting
        // can obscure custom backgrounds. Keep native theme in high contrast.
        if !theme::high_contrast_enabled(){theme::Theme::new(h).grid_theme(list);}
        for (j,(title,width)) in [("Arquivo",w-530),("Bytes",80),("MD5 atual",265),("Situação",155)].into_iter().enumerate(){let mut t=wide(title);let mut c:Col=std::mem::zeroed();c.mask=7;c.cx=width;c.text=t.as_mut_ptr();SendMessageW(list,BASE+97,j,&c as *const _ as L);}
        place("STATIC",hash::MANIFEST,414,0,0,12,bottom-115,w-24,20);
        let info=place("STATIC","O TXT anterior só será substituído após a geração bem-sucedida.",415,0,0,12,bottom-91,w-24,48);
        let verify=place("BUTTON","Verificar",402,TAB,0,w-350,bottom-40,105,28);
        let generate=place("BUTTON","Gerar Hash",401,TAB|1,0,w-235,bottom-40,120,28);
        let _close=place("BUTTON","Fechar",403,TAB,0,w-105,bottom-40,93,28);
        EnableWindow(generate,(!entries.is_empty()) as i32);EnableWindow(verify,1);
        let dialog=Self{window:h,list,count,info,generate,verify,dir:dir.to_owned(),entries};
        dialog.show_entries(Status::Pending);
        EnableWindow(owner,0); ShowWindow(h,5);SetFocus(if dialog.entries.is_empty(){verify}else{generate});
        Some(dialog)
    }
    unsafe fn show_rows(&self, rows:&[FileResult]) {
        SendMessageW(self.list,0x000B,0,0); // WM_SETREDRAW: replace the report in one batch
        SendMessageW(self.list,BASE+9,0,0); // LVM_DELETEALLITEMS
        for (i,row) in rows.iter().enumerate() {
            let mut t=wide(&row.name);let mut item:Item=std::mem::zeroed();
            item.mask=1|4;item.item=i as i32;item.text=t.as_mut_ptr();item.param=row.status.color_code();
            SendMessageW(self.list,BASE+77,0,&item as *const _ as L);
            let size=row.size.map(|n|n.to_string()).unwrap_or_else(||"—".into());
            let digest=if row.digest.is_empty(){"—"}else{row.digest.as_str()};
            for (j,value) in [(1,size.as_str()),(2,digest),(3,row.status.label())] {
                let mut t=wide(value);item.sub=j;item.text=t.as_mut_ptr();
                SendMessageW(self.list,BASE+116,i,&item as *const _ as L);
            }
        }
        SendMessageW(self.list,0x000B,1,0);InvalidateRect(self.list,null(),1);UpdateWindow(self.list);
        text(self.count,&format!("{} arquivo(s) XML na pasta | {} listado(s)",self.entries.len(),rows.len()));
    }
    unsafe fn show_entries(&self,status:Status){
        let rows:Vec<_>=self.entries.iter().map(|e|FileResult::from_entry(e,status,String::new())).collect();
        self.show_rows(&rows);
    }
    pub unsafe fn process(&mut self,publish:bool)->Option<String>{
        EnableWindow(self.generate,0);EnableWindow(self.verify,0);
        text(self.info,if publish{"Gerando hashes…"}else{"Verificando hashes…"});UpdateWindow(self.info);
        // Refresh on each explicit operation; retain the snapshot checks during calculation.
        let result=match hash::scan(&self.dir) {
            Ok(entries)=>{self.entries=entries;hash::process(&self.dir,&self.entries,publish)},
            Err(e)=>Err(e),
        };
        EnableWindow(self.generate,(!self.entries.is_empty()) as i32);EnableWindow(self.verify,1);
        match result {
            Ok(report)=>{
                self.show_rows(&report.files);
                let count=|status|report.files.iter().filter(|f|f.status==status).count();
                let (status,summary)=match report.outcome {
                    hash::Outcome::Matched if publish=>(format!("Manifesto gerado com sucesso. {} arquivo(s).",count(Status::Generated)),"Gerado"),
                    hash::Outcome::Matched=>(format!("Manifesto confere com todos os XMLs. {} conferido(s).",count(Status::Matched)),"Conferido"),
                    hash::Outcome::Missing=>(format!("Manifesto não encontrado. {} XML(s) sem TXT. Gere o manifesto.",count(Status::NoManifest)),"Não encontrado"),
                    hash::Outcome::Different=>{
                        let (ok,diff,new,absent)=(count(Status::Matched),count(Status::Different),count(Status::Unregistered),count(Status::Absent));
                        let reason=if self.entries.is_empty(){"Nenhum XML na pasta."}else if diff+new+absent==0{"Hashes conferem, mas o formato/ordem do TXT diverge."}else{"Existem divergências no manifesto."};
                        (format!("{ok} conferido(s) | {diff} divergente(s) | {new} não registrado(s) | {absent} ausente(s).\r\n{reason} Gere novamente quando houver XMLs."),"Divergente")
                    }
                };
                text(self.info,&status);SetFocus(if publish&&!self.entries.is_empty(){self.generate}else{self.verify});Some(summary.into())
            }
            Err(e)=>{
                self.show_entries(Status::Unverified);text(self.info,"Falha na operação. Nenhum sucesso registrado.");
                message(self.window,"Gerar Hash",&format!("{e}"),0x10);SetFocus(self.verify);None
            }
        }
    }
    pub unsafe fn close(self,owner:H){EnableWindow(owner,1);DestroyWindow(self.window);}
}
