//! Alan adı listesini WebKit'in içerik engelleme kurallarına çevirir.
//! Kurallar WebKit içinde derlenir; her istek için bize sorulmaz, ek RAM harcanmaz.

pub const BUILT_IN: &str = include_str!("../assets/engelle.txt");

pub fn domains(texts: &[&str]) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for text in texts {
        for line in text.lines() {
            let domain = line.split('#').next().unwrap_or("").trim().to_ascii_lowercase();
            // Kural metnine yalnızca gerçek alan adı karakterleri girebilir
            let valid = domain.contains('.')
                && domain.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.');
            if valid {
                all.push(domain);
            }
        }
    }
    all.sort();
    all.dedup();
    all
}

#[cfg_attr(not(any(gtk, target_os = "macos")), allow(dead_code))]
pub fn rules(domains: &[String]) -> String {
    let mut out = String::from("[");
    for (i, domain) in domains.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"trigger\":{\"url-filter\":\"^[a-z]+://([^/]+\\\\.)?");
        out.push_str(&domain.replace('.', "\\\\."));
        out.push_str("[:/]\",\"load-type\":[\"third-party\"]},\"action\":{\"type\":\"block\"}}");
    }
    out.push(']');
    out
}

/// Alan adı ya da üst alan adlarından biri listede mi? `domains` sıralı olmalıdır (bkz. `domains`).
#[cfg(any(windows, test))]
pub fn blocks(domains: &[String], host: &str) -> bool {
    let mut rest = host;
    loop {
        if domains.binary_search_by(|d| d.as_str().cmp(rest)).is_ok() {
            return true;
        }
        match rest.split_once('.') {
            Some((_, parent)) => rest = parent,
            None => return false,
        }
    }
}

#[cfg_attr(not(any(gtk, target_os = "macos")), allow(dead_code))]
/// Liste değişince değişen ad: derlenmiş kurallar ancak o zaman yeniden derlenir.
pub fn identifier(rules: &str) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325u64; // FNV-1a
    for byte in rules.bytes() {
        hash = (hash ^ byte as u64).wrapping_mul(0x100_0000_01b3);
    }
    format!("tuy-{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_escapes() {
        let list = domains(&["# x\nB.com\na.com # not\n", "a.com\nbozuk\n\"},{.com\n"]);
        assert_eq!(list, vec!["a.com", "b.com"]);
        assert_eq!(
            rules(&list[..1]),
            r#"[{"trigger":{"url-filter":"^[a-z]+://([^/]+\\.)?a\\.com[:/]","load-type":["third-party"]},"action":{"type":"block"}}]"#
        );
        assert_eq!(rules(&[]), "[]");
    }

    #[test]
    fn subdomains_are_blocked() {
        let list = domains(&["b.com\na.test\n"]);
        assert!(blocks(&list, "b.com"));
        assert!(blocks(&list, "x.y.b.com"));
        assert!(!blocks(&list, "ab.com"));
        assert!(!blocks(&list, "com"));
    }

    #[test]
    fn identifier_follows_content() {
        assert_eq!(identifier("a"), identifier("a"));
        assert_ne!(identifier("a"), identifier("b"));
        assert!(domains(&[BUILT_IN]).len() > 80);
    }
}
