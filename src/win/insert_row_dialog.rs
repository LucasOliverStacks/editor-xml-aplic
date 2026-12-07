//! Native owned editor: a report list plus one reusable text editor, regardless of column count.
//! Drafts are separate from the document; only explicit confirmation mutates it.
use super::*;
use super::list_values_dialog::Modal;
use editor_xml::{InsertPosition, escape};

#[repr(C)]
struct MonitorInfo { size:u32, monitor:Rect, work:Rect, flags:u32 }
#[link(name="user32")]
extern "system" {
    fn MonitorFromWindow(window:H, flags:u32)->H;
    fn GetMonitorInfoW(monitor:H, info:*mut MonitorInfo)->i32;
}

#[derive(Default)]
pub(super) struct Outcome { pub inserted: Vec<usize> }

struct Form {
    list:H, value:H, stats:H, search:H,
    editing:Option<usize>,
    visible:Vec<usize>, active:Option<usize>, values:Vec<String>,
}
impl Form {
    unsafe fn columns(&self, width:i32){
        let first=width*43/100;let second=width*23/100;
        for (i,(name,cx)) in [("Campo",first),("Tipo / tamanho",second),("Valor",(width-first-second-22).max(60))].iter().enumerate(){
            let mut t=wide(name);let mut c:Col=std::mem::zeroed();c.mask=7;c.cx=*cx;c.text=t.as_mut_ptr();SendMessageW(self.list,BASE+97,i,&c as *const _ as L);
        }
    }
    fn kind(xml:&Xml,idx:usize)->String {
        let Some(meta)=xml.fields.get(&xml.columns[idx])else{return "—".into()};
        let kind=if meta.kind.is_empty(){"—"}else{meta.kind.as_str()};
        match meta.width{Some(w)=>format!("{kind} ({w})"),None=>kind.to_owned()}
    }
    fn summary(value:&str)->String {
        let mut s=String::new();for c in value.chars().take(160){s.push(match c{'\r'|'\n'=>'↵','\t'=>'⇥',_=>c});}if value.chars().nth(160).is_some(){s.push('…');}s
    }
    unsafe fn set_item(&self,row:usize,col:i32,value:&str){let mut t=wide(value);let mut item:Item=std::mem::zeroed();item.sub=col;item.text=t.as_mut_ptr();SendMessageW(self.list,BASE+116,row,&item as *const _ as L);}
    unsafe fn refresh(&mut self,xml:&Xml,session_count:usize){
        let previous=self.active;let query=get(self.search).to_lowercase();self.visible=xml.columns.iter().enumerate().filter(|(_,k)|k.to_lowercase().contains(&query)).map(|(i,_)|i).collect();
        SendMessageW(self.list,0xb,0,0);SendMessageW(self.list,BASE+9,0,0);
        for (row,&idx) in self.visible.iter().enumerate(){
            let mut t=wide(&xml.columns[idx]);let mut item:Item=std::mem::zeroed();item.mask=1;item.item=row as i32;item.text=t.as_mut_ptr();SendMessageW(self.list,BASE+77,0,&item as *const _ as L);
            self.set_item(row,1,&Self::kind(xml,idx));self.set_item(row,2,&Self::summary(&self.values[idx]));
        }
        let select=previous.and_then(|i|self.visible.iter().position(|&j|i==j)).or_else(||(!self.visible.is_empty()).then_some(0));
        if let Some(row)=select{let mut item:Item=std::mem::zeroed();item.state_mask=3;item.state=3;SendMessageW(self.list,BASE+43,row,&item as *const _ as L);SendMessageW(self.list,BASE+19,row,0);}
        SendMessageW(self.list,0xb,1,0);InvalidateRect(self.list,null(),0);self.select();self.update_stats(session_count);Modal::reset_event();
    }
    unsafe fn select(&mut self){
        let n=SendMessageW(self.list,BASE+12,usize::MAX,2);
        self.active=if n<0{None}else{self.visible.get(n as usize).copied()};
    }
    unsafe fn select_row(&mut self,row:usize){
        if row>=self.visible.len(){return}
        let mut item:Item=std::mem::zeroed();item.state_mask=3;
        SendMessageW(self.list,BASE+43,usize::MAX,&item as *const _ as L);
        item.state=3;SendMessageW(self.list,BASE+43,row,&item as *const _ as L);
        SendMessageW(self.list,BASE+19,row,0);self.active=Some(self.visible[row]);
    }
    unsafe fn begin(&mut self,owner:H,replace:bool){
        self.select();let Some(idx)=self.active else{return};
        let Some(row)=self.visible.iter().position(|&i|i==idx)else{return};
        SendMessageW(self.list,BASE+19,row,0);
        let mut r=Rect{left:0,top:2,right:0,bottom:0};
        if SendMessageW(self.list,BASE+56,row,&mut r as *mut _ as L)==0{return}
        let mut clip:Rect=std::mem::zeroed();GetClientRect(self.list,&mut clip);
        r.left=r.left.max(clip.left);r.right=r.right.min(clip.right);r.top=r.top.max(clip.top);r.bottom=r.bottom.min(clip.bottom);
        if r.right-r.left<8||r.bottom-r.top<8{return}
        MapWindowPoints(self.list,owner,&mut r as *mut Rect as *mut Point,2);
        self.editing=Some(idx);EnableWindow(self.value,1);
        SendMessageW(self.value,0x30,SendMessageW(self.list,0x31,0,0) as W,0);
        SetWindowPos(self.value,null_mut(),r.left,r.top,r.right-r.left,r.bottom-r.top,0x40);
        let mut area:Rect=std::mem::zeroed();GetClientRect(self.value,&mut area);
        area.left+=2;area.right=(area.right-2).max(area.left+1);
        SendMessageW(self.value,0xb3,0,&area as *const _ as L);
        text(self.value,if replace{""}else{&self.values[idx]});SetFocus(self.value);
        let end=if replace{0}else{self.values[idx].encode_utf16().count()};
        SendMessageW(self.value,0xb1,end,end as L);SendMessageW(self.value,0xb7,0,0);
        Modal::reset_event();
    }
    unsafe fn finish(&mut self,commit:bool,count:usize,focus:bool){
        let Some(idx)=self.editing.take()else{return};
        if commit{self.values[idx]=get(self.value);if let Some(row)=self.visible.iter().position(|&i|i==idx){self.set_item(row,2,&Self::summary(&self.values[idx]));}}
        ShowWindow(self.value,0);EnableWindow(self.value,0);
        if focus{SetFocus(self.list);}self.update_stats(count);Modal::reset_event();
    }
    unsafe fn advance(&mut self,back:bool)->bool{
        self.select();let Some(row)=self.active.and_then(|i|self.visible.iter().position(|&j|j==i))else{return false};
        let next=if back{row.checked_sub(1)}else{(row+1<self.visible.len()).then_some(row+1)};
        if let Some(next)=next{self.select_row(next);true}else{false}
    }
    // Local pump: intercept only the form's controls; other modal dialogs keep their own behavior.
    unsafe fn step(&mut self,d:&Modal,count:usize)->usize{
        let mut m:Msg=std::mem::zeroed();let result=GetMessageW(&mut m,null_mut(),0,0);
        if result<=0{if result==0{PostQuitMessage(m.w as i32);}return 100}
        let ctrl=GetKeyState(0x11)<0;let shift=GetKeyState(0x10)<0;let alt=GetKeyState(0x12)<0;
        if m.message==0x100&&!alt{
            if ctrl&&m.w==13{self.finish(true,count,true);return if shift{21}else{22}}
            if ctrl&&m.w==70{self.finish(true,count,false);SetFocus(self.search);SendMessageW(self.search,0xb1,0,-1);return 0}
            if m.w==27{if self.editing.is_some(){self.finish(false,count,true);return 0}return 99}
            if m.hwnd==self.value&&self.editing.is_some(){
                if m.w==13&&!ctrl&&!shift{self.finish(true,count,true);self.advance(false);return 0}
                if m.w==9&&!ctrl{self.finish(true,count,true);if self.advance(shift){return 0}m.hwnd=self.list;}
                else if ctrl&&m.w==65{SendMessageW(self.value,0xb1,0,-1);return 0}
                else{TranslateMessage(&m);DispatchMessageW(&m);return 0}
            }else if m.hwnd==self.list{
                if !ctrl&&matches!(m.w,13|113){self.begin(d.h,false);return 0}
                if !ctrl&&m.w==9&&self.advance(shift){return 0}
                if ctrl&&m.w==67{self.select();if let Some(i)=self.active{copy_text(d.h,&self.values[i]);}return 0}
                if ctrl&&m.w==86{self.select();if let (Some(i),Some(v))=(self.active,paste_text(d.h)){self.values[i]=v;if let Some(row)=self.visible.iter().position(|&j|j==i){self.set_item(row,2,&Self::summary(&self.values[i]));}self.update_stats(count);}return 0}
                if (!ctrl||alt)&&m.w!=9{TranslateMessage(&m);DispatchMessageW(&m);self.select();return 0}
            }else if m.hwnd==self.search{if ctrl&&m.w==65{SendMessageW(self.search,0xb1,0,-1);return 0}if !ctrl&&m.w==13{SetFocus(self.list);return 0}}
        }
        // TranslateMessage posts WM_CHAR; use it rather than guessing the keyboard layout.
        if m.message==0x102&&m.hwnd==self.list&&m.w>=32&&m.w!=127{
            if self.editing.is_none(){self.begin(d.h,true);}if self.editing.is_some(){SendMessageW(self.value,0x102,m.w,m.l);}return 0
        }
        if self.editing.is_some()&&m.hwnd!=self.value&&matches!(m.message,0x201|0x203|0x204|0x207|0x20a|0x20e|0xa1|0xa4|0x114|0x115){self.finish(true,count,m.hwnd==self.list||matches!(m.message,0x20a|0x20e|0x114|0x115));}
        if IsDialogMessageW(d.h,&mut m)==0{TranslateMessage(&m);DispatchMessageW(&m);}
        let event=Modal::take_event();
        if self.editing.is_some()&&GetFocus()!=self.value{self.finish(true,count,false);}
        event
    }
    unsafe fn update_stats(&self,session_count:usize){
        let filled=self.values.iter().filter(|s|!s.is_empty()).count();
        text(self.stats,&format!("{} preenchidos | {} vazios | {} inseridos nesta sessão",filled,self.values.len()-filled,session_count));
    }
}

unsafe fn create_modal(owner:H,title:&str)->Option<Modal>{
    let mut mi:MonitorInfo=std::mem::zeroed();mi.size=std::mem::size_of::<MonitorInfo>() as u32;
    let monitor=MonitorFromWindow(owner,2);let has_work=!monitor.is_null()&&GetMonitorInfoW(monitor,&mut mi)!=0;
    let (w,h)=if has_work{((mi.work.right-mi.work.left-16).min(800).max(460),(mi.work.bottom-mi.work.top-16).min(620).max(365))}else{(800,620)};
    let d=Modal::new(owner,title,w,h)?;
    if has_work{let mut r:Rect=std::mem::zeroed();GetWindowRect(d.h,&mut r);let x=r.left.clamp(mi.work.left,(mi.work.right-w).max(mi.work.left));let y=r.top.clamp(mi.work.top,(mi.work.bottom-h).max(mi.work.top));SetWindowPos(d.h,null_mut(),x,y,0,0,0x1|0x4|0x10);}
    Some(d)
}

/// `anchor` is the initially focused stable ID, not the selected checkbox set.
/// UI refresh of the main grid is batched until the modal closes.
pub(super) unsafe fn run(owner:H,file:&str,xml:&mut Xml,history:&mut History,anchor:Option<usize>,duplicate:bool)->Outcome{
    let mut out=Outcome::default();
    let Some(d)=create_modal(owner,if duplicate{"Duplicar linha atual"}else{"Inserir novo registro"})else{ask(owner,"Não foi possível abrir a janela de inserção.",0x10);return out};
    let (w,b)=(d.w,d.b);
    d.place("STATIC",&format!("{file} — {} campos. Todos os atributos serão incluídos.",xml.columns.len()),1,0,0,12,9,w-24,24);
    let search=d.place("EDIT","",12,TAB|0x80,0x200,12,36,w-24,25);SendMessageW(search,0x1501,1,wide("Pesquisar campo...").as_ptr() as L);
    let list=d.place("SysListView32","",17,TAB|1|4|8|0x04000000,0x200,12,69,w-24,(b-210).max(40));
    SendMessageW(list,BASE+54,0,0x10021);
    d.place("STATIC","Enter/F2: editar | Enter/Tab: confirmar e avançar | Esc: cancelar | Ctrl+F: pesquisar",3,0,0,12,b-139,w-24,16);
    let value=d.place("EDIT","",15,4|0x40|0x80|0x04000000,0,0,0,10,10);SendMessageW(value,0xc5,0x7ffffffe,0);
    ShowWindow(value,0);EnableWindow(value,0);
    d.place("STATIC","Posição de inserção no XML:",4,0,0,12,b-126,w-24,20);
    let half=(w-24)/2;
    let positions=[
        d.place("BUTTON","Início do XML",30,TAB|0x20000|9,0,12,b-105,half,20),
        d.place("BUTTON","Antes do registro atual",31,TAB|9,0,12+half,b-105,half,20),
        d.place("BUTTON","Depois do registro atual",32,TAB|9,0,12,b-84,half,20),
        d.place("BUTTON","Final do XML",33,TAB|9,0,12+half,b-84,half,20),
    ];
    SendMessageW(positions[0],0xf1,1,0);for h in [positions[1],positions[2]]{EnableWindow(h,anchor.is_some() as i32);}
    let stats=d.place("STATIC","",5,0,0,12,b-61,w-24,20);
    let clear=d.place("BUTTON","Limpar campos",20,TAB|0x20000,0,12,b-36,105,27);
    let close=d.place("BUTTON","Fechar",99,TAB,0,w-312,b-36,76,27);
    let again=d.place("BUTTON","Inserir e continuar",21,TAB,0,w-230,b-36,132,27);
    let insert=d.place("BUTTON","Inserir",22,TAB,0,w-92,b-36,80,27);
    if [search,list,value,stats,clear,close,again,insert].into_iter().chain(positions).any(|h|h.is_null()){DestroyWindow(d.h);ask(owner,"Não foi possível criar os controles de inserção.",0x10);return out}
    let initial=xml.draft(if duplicate{anchor}else{None});let mut baseline=initial.clone();
    let mut f=Form{list,value,stats,search,editing:None,visible:vec![],active:None,values:initial};
    f.columns(w-24);f.refresh(xml,0);d.show(list);
    let mut mode=0usize;let mut last=None;
    loop{
        let event=f.step(&d,out.inserted.len());
        match event{
            12=>f.refresh(xml,out.inserted.len()),
            15=>{},
            17=>f.select(),
            18=>{f.begin(d.h,false);},
            30..=33=>{let next=event-30;if next!=mode{mode=next;last=None;}},
            20=>{
                if f.values.iter().any(|v|!v.is_empty())&&ask(d.h,"Limpar todos os valores do formulário?",0x134)!=6{continue}
                f.values.iter_mut().for_each(String::clear);f.refresh(xml,out.inserted.len());SetFocus(list);
            },
            100=>break, // propagated WM_QUIT; never loop on the reposted message
            99=>{
                f.finish(true,out.inserted.len(),false);
                if f.values!=baseline&&ask(d.h,"Descartar o formulário ainda não confirmado? Os registros já inseridos serão mantidos.",0x134)!=6{continue}
                break;
            },
            21|22=>{
                f.finish(true,out.inserted.len(),false);
                if let Some((idx,e))=f.values.iter().enumerate().find_map(|(i,v)|escape(v).err().map(|e|(i,e))){ask(d.h,&format!("{}: {e}",xml.columns[idx]),0x10);continue}
                if f.values.iter().all(String::is_empty)&&ask(d.h,"Todos os campos estão vazios. Inserir o registro mesmo assim? Todos os atributos serão incluídos com valor vazio.",0x134)!=6{continue}
                let warnings=xml.insertion_warnings(&f.values);
                if !warnings.is_empty(){let mut msg=warnings.iter().take(8).cloned().collect::<Vec<_>>().join("\n");if warnings.len()>8{msg.push_str(&format!("\n… e {} outros avisos.",warnings.len()-8));}msg.push_str("\n\nAvisos informativos dos metadados; não equivalem à validação APLIC. Inserir sem modificar os valores?");if ask(d.h,&msg,0x134)!=6{continue}}
                let position=if let Some(id)=last{InsertPosition::After(id)}else{match mode{0=>InsertPosition::Start,1=>match anchor{Some(id)=>InsertPosition::Before(id),None=>continue},2=>match anchor{Some(id)=>InsertPosition::After(id),None=>continue},_=>InsertPosition::End}};
                match xml.insert_row(f.values.clone(),position){
                    Ok(id)=>{let abandoned=history.push(Action::Insert{row:id});xml.forget_inactive(&abandoned);out.inserted.push(id);last=Some(id);if event==22{break}f.values.iter_mut().for_each(String::clear);baseline=f.values.clone();f.active=None;text(search,"");f.refresh(xml,out.inserted.len());SetFocus(list);},
                    Err(e)=>{ask(d.h,&e,0x10);}
                }
            },
            _=>{}
        }
    }
    d.close();out
}
