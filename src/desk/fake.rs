//! Sahte yanıtlar: seçilen isteğe sunucuya gitmeden, senin yazdığın yanıt döner.
//! Kurallar pencereyle birlikte silinir; unutulup kafa karıştırmasın diye dosyaya yazılmaz.

use crate::curl;
use serde_json::{Value, json};

const SCRIPT: &str = include_str!("../../assets/masa/sahte.js");

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub method: String,
    /// Tam adres; `*` her şeyle eşleşir
    pub url: String,
    pub status: u16,
    pub delay: u32,
    pub body: String,
    pub on: bool,
}

impl Rule {
    pub fn new(method: &str, url: &str, status: u16, delay: u32, body: &str) -> Rule {
        let method = if method.is_empty() { "GET".to_string() } else { method.to_ascii_uppercase() };
        // `Response` nesnesi başka durum kodunu kabul etmez
        let status = if (200..600).contains(&status) { status } else { 200 };
        Rule { method, url: url.split('#').next().unwrap_or(url).to_string(), status, delay: delay.min(60_000), body: body.to_string(), on: true }
    }

    /// `POST :3000/api/giris 401 {"hata": "parola"}`: yöntem ve durum kodu yazılmayabilir. Adres olduğu gibi döner.
    pub fn parse(text: &str) -> Option<Rule> {
        let mut rest = text.trim();
        let mut word = |accept: &dyn Fn(&str) -> bool| {
            let (first, tail) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            accept(first).then(|| {
                rest = tail.trim_start();
                first.to_string()
            })
        };
        let method = word(&|w| ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"].contains(&w)).unwrap_or_default();
        let url = word(&|w| !w.is_empty())?;
        let status = word(&|w| w.len() == 3 && w.bytes().all(|b| b.is_ascii_digit())).and_then(|w| w.parse().ok()).unwrap_or(200);
        Some(Rule::new(&method, &url, status, 0, rest))
    }

    fn kind(&self) -> &'static str {
        match self.body.trim_start() {
            body if curl::pretty_json(body).is_some() => "application/json; charset=utf-8",
            body if body.starts_with('<') => "text/html; charset=utf-8",
            _ => "text/plain; charset=utf-8",
        }
    }

    pub fn json(&self) -> Value {
        json!({ "yontem": self.method, "adres": self.url, "durum": self.status, "gecikme": self.delay, "govde": self.body, "tur": self.kind(), "acik": self.on })
    }
}

/// Aynı yöntem ve adresin tek kuralı olur; sonuncusu geçerlidir.
pub fn put(rules: &mut Vec<Rule>, rule: Rule) {
    match rules.iter_mut().find(|other| other.method == rule.method && other.url == rule.url) {
        Some(old) => *old = rule,
        None => rules.push(rule),
    }
}

/// Açık kuralların betiği; açık kural yoksa sayfaya bir şey eklenmez.
pub fn script(rules: &[Rule]) -> Option<String> {
    let on: Vec<Value> = rules.iter().filter(|rule| rule.on).map(|rule| rule.json()).collect();
    (!on.is_empty()).then(|| SCRIPT.replace("/*KURALLAR*/", &json!(on).to_string()))
}

/// Açık sayfadaki kuralları kaldırır.
pub const REMOVE: &str = "window.fetch[Symbol.for('tuy.sahte')]?.([])";

/// İsteğin gerçek yanıtını sayfanın çerezleriyle alır; sonuç `govde:` iletisiyle gelir.
pub fn ask_real(url: &str) -> String {
    format!(
        "((adres) => {{
           const kapi = window.ipc || window.webkit?.messageHandlers?.ipc;
           const yolla = (...deger) => kapi.postMessage('govde:' + JSON.stringify([adres, ...deger]));
           window.fetch(adres, {{ [Symbol.for('tuy.sahte')]: true }})
             .then(async (y) => {{ const metin = await y.text(); metin.length > 200000 ? yolla(0, 'Yanıt 200 KB sınırından büyük') : yolla(y.status, metin); }})
             .catch((hata) => yolla(0, String(hata)));
         }})({})",
        json!(url)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_form() {
        let rule = Rule::parse("POST :3000/giris 401 {\"hata\": \"parola yanlış\"}").unwrap();
        assert_eq!((rule.method.as_str(), rule.url.as_str(), rule.status), ("POST", ":3000/giris", 401));
        assert_eq!(rule.body, "{\"hata\": \"parola yanlış\"}");
        let rule = Rule::parse("/api/urun*  [1, 2]").unwrap();
        assert_eq!((rule.method.as_str(), rule.url.as_str(), rule.status, rule.body.as_str()), ("GET", "/api/urun*", 200, "[1, 2]"));
        assert_eq!(Rule::parse("/bos 204").unwrap().status, 204);
        assert!(Rule::parse("  ").is_none());
    }

    #[test]
    fn body_decides_the_type() {
        assert!(Rule::new("", "/", 200, 0, "{\"a\":1}").kind().starts_with("application/json"));
        assert!(Rule::new("", "/", 200, 0, " <p>").kind().starts_with("text/html"));
        assert!(Rule::new("", "/", 99, 0, "merhaba").kind().starts_with("text/plain"));
        assert_eq!(Rule::new("", "/a#b", 99, 0, "").status, 200);
    }

    #[test]
    fn only_active_rules_reach_the_page() {
        let mut rules = vec![Rule::new("get", "https://a.test/x", 200, 0, "</script>")];
        put(&mut rules, Rule::new("GET", "https://a.test/x", 500, 0, "yeni"));
        assert_eq!((rules.len(), rules[0].status), (1, 500));
        assert!(script(&rules).unwrap().contains(r#""govde":"yeni""#));
        rules[0].on = false;
        assert!(script(&rules).is_none());
    }
}
