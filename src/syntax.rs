//! Lexical coloring of the read-only XML preview. Never used to save XML.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind { Tag, Attribute, Value, Comment, Punctuation }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Span { pub start:usize, pub end:usize, pub kind:Kind }
/// Input must use the same paragraph representation as the preview control.
/// Output positions are UTF-16 code units, not UTF-8 bytes.
pub fn spans(s:&str)->Vec<Span>{
    let b=s.as_bytes(); let mut out=Vec::new(); let mut i=0; let mut last=0; let mut units=0;
    let mut emit=|a:usize,z:usize,k:Kind|{if z>a{units+=s[last..a].encode_utf16().count();let end=units+s[a..z].encode_utf16().count();out.push(Span{start:units,end,kind:k});units=end;last=z;}};
    while i<b.len(){
        if b[i]!=b'<' {i+=1;continue;}
        if s[i..].starts_with("<!--") || s[i..].starts_with("<![CDATA[") {
            let (prefix,terminator,kind)=if s[i..].starts_with("<!--"){(4,"-->",Kind::Comment)}else{(9,"]]>",Kind::Value)};
            let end=s[i+prefix..].find(terminator).map(|j|i+prefix+j+terminator.len()).unwrap_or(b.len());emit(i,end,kind);i=end;continue;
        }
        let start=i;i+=1;if i<b.len()&&matches!(b[i],b'/'|b'?'|b'!'){i+=1;}
        while i<b.len()&&!b[i].is_ascii_whitespace()&&!matches!(b[i],b'/'|b'?'|b'>'|b'='|b'\''|b'"'){i+=1;}
        emit(start,i,Kind::Tag);
        while i<b.len(){
            if b[i].is_ascii_whitespace(){i+=1;continue;}
            if b[i]==b'>'{emit(i,i+1,Kind::Tag);i+=1;break;}
            if matches!(b[i],b'/'|b'?')&&b.get(i+1)==Some(&b'>'){emit(i,i+2,Kind::Tag);i+=2;break;}
            if matches!(b[i],b'\''|b'"'){let a=i;let q=b[i];i+=1;while i<b.len()&&b[i]!=q{i+=1;}if i<b.len(){i+=1;}emit(a,i,Kind::Value);continue;}
            if b[i]==b'=' {emit(i,i+1,Kind::Punctuation);i+=1;continue;}
            let a=i;while i<b.len()&&!b[i].is_ascii_whitespace()&&!matches!(b[i],b'/'|b'?'|b'>'|b'='|b'\''|b'"'){i+=1;}
            if i==a{i+=1;emit(a,i,Kind::Punctuation);}else{emit(a,i,Kind::Attribute);}
        }
    }
    out
}
#[cfg(test)] mod tests{use super::*;#[test]fn utf16_and_quotes(){let s="<ROW A=\"ação😀 &amp; >\" B='02'/>\r<!-- ok -->";let u:Vec<u16>=s.encode_utf16().collect();let found:Vec<(String,Kind)>=spans(s).iter().map(|x|(String::from_utf16(&u[x.start..x.end]).unwrap(),x.kind)).collect();assert!(found.contains(&("A".into(),Kind::Attribute)));assert!(found.contains(&("\"ação😀 &amp; >\"".into(),Kind::Value)));assert!(found.contains(&("B".into(),Kind::Attribute)));assert!(found.contains(&("<!-- ok -->".into(),Kind::Comment)));}#[test]fn text_and_cdata(){let s="é😀<x><![CDATA[<a>]]></x>";let v=spans(s);assert_eq!(v[0].start,3);assert_eq!(v[2].kind,Kind::Value);}}

/// ASCII RTF with Unicode escapes, generated in one pass over UTF-16 text.
/// Line endings are normalized for display only; the saved XML is untouched.
pub fn rtf(source:&str)->String {
    use std::fmt::Write;
    let normalized=source.replace("\r\n","\n").replace('\r',"\n");
    let units:Vec<u16>=normalized.encode_utf16().collect();
    let spans=spans(&normalized);
    let mut out=String::with_capacity(normalized.len().saturating_mul(2));
    out.push_str(r"{\rtf1\ansi\ansicpg1252\deff0\uc1{\fonttbl{\f0\fmodern Consolas;}}{\colortbl;\red32\green32\blue32;\red0\green0\blue170;\red175\green35\blue35;\red122\green31\blue161;\red0\green120\blue0;\red90\green90\blue90;}\viewkind4\pard\plain\f0\fs20\cf1 ");
    let mut at=0;let mut current=1;
    for (i,&u) in units.iter().enumerate(){
        while at<spans.len()&&spans[at].end<=i{at+=1;}
        let color=if at<spans.len()&&spans[at].start<=i {match spans[at].kind{Kind::Tag=>2,Kind::Attribute=>3,Kind::Value=>4,Kind::Comment=>5,Kind::Punctuation=>6}}else{1};
        if current!=color{let _=write!(out,"\\cf{} ",color);current=color;}
        match u{10=>out.push_str("\\par\n"),9=>out.push_str("\\tab "),92=>out.push_str("\\\\"),123=>out.push_str("\\{"),125=>out.push_str("\\}"),32..=126=>out.push(char::from_u32(u as u32).unwrap()),_=>{let _=write!(out,"\\u{}?",u as i16);}}
    }
    out.push('}');out
}
#[cfg(test)] mod rtf_tests {use super::*;
    #[test] fn unicode_and_rtf_escaping(){let s=rtf("<x a=\"é😀{\\}\"/>\r\n<!-- ok -->");assert!(s.is_ascii());assert!(s.contains(r"\u233?\u-10179?\u-8704?\{\\\}"));assert!(s.contains(r"\par"));assert!(s.contains(r"\cf5 <!-- ok -->"));}
    #[test] fn colors(){let s=rtf("<ROW A=\"0001\"/>");assert!(s.contains(r"\cf2 <ROW"));assert!(s.contains(r"\cf3 A"));assert!(s.contains(r#"\cf4 "0001""#));}
}
