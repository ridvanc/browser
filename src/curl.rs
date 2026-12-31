//! API istemcisinin istek modeli ve cURL komutlarıyla çevirisi.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Request {
    pub method: String,
    pub url: String,
    /// Satır başına "Ad: değer"
    pub headers: String,
    pub body: String,
}

/// Çerezler oturum anahtarıdır: son istek dosyasına yazılmadan önce çıkarılır.
pub fn without_cookies(headers: &str) -> String {
    headers.lines().filter(|line| !line.trim_start().to_ascii_lowercase().starts_with("cookie:")).collect::<Vec<_>>().join("\n")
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
    let kind = header_lines(&request.headers).into_iter().find(|(name, _)| name.eq_ignore_ascii_case("content-type")).map(|(_, value)| value);
    if request.body.is_empty() {
        return request;
    }
    match kind {
        // Metin kutusu satır sonunu tek karaktere indirir, bu biçim iki karakter ister
        Some(kind) if kind.to_ascii_lowercase().starts_with("multipart/") => {
            request.body = request.body.trim_end().replace("\r\n", "\n").replace('\n', "\r\n") + "\r\n";
        }
        Some(_) => {}
        None => {
            let kind = if pretty_json(&request.body).is_some() { "application/json" } else { "text/plain" };
            request.headers = format!("{}\nContent-Type: {kind}", request.headers.trim_end()).trim_start().to_string();
        }
    }
    request
}

/// Değer bekleyen kısa seçenekler: "-sXPOST" içinde X'ten sonrası değerdir
const SHORT_WITH_VALUE: &str = "AbcCdDeEFhHKmoPQrtTuUwxXyYz";

/// Değer bekleyen uzun seçeneklerden sık geçenler. Listede olmayanın değeri adres sanılmasın diye bkz. `pick_url`.
const LONG_WITH_VALUE: &[&str] = &[
    "--request", "--header", "--data", "--data-raw", "--data-binary", "--data-ascii", "--data-urlencode", "--json", "--form",
    "--form-string", "--user", "--oauth2-bearer", "--cookie", "--user-agent", "--referer", "--url", "--output", "--output-dir",
    "--max-time", "--connect-timeout", "--max-redirs", "--max-filesize", "--retry", "--retry-delay", "--retry-max-time", "--limit-rate",
    "--range", "--proxy", "--preproxy", "--proxy-user", "--noproxy", "--resolve", "--connect-to", "--doh-url", "--dns-servers",
    "--interface", "--unix-socket", "--write-out", "--dump-header", "--cookie-jar", "--config", "--upload-file", "--cacert", "--capath",
    "--cert", "--cert-type", "--key", "--key-type", "--pass", "--ciphers", "--tls-max", "--aws-sigv4", "--trace", "--trace-ascii", "--stderr",
];

/// Yapıştırılan `curl ...` komutunu isteğe çevirir. cURL değilse `None`.
pub fn parse(text: &str) -> Option<Request> {
    let text = text.trim();
    let text = text.strip_prefix("$ ").unwrap_or(text).trim_start();
    let rest = text.strip_prefix("curl.exe").or_else(|| text.strip_prefix("curl"))?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let mut words = if is_cmd(rest) { split_cmd(rest) } else { split(rest) }.into_iter();
    let mut request = Request::default();
    let mut headers: Vec<String> = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut plain: Vec<String> = Vec::new();
    let (mut as_query, mut head, mut json) = (false, false, false);
    'words: while let Some(word) = words.next() {
        if matches!(word.as_str(), "|" | "||" | "&&" | ";" | ">" | ">>" | "2>" | "--next") {
            break;
        }
        // (ad, bitişik değer): "--ad=değer", "-XPOST", "-sXPOST"
        let mut options: Vec<(String, Option<String>)> = Vec::new();
        if word.starts_with("--") {
            options.push(match word.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (word, None),
            });
        } else if let Some(letters) = word.strip_prefix('-') {
            let mut left = letters.chars();
            while let Some(letter) = left.next() {
                let value = left.as_str();
                let takes = SHORT_WITH_VALUE.contains(letter);
                options.push((format!("-{letter}"), (takes && !value.is_empty()).then(|| value.to_string())));
                if takes {
                    break;
                }
            }
        } else {
            plain.push(word);
        }
        for (name, attached) in options {
            let takes = if name.starts_with("--") { LONG_WITH_VALUE.contains(&name.as_str()) } else { SHORT_WITH_VALUE.contains(&name[1..]) };
            if !takes {
                as_query |= name == "-G" || name == "--get";
                head |= name == "-I" || name == "--head";
                continue;
            }
            let Some(value) = attached.or_else(|| words.next()) else { break 'words };
            let mut add = |part: &str| {
                if !request.body.is_empty() && !json {
                    request.body.push('&');
                }
                request.body.push_str(part);
            };
            match name.as_str() {
                "-X" | "--request" => request.method = value.to_ascii_uppercase(),
                "-H" | "--header" => headers.push(value),
                "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-ascii" => add(&value),
                "--data-urlencode" => add(&encoded(&value)),
                "--json" => {
                    // Parçaları curl de araya bir şey koymadan birleştirir
                    json = true;
                    request.body.push_str(&value);
                }
                "-F" | "--form" | "--form-string" => fields.push(value),
                "-u" | "--user" => {
                    let pair = if value.contains(':') { value } else { value + ":" };
                    headers.push(format!("Authorization: Basic {}", crate::tools::base64(pair.as_bytes())))
                }
                "--oauth2-bearer" => headers.push(format!("Authorization: Bearer {value}")),
                // "=" yoksa çerezlerin okunacağı dosyadır
                "-b" | "--cookie" if value.contains('=') => headers.push(format!("Cookie: {value}")),
                "-A" | "--user-agent" => headers.push(format!("User-Agent: {value}")),
                "-e" | "--referer" => headers.push(format!("Referer: {value}")),
                "--url" => request.url = value,
                _ => {}
            }
        }
    }
    if request.url.is_empty() {
        request.url = pick_url(plain);
    }
    if request.url.is_empty() && headers.is_empty() && request.body.is_empty() {
        return None;
    }
    let mut kind = "application/x-www-form-urlencoded".to_string();
    if json {
        kind = "application/json".to_string();
    } else if !fields.is_empty() {
        (kind, request.body) = multipart(&fields);
    }
    if as_query && !request.body.is_empty() {
        let mark = if request.url.contains('?') { '&' } else { '?' };
        request.url = format!("{}{mark}{}", request.url, request.body);
        request.body = String::new();
    }
    let named = |headers: &[String], name: &str| headers.iter().any(|h| h.split(':').next().is_some_and(|n| n.trim().eq_ignore_ascii_case(name)));
    if !request.body.is_empty() && !named(&headers, "content-type") {
        headers.push(format!("Content-Type: {kind}"));
    }
    if json && !named(&headers, "accept") {
        headers.push("Accept: application/json".to_string());
    }
    if request.method.is_empty() {
        request.method = if head { "HEAD" } else if request.body.is_empty() { "GET" } else { "POST" }.to_string();
    }
    request.headers = headers.join("\n");
    Some(request)
}

/// Seçenek olmayan sözcüklerden adres olanı. Tanınmayan bir seçeneğin değeri de buraya düşebilir.
fn pick_url(plain: Vec<String>) -> String {
    let full = plain.iter().position(|word| word.contains("://"));
    let best = full.or_else(|| plain.iter().position(|word| crate::address::as_url(word).is_some())).unwrap_or(0);
    plain.into_iter().nth(best).unwrap_or_default()
}

/// `--data-urlencode` değeri: "ad=içerik", "=içerik" ya da "içerik"; dosya ("@yol") olduğu gibi kalır
fn encoded(value: &str) -> String {
    match value.split_once('=') {
        Some(("", content)) => crate::address::encode(content),
        Some((name, content)) => format!("{name}={}", crate::address::encode(content)),
        None if value.contains('@') => value.to_string(),
        None => crate::address::encode(value),
    }
}

/// `-F ad=değer` alanlarını (tür, gövde) yapar. Dosyalar okunmaz: "@yol" gövdede görünür kalır.
fn multipart(fields: &[String]) -> (String, String) {
    let mut mark = "----tuy".to_string();
    while fields.iter().any(|field| field.contains(&mark)) {
        mark.push('-');
    }
    let mut body = String::new();
    for field in fields {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        let file = value.strip_prefix('@').map(|path| path.split(';').next().unwrap_or("").rsplit(['/', '\\']).next().unwrap_or(""));
        let file = file.map(|name| format!("; filename=\"{name}\"")).unwrap_or_default();
        body.push_str(&format!("--{mark}\r\nContent-Disposition: form-data; name=\"{name}\"{file}\r\n\r\n{value}\r\n"));
    }
    (format!("multipart/form-data; boundary={mark}"), format!("{body}--{mark}--\r\n"))
}

pub fn format(request: &Request) -> String {
    let mut out = String::from("curl");
    match (request.method.as_str(), request.body.is_empty()) {
        ("GET", true) => {}
        // curl "-X HEAD" ile gelmeyecek gövdeyi bekler
        ("HEAD", true) => out.push_str(" -I"),
        (method, _) => out.push_str(&format!(" -X {method}")),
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
    // Satır başı gibi denetim karakterleri uçbirime yapıştırılınca komutu böler
    if !text.contains(|ch: char| ch.is_control() && ch != '\n') {
        return format!("'{}'", text.replace('\'', "'\\''"));
    }
    let mut out = String::from("$'");
    for ch in text.chars() {
        match ch {
            '\\' | '\'' => out.extend(['\\', ch]),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ if ch.is_control() => out.push_str(&format!("\\u{:04x}", ch as u32)),
            _ => out.push(ch),
        }
    }
    out + "'"
}

/// Kabuk gibi sözcüklere ayırır: tek/çift tırnak, $'..' ve ters bölü.
fn split(text: &str) -> Vec<String> {
    let mut chars = text.chars().filter(|ch| *ch != '\r').peekable();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            if started {
                words.push(std::mem::take(&mut word));
                started = false;
            }
            continue;
        }
        if ch == '\\' {
            match chars.next() {
                // Satır sonundaki ters bölü komutu alt satırda sürdürür. Tek satıra yapıştırılınca satır sonu silinmiştir
                Some(next) if next == '\n' || (!started && next.is_whitespace()) => {}
                Some(next) => {
                    word.push(next);
                    started = true;
                }
                None => {}
            }
            continue;
        }
        started = true;
        match ch {
            '\'' => word.extend(chars.by_ref().take_while(|ch| *ch != '\'')),
            '"' => {
                while let Some(ch) = chars.next().filter(|ch| *ch != '"') {
                    match (ch, chars.peek()) {
                        ('\\', Some('\n')) => _ = chars.next(),
                        ('\\', Some('"' | '\\' | '$' | '`')) => word.extend(chars.next()),
                        _ => word.push(ch),
                    }
                }
            }
            '$' if chars.peek() == Some(&'\'') => {
                chars.next();
                while let Some(ch) = chars.next().filter(|ch| *ch != '\'') {
                    if ch == '\\' { escape(&mut chars, &mut word) } else { word.push(ch) }
                }
            }
            _ => word.push(ch),
        }
    }
    if started {
        words.push(word);
    }
    words
}

/// $'..' içinde ters bölüden sonrası
fn escape(chars: &mut std::iter::Peekable<impl Iterator<Item = char>>, word: &mut String) {
    let Some(kind) = chars.next() else { return };
    let mut number = |base: u32, most: usize, mut value: u32| {
        for _ in 0..most {
            let Some(digit) = chars.peek().and_then(|ch| ch.to_digit(base)) else { break };
            chars.next();
            value = value * base + digit;
        }
        char::from_u32(value).unwrap_or('\u{fffd}')
    };
    word.push(match kind {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        'a' => '\u{7}',
        'b' => '\u{8}',
        'e' | 'E' => '\u{1b}',
        'f' => '\u{c}',
        'v' => '\u{b}',
        'x' => number(16, 2, 0),
        'u' => number(16, 4, 0),
        'U' => number(16, 8, 0),
        '0'..='7' => number(8, 2, kind as u32 - '0' as u32),
        other => other,
    });
}

/// Windows'ta kopyalanan biçim mi? Orada kaçış imi ^, satırı sürdüren de odur.
fn is_cmd(text: &str) -> bool {
    text.find(['"', '\'']).is_some_and(|at| text[..at].ends_with('^')) || text.lines().any(|line| line.trim_end().ends_with(" ^"))
}

/// Windows'ta önce komut istemi ^ kaçışlarını, sonra program kendi tırnaklarını çözer.
fn split_cmd(text: &str) -> Vec<String> {
    let mut chars = text.chars().filter(|ch| *ch != '\r');
    let mut plain = String::new();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        quoted ^= ch == '"';
        if ch != '^' || quoted {
            plain.push(ch);
            continue;
        }
        // Satır sonu silinir, ardından gelen karakter olduğu gibi alınır
        let next = chars.next();
        plain.extend(if next == Some('\n') { chars.next() } else { next });
    }
    let mut chars = plain.chars().peekable();
    let (mut words, mut word, mut started) = (Vec::new(), String::new(), false);
    quoted = false;
    while let Some(ch) = chars.next() {
        match (ch, chars.peek()) {
            ('\\', Some('\\' | '"')) | ('"', Some('"')) if ch == '\\' || quoted => word.extend(chars.next()),
            ('"', _) => {
                quoted = !quoted;
                started = true;
            }
            _ if ch.is_whitespace() && !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                }
                started = false;
            }
            _ => {
                word.push(ch);
                started = true;
            }
        }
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
    fn short_options_are_read_like_curl_reads_them() {
        let read = |text: &str| parse(text).unwrap();
        let joined = read("curl -sX POST https://a.b/x -sSLH 'A: b' -d1");
        assert_eq!((joined.method.as_str(), joined.url.as_str(), joined.body.as_str()), ("POST", "https://a.b/x", "1"));
        assert_eq!(joined.headers, "A: b\nContent-Type: application/x-www-form-urlencoded");
        assert_eq!(read("curl -iXDELETE https://a.b/x").method, "DELETE");
        // Tanınmayan seçeneğin değeri adres sanılmaz
        assert_eq!(read("curl --max-redirs 5 --yeni-secenek deger --resolve a.b:443:127.0.0.1 https://a.b/x -D - | jq .a").url, "https://a.b/x");
        assert_eq!(read("curl --yeni-secenek 5 :3000/x > cikti.json").url, ":3000/x");
        assert_eq!(read("curl {{kok}}/x --yeni-secenek 5").url, "{{kok}}/x");
        // -X her sırada önce gelir
        assert_eq!(read("curl -X OPTIONS -I https://a.b/").method, "OPTIONS");
        for text in ["curl -ş x", "curl -", "curl --", "curl -ğ", "curl 'ş", "curl \\"] {
            let _ = parse(text); // çökmesin
        }
    }

    #[test]
    fn shell_escapes_are_decoded() {
        let body = |text: &str| parse(&format!("curl https://a.b/ --data-raw {text}")).unwrap().body;
        // Chrome ünlem imini böyle yazar: kabuk geçmişine karışmasın diye
        assert_eq!(body(r#"$'{"a":"selam\u0021"}'"#), r#"{"a":"selam!"}"#);
        assert_eq!(body(r"$'\x41\101\u011f\U0001F600\e\?\r\n'"), "AAğ😀\u{1b}?\r\n");
        assert_eq!(body(r"$'\u00e7a\'\\n'"), r"ça'\n");
        assert_eq!(body("\"a\\\nb\""), "ab");
        // Adres kutusu satır sonlarını siler: geriye ters bölü ve boşluk kalır
        assert_eq!(parse(r"curl -X POST \  'https://a.b/x' \  -H 'A: b'").unwrap().url, "https://a.b/x");
        assert_eq!(parse("$ curl https://a.b/x").unwrap().url, "https://a.b/x");
    }

    #[test]
    fn windows_copies_are_decoded() {
        // Chrome ve Edge: "Copy as cURL (cmd)"
        let copied = r#"curl ^"https://a.b/x?y=1^&z=^%^20^" ^
  -H ^"accept: */*^" ^
  -H ^"sec-ch-ua: ^\^"Chrome^\^";v=^\^"1^\^"^" ^
  --data-raw ^"^{^\^"a^\^":^\^"b^\^\n^\^",^

^\^"d^\^":1^}^""#;
        for text in [copied.to_string(), copied.replace('\n', "\r\n")] {
            let request = parse(&text).unwrap();
            assert_eq!(request.url, "https://a.b/x?y=1&z=%20");
            assert_eq!(request.headers, "accept: */*\nsec-ch-ua: \"Chrome\";v=\"1\"\nContent-Type: application/x-www-form-urlencoded");
            assert_eq!(request.body, "{\"a\":\"b\\n\",\n\"d\":1}");
        }
        // Elle yazılan
        let request = parse("curl.exe -X POST \"https://a.b/a^b\" ^\n -d \"{\\\"a\\\":\"\"1\"\"}\"").unwrap();
        assert_eq!((request.url.as_str(), request.body.as_str()), ("https://a.b/a^b", r#"{"a":"1"}"#));
    }

    #[test]
    fn data_options() {
        let read = |text: &str| parse(text).unwrap();
        assert_eq!(read("curl https://a.b/ --data-urlencode 'q=a b&c' --data-urlencode '=x y' --data-urlencode 'ş'").body, "q=a%20b%26c&x%20y&%C5%9F");
        assert_eq!(read("curl -G https://a.b/ --data-urlencode 'q=a b'").url, "https://a.b/?q=a%20b");
        // Parçaların arasına "&" girmez
        let json = read("curl https://a.b/ --json '{\"a\":' --json '1}'");
        assert_eq!((json.method.as_str(), json.body.as_str()), ("POST", "{\"a\":1}"));
        assert_eq!(json.headers, "Content-Type: application/json\nAccept: application/json");
        assert_eq!(read("curl -u ada https://a.b/ --oauth2-bearer x -b cerezler.txt").headers, "Authorization: Basic YWRhOg==\nAuthorization: Bearer x");
        // Form alanları görünür ve gönderilir
        let form = with_content_type(read("curl https://a.b/ -F 'ad=tüy ğ' -F resim=@a/b.png"));
        assert_eq!((form.method.as_str(), form.headers.as_str()), ("POST", "Content-Type: multipart/form-data; boundary=----tuy"));
        assert_eq!(
            form.body,
            "------tuy\r\nContent-Disposition: form-data; name=\"ad\"\r\n\r\ntüy ğ\r\n------tuy\r\nContent-Disposition: form-data; name=\"resim\"; filename=\"b.png\"\r\n\r\n@a/b.png\r\n------tuy--\r\n"
        );
        // Yalnızca başlığı olan komut da istektir: belirteci arama motoruna gitmesin
        assert_eq!(read("curl -H 'Authorization: Bearer x'").headers, "Authorization: Bearer x");
        assert!(parse("curl --help").is_none() && parse("curl").is_none() && parse("curling ipucu").is_none());
    }

    #[test]
    fn multipart_lines_end_with_crlf() {
        // Metin kutusu satır sonlarını tek karaktere indirir; sunucular iki karakter bekler
        let request = Request { headers: "Content-Type: multipart/form-data; boundary=x".to_string(), body: "--x\nA: b\r\n\n1\n--x--".to_string(), ..Request::default() };
        assert_eq!(with_content_type(request).body, "--x\r\nA: b\r\n\r\n1\r\n--x--\r\n");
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
        let make = |method: &str, body: &str| Request { method: method.to_string(), url: "https://a.b/".to_string(), headers: "Content-Type: a/b".to_string(), body: body.to_string() };
        for request in [make("GET", "{}"), make("GET", ""), make("POST", ""), make("HEAD", ""), make("POST", "a\r\nb\t'\u{7}\\x"), make("DELETE", "ş!")] {
            assert_eq!(parse(&format(&request)).unwrap(), request, "{}", format(&request));
        }
        assert!(format(&make("HEAD", "")).starts_with("curl -I "));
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
