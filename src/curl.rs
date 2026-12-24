//! API istemcisinin istek modeli ve cURL komutlarıyla çevirisi.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Request {
    pub method: String,
    pub url: String,
    /// Satır başına "Ad: değer"
    pub headers: String,
    pub body: String,
}

/// "Ad: değer" satırlarını ayırır; bozuk satırları atlar.
pub fn header_lines(text: &str) -> Vec<(String, String)> {
    let mut all = Vec::new();
    for line in text.lines() {
        if let Some((name, value)) = line.split_once(':') {
            let name = name.trim();
            if !name.is_empty() && !name.contains(char::is_whitespace) {
                all.push((name.to_string(), value.trim().to_string()));
            }
        }
    }
    all
}

/// Gövdesi olup türü yazılmamış isteğe tür ekler; gönderilenle kopyalanan cURL aynı olsun.
pub fn with_content_type(mut request: Request) -> Request {
    let named = header_lines(&request.headers).iter().any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
    if !request.body.is_empty() && !named {
        let kind = if pretty_json(&request.body).is_some() { "application/json" } else { "text/plain" };
        request.headers = format!("{}\nContent-Type: {kind}", request.headers.trim_end()).trim_start().to_string();
    }
    request
}

/// Yapıştırılan `curl ...` komutunu isteğe çevirir. cURL değilse `None`.
pub fn parse(text: &str) -> Option<Request> {
    let words = split(text.trim());
    if words.first().map(|w| w.as_str()) != Some("curl") {
        return None;
    }
    let mut request = Request::default();
    let mut headers: Vec<String> = Vec::new();
    let mut body: Vec<String> = Vec::new();
    let mut as_query = false;
    let mut i = 1;
    while i < words.len() {
        let word = words[i].as_str();
        i += 1;
        if !word.starts_with('-') || word == "-" {
            if request.url.is_empty() {
                request.url = word.to_string();
            }
            continue;
        }
        // "--ad=değer" ve "-XPOST" yazımları
        let (name, attached) = if word.starts_with("--") {
            match word.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (word.to_string(), None),
            }
        } else if word.len() > 2 && "XHdubAe".contains(&word[1..2]) {
            (word[..2].to_string(), Some(word[2..].to_string()))
        } else {
            (word.to_string(), None)
        };
        let takes_value = [
            "-X", "--request", "-H", "--header", "-d", "--data", "--data-raw", "--data-binary", "--data-ascii",
            "--data-urlencode", "--json", "-u", "--user", "-b", "--cookie", "-A", "--user-agent", "-e", "--referer",
            "--url", "-o", "--output", "-m", "--max-time", "--connect-timeout", "-x", "--proxy", "-F", "--form",
            "-w", "--write-out", "--cacert", "--cert", "--key", "-c", "--cookie-jar", "--retry", "-T",
        ];
        let value = if !takes_value.contains(&name.as_str()) {
            if name == "-G" || name == "--get" {
                as_query = true;
            } else if name == "-I" || name == "--head" {
                request.method = "HEAD".to_string();
            }
            continue;
        } else if let Some(value) = attached {
            value
        } else if i < words.len() {
            i += 1;
            words[i - 1].clone()
        } else {
            break;
        };
        match name.as_str() {
            "-X" | "--request" => request.method = value.to_ascii_uppercase(),
            "-H" | "--header" => headers.push(value),
            "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-ascii" | "--data-urlencode" => body.push(value),
            "--json" => {
                body.push(value);
                headers.push("Content-Type: application/json".to_string());
                headers.push("Accept: application/json".to_string());
            }
            "-u" | "--user" => {
                headers.push(format!("Authorization: Basic {}", crate::tools::base64(value.as_bytes())))
            }
            "-b" | "--cookie" => headers.push(format!("Cookie: {value}")),
            "-A" | "--user-agent" => headers.push(format!("User-Agent: {value}")),
            "-e" | "--referer" => headers.push(format!("Referer: {value}")),
            "--url" => request.url = value,
            _ => {}
        }
    }
    if request.url.is_empty() {
        return None;
    }
    request.body = body.join("&");
    if as_query && !request.body.is_empty() {
        let mark = if request.url.contains('?') { '&' } else { '?' };
        request.url = format!("{}{mark}{}", request.url, request.body);
        request.body = String::new();
    }
    let has_type = headers.iter().any(|h| h.to_ascii_lowercase().starts_with("content-type:"));
    if !request.body.is_empty() && !has_type {
        headers.push("Content-Type: application/x-www-form-urlencoded".to_string());
    }
    if request.method.is_empty() {
        request.method = if request.body.is_empty() { "GET" } else { "POST" }.to_string();
    }
    request.headers = headers.join("\n");
    Some(request)
}

pub fn format(request: &Request) -> String {
    let mut out = String::from("curl");
    if request.method != "GET" {
        out.push_str(&format!(" -X {}", request.method));
    }
    out.push_str(&format!(" {}", quote(&request.url)));
    for (name, value) in header_lines(&request.headers) {
        out.push_str(&format!(" \\\n  -H {}", quote(&format!("{name}: {value}"))));
    }
    if !request.body.is_empty() {
        out.push_str(&format!(" \\\n  --data-raw {}", quote(&request.body)));
    }
    out
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Kabuk gibi sözcüklere ayırır: tek/çift tırnak, $'..' ve ters bölü.
fn split(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        i += 1;
        if ch.is_whitespace() {
            if started {
                words.push(std::mem::take(&mut word));
                started = false;
            }
            continue;
        }
        if ch == '\\' && i < chars.len() {
            i += 1;
            // Satır sonundaki ters bölü komutu alt satırda sürdürür
            if chars[i - 1] != '\n' && chars[i - 1] != '\r' {
                word.push(chars[i - 1]);
                started = true;
            }
            continue;
        }
        started = true;
        let ansi = ch == '$' && i < chars.len() && chars[i] == '\'';
        if ansi {
            i += 1;
        }
        if ch != '\'' && ch != '"' && !ansi {
            word.push(ch);
            continue;
        }
        let end = if ansi { '\'' } else { ch };
        while i < chars.len() && chars[i] != end {
            if chars[i] == '\\' && end != '\'' && i + 1 < chars.len() {
                i += 1;
                if !['"', '\\', '$', '`'].contains(&chars[i]) {
                    word.push('\\');
                }
                word.push(chars[i]);
            } else if chars[i] == '\\' && ansi && i + 1 < chars.len() {
                i += 1;
                word.push(match chars[i] {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    other => other,
                });
            } else {
                word.push(chars[i]);
            }
            i += 1;
        }
        i += 1; // kapanış tırnağı
    }
    if started {
        words.push(word);
    }
    words
}

/// Geçerli görünen JSON'u girintiler. Sayıları ve metinleri olduğu gibi korur.
pub fn pretty_json(text: &str) -> Option<String> {
    let text = text.trim();
    if !(text.starts_with('{') || text.starts_with('[')) {
        return None;
    }
    let mut out = String::new();
    let mut open: Vec<char> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                out.push(ch);
            }
            '{' | '[' => {
                out.push(ch);
                while chars.peek().is_some_and(|c| c.is_whitespace()) {
                    chars.next();
                }
                let end = if ch == '{' { '}' } else { ']' };
                if chars.peek() == Some(&end) {
                    chars.next();
                    out.push(end);
                } else {
                    open.push(end);
                    new_line(&mut out, open.len());
                }
            }
            '}' | ']' => {
                if open.pop() != Some(ch) {
                    return None;
                }
                new_line(&mut out, open.len());
                out.push(ch);
            }
            ',' => {
                out.push(ch);
                new_line(&mut out, open.len());
            }
            ':' => out.push_str(": "),
            _ if ch.is_whitespace() => {}
            _ => out.push(ch),
        }
    }
    if in_string || !open.is_empty() { None } else { Some(out) }
}

fn new_line(out: &mut String, depth: usize) {
    out.push('\n');
    for _ in 0..depth {
        out.push_str("  ");
    }
}

/// Bundan uzun yanıtın yalnızca başı gösterilir
const SHOWN_BYTES: usize = 1_000_000;

/// Okunur boyut: 1536 -> "1.5 KB"
pub fn size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

/// Yanıt gövdesini gösterilecek metne çevirir: JSON girintilenir, ikili veri özetlenir.
pub fn readable(bytes: &[u8]) -> String {
    if bytes.iter().take(4096).any(|b| *b == 0) {
        return format!("(ikili veri, {})", size(bytes.len()));
    }
    if bytes.len() > SHOWN_BYTES {
        let start = String::from_utf8_lossy(&bytes[..SHOWN_BYTES]).to_string();
        return format!("{start}\n\n… yanıtın yalnızca başı gösteriliyor ({})", size(bytes.len()));
    }
    let text = String::from_utf8_lossy(bytes).to_string();
    pretty_json(&text).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_devtools_curl() {
        let request = parse(
            "curl 'https://a.b/x?y=1' \\\n  -X 'POST' \\\n  -H 'Content-Type: application/json' -H \"X-A: b \\\"c\\\"\" \\\n  --data-raw $'{\"a\":\"it\\'s\"}' --compressed",
        )
        .unwrap();
        assert_eq!(request.method, "POST");
        assert_eq!(request.url, "https://a.b/x?y=1");
        assert_eq!(request.headers, "Content-Type: application/json\nX-A: b \"c\"");
        assert_eq!(request.body, "{\"a\":\"it's\"}");
    }

    #[test]
    fn infers_method_and_type() {
        let post = parse("curl -d a=1 -d b=2 localhost:3000 -s").unwrap();
        assert_eq!((post.method.as_str(), post.body.as_str()), ("POST", "a=1&b=2"));
        assert_eq!(post.headers, "Content-Type: application/x-www-form-urlencoded");
        let get = parse("curl -G -d q=1 https://a.b/").unwrap();
        assert_eq!((get.method.as_str(), get.url.as_str()), ("GET", "https://a.b/?q=1"));
        assert_eq!(parse("curl -XDELETE -uada:gizli http://x/").unwrap().headers, "Authorization: Basic YWRhOmdpemxp");
        assert_eq!(parse("curl -I http://x/").unwrap().method, "HEAD");
        assert!(parse("https://a.b").is_none());
        assert!(parse("curl -H").is_none());
    }

    #[test]
    fn content_type_is_guessed_once() {
        let request = |headers: &str, body: &str| Request {
            headers: headers.to_string(),
            body: body.to_string(),
            ..Request::default()
        };
        assert_eq!(with_content_type(request("", "[1]")).headers, "Content-Type: application/json");
        assert_eq!(with_content_type(request("A: 1\n", "x")).headers, "A: 1\nContent-Type: text/plain");
        assert_eq!(with_content_type(request("content-type: a/b", "x")).headers, "content-type: a/b");
        assert_eq!(with_content_type(request("", "")).headers, "");
    }

    #[test]
    fn round_trip() {
        let request = Request {
            method: "PUT".to_string(),
            url: "http://localhost:3000/a?b='c'".to_string(),
            headers: "Content-Type: text/plain\nB: iki üç".to_string(),
            body: "satır 1\n'satır' \\ 2".to_string(),
        };
        assert_eq!(parse(&format(&request)).unwrap(), request);
    }

    #[test]
    fn json_is_indented_without_changing_values() {
        assert_eq!(
            pretty_json("{\"a\":1.50,\"b\":[],\"c\":[true,{\"d\":\"x{,:}\\\"\"}]}").unwrap(),
            "{\n  \"a\": 1.50,\n  \"b\": [],\n  \"c\": [\n    true,\n    {\n      \"d\": \"x{,:}\\\"\"\n    }\n  ]\n}"
        );
        assert_eq!(pretty_json("{ }").unwrap(), "{}");
        for broken in ["merhaba", "{\"a\":1", "[1}", "[\"a]"] {
            assert!(pretty_json(broken).is_none(), "{broken}");
        }
    }

    #[test]
    fn bodies_are_readable() {
        assert_eq!(readable(b"[1]"), "[\n  1\n]");
        assert_eq!(readable("düz".as_bytes()), "düz");
        assert_eq!(readable(b"\x89PNG\0\0"), "(ikili veri, 6 B)");
        assert!(readable(&vec![b'a'; SHOWN_BYTES + 5]).contains("yalnızca başı"));
        assert_eq!(size(1536), "1.5 KB");
    }
}
