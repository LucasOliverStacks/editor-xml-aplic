//! Text-only list preparation and extraction, independent of Win32.
use std::collections::HashSet;
pub fn parse(raw:&str, comma:bool)->Vec<String>{
 let mut seen=HashSet::new();
 raw.split(|c| c=='\n'||c=='\r'||(comma&&c==','))
 .map(str::trim).filter(|v|!v.is_empty()).filter(|v|seen.insert(*v)).map(str::to_owned).collect()
}
pub fn format(values:&[String],comma:bool)->Option<String>{
 if comma && values.iter().any(|v|v.contains(',')){return None}
 Some(values.join(if comma {", "}else{"\r\n"}))
}
pub fn extract(raw:&str,field:&str)->(Vec<String>,usize){
 let mut seen=HashSet::new();let mut values=Vec::new();let mut count=0;
 if field.is_empty(){return (values,count)}
 for (i,_) in raw.match_indices(field){
  if raw[..i].chars().next_back().is_some_and(|c|c.is_alphanumeric()||matches!(c,'_'|'-'|'.'|':')){continue}
  let tail=raw[i+field.len()..].trim_start_matches([' ','\t']);
  let Some(tail)=tail.strip_prefix(':')else{continue};
  let value=tail.split([';','\r','\n','\t','|']).next().unwrap_or("").trim();
  if value.is_empty(){continue}count+=1;if seen.insert(value){values.push(value.to_owned());}
 }
 (values,count)
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn lists(){assert_eq!(parse(" 001\r\n1\n001\nA,B\n",false),["001","1","A,B"]);assert_eq!(parse("001, 1,001,",true),["001","1"]);assert!(format(&["A,B".into()],true).is_none());assert!(parse(" \n",false).is_empty());}
 #[test]fn extraction(){let (v,n)=extract("XCG:bad; CG_extra:no; CG : 001; E:2\r\n4\tCDP\tCG:001; E:2\n| CG:02 |\nCG:; CG:03","CG");assert_eq!(v,["001","02","03"]);assert_eq!(n,4);assert_eq!(extract("CG: 01","E").1,0);}
}
