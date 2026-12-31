//! API istemcisinin kayıtlı istekleri ve ortam değişkenleri. Bellekte tutulmaz, gerektikçe dosyadan okunur.

use crate::curl::Request;
use crate::store;
use serde_json::{Value, json};

#[derive(Debug, Default, PartialEq)]
pub struct Saved {
    /// Değişkenleri kullanılan ortam; boşsa yalnızca ortak olanlar geçerlidir
    pub environment: String,
    pub requests: Vec<(String, Request)>,
}

impl Saved {
    /// Dosya bozuksa hata döner ki üstüne yazılıp içindekiler kaybolmasın.
    pub fn parse(text: &str) -> Result<Saved, String> {
        if text.trim().is_empty() {
            return Ok(Saved::default());
        }
        let all: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
        let text = |value: &Value| value.as_str().unwrap_or("").to_string();
        let requests = all["istekler"].as_array().ok_or("\"istekler\" listesi yok")?.iter().map(|one| {
            let request = Request { method: text(&one["yontem"]), url: text(&one["adres"]), headers: text(&one["basliklar"]), body: text(&one["govde"]) };
            (text(&one["ad"]), request)
        });
        Ok(Saved { environment: text(&all["ortam"]), requests: requests.collect() })
    }

    pub fn format(&self) -> String {
        let requests: Vec<Value> = self
            .requests
            .iter()
            .map(|(name, r)| json!({ "ad": name, "yontem": r.method, "adres": r.url, "basliklar": r.headers, "govde": r.body }))
            .collect();
        serde_json::to_string_pretty(&json!({ "ortam": self.environment, "istekler": requests })).unwrap_or_default() + "\n"
    }

    /// Aynı adlı istek varsa yerinde değişir.
    pub fn put(&mut self, name: &str, request: Request) {
        match self.requests.iter_mut().find(|(other, _)| other == name) {
            Some((_, old)) => *old = request,
            None => self.requests.push((name.to_string(), request)),
        }
    }

    /// Tam adıyla, yoksa adının başıyla; büyük küçük ve Türkçe harf fark etmez.
    pub fn find(&self, name: &str) -> Option<&(String, Request)> {
        let name = store::plain(name);
        let by = |test: &dyn Fn(&str) -> bool| self.requests.iter().find(|(other, _)| test(&store::plain(other)));
        by(&|other| other == name).or_else(|| by(&|other| !name.is_empty() && other.starts_with(&name)))
    }
}

/// Değişken dosyasındaki `[ortam]` başlıkları, yazılış sırasıyla.
pub fn environments(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for name in text.lines().filter_map(heading) {
        if !name.is_empty() && !all.iter().any(|other| other == name) {
            all.push(name.to_string());
        }
    }
    all
}

fn heading(line: &str) -> Option<&str> {
    Some(line.trim().strip_prefix('[')?.strip_suffix(']')?.trim())
}

/// `ad = değer` satırları. İlk başlıktan öncekiler her ortamda geçerlidir; ortamınki onları ezer.
pub fn variables(text: &str, environment: &str) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = Vec::new();
    let mut section = "";
    for line in text.lines().filter(|line| !line.trim_start().starts_with('#')) {
        if let Some(name) = heading(line) {
            section = name;
        } else if let (true, Some((name, value))) = (section.is_empty() || section == environment, line.split_once('=')) {
            let name = name.trim();
            all.retain(|(other, _)| other != name);
            all.push((name.to_string(), value.trim().to_string()));
        }
    }
    all
}

/// `{{ad}}` yerlerini doldurur. Tanımsız olanın adını hata olarak verir: yarım istek gönderilmesin.
pub fn expand(request: &Request, variables: &[(String, String)]) -> Result<Request, String> {
    let fill = |text: &str| fill(text, variables);
    Ok(Request { method: request.method.clone(), url: fill(&request.url)?, headers: fill(&request.headers)?, body: fill(&request.body)? })
}

fn fill(text: &str, variables: &[(String, String)]) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let name = rest[2..].split_once("}}").map(|(name, _)| name);
        // Ada benzemeyen `{{`, gövdenin kendi yazısıdır
        match name.filter(|name| !name.trim().is_empty() && name.trim().chars().all(|c| c.is_alphanumeric() || "_-.".contains(c))) {
            Some(name) => {
                let value = variables.iter().find(|(other, _)| other == name.trim()).ok_or(name.trim())?;
                out.push_str(&value.1);
                rest = &rest[name.len() + 4..];
            }
            None => {
                out.push_str("{{");
                rest = &rest[2..];
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "ortak = 1\nkok = http://yedek\n\n[yerel]\nkok = http://localhost:3000\n# kok = eski\n[canlı]\nkok=https://a.test?x=1\n";

    fn request(url: &str, body: &str) -> Request {
        Request { method: "POST".into(), url: url.into(), headers: "X: {{ ortak }}".into(), body: body.into() }
    }

    #[test]
    fn saved_requests_round_trip_and_broken_files_are_refused() {
        let mut saved = Saved { environment: "yerel".into(), ..Default::default() };
        saved.put("Giriş", request("{{kok}}/giris", "# satır\n\"tırnak\""));
        saved.put("Çıkış", request(":3000/cikis", ""));
        saved.put("Giriş", request("{{kok}}/v2/giris", ""));
        assert_eq!(Saved::parse(&saved.format()), Ok(saved));
        assert_eq!(Saved::parse(" \n"), Ok(Saved::default()));
        assert!(Saved::parse("{\"istekler\": [").is_err());
        assert!(Saved::parse("{}").is_err());
    }

    #[test]
    fn requests_are_found_by_name_then_by_its_start() {
        let mut saved = Saved::default();
        saved.put("Sepeti sil", request("/1", ""));
        saved.put("Sepet", request("/2", ""));
        assert_eq!(saved.find("sepet").unwrap().1.url, "/2");
        assert_eq!(saved.find("SEPETİ").map(|r| r.1.url.as_str()).or(saved.find("sepeti s").map(|r| r.1.url.as_str())), Some("/1"));
        assert!(saved.find("").is_none() && saved.find("yok").is_none());
    }

    #[test]
    fn environment_overrides_shared_variables() {
        assert_eq!(environments(FILE), ["yerel", "canlı"]);
        let url = |environment| expand(&request("{{kok}}/a", ""), &variables(FILE, environment)).unwrap().url;
        assert_eq!(url("yerel"), "http://localhost:3000/a");
        assert_eq!(url("canlı"), "https://a.test?x=1/a");
        assert_eq!(url(""), "http://yedek/a");
    }

    #[test]
    fn only_names_are_filled_and_missing_ones_stop_the_request() {
        let all = variables(FILE, "yerel");
        let body = "{\"a\":{\"b\":{{ortak}}}} {{#if x}} {{";
        let filled = expand(&request("/", body), &all).unwrap();
        assert_eq!(filled.body, "{\"a\":{\"b\":1}} {{#if x}} {{");
        assert_eq!(filled.headers, "X: 1");
        assert_eq!(expand(&request("{{yok}}/", ""), &all), Err("yok".to_string()));
    }
}
