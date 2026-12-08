//! Stable release discovery: only canonical tags and fixed official download URLs.
pub const REPO: &str = "https://github.com/LucasOliverStacks/editor-xml-aplic";
pub fn stable(s: &str) -> Option<[u64; 3]> {
    let mut parts = s.split('.');
    let mut v = [0; 3];
    for n in &mut v {
        let p = parts.next()?;
        if p.is_empty() || (p.len() > 1 && p.starts_with('0')) || !p.bytes().all(|b| b.is_ascii_digit()) { return None; }
        *n = p.parse().ok()?;
    }
    if parts.next().is_some() { return None; }
    Some(v)
}
pub fn latest_tag(location: &str) -> Option<&str> {
    let tag = location.strip_prefix("https://github.com/LucasOliverStacks/editor-xml-aplic/releases/tag/v")
        .or_else(|| location.strip_prefix("/LucasOliverStacks/editor-xml-aplic/releases/tag/v"))?;
    stable(tag)?;
    Some(tag)
}
pub fn newer(current: &str, latest: &str) -> bool {
    let base = current.split('-').next().unwrap_or(current);
    match (stable(base), stable(latest)) {
        (Some(a), Some(b)) => b > a || (b == a && current.contains('-')),
        _ => false,
    }
}
pub fn download(version: &str, arch: &str) -> Option<String> {
    stable(version)?;
    if !matches!(arch, "x86" | "x64") { return None; }
    Some(format!("{REPO}/releases/download/v{version}/EditorXML-v{version}-{arch}.zip"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn versions() {
        assert!(newer("0.9.9","0.10.0"));
        assert!(newer("0.12.0-dev","0.12.0"));
        assert!(!newer("0.12.0","0.12.0"));
        assert!(!newer("0.12.0","0.11.0"));
        assert!(!newer("0.11.0","0.12.0-rc.1"));
        for s in ["01.2.3","1.2","1.2.3.4","1.2.+3","1.2.3/evil","1.2.3?x","18446744073709551616.0.0"] { assert!(stable(s).is_none()); }
    }
    #[test] fn official_links() {
        assert_eq!(latest_tag(&format!("{REPO}/releases/tag/v0.12.0")),Some("0.12.0"));
        assert!(latest_tag("https://evil.example/releases/tag/v0.12.0").is_none());
        assert!(latest_tag(&format!("{REPO}/releases/tag/v0.12.0?x")).is_none());
        assert_eq!(download("0.12.0","x86").unwrap(),format!("{REPO}/releases/download/v0.12.0/EditorXML-v0.12.0-x86.zip"));
        assert!(download("0.12.0","arm").is_none());
    }
}
