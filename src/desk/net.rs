//! Ağ izleyici: etkin sekmenin istekleri. Yalnızca panel açıkken tutulur, kapanınca bellekten silinir.
//!
//! Olayları motorun kendisi bildirir (WebView2: DevTools protokolü, WKWebView: kaynak temsilcisi).
//! İzleyici açılmadan önce gidenleri ve motorun bildirmediği boyutları sayfanın Performance kaydı tamamlar.

use crate::address;
use crate::curl::{self, Request};
use super::cookies::Cookie;
use serde_json::{Value, json};
use std::collections::HashMap;

/// Bu kadar istekten sonra en eskiler atılır.
const LIMIT: usize = 1000;
const LONGEST: usize = 64 * 1024;

/// Sayfanın kendi kaydı: [adres, başlatan, başlangıç, süre, boyut, durum]
pub const PAST: &str = "performance.getEntriesByType('navigation').concat(performance.getEntriesByType('resource')).slice(-1000)
  .map((e) => [e.name, e.initiatorType, e.startTime, e.duration, e.encodedBodySize || e.transferSize || 0, e.responseStatus || 0])";

/// Motordan gelen olay. Zamanlar milisaniyedir; başlangıcı motora göre değişir, yalnızca farkı kullanılır.
#[derive(Debug, Clone)]
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub enum Seen {
    /// `body` yerine `None`: gövde var ama motor vermedi (dosya yükleme gibi)
    Sent { key: String, method: String, url: String, kind: String, headers: String, body: Option<String>, time: f64 },
    Answered { key: String, status: u16, mime: String, headers: String, cached: bool, bytes: Option<u64> },
    /// Yönlendirme: aynı anahtarla yeni bir `Sent` gelir
    Redirected { key: String, status: u16, headers: String, time: f64 },
    Done { key: String, bytes: Option<u64>, time: f64 },
    Failed { key: String, reason: String, time: f64 },
    Blocked { url: String },
    /// Sahte yanıtla karşılandı, ağa hiç çıkmadı
    Faked { method: String, url: String, status: u16, bytes: u64, took: f64 },
}

#[derive(Default)]
struct Entry {
    n: u64,
    method: String,
    url: String,
    kind: &'static str,
    status: u16,
    mime: String,
    bytes: Option<u64>,
    started: f64,
    took: Option<f64>,
    error: String,
    headers: String,
    body: String,
    /// Gövdenin tamamı bilinmiyor: çok uzun ya da motor vermedi
    partial: bool,
    answer: String,
    /// İzleyici açılmadan önce gitmiş; başlıkları bilinmez
    past: bool,
    blocked: bool,
    faked: bool,
    cached: bool,
    changed: bool,
    /// Boyutu sayfanın kaydından soruldu
    asked: bool,
}

#[derive(Default)]
pub struct Log {
    items: Vec<Entry>,
    open: HashMap<String, u64>,
    next: u64,
    host: String,
    /// Arayüz listeyi baştan çizsin
    reset: bool,
}

/// Süzgeçteki tür. Motorun bildirdiği addan, o yoksa içeriğin türünden bulunur.
fn kind(given: &str, mime: &str) -> &'static str {
    match given.to_ascii_lowercase().as_str() {
        "document" | "navigation" | "iframe" | "frame" => "belge",
        "xhr" | "fetch" | "xmlhttprequest" | "eventsource" | "preflight" => "veri",
        "script" => "betik",
        "stylesheet" | "css" => "stil",
        "image" | "img" | "icon" => "resim",
        "font" => "yazı tipi",
        "media" | "audio" | "video" | "track" => "medya",
        "beacon" | "ping" | "cspviolationreport" => "işaret",
        _ => {
            let mime = mime.to_ascii_lowercase();
            match () {
                _ if mime.contains("html") => "belge",
                _ if mime.contains("javascript") || mime.contains("ecmascript") => "betik",
                _ if mime.contains("css") => "stil",
                _ if mime.starts_with("image/") => "resim",
                _ if mime.contains("font") => "yazı tipi",
                _ if mime.starts_with("video/") || mime.starts_with("audio/") => "medya",
                _ if mime.contains("json") || mime.contains("xml") => "veri",
                _ => "",
            }
        }
    }
}

/// "www.site.com.tr" ile "cdn.site.com.tr" aynı siteye aittir.
fn site(host: &str) -> &str {
    let host = host.trim_end_matches('.');
    if host.parse::<std::net::IpAddr>().is_ok() || host.starts_with('[') {
        return host;
    }
    psl::domain_str(host).unwrap_or(host)
}

fn cut(mut text: String) -> String {
    if text.len() > LONGEST {
        let end = (0..=LONGEST).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
        text.truncate(end);
    }
    text
}

fn plain(url: &str) -> &str {
    url.split('#').next().unwrap_or(url)
}

impl Log {
    pub fn new(page: &str) -> Log {
        Log { host: address::host_of(page).to_string(), reset: true, ..Log::default() }
    }

    fn at(&mut self, key: &str) -> Option<&mut Entry> {
        let n = *self.open.get(key)?;
        self.item(n)
    }

    fn item(&mut self, n: u64) -> Option<&mut Entry> {
        let at = self.items.binary_search_by_key(&n, |e| e.n).ok()?;
        self.items.get_mut(at)
    }

    fn push(&mut self, mut entry: Entry) -> u64 {
        self.next += 1;
        entry.n = self.next;
        entry.changed = true;
        self.items.push(entry);
        if self.items.len() > LIMIT {
            self.drop_first(LIMIT / 5);
        }
        self.next
    }

    /// En eski `count` isteği bırakır.
    fn drop_first(&mut self, count: usize) {
        self.items.drain(..count);
        let first = self.items.first().map_or(self.next + 1, |e| e.n);
        self.open.retain(|_, n| *n >= first);
        self.reset = true;
    }

    pub fn see(&mut self, seen: Seen) {
        match seen {
            Seen::Sent { key, method, url, kind: given, headers, body, time } => {
                if url.starts_with("data:") || url.starts_with("blob:") || url.starts_with("about:") {
                    return;
                }
                // WebView2 engelleneni de bildirir; hangisinin önce geleceği belli değildir
                let blocked = self.items.iter().rev().take(50).find(|e| e.blocked && e.method.is_empty() && e.url == url).map(|e| e.n);
                let partial = body.as_ref().is_none_or(|body| body.len() > LONGEST);
                let body = body.unwrap_or_default();
                let fresh = Entry { method, url, partial, kind: kind(&given, ""), headers: cut(headers), body: cut(body), started: time, ..Entry::default() };
                let n = match blocked.and_then(|n| self.item(n)) {
                    Some(entry) => {
                        *entry = Entry { n: entry.n, blocked: true, changed: true, ..fresh };
                        entry.n
                    }
                    None => self.push(fresh),
                };
                self.open.insert(key, n);
            }
            Seen::Answered { key, status, mime, headers, cached, bytes } => {
                if let Some(entry) = self.at(&key) {
                    entry.status = status;
                    entry.mime = mime.split(';').next().unwrap_or("").trim().to_string();
                    if entry.kind.is_empty() {
                        entry.kind = kind("", &entry.mime);
                    }
                    entry.answer = cut(headers);
                    entry.cached = cached;
                    entry.bytes = bytes.or(entry.bytes);
                    entry.changed = true;
                }
            }
            Seen::Redirected { key, status, headers, time } => {
                if let Some(entry) = self.at(&key) {
                    entry.status = status;
                    entry.answer = cut(headers);
                    entry.took = Some((time - entry.started).max(0.0));
                    entry.changed = true;
                }
                self.open.remove(&key);
            }
            Seen::Done { key, bytes, time } => {
                if let Some(entry) = self.at(&key) {
                    entry.took = Some((time - entry.started).max(0.0));
                    entry.bytes = bytes.or(entry.bytes);
                    entry.changed = true;
                }
                self.open.remove(&key);
            }
            Seen::Failed { key, reason, time } => {
                if let Some(entry) = self.at(&key) {
                    entry.took = Some((time - entry.started).max(0.0));
                    entry.error = reason;
                    entry.changed = true;
                }
                self.open.remove(&key);
            }
            Seen::Faked { method, url, status, bytes, took } => {
                let started = self.items.last().map(|e| e.started).unwrap_or(0.0);
                self.push(Entry { method, url, kind: "veri", status, bytes: Some(bytes), started, took: Some(took), faked: true, asked: true, ..Entry::default() });
            }
            Seen::Blocked { url } => {
                let known = self.items.iter_mut().rev().take(50).find(|e| !e.blocked && !e.past && e.url == url && e.took.is_none());
                match known {
                    Some(entry) => {
                        entry.blocked = true;
                        entry.changed = true;
                    }
                    None => {
                        self.push(Entry { url, blocked: true, ..Entry::default() });
                    }
                }
            }
        }
    }

    /// `PAST` betiğinin yanıtı. `first`: izleyici yeni açıldı, bilinmeyen istekler de listeye girer.
    pub fn fill(&mut self, answer: &str, first: bool) {
        let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(answer) else { return };
        let mut used: HashMap<String, u64> = HashMap::new();
        for row in rows.iter().take(LIMIT) {
            let url = plain(row[0].as_str().unwrap_or("")).to_string();
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                continue;
            }
            let number = |i: usize| row[i].as_f64().filter(|n| n.is_finite() && *n > 0.0);
            let (given, bytes) = (row[1].as_str().unwrap_or(""), number(4).map(|n| n as u64));
            // Aynı adres birkaç kez istenmiş olabilir: sırayla eşlenir
            let after = used.get(&url).copied().unwrap_or(0);
            let known = self.items.iter_mut().find(|e| e.n > after && !e.blocked && !e.faked && plain(&e.url) == url);
            if let Some(entry) = known {
                used.insert(url, entry.n);
                let better = kind(given, &entry.mime);
                if entry.kind.is_empty() && !better.is_empty() || entry.kind == "veri" && better == "belge" {
                    entry.kind = better;
                    entry.changed = true;
                }
                if better == "veri" && entry.kind != "veri" {
                    entry.kind = better;
                    entry.changed = true;
                }
                // Yönlendirmede kayıttaki boyut, varılan yanıtındır
                if entry.bytes.is_none() && bytes.is_some() && !(300..400).contains(&entry.status) {
                    entry.bytes = bytes;
                    entry.changed = true;
                }
            } else if first {
                let guess = url.split('?').next().unwrap_or("").rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                // "link" ve "other" türü söylemez; uzantıya bakılır
                let kind = match kind(given, "") {
                    "" => match guess.as_str() {
                        "js" | "mjs" => "betik",
                        "css" => "stil",
                        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "avif" | "ico" => "resim",
                        "woff" | "woff2" | "ttf" | "otf" => "yazı tipi",
                        _ => "",
                    },
                    // Stil dosyasının istediği şey resim ya da yazı tipidir
                    "stil" if given == "css" => if guess.starts_with("woff") || guess == "ttf" || guess == "otf" { "yazı tipi" } else { "resim" },
                    known => known,
                };
                let n = self.push(Entry {
                    url: url.clone(),
                    kind,
                    status: number(5).map(|n| n as u16).unwrap_or(0),
                    bytes,
                    started: number(2).unwrap_or(0.0),
                    took: Some(number(3).unwrap_or(0.0)),
                    past: true,
                    ..Entry::default()
                });
                used.insert(url, n);
            }
        }
    }

    /// Sekme yeni sayfaya geçti: eski sayfanın istekleri silinir, yenisini getiren istek kalır.
    pub fn navigated(&mut self, url: &str) {
        self.host = address::host_of(url).to_string();
        let mut keep = self.items.iter().rposition(|e| !e.past && !e.blocked && plain(&e.url) == plain(url)).unwrap_or(self.items.len());
        while keep > 0 && (300..400).contains(&self.items[keep - 1].status) && matches!(self.items[keep - 1].kind, "belge" | "") {
            keep -= 1;
        }
        self.drop_first(keep);
        if let Some(first) = self.items.first_mut() {
            first.kind = "belge";
        }
    }

    /// Motorun boyutunu ya da türünü bildirmediği yeni bitmiş istek var mı? Her istek için bir kez sorulur.
    pub fn is_missing_sizes(&mut self) -> bool {
        let mut found = false;
        for entry in &mut self.items {
            if !entry.asked && !entry.past && !entry.blocked && entry.took.is_some() {
                entry.asked = true;
                found |= entry.bytes.is_none() || entry.kind.is_empty();
            }
        }
        found
    }

    /// Arayüz listeyi baştan istiyor.
    pub fn resend(&mut self) {
        self.reset = true;
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.open.clear();
        self.reset = true;
    }

    /// Arayüzün henüz bilmediği satırlar; değişiklik yoksa `None`.
    pub fn changes(&mut self) -> Option<Value> {
        let all = std::mem::take(&mut self.reset);
        let own = site(&self.host).to_string();
        let mut rows = Vec::new();
        for entry in &mut self.items {
            if std::mem::take(&mut entry.changed) || all {
                rows.push(row(entry, &own));
            }
        }
        (all || !rows.is_empty()).then(|| json!({ "bastan": all, "satirlar": rows }))
    }

    /// `tuy --durum` ve deneme betiği için listenin tamamı.
    pub fn all(&self) -> Vec<Value> {
        let own = site(&self.host).to_string();
        let count = |text: &str| text.lines().count();
        let mut rows = Vec::new();
        for entry in &self.items {
            let mut row = row(entry, &own);
            row["basliklar"] = json!([count(&entry.headers), count(&entry.answer)]);
            row["govde"] = json!(entry.body.len());
            rows.push(row);
        }
        rows
    }

    pub fn details(&self, n: u64) -> Option<Value> {
        let entry = self.items.iter().find(|e| e.n == n)?;
        Some(json!({ "n": n, "basliklar": entry.headers, "govde": entry.body, "yanit": entry.answer, "icerik": entry.mime }))
    }

    /// İsteği açık sayfadan yeniden yollayan betik: sayfanın çerezleri ve yetkileriyle gider.
    pub fn repeat(&self, n: u64) -> Result<String, &'static str> {
        let entry = self.items.iter().find(|e| e.n == n).ok_or("Bu istek artık listede yok")?;
        let request = self.request(n).ok_or("Bu istek artık listede yok")?;
        if entry.past && matches!(entry.kind, "veri" | "") {
            return Err("Bu istek izleyici açılmadan önce gitti, yöntemi ve gövdesi bilinmiyor. Önce sayfayı yenile");
        }
        let plain = matches!(request.method.as_str(), "GET" | "HEAD");
        if entry.partial && !plain {
            return Err("Gövdenin tamamı bilinmiyor (çok büyük ya da dosya yükleme), tekrar gönderilemiyor");
        }
        // Sayfanın koyamayacağı başlıkları tarayıcı kendisi ekler
        let skip = ["cookie", "origin", "referer", "user-agent"];
        let headers: Vec<(String, String)> =
            curl::header_lines(&request.headers).into_iter().filter(|(name, _)| !skip.contains(&name.to_ascii_lowercase().as_str())).map(|(n, v)| (n.to_string(), v.to_string())).collect();
        let allows = curl::header_lines(&entry.answer)
            .into_iter()
            .any(|(name, value)| name.eq_ignore_ascii_case("access-control-allow-credentials") && value.eq_ignore_ascii_case("true"));
        let options = json!({
            "method": request.method,
            "headers": headers,
            "body": if plain || request.body.is_empty() { Value::Null } else { json!(request.body) },
            "cache": "no-store",
            // Resim, betik gibi başka siteden gelenler izin istemeden gider; veri isteği izinle gitmişti
            "elsewhere": if entry.kind == "veri" { "cors" } else { "no-cors" },
            "allows": allows,
        });
        Ok(format!(
            "(() => {{
              const {{ elsewhere, allows, body, ...rest }} = {options};
              const url = {};
              const own = new URL(url, location.href).origin === location.origin;
              fetch(url, {{ ...rest, body: body ?? undefined, mode: own ? 'cors' : elsewhere, credentials: own || allows || elsewhere === 'no-cors' ? 'include' : 'omit' }})
                .catch((error) => window.ipc?.postMessage('tekrar:' + error));
            }})()",
            json!(request.url)
        ))
    }

    /// İsteğin API istemcisinde ya da cURL ile yinelenebilir hali.
    pub fn request(&self, n: u64) -> Option<Request> {
        let entry = self.items.iter().find(|e| e.n == n)?;
        // Tarayıcıya özgü ya da araçların kendisinin koyduğu başlıklar yinelenmez
        let skip = ["host", "content-length", "connection", "accept-encoding", "upgrade-insecure-requests"];
        let headers: Vec<String> = curl::header_lines(&entry.headers)
            .into_iter()
            .filter(|(name, _)| {
                let name = name.to_ascii_lowercase();
                !skip.contains(&name.as_str()) && !name.starts_with("sec-") && !name.starts_with(':')
            })
            .map(|(name, value)| format!("{name}: {value}"))
            .collect();
        let method = if entry.method.is_empty() { "GET".to_string() } else { entry.method.clone() };
        Some(Request { method, url: entry.url.clone(), headers: headers.join("\n"), body: entry.body.clone() })
    }
}

/// Yol ve şifreli bağlantı koşuluna uyan çerezler, `Cookie` başlığı olarak eklenir.
pub fn with_cookies(headers: &str, url: &str, cookies: &[Cookie]) -> String {
    if curl::header_lines(headers).iter().any(|(name, _)| name.eq_ignore_ascii_case("cookie")) {
        return headers.to_string();
    }
    let path = url.split_once("://").and_then(|(_, rest)| rest.find('/').map(|at| &rest[at..])).unwrap_or("/");
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let secure = url.starts_with("https://") || address::is_loopback(address::host_of(url));
    let under = |of: &str| of.is_empty() || of == "/" || path == of || path.starts_with(&format!("{}/", of.trim_end_matches('/')));
    let pairs: Vec<String> =
        cookies.iter().filter(|c| under(&c.path) && (secure || !c.secure)).map(|c| format!("{}={}", c.name, c.value)).collect();
    if pairs.is_empty() {
        return headers.to_string();
    }
    format!("{headers}\nCookie: {}", pairs.join("; ")).trim_start().to_string()
}

fn row(entry: &Entry, own: &str) -> Value {
    let host = address::host_of(&entry.url);
    json!({
        "n": entry.n,
        "yontem": entry.method,
        "adres": entry.url,
        "alan": host,
        "durum": entry.status,
        "hata": entry.error,
        "tur": entry.kind,
        "bayt": entry.bytes,
        "bas": entry.started.round(),
        "sure": entry.took.map(|ms| ms.round()),
        "ucuncu": site(host) != own,
        "onceki": entry.past,
        "engel": entry.blocked,
        "sahte": entry.faked,
        "onbellek": entry.cached,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(key: &str, url: &str, kind: &str, time: f64) -> Seen {
        let headers = "Accept: */*\nsec-fetch-mode: cors\nX-Ad: 1".to_string();
        Seen::Sent { key: key.into(), method: "GET".into(), url: url.into(), kind: kind.into(), headers, body: Some(String::new()), time }
    }

    fn answered(key: &str, status: u16, mime: &str) -> Seen {
        Seen::Answered { key: key.into(), status, mime: mime.into(), headers: "content-type: x".into(), cached: false, bytes: None }
    }

    #[test]
    fn sites() {
        assert_eq!(site("cdn.a.site.com"), "site.com");
        assert_eq!(site("www.site.com.tr"), "site.com.tr");
        assert_eq!(site("site.com.tr"), "site.com.tr");
        assert_eq!((site("cdn.abc.io"), site("www.abc.io")), ("abc.io", "abc.io"));
        // Ortak barındırmada her ad ayrı bir sitedir
        assert_eq!(site("a.github.io"), "a.github.io");
        assert_eq!(site("localhost"), "localhost");
        assert_eq!(site("127.0.0.1"), "127.0.0.1");
    }

    #[test]
    fn follows_a_request() {
        let mut log = Log::new("https://a.com/");
        log.see(sent("1", "https://a.com/x", "Fetch", 100.0));
        log.see(answered("1", 200, "application/json; charset=utf-8"));
        log.see(Seen::Done { key: "1".into(), bytes: Some(12), time: 140.4 });
        log.see(sent("2", "https://b.com/y.png", "", 100.0));
        log.see(answered("2", 404, "image/png"));
        let all = log.all();
        assert_eq!((all[0]["tur"].as_str(), all[0]["sure"].as_f64(), all[0]["bayt"].as_u64()), (Some("veri"), Some(40.0), Some(12)));
        assert_eq!((all[1]["tur"].as_str(), all[1]["ucuncu"].as_bool(), all[1]["durum"].as_u64()), (Some("resim"), Some(true), Some(404)));
        assert!(all[1]["sure"].is_null());
        // Yinelenirken tarayıcıya özgü başlıklar atılır
        assert_eq!(log.request(1).unwrap().headers, "Accept: */*\nX-Ad: 1");
        assert_eq!(log.changes().unwrap()["satirlar"].as_array().unwrap().len(), 2);
        assert!(log.changes().is_none());
        log.see(Seen::Failed { key: "2".into(), reason: "koptu".into(), time: 101.0 });
        assert_eq!(log.changes().unwrap()["satirlar"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn repeats_with_the_same_request() {
        let post = |key: &str, url: &str, body: Option<&str>| Seen::Sent {
            key: key.into(), method: "POST".into(), url: url.into(), kind: "Fetch".into(), body: body.map(|b| b.to_string()), time: 0.0,
            headers: "Content-Type: application/json\nCookie: a=1\nReferer: https://a.com/\nX-Ad: 1".into(),
        };
        let mut log = Log::new("https://a.com/");
        log.see(post("1", "https://a.com/x", Some("{\"a\":\"</script>\"}")));
        log.see(post("2", "https://b.com/x", None));
        log.see(post("3", "https://b.com/x", Some(&"x".repeat(LONGEST + 1))));
        let script = log.repeat(1).unwrap();
        assert!(script.contains(r#""method":"POST""#) && script.contains(r#"["X-Ad","1"]"#) && script.contains("https://a.com/x"));
        assert!(!script.contains("Cookie") && !script.contains("Referer"));
        assert!(log.repeat(2).unwrap_err().contains("Gövdenin tamamı"));
        assert!(log.repeat(3).is_err() && log.repeat(9).is_err());
        // İzleyiciden önce gidenlerden yalnızca türü yöntemini belli edenler
        log.clear();
        log.fill(r#"[["https://a.com/api","fetch",5,9.4,77,0],["https://a.com/a.png","img",5,9.4,77,0]]"#, true);
        let past: Vec<bool> = log.all().iter().map(|row| log.repeat(row["n"].as_u64().unwrap()).is_ok()).collect();
        assert_eq!(past, [false, true]);
    }

    #[test]
    fn session_goes_to_the_api_client() {
        let cookie = |name: &str, path: &str, secure| Cookie {
            name: name.into(), value: "1".into(), domain: "a.com".into(), path: path.into(), expires: None, secure, http_only: true, same_site: String::new(),
        };
        let all = [cookie("kok", "/", false), cookie("yol", "/api", false), cookie("baska", "/apix", false), cookie("sifreli", "/", true)];
        assert_eq!(with_cookies("X: 1", "https://a.com/api/b?c=/apix", &all), "X: 1\nCookie: kok=1; yol=1; sifreli=1");
        assert_eq!(with_cookies("", "http://a.com", &all), "Cookie: kok=1");
        assert_eq!(with_cookies("cookie: z=2", "https://a.com/", &all), "cookie: z=2");
        assert_eq!(with_cookies("X: 1", "https://a.com/", &[]), "X: 1");
    }

    #[test]
    fn redirects_and_navigation() {
        let mut log = Log::new("https://old.com/");
        log.see(sent("0", "https://old.com/a.js", "Script", 0.0));
        log.see(sent("1", "https://a.com/git", "Document", 1.0));
        log.see(Seen::Redirected { key: "1".into(), status: 302, headers: String::new(), time: 2.0 });
        log.see(sent("1", "https://a.com/geldi", "Document", 2.0));
        log.navigated("https://a.com/geldi#x");
        let all = log.all();
        assert_eq!(all.iter().map(|e| e["adres"].as_str().unwrap()).collect::<Vec<_>>(), ["https://a.com/git", "https://a.com/geldi"]);
        assert_eq!(all[0]["durum"], 302);
        log.see(Seen::Done { key: "1".into(), bytes: None, time: 9.0 });
        assert_eq!(log.all()[1]["sure"], 7.0);
        log.navigated("https://bilinmeyen.com/");
        assert!(log.all().is_empty());
    }

    #[test]
    fn blocked_in_either_order() {
        for first in [true, false] {
            let mut log = Log::new("https://a.com/");
            if first {
                log.see(Seen::Blocked { url: "https://r.com/x.js".into() });
            }
            log.see(sent("1", "https://r.com/x.js", "Script", 0.0));
            if !first {
                log.see(Seen::Blocked { url: "https://r.com/x.js".into() });
            }
            log.see(answered("1", 403, ""));
            let all = log.all();
            assert_eq!((all.len(), all[0]["engel"].as_bool(), all[0]["tur"].as_str()), (1, Some(true), Some("betik")));
        }
    }

    #[test]
    fn page_record_completes_the_list() {
        let record = r#"[["https://a.com/","navigation",0,20,500,200],["https://a.com/f.woff2","css",3,4,0,0],["https://a.com/api","fetch",5,9.4,77,0],["blob:x","img",1,1,1,0]]"#;
        let mut log = Log::new("https://a.com/");
        log.see(sent("1", "https://a.com/api", "", 0.0));
        log.fill(record, true);
        let all = log.all();
        assert_eq!(all.iter().map(|e| e["tur"].as_str().unwrap()).collect::<Vec<_>>(), ["veri", "belge", "yazı tipi"]);
        assert_eq!((all[0]["bayt"].as_u64(), all[0]["onceki"].as_bool()), (Some(77), Some(false)));
        assert_eq!((all[1]["durum"].as_u64(), all[1]["onceki"].as_bool()), (Some(200), Some(true)));
        log.clear();
        log.fill(record, false);
        assert!(log.all().is_empty());
        log.fill("bozuk", true);
        assert!(log.all().is_empty());
    }

    #[test]
    fn old_ones_are_dropped() {
        let mut log = Log::new("https://a.com/");
        for i in 0..LIMIT + 1 {
            log.see(sent(&i.to_string(), "https://a.com/x", "Fetch", 0.0));
        }
        assert_eq!(log.all().len(), LIMIT + 1 - LIMIT / 5);
        // Atılanın yanıtı gelirse bir şey olmaz
        log.see(answered("0", 200, ""));
        log.see(answered(&LIMIT.to_string(), 204, ""));
        assert_eq!(log.all().last().unwrap()["durum"], 204);
    }
}
