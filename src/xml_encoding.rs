//! XML disk encodings. Internal XML and patch offsets always use UTF-8.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Encoding {
    #[default]
    Utf8,
    Latin1,
}
impl Encoding {
    pub fn name(self) -> &'static str {
        match self { Self::Utf8 => "UTF-8", Self::Latin1 => "ISO-8859-1" }
    }
    pub fn encode(self, text: &str) -> Result<Vec<u8>, String> {
        match self {
            Self::Utf8 => Ok(text.as_bytes().to_vec()),
            Self::Latin1 => text.chars().map(|c| {
                u8::try_from(c as u32).map_err(|_| format!(
                    "O arquivo utiliza ISO-8859-1. O caractere U+{:04X} ({c}) não pode ser gravado nessa codificação. Corrija o valor antes de salvar.", c as u32))
            }).collect(),
        }
    }
}

/// Read only the declaration, not comments, attributes or document content.
/// XML syntax is validated separately by the XML parser.
pub fn declared(bytes: &[u8]) -> Result<Option<Encoding>, String> {
    if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) || bytes.contains(&0) {
        return Err("UTF-16 ou formato binário não suportado".into());
    }
    let bom = bytes.starts_with(&[0xef, 0xbb, 0xbf]);
    let bytes = if bom { &bytes[3..] } else { bytes };
    if !bytes.starts_with(b"<?xml") || !bytes.get(5).is_some_and(|b| b.is_ascii_whitespace()) {
        return Ok(None);
    }
    let end = bytes.windows(2).position(|w| w == b"?>").ok_or("Declaração XML inválida")?;
    let mut rest = std::str::from_utf8(&bytes[5..end]).map_err(|_| "Declaração XML inválida")?;
    while !rest.trim_start().is_empty() {
        rest = rest.trim_start();
        let end = rest.find(|c: char| c.is_ascii_whitespace() || c == '=').ok_or("Declaração XML inválida")?;
        let name = &rest[..end];
        rest = rest[end..].trim_start().strip_prefix('=').ok_or("Declaração XML inválida")?.trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"')).ok_or("Declaração XML inválida")?;
        rest = &rest[1..];
        let end = rest.find(quote).ok_or("Declaração XML inválida")?;
        let value = &rest[..end];
        rest = &rest[end+1..];
        if name == "encoding" {
            if value.eq_ignore_ascii_case("UTF-8") { return Ok(Some(Encoding::Utf8)); }
            if value.eq_ignore_ascii_case("ISO-8859-1") {
                if bom { return Err("BOM UTF-8 incompatível com declaração ISO-8859-1".into()); }
                return Ok(Some(Encoding::Latin1));
            }
            return Err("Somente declarações UTF-8 e ISO-8859-1 são suportadas nesta versão".into());
        }
    }
    Ok(None)
}

pub fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Xml;
    const ISO: &str = "<?xml version='1.0' encoding='ISO-8859-1'?>\r\n<DATAPACKET><ROWDATA><ROW A='João &amp; café' B='001'/></ROWDATA></DATAPACKET>";
    #[test]
    fn latin1_roundtrip_and_patch() {
        let bytes = Encoding::Latin1.encode(ISO).unwrap();
        assert!(bytes.contains(&0xe3));
        assert_eq!(declared(&bytes).unwrap(), Some(Encoding::Latin1));
        let mut xml = Xml::parse(decode_latin1(&bytes)).unwrap();
        assert_eq!(xml.rows[0].cells["A"].value, "João & café");
        assert_eq!(Encoding::Latin1.encode(&xml.render().unwrap()).unwrap(), bytes);
        xml.rows[0].cells.get_mut("B").unwrap().value = "ação".into();
        let saved = Encoding::Latin1.encode(&xml.render().unwrap()).unwrap();
        assert_eq!(saved, Encoding::Latin1.encode(&ISO.replace("001", "ação")).unwrap());
        assert_eq!(Xml::parse(decode_latin1(&saved)).unwrap().rows[0].cells["B"].value, "ação");
    }
    #[test]
    fn rejects_unrepresentable_without_substitution() {
        for value in ["€", "😀", "漢"] {
            let mut xml = Xml::parse(ISO.into()).unwrap();
            xml.rows[0].cells.get_mut("A").unwrap().value = value.into();
            assert!(Encoding::Latin1.encode(&xml.render().unwrap()).is_err());
            assert!(Encoding::Utf8.encode(value).is_ok());
        }
    }
    #[test]
    fn declaration_and_true_latin1() {
        assert_eq!(declared(b"<?xml version=\"1.0\" encoding = \"iso-8859-1\"?>").unwrap(), Some(Encoding::Latin1));
        assert_eq!(declared(b"<?xml version='1.0' encoding='UTF-8'?>").unwrap(), Some(Encoding::Utf8));
        assert_eq!(declared(b"<?xml version='1.0'?>").unwrap(), None);
        assert_eq!(declared(b"<?xml-stylesheet encoding='ISO-8859-1'?>").unwrap(), None);
        assert!(declared(b"<?xml version='1.0' encoding='Windows-1252'?>").is_err());
        assert!(declared(b"\xef\xbb\xbf<?xml version='1.0' encoding='ISO-8859-1'?>").is_err());
        assert_eq!(decode_latin1(&[0x80,0xe9]), "\u{80}é");
        assert_eq!(Encoding::Latin1.encode(&decode_latin1(&[0x80,0xe9])).unwrap(), [0x80,0xe9]);
    }
}
