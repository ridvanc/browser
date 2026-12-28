//! Adres çubuğuna yazılanı yorumlar. GTK bilmez, saf metin işler.

use crate::curl;

#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Empty,
    Url(String),
    /// `>` ile başlayan komut (`>` hariç)
    Command(String),
}

/// API istemcisi. Web sayfası değil, yerel ekrandır.
pub const API_PAGE: &str = "tuy:api";

/// Tüy'ün kendi sayfaları; Linux arayüzünde (GTK) yoktur.
pub const OWN_PAGES: &[&str] = &["tuy:gecmis", "tuy:yer-imleri", "tuy:indirilenler", "tuy:ayarlar"];

/// Süreç açmadan, yerel arayüzle gösterilen sekmeler (boş sekme ve API istemcisi).
pub fn is_native(url: &str) -> bool {
    url.is_empty() || url == API_PAGE
}

/// Tek başına yazıldığında site değil dosya adı sayılacak uzantılar ("index.js" -> ara).
const FILE_EXTENSIONS: &[&str] = &[
    "js", "ts", "jsx", "tsx", "json", "css", "scss", "html", "htm", "xml", "yml", "yaml", "toml",
    "txt", "md", "java", "kt", "go", "cpp", "hpp", "exe", "dll", "lock", "php", "vue", "sql", "log",
    "swift", "ini", "cfg", "conf", "env", "png", "jpg", "svg", "pdf", "rt", "rb", "py", "sh", "rs",
];

/// `searches`: (kısaltma, `%s` içeren adres). Boş kısaltma varsayılan arama motorudur.
pub fn interpret(text: &str, searches: &[(String, String)]) -> Input {
    let text = text.trim();
    if text.is_empty() {
        return Input::Empty;
    }
    if let Some(command) = text.strip_prefix('>') {
        return Input::Command(command.trim().to_string());
    }
    // cURL komutu belirteç taşıyabilir: arama motoruna değil API istemcisine gider
    if let Some(request) = curl::parse(text) {
        if as_url(&request.url).is_some() || text.contains(" -") {
            return Input::Command(format!("api {text}"));
        }
    }
    if let Some(url) = as_url(text) {
        return Input::Url(url);
    }
    if let Some((key, query)) = text.split_once(' ') {
        for (name, template) in searches {
            if !name.is_empty() && name == key {
                return Input::Url(fill(template, query.trim()));
            }
        }
    }
    for (name, template) in searches {
        if name.is_empty() {
            return Input::Url(fill(template, text));
        }
    }
    Input::Url(fill("https://duckduckgo.com/?q=%s", text))
}

/// Komut satırı değeri. Var olan dosya, aynı adlı siteden önce gelir.
pub fn target(argument: &str, directory: &str, searches: &[(String, String)]) -> Option<String> {
    let path = std::path::Path::new(directory).join(argument);
    if path.exists() {
        if let Input::Url(url) = interpret(&path.to_string_lossy(), &[]) {
            return Some(url);
        }
    }
    match interpret(argument, searches) {
        Input::Url(url) => Some(url),
        _ => None,
    }
}

/// `file://` adresinin diskteki yolu; başka adreslerde `None`.
pub fn file_path(url: &str) -> Option<String> {
    let path = decode(url.strip_prefix("file://")?.split(['?', '#']).next()?);
    // "/C:/x" -> "C:/x"
    match path.as_bytes() {
        [b'/', drive, b':', ..] if drive.is_ascii_alphabetic() => Some(path[1..].to_string()),
        _ => Some(path),
    }
}

pub fn fill(template: &str, query: &str) -> String {
    template.replace("%s", &encode(query))
}

/// Metin bir adresse tam URL'yi verir, aramaysa `None`.
fn as_url(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for scheme in ["http://", "https://", "file://", "about:", "data:", "blob:"] {
        if lower.starts_with(scheme) {
            return Some(text.to_string());
        }
    }
    if lower == API_PAGE || (cfg!(not(gtk)) && OWN_PAGES.contains(&lower.as_str())) {
        return Some(lower);
    }
    if text.starts_with('/') {
        return Some(format!("file://{}", encode_path(text)));
    }
    // "C:\\site\\a.html" -> file:///C:/site/a.html
    if let [drive, b':', b'\\' | b'/', ..] = text.as_bytes() {
        if drive.is_ascii_alphabetic() {
            let rest = text[2..].replace('\\', "/");
            return Some(format!("file:///{}:{}", &text[..1], encode_path(&rest)));
        }
    }
    if text.contains(char::is_whitespace) {
        return None;
    }
    // ":3000/api" -> http://localhost:3000/api
    if let Some(rest) = text.strip_prefix(':') {
        let port = rest.split(['/', '?', '#']).next().unwrap_or("");
        return if is_port(port) { Some(format!("http://localhost:{rest}")) } else { None };
    }
    let authority = text.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return None; // e-posta
    }
    let has_path = authority.len() < text.len();
    let (host, port) = split_port(authority)?;
    if host.starts_with('[') {
        return Some(format!("http://{text}"));
    }
    if is_local_host(host) {
        return Some(format!("http://{text}"));
    }
    let last = host.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let valid = host.contains('.')
        && host.split('.').all(|label| !label.is_empty())
        && host.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '.');
    if !valid || last.chars().count() < 2 || last.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    if !has_path && port.is_empty() && FILE_EXTENSIONS.contains(&last.as_str()) {
        return None;
    }
    Some(format!("https://{text}"))
}

/// "host:80" -> ("host", "80"). Bozuk porta `None`.
fn split_port(authority: &str) -> Option<(&str, &str)> {
    if authority.starts_with('[') {
        let end = authority.find(']')?;
        let port = &authority[end + 1..];
        if port.is_empty() {
            return Some((authority, ""));
        }
        let port = port.strip_prefix(':')?;
        return if is_port(port) { Some((&authority[..end + 1], port)) } else { None };
    }
    match authority.split_once(':') {
        None => Some((authority, "")),
        Some((host, port)) if is_port(port) && !host.is_empty() => Some((host, port)),
        Some(_) => None,
    }
}

fn is_port(text: &str) -> bool {
    match text.parse::<u32>() {
        Ok(port) => port > 0 && port < 65536 && text.bytes().all(|b| b.is_ascii_digit()),
        Err(_) => false,
    }
}

/// Geliştirme makinesine ait adlar: http ile açılır, kendinden imzalı sertifikası kabul edilir.
pub fn is_local_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == "localhost" || host.ends_with(".localhost") || host == "[::1]" || is_ipv4(&host)
}

/// Yalnızca bu makinenin kendisi. Sertifika istisnası bundan genişletilmemeli.
pub fn is_loopback(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == "localhost"
        || host.ends_with(".localhost")
        || host == "[::1]"
        || host == "::1"
        || (is_ipv4(&host) && host.starts_with("127."))
}

fn is_ipv4(host: &str) -> bool {
    host.split('.').count() == 4
        && host.split('.').all(|part| {
            part.len() <= 3
                && part.bytes().all(|b| b.is_ascii_digit())
                && part.parse::<u32>().is_ok_and(|n| n < 256)
        })
}

/// URL'nin ana makine adı (portsuz).
pub fn host_of(url: &str) -> &str {
    let Some((_, rest)) = url.split_once("://") else { return "" };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or("");
    match split_port(authority) {
        Some((host, _)) => host,
        None => authority,
    }
}

/// Bu alan adına ait çerez `host` sitesine gönderilir mi? Baştaki nokta "alt alanlar da" demektir.
#[cfg_attr(gtk, allow(dead_code))]
pub fn cookie_applies(host: &str, domain: &str) -> bool {
    let clean = |s: &str| s.trim_matches(['[', ']']).to_ascii_lowercase();
    let (host, exact) = (clean(host), !domain.starts_with('.'));
    let domain = clean(domain.trim_start_matches('.'));
    !domain.is_empty() && (host == domain || (!exact && host.strip_suffix(&domain).is_some_and(|rest| rest.ends_with('.'))))
}

/// Listelerde görünen kısa ad: "github.com", "localhost:3000"
#[cfg_attr(gtk, allow(dead_code))]
pub fn site_name(url: &str) -> String {
    let host = host_of(url);
    let host = host.strip_prefix("www.").unwrap_or(host);
    match port_of(url) {
        _ if host.is_empty() => url.split(['/', '?']).next().unwrap_or("").to_string(),
        Some(port) if port != 80 && port != 443 => format!("{host}:{port}"),
        _ => host.to_string(),
    }
}

/// URL'nin portu; yazılmamışsa şemanınki.
pub fn port_of(url: &str) -> Option<u16> {
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let (_, port) = split_port(authority.rsplit('@').next().unwrap_or(""))?;
    match (port, scheme) {
        ("", "http") => Some(80),
        ("", "https") => Some(443),
        _ => port.parse::<u16>().ok(),
    }
}

/// Sorgu parametresi için yüzde kodlaması.
pub fn encode(text: &str) -> String {
    encode_except(text, b"-_.~")
}

fn encode_path(text: &str) -> String {
    encode_except(text, b"-_.~/")
}

fn encode_except(text: &str, keep: &[u8]) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || keep.contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Yüzde kodlamasını çözer; bozuk dizileri olduğu gibi bırakır.
pub fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(high * 16 + low);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(text: &str) -> String {
        let searches = vec![
            (String::new(), "https://ara.test/?q=%s".to_string()),
            ("gh".to_string(), "https://github.com/search?q=%s".to_string()),
        ];
        match interpret(text, &searches) {
            Input::Url(url) => url,
            Input::Command(command) => format!("komut:{command}"),
            Input::Empty => "bos".to_string(),
        }
    }

    #[test]
    fn sites_have_short_names() {
        assert_eq!(site_name("https://www.github.com/pulls"), "github.com");
        assert_eq!(site_name("http://localhost:3000/a?b"), "localhost:3000");
        assert_eq!(site_name("https://a.com:443/"), "a.com");
        assert_eq!(site_name("file:///tmp/a.html"), "file:");
    }

    #[test]
    fn cookies_match_their_site() {
        assert!(cookie_applies("a.com", "a.com") && cookie_applies("a.com", ".a.com"));
        assert!(cookie_applies("www.A.com", ".a.com") && cookie_applies("127.0.0.1", "127.0.0.1") && cookie_applies("[::1]", "::1"));
        assert!(!cookie_applies("www.a.com", "a.com") && !cookie_applies("a.com", "www.a.com"));
        assert!(!cookie_applies("ba.com", ".a.com") && !cookie_applies("a.com", "") && !cookie_applies("a.com", "."));
    }

    #[test]
    fn curl_never_reaches_the_search_engine() {
        let command = "curl https://api.test/x -H 'Authorization: Bearer gizli'";
        assert_eq!(go(command), format!("komut:api {command}"));
        assert_eq!(go("curl :3000/x"), "komut:api curl :3000/x");
        assert!(go("curl nedir").starts_with("https://ara.test/"));
    }

    #[test]
    fn file_paths() {
        assert_eq!(go("/a b/x.html"), "file:///a%20b/x.html");
        assert_eq!(go(r"C:\site\a b.html"), "file:///C:/site/a%20b.html");
        assert_eq!(file_path("file:///C:/site/a%20b.html?x").unwrap(), "C:/site/a b.html");
        assert_eq!(file_path("file:///home/x/i.html").unwrap(), "/home/x/i.html");
        assert!(file_path("https://a.test/").is_none());
    }

    #[test]
    fn local_addresses() {
        assert_eq!(go(":3000"), "http://localhost:3000");
        assert_eq!(go(":8080/api?x=1"), "http://localhost:8080/api?x=1");
        assert_eq!(go("localhost:5173/a"), "http://localhost:5173/a");
        assert_eq!(go("127.0.0.1:80"), "http://127.0.0.1:80");
        assert_eq!(go("[::1]:3000/x"), "http://[::1]:3000/x");
        assert_eq!(go("app.localhost"), "http://app.localhost");
        assert_eq!(go(":99999"), "https://ara.test/?q=%3A99999");
        assert_eq!(go(":wq"), "https://ara.test/?q=%3Awq");
    }

    #[test]
    fn sites_and_searches() {
        assert_eq!(go("github.com"), "https://github.com");
        assert_eq!(go(" doc.rust-lang.org/std "), "https://doc.rust-lang.org/std");
        assert_eq!(go("https://a.b/c d"), "https://a.b/c d");
        assert_eq!(go("türkçe.com"), "https://türkçe.com");
        assert_eq!(go("rust vec nedir"), "https://ara.test/?q=rust%20vec%20nedir");
        assert_eq!(go("ş"), "https://ara.test/?q=%C5%9F");
        assert_eq!(go("gh webkit gtk"), "https://github.com/search?q=webkit%20gtk");
        assert_eq!(go("gh"), "https://ara.test/?q=gh");
        assert_eq!(go("std::vec"), "https://ara.test/?q=std%3A%3Avec");
        assert_eq!(go("a@b.com"), "https://ara.test/?q=a%40b.com");
        assert_eq!(go("3.14"), "https://ara.test/?q=3.14");
        assert_eq!(go("javascript:alert(1)"), "https://ara.test/?q=javascript%3Aalert%281%29");
    }

    #[test]
    fn file_names_are_searched() {
        assert_eq!(go("index.js"), "https://ara.test/?q=index.js");
        assert_eq!(go("main.rs"), "https://ara.test/?q=main.rs");
        assert_eq!(go("main.rs/x"), "https://main.rs/x");
        assert_eq!(go("/tmp/a b.html"), "file:///tmp/a%20b.html");
    }

    #[test]
    fn commands_and_empty() {
        assert_eq!(go("  "), "bos");
        assert_eq!(go("> ram "), "komut:ram");
    }

    #[test]
    fn hosts() {
        assert_eq!(host_of("https://user:pw@example.com:8443/x"), "example.com");
        assert_eq!(host_of("http://[::1]:3000/"), "[::1]");
        assert_eq!(host_of("about:blank"), "");
        assert_eq!(port_of("http://[::1]:3000/x"), Some(3000));
        assert_eq!(port_of("https://a.b/"), Some(443));
        assert_eq!(port_of("about:blank"), None);
        assert!(is_loopback(host_of("https://localhost:8443/")));
        assert!(is_loopback("127.1.2.3"));
        // Sertifika istisnası dışarı sızmamalı
        assert!(!is_loopback(host_of("https://localhost@evil.com/")));
        assert!(!is_loopback("127.evil.com"));
        assert!(!is_loopback("notlocalhost"));
        assert!(!is_loopback("192.168.1.1"));
    }

    #[test]
    fn percent_round_trip() {
        assert_eq!(decode(&encode("ğ %&=/")), "ğ %&=/");
        assert_eq!(decode("100%"), "100%");
        assert_eq!(decode("%zz%4"), "%zz%4");
        assert_eq!(decode("a%41"), "aA");
    }
}
