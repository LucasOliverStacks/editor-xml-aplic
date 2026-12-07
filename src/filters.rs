use crate::Row;
use std::collections::{BTreeMap,BTreeSet,HashSet};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Op { Eq, Ne, Contains, NotContains, Starts, Ends, Gt, Lt, Ge, Le, Empty, NotEmpty, In, NotIn }
impl Op {
 pub const ALL:[Self;14]=[Self::Eq,Self::Ne,Self::Contains,Self::NotContains,Self::Starts,Self::Ends,Self::Gt,Self::Lt,Self::Ge,Self::Le,Self::Empty,Self::NotEmpty,Self::In,Self::NotIn];
 pub const LABELS:[&'static str;14]=["É igual a","É diferente de","Contém","Não contém","Começa com","Termina com","Maior que","Menor que","Maior ou igual a","Menor ou igual a","Está vazio","Não está vazio","Está na lista","Não está na lista"];
 pub fn label(self)->&'static str{Self::LABELS[Self::ALL.iter().position(|x|*x==self).unwrap()]}
 pub fn list(self)->bool{matches!(self,Self::In|Self::NotIn)}
 pub fn numeric(self)->bool{matches!(self,Self::Gt|Self::Lt|Self::Ge|Self::Le)}
 pub fn matches(self,a:&str,b:&str)->bool{match self{Self::Eq=>a==b,Self::Ne=>a!=b,Self::Contains=>a.to_lowercase().contains(&b.to_lowercase()),Self::NotContains=>!a.to_lowercase().contains(&b.to_lowercase()),Self::Starts=>a.to_lowercase().starts_with(&b.to_lowercase()),Self::Ends=>a.to_lowercase().ends_with(&b.to_lowercase()),Self::Empty=>a.is_empty(),Self::NotEmpty=>!a.is_empty(),Self::In|Self::NotIn=>false,_=>{let (Some(a),Some(b))=(number(a),number(b))else{return false};match self{Self::Gt=>a>b,Self::Lt=>a<b,Self::Ge=>a>=b,Self::Le=>a<=b,_=>false}}}}
}
pub fn number(s:&str)->Option<f64>{s.trim().replace(',',".").parse::<f64>().ok().filter(|n|n.is_finite())}
pub fn cell<'a>(r:&'a Row,k:&str)->&'a str{r.cells.get(k).map(|c|c.value.as_str()).unwrap_or("")}
#[derive(Clone,Debug)] pub struct Rule{pub column:String,pub op:Op,pub value:String,pub list:HashSet<String>}
impl Rule{pub fn new(column:String,op:Op,value:String)->Self{let list=if op.list(){crate::list_values::parse(&value,false).into_iter().collect()}else{HashSet::new()};Self{column,op,value,list}}pub fn matches(&self,r:&Row)->bool{let v=cell(r,&self.column);match self.op{Op::In=>self.list.contains(v),Op::NotIn=>!self.list.contains(v),_=>self.op.matches(v,&self.value)}}pub fn summary(&self)->String{if self.op.list(){format!("{} valores",self.list.len())}else{self.value.clone()}}}
#[derive(Clone,Debug,Default)] pub struct Group{pub any:bool,pub rules:Vec<Rule>}
#[derive(Clone,Debug,Default)] pub struct Filters{pub columns:BTreeMap<String,BTreeSet<String>>,pub groups:Vec<Group>,pub any:bool}
impl Filters{
 pub fn matches(&self,r:&Row)->bool{self.columns.iter().all(|(k,v)|v.contains(cell(r,k)))&&self.advanced(r)}
 fn advanced(&self,r:&Row)->bool{let mut groups=self.groups.iter().filter(|g|!g.rules.is_empty()).peekable();if groups.peek().is_none(){return true}let test=|g:&Group|{let m=|rule:&Rule|rule.matches(r);if g.any{g.rules.iter().any(m)}else{g.rules.iter().all(m)}};if self.any{groups.any(test)}else{groups.all(test)}}
 pub fn count(&self)->usize{self.columns.len()+self.groups.iter().map(|g|g.rules.len()).sum::<usize>()}
}
#[cfg(test)] mod tests{use super::*;use crate::Xml;#[test]fn combinations(){let x=Xml::parse("<DATAPACKET><ROWDATA><ROW A='00542' B='537'/><ROW A='00542' B='542'/><ROW A='00543' B='542'/></ROWDATA></DATAPACKET>".into()).unwrap();let rule=|k:&str,v:&str|Rule::new(k.into(),Op::Eq,v.into());let mut f=Filters{groups:vec![Group{any:false,rules:vec![rule("A","00542")]},Group{any:true,rules:vec![rule("B","537"),rule("B","542")]}],..Default::default()};assert_eq!(x.rows.iter().filter(|r|f.matches(r)).count(),2);f.columns.insert("B".into(),["542".into()].into_iter().collect());assert_eq!(x.rows.iter().filter(|r|f.matches(r)).count(),1);assert!(!Op::Eq.matches("00542","542"));assert!(Op::Gt.matches("10,5","9"));assert!(!Op::Gt.matches("abc","9"));}}
#[cfg(test)] mod regression {
 use super::*;use crate::Xml;
 #[test]fn filtering_does_not_mutate_xml(){let source="<DATAPACKET><ROWDATA><ROW A='0001' B=''/><ROW A='0002' B='teste'/></ROWDATA></DATAPACKET>";let x=Xml::parse(source.into()).unwrap();let mut f=Filters::default();f.groups.push(Group{any:true,rules:vec![Rule::new("A".into(),Op::Eq,"0002".into()),Rule::new("B".into(),Op::Empty,String::new())]});assert_eq!(x.rows.iter().filter(|r|f.matches(r)).count(),2);f.groups[0].any=false;assert_eq!(x.rows.iter().filter(|r|f.matches(r)).count(),0);assert!(!x.dirty());assert_eq!(x.render().unwrap(),source);}
}

#[cfg(test)]mod lists{use super::*;use crate::Xml;#[test]fn membership(){let x=Xml::parse("<DATAPACKET><ROWDATA><ROW A='001'/><ROW A='1'/><ROW A=''/><ROW/></ROWDATA></DATAPACKET>".into()).unwrap();for (op,n) in [(Op::In,1),(Op::NotIn,3)]{let r=Rule::new("A".into(),op,"001".into());assert_eq!(x.rows.iter().filter(|row|r.matches(row)).count(),n);}}}
