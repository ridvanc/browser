//! Adres kutusunun listesi: Enter'ın yapacağı iş, açık sekmeler, bilinen sayfalar ve arama motorunun önerileri.

use crate::address::{self, Input};
use crate::catalog;
use crate::store::{self, Page};
use serde_json::{Value, json};

/// (ad, arama adresi, öneri adresi). Öneriler hepsinde aynı biçimdedir: `["yazılan", ["öneri", …]]`
pub const ENGINES: &[(&str, &str, &str)] = &[
    ("DuckDuckGo", "https://duckduckgo.com/?q=%s", "https://duckduckgo.com/ac/?type=list&q=%s"),
    ("Google", "https://www.google.com/search?q=%s", "https://suggestqueries.google.com/complete/search?client=firefox&ie=UTF-8&oe=UTF-8&q=%s"),
    ("Bing", "https://www.bing.com/search?q=%s", "https://api.bing.com/osjson.aspx?query=%s"),
    ("Brave", "https://search.brave.com/search?q=%s", "https://search.brave.com/api/suggest?q=%s"),
];

const TABS: usize = 3;
const PAGES: usize = 5;
const HINTS: usize = 4;

#[derive(Debug, PartialEq)]
pub struct Row {
    /// git, ara, sekme, imi, gecmis, oneri, komut
    pub kind: &'static str,
    pub title: String,
    pub detail: String,
    /// Seçilince `Desk::submit`e giden metin
    pub value: String,
}

impl Row {
    fn new(kind: &'static str, title: &str, detail: &str, value: &str) -> Row {
        Row { kind, title: title.to_string(), detail: detail.to_string(), value: value.to_string() }
    }

    pub fn json(&self) -> Value {
        json!([self.kind, self.title, self.detail, self.value])
    }
}

/// Arama motorunun adı; listede yoksa sitesinin adı.
pub fn engine_name(searches: &[(String, String)]) -> String {
    let template = searches.iter().find(|(name, _)| name.is_empty()).map(|(_, template)| template.as_str()).unwrap_or(ENGINES[0].1);
    let known = ENGINES.iter().find(|engine| address::host_of(engine.1) == address::host_of(template));
    known.map(|engine| engine.0.to_string()).unwrap_or(address::host_of(template).trim_start_matches("www.").to_string())
}

fn hint_template(searches: &[(String, String)], own: &str) -> String {
    if !own.is_empty() {
        return own.to_string();
    }
    let name = engine_name(searches);
    ENGINES.iter().find(|engine| engine.0 == name).map(|engine| engine.2.to_string()).unwrap_or_default()
}

/// Yazılan için sorulacak öneri adresi. Adres, komut, yol ya da belirteç olabilecek metin hiç yollanmaz.
pub fn hint_address(typed: &str, searches: &[(String, String)], own: &str) -> Option<String> {
    let typed = typed.trim();
    let length = typed.chars().count();
    if !(2..=60).contains(&length) || typed.starts_with("curl ") || typed.contains(['>', ':', '/', '\\', '@', '=', '{', '}', '"', '|', '$']) {
        return None;
    }
    // Uzun tek parça ya da rakamla harfin karıştığı parça: anahtar, kimlik, özet
    let secret = |word: &str| {
        let digits = word.chars().filter(|c| c.is_ascii_digit()).count();
        word.chars().count() > 24 || (word.len() >= 12 && digits >= 3 && digits < word.len())
    };
    if typed.split_whitespace().any(secret) {
        return None;
    }
    // Kendi kısaltmasıyla arama ("gh …") başka siteye gider
    let first = typed.split(' ').next().unwrap_or("");
    if typed.contains(' ') && searches.iter().any(|(name, _)| name == first) {
        return None;
    }
    let Input::Url(url) = address::interpret(typed, &[(String::new(), "ara:%s".to_string())]) else { return None };
    let query = url.strip_prefix("ara:")?;
    let template = hint_template(searches, own);
    (template.contains("%s") && template.starts_with("http")).then(|| template.replace("%s", query))
}

/// `["yazılan", ["öneri", …]]` ya da `[{"phrase": "öneri"}, …]`
pub fn read_hints(answer: &str) -> Vec<String> {
    let answer: Value = serde_json::from_str(answer).unwrap_or_default();
    let list = if answer[1].is_array() { &answer[1] } else { &answer };
    let text = |item: &Value| item.as_str().or(item["phrase"].as_str()).map(|text| text.trim().to_string());
    list.as_array().into_iter().flatten().filter_map(text).filter(|text| !text.is_empty() && text.chars().count() < 120).collect()
}

pub fn rows(typed: &str, searches: &[(String, String)], open: &[(u64, Page)], bookmarks: &[Page], history: &[Page], hints: &[String]) -> Vec<Row> {
    let text = typed.trim();
    if text.is_empty() {
        return Vec::new();
    }
    if text.starts_with('>') {
        let known = catalog::suggestions(typed, &[], &[], &[]);
        return known.iter().map(|(shown, value)| Row::new("komut", shown, "", value)).collect();
    }
    let mut rows = Vec::new();
    match address::interpret(text, searches) {
        Input::Url(url) => {
            let own = address::interpret(text, &[(String::new(), "ara:%s".to_string())]);
            let is_search = matches!(&own, Input::Url(own) if own.starts_with("ara:"));
            let keyword = text.split_once(' ').filter(|(first, _)| searches.iter().any(|(name, _)| name == first));
            rows.push(match (is_search, keyword) {
                (_, Some((_, query))) => Row::new("ara", query.trim(), &format!("{} içinde ara", address::host_of(&url)), text),
                (true, _) => Row::new("ara", text, &format!("{} ile ara", engine_name(searches)), text),
                (false, _) => Row::new("git", &url, "Adrese git", text),
            });
        }
        Input::Command(_) => rows.push(Row::new("komut", "Bu cURL isteğini API istemcisinde aç", "", text)),
        Input::Empty => {}
    }
    for (id, page) in store::suggest_tabs(text, open, TABS) {
        let name = if page.title.is_empty() { &page.url } else { &page.title };
        rows.push(Row::new("sekme", name, "Açık sekmeye geç", &format!("sekme:{id}")));
    }
    for page in store::suggest(text, bookmarks, history, PAGES) {
        let kind = if bookmarks.iter().any(|b| b.url == page.url) { "imi" } else { "gecmis" };
        let (title, detail) = if page.title.is_empty() { (&page.url, "") } else { (&page.title, page.url.as_str()) };
        rows.push(Row::new(kind, title, detail, &page.url));
    }
    let same = store::plain(text);
    for hint in hints.iter().filter(|hint| store::plain(hint) != same).take(HINTS) {
        // "example.com" gibi bir öneri de arama olarak gitsin diye değer hazır arama adresidir
        let template = searches.iter().find(|(name, _)| name.is_empty()).map(|(_, template)| template.as_str()).unwrap_or(ENGINES[0].1);
        rows.push(Row::new("oneri", hint, "", &address::fill(template, hint)));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn searches() -> Vec<(String, String)> {
        vec![(String::new(), "https://www.google.com/search?q=%s".to_string()), ("gh".to_string(), "https://github.com/search?q=%s".to_string())]
    }

    #[test]
    fn first_row_is_what_enter_does() {
        let first = |typed: &str| {
            let row = rows(typed, &searches(), &[], &[], &[], &[]).remove(0);
            (row.kind, row.title, row.detail)
        };
        let row = |kind, title: &str, detail: &str| (kind, title.to_string(), detail.to_string());
        assert_eq!(first("rust async"), row("ara", "rust async", "Google ile ara"));
        assert_eq!(first("gh webkit"), row("ara", "webkit", "github.com içinde ara"));
        assert_eq!(first(":3000/x"), row("git", "http://localhost:3000/x", "Adrese git"));
        assert_eq!(first(">ram").0, "komut");
        assert!(rows("  ", &searches(), &[], &[], &[], &[]).is_empty());
    }

    #[test]
    fn known_pages_come_before_hints() {
        let open = [(7, Page::new("https://rust.test/", "Rust sekmesi"))];
        let history = [Page::new("https://rust-lang.org/", "Rust"), Page::new("https://doc.rust-lang.org/", "")];
        let hints = ["rust".to_string(), "rust dili".to_string()];
        let found = rows("rust", &searches(), &open, &history[..1], &history, &hints);
        let kinds: Vec<&str> = found.iter().map(|row| row.kind).collect();
        assert_eq!(kinds, ["ara", "sekme", "imi", "gecmis", "oneri"]);
        assert_eq!(found[4].value, "https://www.google.com/search?q=rust%20dili");
    }

    #[test]
    fn one_page_of_two_users_is_offered_twice() {
        let page = |title: &str| Page::new("http://localhost:3000/panel", title);
        let open = [(7, page("Panel")), (8, page("Panel · admin")), (9, page("Panel"))];
        let found = rows("panel", &searches(), &open, &[], &[], &[]);
        assert_eq!(found[1..].iter().map(|row| row.value.as_str()).collect::<Vec<_>>(), ["sekme:7", "sekme:8"]);
        assert_eq!(rows("admin", &searches(), &open, &[], &[], &[])[1].value, "sekme:8");
    }

    #[test]
    fn only_plain_words_leave_the_computer() {
        let asked = |typed: &str| hint_address(typed, &searches(), "https://o.test/?q=%s").is_some();
        assert!(asked("rust async") && asked("hava durumu") && asked("windows 11 update"));
        for typed in [
            "a", ">ram", "github.com/x", "localhost:3000", "http://a", "kullanici@site.com", "gh webkit", "C:\\proje", "ANAHTAR=deger", "ghp_a1B2c3D4e5F6g7H8",
            "0123456789abcdef0123456789abcdef", "cokuzunvehicboslukicermeyenbirparcametin", "{\"a\":1}", "curl -H x", "github.com", "10.0.0.1",
        ] {
            assert!(!asked(typed), "{typed}");
        }
        assert!(hint_address("rust", &[(String::new(), "https://kendi.test/?q=%s".to_string())], "").is_none());
        assert!(hint_address("rust", &searches(), "").unwrap().starts_with("https://suggestqueries.google.com/"));
    }

    #[test]
    fn reads_both_answer_forms() {
        assert_eq!(read_hints(r#"["ru",["rust","ruby"]]"#), ["rust", "ruby"]);
        assert_eq!(read_hints(r#"[{"phrase":"rust"},{"phrase":""}]"#), ["rust"]);
        assert!(read_hints("<html>").is_empty() && read_hints("[]").is_empty());
    }
}
