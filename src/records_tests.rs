//! Synthetic fixtures only; these tests run through the project's Docker build.
use super::*;
use crate::{duplicates::{self,Criteria}, filters::{Filters,Group,Rule,Op}, history::{Action,History}};

const META:&str="<METADATA><FIELDS><FIELD attrname='A' fieldtype='string' WIDTH='6'/><FIELD attrname='B' fieldtype='i4'/></FIELDS></METADATA>";
fn document(data:&str)->String{format!("<?xml version='1.0' encoding='UTF-8'?><DATAPACKET>{META}{data}</DATAPACKET>")}
fn values(a:&str,b:&str)->Vec<String>{vec![a.into(),b.into()]}
fn sample()->Xml{Xml::parse(document("<ROWDATA><ROW A='001' B='1'/><ROW A='002' B='2'/><ROW A='003'/></ROWDATA>")).unwrap()}
fn ids(x:&Xml)->Vec<usize>{x.active_ids().collect()}
fn a_values(x:&Xml)->Vec<String>{x.active_ids().map(|id|x.rows[id].cells["A"].value.clone()).collect()}
fn record(x:&mut Xml,h:&mut History,vs:Vec<String>,pos:InsertPosition)->usize{let id=x.insert_row(vs,pos).unwrap();let stale=h.push(Action::Insert{row:id});x.forget_inactive(&stale);id}

#[test]
fn four_positions_stable_ids_and_byte_preservation(){
 let mut x=sample();let original=x.source.clone();
 let n=x.insert_row(values("004",""),InsertPosition::Start).unwrap();assert_eq!(n,3);
 let b=x.insert_row(values("005",""),InsertPosition::Before(1)).unwrap();
 let c=x.insert_row(values("006",""),InsertPosition::After(1)).unwrap();
 let d=x.insert_row(values("007",""),InsertPosition::End).unwrap();
 assert_eq!(ids(&x),vec![n,0,b,1,c,2,d]);assert_eq!(x.filtered(""),ids(&x));
 assert_eq!(x.filtered("A=001"),vec![0]);assert_eq!(x.inserted_count(),4);
 assert!(x.rows[n].is_new());assert!(x.rows[0].range.is_some());assert!(x.rows[n].cells["A"].range.is_none());
 let expected=original.replace("<ROW A='001' B='1'/>","<ROW A=\"004\" B=\"\"/><ROW A='001' B='1'/>")
  .replace("<ROW A='002' B='2'/>","<ROW A=\"005\" B=\"\"/><ROW A='002' B='2'/><ROW A=\"006\" B=\"\"/>")
  .replace("</ROWDATA>","<ROW A=\"007\" B=\"\"/></ROWDATA>");
 assert_eq!(x.render().unwrap(),expected);
 let reopened=Xml::parse(expected).unwrap();assert_eq!(a_values(&reopened),a_values(&x));assert!(!reopened.dirty());assert_eq!(reopened.inserted_count(),0);
}

#[test]
fn duplicate_uses_current_values_and_completes_every_field(){
 let mut x=sample();x.rows[2].cells.get_mut("A").unwrap().value="000099".into();
 assert_eq!(x.draft(Some(2)),values("000099",""));assert_eq!(x.fields["A"].kind,"string");assert_eq!(x.fields["A"].width,Some(6));
 let id=x.insert_row(x.draft(Some(2)),InsertPosition::Start).unwrap();
 assert_eq!(x.rows[id].cells.len(),2);assert_eq!(x.rows[id].cells["B"].value,"");assert!(!x.rows[2].cells.contains_key("B"));
 assert!(x.render().unwrap().contains("<ROW A=\"000099\" B=\"\"/><ROW A='001'"));
 let duplicate=x.insert_row(x.draft(Some(id)),InsertPosition::After(id)).unwrap();assert_eq!(x.draft(Some(duplicate)),x.draft(Some(id)));
}

#[test]
fn recognized_extra_columns_are_appended_in_existing_order(){
 let mut x=Xml::parse(document("<ROWDATA><ROW C='x' A='0001'/></ROWDATA>")).unwrap();
 assert_eq!(x.columns,vec!["A","B","C"]);let id=x.insert_row(x.draft(None),InsertPosition::End).unwrap();
 assert_eq!(x.rows[id].cells.len(),3);assert!(x.render().unwrap().contains("<ROW A=\"\" B=\"\" C=\"\"/>"));
}

#[test]
fn empty_rowdata_paired_and_self_closed(){
 for (data,expected) in [
  ("<ROWDATA></ROWDATA>","<ROWDATA><ROW A=\"\" B=\"\"/></ROWDATA>"),
  ("<ROWDATA/>","<ROWDATA><ROW A=\"\" B=\"\"/></ROWDATA>"),
  ("<ROWDATA />","<ROWDATA ><ROW A=\"\" B=\"\"/></ROWDATA>"),
  ("<ROWDATA>\r\n</ROWDATA>","<ROWDATA>\r\n  <ROW A=\"\" B=\"\"/>\r\n</ROWDATA>"),
  ("<ROWDATA>\n</ROWDATA>","<ROWDATA>\n  <ROW A=\"\" B=\"\"/>\n</ROWDATA>"),
 ]{
  let mut x=Xml::parse(document(data)).unwrap();assert!(x.can_insert());assert!(x.rows.is_empty());
  let id=x.insert_row(x.draft(None),InsertPosition::Start).unwrap();assert_eq!(id,0);assert_eq!(x.render().unwrap(),document(expected));
  let new=Xml::parse(x.render().unwrap()).unwrap();assert_eq!(new.rows[0].cells.len(),2);
  x.rows[id].removed=true;assert!(!x.dirty());assert_eq!(x.render().unwrap(),document(data));
 }
}

#[test]
fn adjacent_rows_deleted_anchor_and_multiple_insertions(){
 let mut x=sample();let first=x.insert_row(values("first",""),InsertPosition::Start).unwrap();
 let second=x.insert_row(values("second",""),InsertPosition::After(first)).unwrap();
 let third=x.insert_row(values("third",""),InsertPosition::After(second)).unwrap();
 let between=x.insert_row(values("between",""),InsertPosition::Before(second)).unwrap();
 let after=x.insert_row(values("after",""),InsertPosition::After(1)).unwrap();
 x.rows[0].removed=true;x.rows[1].removed=true;x.rows[second].removed=true;
 assert_eq!(ids(&x),vec![first,between,third,after,2]);
 let rendered=x.render().unwrap();let reopened=Xml::parse(rendered).unwrap();assert_eq!(a_values(&reopened),a_values(&x));
 x.rows[1].removed=false;assert_eq!(ids(&x),vec![first,between,third,1,after,2]);
}

#[test]
fn mixed_edits_comments_crlf_and_escapes(){
 let data="<ROWDATA>\r\n  <!-- antes -->\r\n  <ROW A='001' B='2'/>\r\n  <!-- entre -->\r\n  <ROW A=\"002\" B='3'/>\r\n</ROWDATA>";
 let mut x=Xml::parse(document(data)).unwrap();
 let special="001<&>\"'é\t\r\n";
 let id=x.insert_row(values(special,""),InsertPosition::Before(1)).unwrap();
 x.rows[0].cells.get_mut("B").unwrap().value="4".into();x.rows[1].removed=true;
 let actual=x.render().unwrap();
 let expected=document(data).replace("B='2'","B='4'").replace("<ROW A=\"002\" B='3'/>","<ROW A=\"001&lt;&amp;&gt;&quot;&apos;é&#9;&#13;&#10;\" B=\"\"/>\r\n  ");
 assert_eq!(actual,expected);assert!(actual.contains("<!-- entre -->"));
 let reopen=Xml::parse(actual).unwrap();assert_eq!(reopen.rows[1].cells["A"].value,special);
 assert_eq!(x.rows[id].cells["A"].value,special);
}

#[test]
fn invalid_values_bad_metadata_and_reference_are_rejected_without_mutation(){
 let mut x=sample();let before=x.source.clone();assert!(x.insert_row(values("bad\0",""),InsertPosition::Start).is_err());
 assert!(x.insert_row(vec!["x".into()],InsertPosition::End).is_err());assert!(x.insert_row(values("x",""),InsertPosition::Before(99)).is_err());
 assert!(!x.dirty());assert_eq!(x.render().unwrap(),before);
 for source in ["<DATAPACKET><ROWDATA/></DATAPACKET>","<DATAPACKET><METADATA><FIELDS><FIELD attrname='A B'/></FIELDS></METADATA><ROWDATA/></DATAPACKET>","<DATAPACKET><METADATA><FIELDS><FIELD attrname='A'/><FIELD attrname='A'/></FIELDS></METADATA><ROWDATA/></DATAPACKET>"]{let x=Xml::parse(source.into()).unwrap();assert!(!x.can_insert());}
 assert!(Xml::parse("<DATAPACKET/>".into()).is_err());
 let warnings=x.insertion_warnings(&values("1234567","abc"));assert_eq!(warnings.len(),2);assert!(x.insertion_warnings(&values("0001","001")).is_empty());assert!(x.insertion_warnings(&values("","")).is_empty());
}

#[test]
fn history_insert_edit_delete_undo_redo_and_branch(){
 let mut x=sample();let original=x.source.clone();let mut h=History::default();
 let id=record(&mut x,&mut h,values("0004",""),InsertPosition::Start);assert!(x.dirty());
 let action=Action::Cell{row:id,key:"B".into(),before:String::new(),after:"22".into()};action.apply(&mut x,true);let stale=h.push(action);x.forget_inactive(&stale);
 let action=Action::Delete{rows:vec![id]};action.apply(&mut x,true);let stale=h.push(action);x.forget_inactive(&stale);assert!(!x.dirty());assert_eq!(x.render().unwrap(),original);
 h.step(&mut x,false);assert_eq!(x.rows[id].cells["B"].value,"22");assert_eq!(ids(&x)[0],id);
 h.step(&mut x,false);assert_eq!(x.rows[id].cells["B"].value,"");
 h.step(&mut x,false);assert!(!x.dirty());assert_eq!(x.render().unwrap(),original);
 h.step(&mut x,true);assert_eq!(ids(&x)[0],id);h.step(&mut x,true);assert_eq!(x.rows[id].cells["B"].value,"22");h.step(&mut x,true);assert!(!x.dirty());
 for _ in 0..3{h.step(&mut x,false);}let other=record(&mut x,&mut h,values("0005",""),InsertPosition::Start);assert!(other>id);assert!(!h.can_redo());assert!(x.rows[id].cells.is_empty());
 x.discard_changes();h.clear();assert!(!x.dirty());assert_eq!(x.render().unwrap(),original);assert_eq!(ids(&x),vec![0,1,2]);
 let new=record(&mut x,&mut h,values("0006",""),InsertPosition::End);assert!(new>other);
}

#[test]
fn filters_and_duplicates_respect_logical_order_and_ignore_inactive(){
 let mut x=sample();let a=x.insert_row(x.draft(Some(0)),InsertPosition::Start).unwrap();
 let b=x.insert_row(values("001","different"),InsertPosition::End).unwrap();
 let c=Criteria{columns:Some(vec!["A".into()]),visible_only:false};
 let d=duplicates::find(&x,&c,&[]);assert_eq!(d.groups,vec![vec![a,0,b]]);assert_eq!(d.criteria_excess(&[b,0,a]),[0,b].into_iter().collect());assert!(d.safe_excess(&x,&[a,0,b]).is_empty());
 let c=Criteria{columns:None,visible_only:true};let d=duplicates::find(&x,&c,&[0,a]);assert_eq!(d.groups,vec![vec![a,0]]);assert_eq!(d.safe_excess(&x,&[0,a]),[0].into_iter().collect());
 let mut f=Filters::default();f.groups.push(Group{any:false,rules:vec![Rule::new("A".into(),Op::In,"001\n003".into())]});
 assert_eq!(x.active_ids().filter(|&i|f.matches(&x.rows[i])).collect::<Vec<_>>(),vec![a,0,2,b]);
 x.rows[a].removed=true;assert_eq!(x.filtered("A=001"),vec![0,b]);assert_eq!(duplicates::find(&x,&c,&[0,a]).involved(),0);
}
