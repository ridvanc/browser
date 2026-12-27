//! Başka tarayıcılardan yer imi alma: Chrome ailesinin kendi dosyası ve her tarayıcının dışa aktardığı HTML.

use crate::store::Page;
use serde_json::Value;
use std::path::{Path, PathBuf};

const OTHER: &str = "Diğer yer imleri";

/// Chrome ailesinin bu sistemdeki veri klasörleri, ev klasörüne göre.
#[cfg(windows)]
const HOMES: &[(&str, &str)] = &[
    ("Chrome", "AppData/Local/Google/Chrome/User Data"),
    ("Edge", "AppData/Local/Microsoft/Edge/User Data"),
    ("Brave", "AppData/Local/BraveSoftware/Brave-Browser/User Data"),
    ("Vivaldi", "AppData/Local/Vivaldi/User Data"),
];
#[cfg(target_os = "macos")]
const HOMES: &[(&str, &str)] = &[
    ("Chrome", "Library/Application Support/Google/Chrome"),
    ("Edge", "Library/Application Support/Microsoft Edge"),
    ("Brave", "Library/Application Support/BraveSoftware/Brave-Browser"),
    ("Vivaldi", "Library/Application Support/Vivaldi"),
];
#[cfg(target_os = "linux")]
const HOMES: &[(&str, &str)] = &[("Chrome", ".config/google-chrome"), ("Chromium", ".config/chromium"), ("Brave", ".config/BraveSoftware/Brave-Browser")];

/// Bu bilgisayardaki yer imi dosyaları: (tarayıcının adı, dosya). Profil birden çoksa adı da yazılır.
pub fn sources(home: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for (name, folder) in HOMES {
        let Ok(entries) = std::fs::read_dir(home.join(folder)) else { continue };
        let mut profiles: Vec<String> = entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|profile| profile == "Default" || profile.starts_with("Profile "))
            .filter(|profile| home.join(folder).join(profile).join("Bookmarks").is_file())
            .collect();
        profiles.sort();
        for profile in &profiles {
            let shown = if profiles.len() == 1 { name.to_string() } else { format!("{name} ({profile})") };
            found.push((shown, home.join(folder).join(profile).join("Bookmarks")));
        }
    }
    found
}

pub fn read(path: &Path) -> Result<Vec<Page>, String> {
    let text = std::fs::read(path).map_err(|error| format!("{} okunamadı: {error}", path.display()))?;
    let text = String::from_utf8_lossy(&text);
    let found = if text.trim_start().starts_with('{') { from_chrome(&text) } else { from_html(&text) };
    if found.is_empty() {
        return Err("Dosyada yer imi bulunamadı".to_string());
    }
    Ok(found)
}

fn wanted(url: &str) -> bool {
    ["http://", "https://", "file://"].iter().any(|scheme| url.starts_with(scheme))
}

/// Çubuktakiler klasörsüz gelir, ötekiler kendi klasörüyle: "İş/Belgeler".
fn from_chrome(text: &str) -> Vec<Page> {
    let all: Value = serde_json::from_str(text).unwrap_or_default();
    let mut found = Vec::new();
    for (root, folder) in [("bookmark_bar", ""), ("other", OTHER), ("synced", OTHER)] {
        collect(&all["roots"][root]["children"], folder, &mut found);
    }
    found
}

fn collect(children: &Value, folder: &str, found: &mut Vec<Page>) {
    for node in children.as_array().into_iter().flatten() {
        let (name, url) = (node["name"].as_str().unwrap_or("").trim(), node["url"].as_str().unwrap_or(""));
        if node["type"] == "folder" {
            collect(&node["children"], &inside(folder, name), found);
        } else if wanted(url) {
            found.push(Page { extra: folder.to_string(), ..Page::new(url, name) });
        }
    }
}

fn inside(folder: &str, name: &str) -> String {
    let name = name.replace('/', "∕");
    match (folder.is_empty(), name.is_empty()) {
        (_, true) => folder.to_string(),
        (true, _) => name,
        _ => format!("{folder}/{name}"),
    }
}

/// Tarayıcıların ortak dışa aktarma biçimi (Netscape Bookmark File).
fn from_html(text: &str) -> Vec<Page> {
    let mut found = Vec::new();
    let mut folders: Vec<String> = Vec::new();
    // Başlığı okunmuş, listesi henüz başlamamış klasör
    let mut heading = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        let Some(end) = rest.find('>') else { break };
        let (tag, after) = (&rest[..end], &rest[end + 1..]);
        let name = tag.split([' ', '\t', '\r', '\n']).next().unwrap_or("").to_ascii_lowercase();
        let inner = || unescape(after[..after.find('<').unwrap_or(after.len())].trim());
        match name.as_str() {
            "h3" => {
                // Çubuğun kendi klasörü Tüy'de de çubuktur
                let bar = tag.to_ascii_lowercase().contains("personal_toolbar_folder=\"true\"");
                heading = if bar { String::new() } else { inner() };
            }
            "dl" => {
                let parent = folders.last().cloned().unwrap_or_default();
                folders.push(inside(&parent, &std::mem::take(&mut heading)));
            }
            "/dl" => _ = folders.pop(),
            "a" => {
                let url = attribute(tag, "href").map(|url| unescape(&url)).unwrap_or_default();
                if wanted(&url) {
                    found.push(Page { extra: folders.last().cloned().unwrap_or_default(), ..Page::new(&url, &inner()) });
                }
            }
            _ => {}
        }
        rest = after;
    }
    found
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let start = tag.to_ascii_lowercase().find(&format!("{name}=\""))? + name.len() + 2;
    let value = tag.get(start..)?;
    Some(value[..value.find('"')?].to_string())
}

fn unescape(text: &str) -> String {
    let named = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'");
    named.replace("&amp;", "&")
}

/// Zaten olan adresler atlanır; eklenenlerin sayısı döner.
pub fn add(own: &mut Vec<Page>, new: Vec<Page>) -> usize {
    let mut known: std::collections::HashSet<String> = own.iter().map(|page| page.url.clone()).collect();
    let before = own.len();
    own.extend(new.into_iter().filter(|page| known.insert(page.url.clone())));
    own.len() - before
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(pages: &[Page]) -> Vec<(&str, &str, &str)> {
        pages.iter().map(|p| (p.extra.as_str(), p.title.as_str(), p.url.as_str())).collect()
    }

    #[test]
    fn reads_the_chrome_file() {
        let text = r#"{"checksum":"x","roots":{
          "bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
            {"type":"url","name":"GitHub","url":"https://github.com/"},
            {"type":"folder","name":"İş","children":[{"type":"url","name":"","url":"https://a.b/"},
              {"type":"folder","name":"C/D","children":[{"type":"url","name":"Derin","url":"http://c.d/"}]}]},
            {"type":"url","name":"betik","url":"javascript:alert(1)"},{"type":"url","name":"ayar","url":"chrome://settings"}]},
          "other":{"type":"folder","name":"Other","children":[{"type":"url","name":"Öteki","url":"https://e.f/"}]}}}"#;
        let found = from_chrome(text);
        assert_eq!(
            rows(&found),
            [("", "GitHub", "https://github.com/"), ("İş", "", "https://a.b/"), ("İş/C∕D", "Derin", "http://c.d/"), (OTHER, "Öteki", "https://e.f/")]
        );
        assert!(from_chrome("{bozuk").is_empty());
    }

    #[test]
    fn reads_the_exported_page() {
        let text = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<TITLE>Bookmarks</TITLE><H1>Bookmarks</H1>\n<DL><p>\n\
            <DT><H3 ADD_DATE=\"1\" PERSONAL_TOOLBAR_FOLDER=\"true\">Çubuk</H3>\n<DL><p>\n<DT><A HREF=\"https://a.b/?x=1&amp;y=2\" ICON=\"data:x\">A &amp; B</A>\n\
            <DT><H3>İş</H3><DL><p><DT><A HREF=\"https://c.d/\">C</A></DL><p></DL><p>\n<DT><A HREF=\"place:sort=8\">Akıllı</A><DT><A HREF=\"https://e.f/\">E</A></DL>";
        assert_eq!(rows(&from_html(text)), [("", "A & B", "https://a.b/?x=1&y=2"), ("İş", "C", "https://c.d/"), ("", "E", "https://e.f/")]);
        assert!(from_html("<a href=\"").is_empty() && from_html("< é <").is_empty());
    }

    #[test]
    fn known_ones_are_not_added_twice() {
        let mut own = vec![Page::new("https://a/", "Benim adım")];
        let new = ["https://a/", "https://b/", "https://b/"].map(|url| Page::new(url, "Yeni")).to_vec();
        assert_eq!(add(&mut own, new), 1);
        assert_eq!(rows(&own), [("", "Benim adım", "https://a/"), ("", "Yeni", "https://b/")]);
    }

    #[test]
    fn finds_every_profile() {
        let home = std::env::temp_dir().join(format!("tuy-yerimi-{}", std::process::id()));
        for profile in ["Default", "Profile 2", "Baska"] {
            let folder = home.join(HOMES[0].1).join(profile);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("Bookmarks"), "{}").unwrap();
        }
        let names: Vec<String> = sources(&home).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["Chrome (Default)", "Chrome (Profile 2)"]);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
