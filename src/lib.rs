use std::{ops::Range, collections::BTreeMap};

#[derive(Clone, Debug)]
pub struct Cell { pub range: Option<Range<usize>>, pub original: String, pub value: String }
#[derive(Clone, Debug)]
pub struct Row { pub range: Option<Range<usize>>, pub cells: BTreeMap<String,Cell>, pub removed: bool }
impl Row { pub fn is_new(&self) -> bool { self.range.is_none() } }
#[derive(Clone, Debug, Default)]
pub struct FieldInfo { pub kind: String, pub width: Option<usize> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertPosition { Start, Before(usize), After(usize), End }

pub struct Xml {
    pub source: String,
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
    /// Stable IDs in document order, including tombstones. Never sort this for the grid.
    pub order: Vec<usize>,
    pub fields: BTreeMap<String, FieldInfo>,
    data_range: Range<usize>,
    insertable: bool,
}
impl Xml {
 pub fn parse(source:String)->Result<Self,String>{
  let doc=roxmltree::Document::parse(&source).map_err(|e|e.to_string())?;
  let root=doc.root_element();
  if !root.has_tag_name("DATAPACKET"){return Err("Esperado DATAPACKET do APLIC".into())}
  let data=root.children().find(|n|n.has_tag_name("ROWDATA")).ok_or("ROWDATA ausente")?;
  let data_range=data.range();
  let mut columns=Vec::new();let mut field_info=BTreeMap::new();let mut schema_valid=true;
  if let Some(fields)=root.children().find(|n|n.has_tag_name("METADATA")).and_then(|n|n.children().find(|n|n.has_tag_name("FIELDS"))){
   for f in fields.children().filter(|n|n.has_tag_name("FIELD")){
    if let Some(s)=f.attribute("attrname"){
     if !columns.iter().any(|c|c==s){columns.push(s.to_owned());}else{schema_valid=false;}
     field_info.insert(s.to_owned(),FieldInfo{kind:f.attribute("fieldtype").unwrap_or("").to_owned(),width:f.attribute("WIDTH").or_else(||f.attribute("width")).and_then(|v|v.parse().ok())});
    }else{schema_valid=false;}
   }
  }
  let mut rows=Vec::new();
  for n in data.children().filter(|n|n.is_element()){
   if !n.has_tag_name("ROW")||n.children().any(|c|c.is_element()){return Err("ROWDATA com estrutura não suportada".into())}
   let mut cells=BTreeMap::new();
   for a in n.attributes(){if a.namespace().is_some(){return Err("Atributos com namespace não suportados".into())} let k=a.name().to_owned(); if !columns.contains(&k){columns.push(k.clone())} let r=a.range_value(); if source.as_bytes().get(r.start.wrapping_sub(1)).map_or(true,|b|*b!=b'\''&&*b!=b'"'){return Err("Posição de atributo inválida".into())} cells.insert(k,Cell{range:Some(r),original:a.value().into(),value:a.value().into()});}
   rows.push(Row{range:Some(n.range()),cells,removed:false});
  }
  let order=(0..rows.len()).collect();
  let insertable=schema_valid&&!columns.is_empty()&&valid_columns(&columns);
  drop(doc); Ok(Self{source,columns,rows,order,fields:field_info,data_range,insertable})
 }
 pub fn can_insert(&self)->bool{self.insertable}
 pub fn active_ids(&self)->impl Iterator<Item=usize>+'_ {self.order.iter().copied().filter(move |&i|!self.rows[i].removed)}
 pub fn inserted_count(&self)->usize{self.rows.iter().filter(|r|r.is_new()&&!r.removed).count()}
 pub fn draft(&self,duplicate:Option<usize>)->Vec<String>{self.columns.iter().map(|k|duplicate.and_then(|i|self.rows.get(i)).and_then(|r|r.cells.get(k)).map(|c|c.value.clone()).unwrap_or_default()).collect()}
 /// Metadata hints only. Do not normalize, truncate or require non-empty values.
 pub fn insertion_warnings(&self,values:&[String])->Vec<String>{
  let mut out=Vec::new();for (key,value) in self.columns.iter().zip(values){
   if value.is_empty(){continue}let Some(meta)=self.fields.get(key)else{continue};
   if let Some(width)=meta.width{if value.chars().count()>width{out.push(format!("{key}: quantidade de caracteres acima de WIDTH={width}."));}}
   let valid=match meta.kind.to_ascii_lowercase().as_str(){
    "i1"=>value.parse::<i8>().is_ok(),"i2"=>value.parse::<i16>().is_ok(),"i4"=>value.parse::<i32>().is_ok(),"i8"=>value.parse::<i64>().is_ok(),
    "ui1"=>value.parse::<u8>().is_ok(),"ui2"=>value.parse::<u16>().is_ok(),"ui4"=>value.parse::<u32>().is_ok(),"ui8"=>value.parse::<u64>().is_ok(),
    "r4"|"r8"=>crate::filters::number(value).is_some(),_=>true
   };if !valid{out.push(format!("{key}: valor possivelmente incompatível com {}.",meta.kind));}
  }out
 }
 pub fn insert_row(&mut self, values:Vec<String>, position:InsertPosition)->Result<usize,String>{
  if !self.can_insert(){return Err("Não há campos válidos para inserir registros neste XML.".into())}
  if values.len()!=self.columns.len(){return Err("Quantidade de campos incompatível.".into())}
  for v in &values{escape(v)?;}
  let at=match position{
   InsertPosition::Start=>0,InsertPosition::End=>self.order.len(),
   InsertPosition::Before(id)|InsertPosition::After(id)=>{
    if !self.rows.get(id).is_some_and(|r|!r.removed){return Err("Registro de referência indisponível.".into())}
    self.order.iter().position(|&i|i==id).ok_or("Registro de referência ausente")?+usize::from(matches!(position,InsertPosition::After(_)))
   }
  };
  let cells=self.columns.iter().cloned().zip(values.into_iter().map(|value|Cell{range:None,original:value.clone(),value})).collect();
  let id=self.rows.len();self.rows.push(Row{range:None,cells,removed:false});self.order.insert(at,id);Ok(id)
 }
 /// Release payloads of abandoned redo insertions; IDs are never reused.
 pub fn forget_inactive(&mut self,ids:&[usize]){
  if ids.is_empty(){return}let mut forgotten=std::collections::BTreeSet::new();
  for &id in ids{if let Some(r)=self.rows.get_mut(id){if r.is_new()&&r.removed{r.cells.clear();forgotten.insert(id);}}}
  if !forgotten.is_empty(){self.order.retain(|id|!forgotten.contains(id));}
 }
 pub fn dirty(&self)->bool{self.rows.iter().any(|r|if r.is_new(){!r.removed}else{r.removed||r.cells.values().any(|c|c.original!=c.value)})}
 pub fn discard_changes(&mut self){for row in &mut self.rows{if row.is_new(){row.removed=true;row.cells.clear();}else{row.removed=false;for cell in row.cells.values_mut(){if cell.value!=cell.original{cell.value.clone_from(&cell.original);}}}}let rows=&self.rows;self.order.retain(|&i|!rows[i].is_new());}
 fn new_element(&self,id:usize)->Result<String,String>{
  let mut s=String::from("<ROW");
  for key in &self.columns{let c=self.rows[id].cells.get(key).ok_or("Atributo obrigatório ausente em registro novo")?;s.push(' ');s.push_str(key);s.push_str("=\"");s.push_str(&escape(&c.value)?);s.push('"');}
  s.push_str("/>");Ok(s)
 }
 pub fn render(&self)->Result<String,String>{
  let mut changes=Vec::new();let mut pending=Vec::new();let mut last_original:Option<Range<usize>>=None;
  // New elements preceding each original share its byte anchor, even when that original is deleted.
  for &id in &self.order{
   let row=&self.rows[id];
   let Some(range)=&row.range else{if !row.removed{pending.push(self.new_element(id)?);}continue};
   if !pending.is_empty(){let sep=whitespace_before(&self.source,range.start);let mut value=pending.join(sep);value.push_str(sep);changes.push((range.start..range.start,value));pending.clear();}
   last_original=Some(range.clone());
   if row.removed{changes.push((range.clone(),String::new()));continue}
   for c in row.cells.values(){if c.value!=c.original{changes.push((c.range.clone().ok_or("Intervalo de atributo original ausente")?,escape(&c.value)?));}}
  }
  if !pending.is_empty(){
   if let Some(r)=last_original{
    let sep=whitespace_before(&self.source,r.start);let mut value=sep.to_owned();value.push_str(&pending.join(sep));changes.push((r.end..r.end,value));
   }else{
    let data=&self.source[self.data_range.clone()];
    if data.ends_with("/>"){
     let name=data[1..].split(|c:char|c.is_whitespace()||c=='/'||c=='>').next().ok_or("Nome de ROWDATA inválido")?;
     let at=self.data_range.end-2;changes.push((at..self.data_range.end,format!(">{}</{}>",pending.join(""),name)));
    }else{
     let close=self.data_range.start+data.rfind("</").ok_or("Fechamento de ROWDATA ausente")?;
     let trailing=whitespace_before(&self.source,close);let at=close-trailing.len();
     let sep=if let Some(n)=trailing.rfind('\n'){format!("{}{}  ",if n>0&&trailing.as_bytes()[n-1]==b'\r'{"\r\n"}else{"\n"},&trailing[n+1..])}else if trailing.contains('\r'){format!("\r{}  ",trailing.rsplit('\r').next().unwrap_or(""))}else{String::new()};
     let mut value=sep.clone();value.push_str(&pending.join(&sep));changes.push((at..at,value));
    }
   }
  }
  // At the same byte offset, a zero-length insertion must precede a replacement/deletion.
  changes.sort_by_key(|(r,_)|(r.start,r.end));let mut out=String::with_capacity(self.source.len());let mut pos=0;
  for (r,v) in changes{if r.start<pos||r.end>self.source.len()||!self.source.is_char_boundary(r.start)||!self.source.is_char_boundary(r.end){return Err("Intervalo inválido".into())}out.push_str(&self.source[pos..r.start]);out.push_str(&v);pos=r.end;}
  out.push_str(&self.source[pos..]);roxmltree::Document::parse(&out).map_err(|e|e.to_string())?;Ok(out)
 }
 pub fn filtered(&self,q:&str)->Vec<usize>{let q=q.trim();let eq=q.split_once('=');let lower=q.to_lowercase();self.active_ids().filter(|&i|{let r=&self.rows[i];if let Some((k,v))=eq{r.cells.get(k.trim()).is_some_and(|c|c.value==v.trim().trim_matches('\'').trim_matches('"'))}else{q.is_empty()||r.cells.values().any(|c|c.value.to_lowercase().contains(&lower))}}).collect()}
}
fn valid_columns(columns:&[String])->bool{
 // Validate lexical names with the XML parser, and reject namespaces/injection by checking exact attributes.
 let mut sample=String::from("<ROW");for k in columns{sample.push(' ');sample.push_str(k);sample.push_str("=\"\"");}sample.push_str("/>");
 let Ok(doc)=roxmltree::Document::parse(&sample)else{return false};let root=doc.root_element();
 root.has_tag_name("ROW")&&root.children().count()==0&&root.attributes().count()==columns.len()&&root.attributes().zip(columns).all(|(a,k)|a.namespace().is_none()&&a.name()==k.as_str()&&a.value().is_empty())
}
fn whitespace_before(s:&str,at:usize)->&str{let start=s[..at].as_bytes().iter().rposition(|b|!matches!(*b,b' '|b'\t'|b'\r'|b'\n')).map_or(0,|i|i+1);&s[start..at]}
pub fn escape(s:&str)->Result<String,String>{let mut o=String::new();for c in s.chars(){match c{'&'=>o.push_str("&amp;"),'<'=>o.push_str("&lt;"),'>'=>o.push_str("&gt;"),'"'=>o.push_str("&quot;"),'\''=>o.push_str("&apos;"),'\r'=>o.push_str("&#13;"),'\n'=>o.push_str("&#10;"),'\t'=>o.push_str("&#9;"),c if c<' '||c=='\u{fffe}'||c=='\u{ffff}'=>return Err("Caractere inválido no XML".into()),c=>o.push(c)}}Ok(o)}
pub fn pretty(s:&str)->Result<String,String>{
 let d=roxmltree::Document::parse(s).map_err(|e|e.to_string())?;
 fn emit(n:roxmltree::Node,s:&str,depth:usize,out:&mut String){
  let r=n.range(); if n.is_element() && n.children().any(|c|c.is_element()) && !n.children().any(|c|c.is_text()&&!c.text().unwrap_or("").trim().is_empty()){
   let start=n.children().next().map(|c|c.range().start).unwrap_or(r.end);let head=&s[r.start..start];out.push_str(&"  ".repeat(depth));out.push_str(head.trim_end());out.push_str("\r\n");
   for c in n.children(){if !c.is_text()||!c.text().unwrap_or("").trim().is_empty(){emit(c,s,depth+1,out)}}
   if let Some(end)=s[r.clone()].rfind("</"){out.push_str(&"  ".repeat(depth));out.push_str(&s[r.start+end..r.end]);out.push_str("\r\n");}
  }else{out.push_str(&"  ".repeat(depth));out.push_str(&s[r]);out.push_str("\r\n");}
 }
 let mut out=String::new();let root=d.root_element();let prefix=&s[..root.range().start];if !prefix.trim().is_empty(){out.push_str(prefix.trim_end());out.push_str("\r\n");}emit(root,s,0,&mut out);out.push_str(&s[root.range().end..]);Ok(out)
}
#[cfg(test)] mod tests{use super::*;const SAMPLE:&str="<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>  <DATAPACKET><METADATA><FIELDS><FIELD attrname=\"A\"/></FIELDS></METADATA><ROWDATA><ROW A='0001'/><ROW A=\"a&amp;b\"/></ROWDATA></DATAPACKET>";#[test]fn roundtrip(){let mut x=Xml::parse(SAMPLE.into()).unwrap();assert_eq!(x.render().unwrap(),SAMPLE);x.rows[0].cells.get_mut("A").unwrap().value="é&\n".into();assert_eq!(x.render().unwrap(),SAMPLE.replace("0001","é&amp;&#10;"));x.rows[1].removed=true;assert!(!x.render().unwrap().contains("a&amp;b"));}#[test]fn filter(){let x=Xml::parse(SAMPLE.into()).unwrap();assert_eq!(x.filtered("A='0001'"),vec![0]);assert_eq!(x.filtered("a&b"),vec![1]);}#[test]fn preview(){let p=pretty(SAMPLE).unwrap();assert!(p.contains("\r\n"));assert!(roxmltree::Document::parse(&p).is_ok());}}

pub mod filters;

/// Cycles the selected column through ascending, descending and source order.
pub fn next_sort(current: Option<&(String,bool)>, column: &str) -> Option<(String,bool)> {
    match current {
        Some((key, false)) if key == column => Some((column.to_owned(), true)),
        Some((key, true)) if key == column => None,
        _ => Some((column.to_owned(), false)),
    }
}
#[cfg(test)]
mod sort_cycle_tests {
    use super::next_sort;
    #[test]
    fn cycles_and_switches_columns() {
        let a = next_sort(None, "A");
        assert_eq!(a, Some(("A".into(), false)));
        let b = next_sort(a.as_ref(), "A");
        assert_eq!(b, Some(("A".into(), true)));
        assert_eq!(next_sort(b.as_ref(), "A"), None);
        assert_eq!(next_sort(b.as_ref(), "B"), Some(("B".into(), false)));
    }
}

pub mod syntax;

#[cfg(test)]
mod discard_tests {
 use super::*;
 #[test] fn restores_values_and_deleted_rows_without_changing_source(){
  let source = "<DATAPACKET><ROWDATA><ROW A='0001'/><ROW A=\"a&amp;b\"/></ROWDATA></DATAPACKET>";
  let mut x=Xml::parse(source.into()).unwrap();
  x.rows[0].cells.get_mut("A").unwrap().value="edited".into();
  x.rows[1].removed=true;
  assert!(x.dirty());x.discard_changes();
  assert!(!x.dirty());assert_eq!(x.render().unwrap(),source);
  assert_eq!(x.filtered(""),vec![0,1]);
  x.discard_changes();assert_eq!(x.render().unwrap(),source);
 }
}

pub mod history;

pub mod hash;

pub mod duplicates;

pub mod list_values;

pub mod selection;

#[cfg(test)]
mod records_tests;

pub mod updater;

pub mod xml_encoding;
