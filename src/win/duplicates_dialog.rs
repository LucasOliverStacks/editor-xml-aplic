//! Owned modal for configuring the duplicate filter; changes are applied only on confirmation.
use super::*;
use editor_xml::duplicates::Criteria;

pub(super) struct DuplicatesDialog {
    pub window: H, list: H, search: H, all: H, scope: H, select: H, clear: H,
    columns: Vec<String>, chosen: BTreeSet<usize>, shown: Vec<usize>,
}
unsafe extern "system" fn window_proc(h:H,m:u32,w:W,l:L)->R {
    match m {
        0x111 => { let id=w&0xffff; if (501..=507).contains(&id) {SendMessageW(GetWindow(h,4),m,w,l);} return 0; }
        0x10 => {SendMessageW(GetWindow(h,4),0x111,502,0);return 0;}
        _=>{}
    }
    DefWindowProcW(h,m,w,l)
}
impl DuplicatesDialog {
    pub unsafe fn open(owner:H,columns:&[String],current:Option<&Criteria>,active_col:Option<usize>)->Option<Self>{
        let inst=GetModuleHandleW(null());let name=wide("AplicDuplicatesDialog");
        let class=Class{style:3,proc:Some(window_proc),cls:0,extra:0,instance:inst,icon:LoadIconW(inst,1 as *const u16),cursor:LoadCursorW(null_mut(),32512 as *const u16),bg:16 as H,menu:null(),name:name.as_ptr()};RegisterClassW(&class);
        let mut r:Rect=std::mem::zeroed();GetWindowRect(owner,&mut r);let (width,height)=(650,525);
        let h=CreateWindowExW(1,name.as_ptr(),wide("Localizar registros duplicados").as_ptr(),0x00c80000,r.left+((r.right-r.left-width)/2).max(0),r.top+((r.bottom-r.top-height)/2).max(0),width,height,owner,null_mut(),inst,null_mut());if h.is_null(){return None}
        GetClientRect(h,&mut r);let w=r.right;let b=r.bottom;
        let place=|cl:&str,label:&str,id:usize,style:u32,ex:u32,x:i32,y:i32,cx:i32,cy:i32|{let c=control(h,cl,label,id,style,ex);MoveWindow(c,x,y,cx,cy,1);c};
        place("STATIC","Escolha uma ou mais colunas. Todos os valores selecionados devem coincidir.",510,0,0,12,10,w-24,23);
        let all=place("BUTTON","Comparar todas as colunas (registro integral)",503,TAB|3,0,12,38,w-24,25);
        let search=place("EDIT","",504,TAB|0x80,0x200,12,70,w-24,26);SendMessageW(search,0x1501,1,wide("Pesquisar coluna...").as_ptr() as L);
        let list=place("SysListView32","",511,TAB|1|8,0x200,12,102,w-24,b-220);SendMessageW(list,BASE+54,0,0x10005);
        let mut t=wide("Colunas do XML");let mut col:Col=std::mem::zeroed();col.mask=7;col.cx=w-50;col.text=t.as_mut_ptr();SendMessageW(list,BASE+97,0,&col as *const _ as L);
        let select=place("BUTTON","Selecionar todas",505,TAB,0,12,b-110,145,27);
        let clear=place("BUTTON","Desmarcar todas",506,TAB,0,165,b-110,145,27);
        let scope=place("BUTTON","Somente registros visíveis pelos demais filtros e pesquisa",507,TAB|3,0,12,b-78,w-24,27);
        let cancel=place("BUTTON","Cancelar",502,TAB,0,w-112,b-39,100,28);
        let apply=place("BUTTON","Localizar duplicados",501,TAB|1,0,w-290,b-39,165,28);
        if [all,search,list,select,clear,scope,cancel,apply].iter().any(|h|h.is_null()){DestroyWindow(h);return None}
        let chosen=match current {Some(Criteria{columns:Some(keys),..})=>columns.iter().enumerate().filter(|(_,k)|keys.contains(k)).map(|(i,_)|i).collect(),Some(Criteria{columns:None,..})=>BTreeSet::new(),None=>active_col.into_iter().filter(|&i|i<columns.len()).collect()};
        SendMessageW(all,0xf1,current.is_some_and(|c|c.columns.is_none()) as W,0);SendMessageW(scope,0xf1,current.is_some_and(|c|c.visible_only) as W,0);
        let mut d=Self{window:h,list,search,all,scope,select,clear,columns:columns.to_vec(),chosen,shown:vec![]};d.populate();d.update_mode();EnableWindow(owner,0);ShowWindow(h,5);SetFocus(apply);Some(d)
    }
    unsafe fn collect(&mut self){for (row,&i) in self.shown.iter().enumerate(){let state=SendMessageW(self.list,BASE+44,row,0xf000);if state&0xf000==0x2000{self.chosen.insert(i);}else{self.chosen.remove(&i);}}}
    unsafe fn populate(&mut self){let q=get(self.search).to_lowercase();self.shown=self.columns.iter().enumerate().filter(|(_,c)|c.to_lowercase().contains(&q)).map(|(i,_)|i).collect();SendMessageW(self.list,0xB,0,0);SendMessageW(self.list,BASE+9,0,0);for (row,&i) in self.shown.iter().enumerate(){let mut t=wide(&self.columns[i]);let mut item:Item=std::mem::zeroed();item.mask=1;item.item=row as i32;item.text=t.as_mut_ptr();let inserted=SendMessageW(self.list,BASE+77,0,&item as *const _ as L);
        // LVS_EX_CHECKBOXES ignores state-image bits on LVM_INSERTITEM.
        // Restore the check state explicitly, including after search/repopulation.
        if inserted>=0 {let mut state:Item=std::mem::zeroed();state.state_mask=0xf000;state.state=if self.chosen.contains(&i){0x2000}else{0x1000};SendMessageW(self.list,BASE+43,inserted as W,&state as *const _ as L);}}SendMessageW(self.list,0xB,1,0);InvalidateRect(self.list,null(),0);}
    unsafe fn update_mode(&self){let enabled=(SendMessageW(self.all,0xf0,0,0)==0) as i32;for h in [self.search,self.list,self.select,self.clear]{EnableWindow(h,enabled);}}
    pub unsafe fn command(&mut self,id:usize,notification:usize){match id{503 if notification==0=>self.update_mode(),504 if notification==0x300=>{self.collect();self.populate();},505 if notification==0=>{self.chosen=(0..self.columns.len()).collect();self.populate();},506 if notification==0=>{self.chosen.clear();self.populate();},_=>{}}}
    pub unsafe fn criteria(&mut self)->Option<Criteria>{self.collect();let all=SendMessageW(self.all,0xf0,0,0)!=0;if !all&&self.chosen.is_empty(){message(self.window,"Localizar duplicados","Selecione pelo menos uma coluna ou marque a comparação integral.",0x40);return None}Some(Criteria{columns:if all{None}else{Some(self.chosen.iter().map(|&i|self.columns[i].clone()).collect())},visible_only:SendMessageW(self.scope,0xf0,0,0)!=0})}
    pub unsafe fn close(self,owner:H){EnableWindow(owner,1);DestroyWindow(self.window);}
}
