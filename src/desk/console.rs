//! Konsol paneli: etkin sekmenin yazdıkları ve hataları. Yalnızca açıkken tutulur.
//!
//! Windows'ta DevTools protokolünden okunur (panel açılmadan önce yazılanlar da gelir), macOS'te
//! `assets/masa/konsol.js` sayfadan yollar. Yazılan ifade de burada çalıştırılır.

use serde_json::{Value, json};

const LIMIT: usize = 500;
const LONGEST: usize = 8000;

const FORMAT: &str = include_str!("../../assets/masa/bicim.js");
const LISTENER: &str = include_str!("../../assets/masa/konsol.js");

/// Sayfaya eklenen dinleyici.
#[cfg_attr(windows, allow(dead_code))]
pub fn listener() -> String {
    LISTENER.replace("/*BICIM*/", format_function())
}

/// Dinleyiciyi geri alan betik.
#[cfg_attr(windows, allow(dead_code))]
pub const REMOVE: &str = "console[Symbol.for('tuy.konsol')]?.()";

fn format_function() -> &'static str {
    // Açıklama satırı, betiğin ortasında kalmasın
    FORMAT.split_once('\n').map(|(_, rest)| rest.trim_end()).unwrap_or(FORMAT)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// Düzey: log, info, warn, error, debug, giris (yazılan ifade), sonuc
    Line { level: &'static str, text: String, source: String },
    /// Sayfa değişti ya da `console.clear()`
    Cleared,
}

struct Line {
    n: u64,
    level: &'static str,
    text: String,
    source: String,
    count: u32,
    changed: bool,
}

#[derive(Default)]
pub struct Log {
    lines: Vec<Line>,
    next: u64,
    reset: bool,
}

fn level(name: &str) -> &'static str {
    match name {
        "info" => "info",
        "warn" | "warning" => "warn",
        "error" | "assert" | "hata" => "error",
        "debug" | "verbose" => "debug",
        "giris" => "giris",
        "sonuc" => "sonuc",
        _ => "log",
    }
}

fn cut(text: &str) -> String {
    match text.char_indices().nth(LONGEST) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

impl Log {
    pub fn new() -> Log {
        Log { reset: true, ..Log::default() }
    }

    pub fn hear(&mut self, said: Said) {
        let Said::Line { level, text, source } = said else {
            self.clear();
            return;
        };
        let text = cut(&text);
        // Art arda gelen aynı satır yer kaplamaz, sayısı artar
        if let Some(last) = self.lines.last_mut() {
            if last.level == level && last.text == text && last.source == source && !matches!(level, "giris" | "sonuc") {
                last.count += 1;
                last.changed = true;
                return;
            }
        }
        self.next += 1;
        self.lines.push(Line { n: self.next, level, text, source, count: 1, changed: true });
        if self.lines.len() > LIMIT {
            self.lines.drain(..LIMIT / 5);
            self.reset = true;
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.reset = true;
    }

    pub fn resend(&mut self) {
        self.reset = true;
    }

    pub fn changes(&mut self) -> Option<Value> {
        let all = std::mem::take(&mut self.reset);
        let mut rows = Vec::new();
        for line in &mut self.lines {
            if std::mem::take(&mut line.changed) || all {
                rows.push(row(line));
            }
        }
        (all || !rows.is_empty()).then(|| json!({ "bastan": all, "satirlar": rows }))
    }

    pub fn all(&self) -> Vec<Value> {
        self.lines.iter().map(row).collect()
    }
}

fn row(line: &Line) -> Value {
    json!({ "n": line.n, "tur": line.level, "metin": line.text, "kaynak": line.source, "adet": line.count })
}

/// `konsol.js` iletisi: ["log", "metin", "kaynak"]. Sayfa da yazabilir, yalnızca metin olarak gösterilir.
pub fn from_page(text: &str) -> Option<Said> {
    let parts: Vec<String> = serde_json::from_str(text).ok()?;
    let [name, text, source] = parts.try_into().ok()?;
    if name == "temizle" {
        return Some(Said::Cleared);
    }
    // Yazılan ifadeyi yalnızca kullanıcı yazabilir
    let level = level(&name);
    (level != "giris").then_some(Said::Line { level, text, source })
}

// --- İfade çalıştırma (macOS ve Linux) ---

/// Metni çalıştırmadan türünü söyler: "ifade", "deyim" (ör. `let x = 1`) ya da söz dizimi hatası.
/// Çalıştırıp görmek olmaz: motor, başarısız denemeyi sayfanın kendi hatası gibi bildirir.
#[cfg_attr(windows, allow(dead_code))]
pub fn kind(source: &str) -> String {
    format!(
        "((metin) => {{
           let hata;
           const derlenir = (Tur, metin) => {{
             try {{ new Tur(metin); return true; }} catch (neden) {{ hata = neden; }}
             // Derlemeyi sayfanın güvenlik kuralı engellediyse metin doğru sayılır, engel konsola yazılmaz
             return !(hata instanceof SyntaxError) && (document[Symbol.for('tuy-deneme')] = true);
           }};
           // `function f() {{}}` ifade olarak da derlenir ama o zaman f tanımlanmaz
           const deyim = /^\\s*(var|let|const|function|class|if|for|while|do|switch|throw|try|async\\s+function|;)(?![\\w$])/.test(metin);
           if (!deyim && derlenir((async () => {{}}).constructor, 'await (' + metin + '\\n)')) return 'ifade';
           return derlenir(Function, metin) ? 'deyim' : String(hata);
         }})({})",
        json!(source)
    )
}

/// Değeri olan ifade: sonuç `konsol:` iletisiyle gelir, söz verildiyse beklenir. Betik "1" döndürür.
#[cfg_attr(windows, allow(dead_code))]
pub fn expression(source: &str) -> String {
    format!(
        "(async () => {{
           const yolla = (tur, metin) => window.webkit.messageHandlers.ipc.postMessage('konsol:' + JSON.stringify([tur, metin.slice(0, 8000), '']));
           const bicim = {};
           try {{ const deger = await (\n{source}\n); yolla('sonuc', typeof deger === 'string' ? JSON.stringify(deger) : bicim(deger)); }}
           catch (hata) {{ yolla('hata', bicim(hata, 1)); }}
         }})();1",
        format_function()
    )
}

#[cfg_attr(windows, allow(dead_code))]
pub fn statement(source: &str) -> String {
    format!("{source}\n;1")
}

// --- DevTools protokolü (Windows) ---

/// `Runtime.*` ve `Log.*` olaylarının karşılığı.
#[cfg(any(windows, test))]
pub fn chrome(name: &str, event: &Value) -> Option<Said> {
    let place = |url: &Value, line: &Value| match url.as_str().filter(|url| !url.is_empty()) {
        Some(url) => format!("{url}:{}", line.as_u64().unwrap_or(0) + 1),
        None => String::new(),
    };
    match name {
        "Runtime.executionContextsCleared" => Some(Said::Cleared),
        "Runtime.consoleAPICalled" => {
            let kind = event["type"].as_str().unwrap_or("log");
            if kind == "clear" {
                return Some(Said::Cleared);
            }
            if kind == "endGroup" {
                return None;
            }
            let frame = &event["stackTrace"]["callFrames"][0];
            Some(Said::Line { level: level(kind), text: join(event["args"].as_array()?), source: place(&frame["url"], &frame["lineNumber"]) })
        }
        "Runtime.exceptionThrown" => {
            let details = &event["exceptionDetails"];
            let frame = &details["stackTrace"]["callFrames"][0];
            let source = if details["url"].is_string() { place(&details["url"], &details["lineNumber"]) } else { place(&frame["url"], &frame["lineNumber"]) };
            Some(Said::Line { level: "error", text: format!("Yakalanmamış {}", exception(details)), source })
        }
        "Log.entryAdded" => {
            let entry = &event["entry"];
            let source = place(&entry["url"], &entry["lineNumber"]);
            Some(Said::Line { level: level(entry["level"].as_str()?), text: entry["text"].as_str()?.to_string(), source })
        }
        _ => None,
    }
}

#[cfg(any(windows, test))]
fn exception(details: &Value) -> String {
    let thrown = &details["exception"];
    if thrown.is_object() { remote(thrown, false) } else { details["text"].as_str().unwrap_or("hata").to_string() }
}

/// `Runtime.evaluate` yanıtı.
#[cfg(any(windows, test))]
pub fn evaluated(answer: &str) -> Said {
    let answer: Value = serde_json::from_str(answer).unwrap_or_default();
    let line = |level, text| Said::Line { level, text, source: String::new() };
    if answer["exceptionDetails"].is_object() {
        return line("error", exception(&answer["exceptionDetails"]));
    }
    if !answer["result"].is_object() {
        return line("error", "Çalıştırılamadı".to_string());
    }
    line("sonuc", remote(&answer["result"], true))
}

/// `console.log("%s kez", 3)` gibi biçimler dahil, bağımsız değişkenlerin birleşimi.
#[cfg(any(windows, test))]
fn join(values: &[Value]) -> String {
    let mut rest = values.iter();
    let mut out = Vec::new();
    if let Some(pattern) = values.first().and_then(|v| v["value"].as_str()).filter(|p| p.contains('%')) {
        rest.next();
        let (mut text, mut chars) = (String::new(), pattern.chars().peekable());
        while let Some(c) = chars.next() {
            match chars.peek().copied().filter(|_| c == '%') {
                Some('%') => {
                    chars.next();
                    text.push('%');
                }
                Some(kind @ ('s' | 'd' | 'i' | 'f' | 'o' | 'O' | 'c')) if rest.len() > 0 => {
                    chars.next();
                    let value = remote(rest.next().expect("uzunluğu soruldu"), false);
                    if kind != 'c' {
                        text.push_str(&value);
                    }
                }
                _ => text.push(c),
            }
        }
        out.push(text);
    }
    out.extend(rest.map(|value| remote(value, false)));
    out.join(" ")
}

/// Protokoldeki `RemoteObject`in metni.
#[cfg(any(windows, test))]
fn remote(object: &Value, quoted: bool) -> String {
    let description = || object["description"].as_str().unwrap_or("").to_string();
    match (object["type"].as_str().unwrap_or(""), object["subtype"].as_str().unwrap_or("")) {
        ("string", _) if quoted => object["value"].to_string(),
        ("string", _) => object["value"].as_str().unwrap_or("").to_string(),
        ("undefined", _) => "undefined".to_string(),
        (_, "null") => "null".to_string(),
        ("function", _) => description().lines().next().unwrap_or("").chars().take(200).collect(),
        (_, "error" | "node" | "date" | "regexp") => description(),
        ("object", _) if object["preview"].is_object() => preview(&object["preview"]),
        ("object" | "symbol", _) => description(),
        _ => match &object["value"] {
            Value::Null => object["unserializableValue"].as_str().unwrap_or("").to_string(),
            value => value.to_string(),
        },
    }
}

#[cfg(any(windows, test))]
fn preview(object: &Value) -> String {
    let list = object["subtype"] == "array" || object["subtype"] == "typedarray";
    let part = |property: &Value| {
        let value = match (property["type"].as_str(), property["valuePreview"].is_object()) {
            (_, true) => preview(&property["valuePreview"]),
            (Some("string"), _) => json!(property["value"].as_str().unwrap_or("")).to_string(),
            (Some("function"), _) => "ƒ()".to_string(),
            (Some("accessor"), _) => "(…)".to_string(),
            _ => property["value"].as_str().unwrap_or("").to_string(),
        };
        let name = property["name"].as_str().unwrap_or("");
        if list && name.parse::<u32>().is_ok() { value } else { format!("{name}: {value}") }
    };
    let mut parts: Vec<String> = object["properties"].as_array().into_iter().flatten().map(part).collect();
    for entry in object["entries"].as_array().into_iter().flatten() {
        let text = |side: &Value| if side["type"] == "string" { json!(side["description"].as_str().unwrap_or("")).to_string() } else { preview_or_text(side) };
        let value = text(&entry["value"]);
        parts.push(if entry["key"].is_object() { format!("{} => {value}", text(&entry["key"])) } else { value });
    }
    if object["overflow"] == true {
        parts.push("…".to_string());
    }
    let name = object["description"].as_str().filter(|name| *name != "Object" && !name.starts_with("Array(")).map(|name| format!("{name} ")).unwrap_or_default();
    if list { format!("{name}[{}]", parts.join(", ")) } else { format!("{name}{{{}}}", parts.join(", ")) }
}

#[cfg(any(windows, test))]
fn preview_or_text(side: &Value) -> String {
    if side["properties"].as_array().is_some_and(|p| !p.is_empty()) { preview(side) } else { side["description"].as_str().unwrap_or("").to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(level: &'static str, text: &str) -> Said {
        Said::Line { level, text: text.into(), source: String::new() }
    }

    #[test]
    fn repeats_are_counted_and_old_lines_dropped() {
        let mut log = Log::new();
        log.hear(line("log", "a"));
        log.hear(line("log", "a"));
        log.hear(line("warn", "a"));
        let first = log.changes().unwrap();
        assert_eq!((first["bastan"].as_bool(), first["satirlar"][0]["adet"].as_u64(), first["satirlar"][1]["tur"].as_str()), (Some(true), Some(2), Some("warn")));
        assert!(log.changes().is_none());
        for i in 0..LIMIT {
            log.hear(line("log", &i.to_string()));
        }
        assert!(log.all().len() <= LIMIT);
        log.hear(Said::Cleared);
        assert!(log.all().is_empty());
        log.hear(line("log", &"ü".repeat(LONGEST + 5)));
        assert_eq!(log.all()[0]["metin"].as_str().unwrap().chars().count(), LONGEST + 1);
    }

    #[test]
    fn page_messages_are_checked() {
        assert_eq!(from_page(r#"["warning","x","a.js:1"]"#), Some(Said::Line { level: "warn", text: "x".into(), source: "a.js:1".into() }));
        assert_eq!(from_page(r#"["temizle","",""]"#), Some(Said::Cleared));
        assert_eq!(from_page(r#"["giris","sahte",""]"#), None);
        assert_eq!(from_page(r#"["log",1]"#), None);
        assert_eq!(from_page("bozuk"), None);
    }

    #[test]
    fn scripts_are_complete() {
        assert!(!listener().contains("/*BICIM*/"));
        assert!(!format_function().contains("//") && format_function().starts_with("((deger"));
        assert!(kind("\"</script>").ends_with(r#"("\"</script>")"#));
    }

    #[test]
    fn reads_devtools_messages() {
        let call = json!({ "type": "warning", "args": [
            { "type": "string", "value": "%s: %d kez %cx" }, { "type": "string", "value": "ad" }, { "type": "number", "value": 3 }, { "type": "string", "value": "color:red" },
            { "type": "object", "description": "Object", "preview": { "description": "Object", "overflow": true, "properties": [
                { "name": "a", "type": "string", "value": "b" }, { "name": "c", "type": "object", "value": "Array(1)", "valuePreview": { "subtype": "array", "description": "Array(1)", "properties": [{ "name": "0", "type": "number", "value": "7" }] } }] } }],
            "stackTrace": { "callFrames": [{ "url": "https://a.com/x.js", "lineNumber": 11 }] } });
        assert_eq!(chrome("Runtime.consoleAPICalled", &call), Some(Said::Line { level: "warn", text: "ad: 3 kez x {a: \"b\", c: [7], …}".into(), source: "https://a.com/x.js:12".into() }));
        let thrown = json!({ "exceptionDetails": { "text": "Uncaught", "url": "https://a.com/", "lineNumber": 0, "exception": { "type": "object", "subtype": "error", "description": "TypeError: x\n    at a" } } });
        assert_eq!(chrome("Runtime.exceptionThrown", &thrown), Some(Said::Line { level: "error", text: "Yakalanmamış TypeError: x\n    at a".into(), source: "https://a.com/:1".into() }));
        let entry = json!({ "entry": { "level": "error", "text": "Failed to load", "url": "https://a.com/y" } });
        assert!(matches!(chrome("Log.entryAdded", &entry), Some(Said::Line { level: "error", .. })));
        assert_eq!(chrome("Runtime.executionContextsCleared", &json!({})), Some(Said::Cleared));
        assert_eq!(evaluated(r#"{"result":{"type":"string","value":"a\"b"}}"#), line("sonuc", r#""a\"b""#));
        assert_eq!(evaluated(r#"{"result":{"type":"number","value":2,"description":"2"}}"#), line("sonuc", "2"));
        assert_eq!(evaluated(r#"{"result":{"type":"number","unserializableValue":"NaN","description":"NaN"}}"#), line("sonuc", "NaN"));
        assert_eq!(evaluated(r#"{"result":{"type":"object","subtype":"null","value":null}}"#), line("sonuc", "null"));
        assert!(matches!(evaluated(""), Said::Line { level: "error", .. }));
        let map = json!({ "type": "object", "subtype": "map", "description": "Map(1)", "preview": { "subtype": "map", "description": "Map(1)", "properties": [], "entries": [{ "key": { "type": "string", "description": "k" }, "value": { "type": "number", "description": "1" } }] } });
        assert_eq!(remote(&map, true), "Map(1) {\"k\" => 1}");
    }
}
