//! Diskte duran her şey: ayarlar, yer imleri, geçmiş, oturum. Hepsi elle düzenlenebilir düz metin.

use crate::sleep::Limits;
use std::fs;
use std::path::PathBuf;

const HISTORY_LIMIT: usize = 2000;

pub const DEFAULT_SETTINGS: &str = include_str!("../assets/ayarlar.conf");

#[derive(Debug, Clone)]
pub struct Settings {
    pub limits: Limits,
    /// Tek bir sayfanın bellek sınırı; yaklaşınca WebKit önbelleklerini boşaltır
    pub page_mb: u32,
    pub load_in_background: bool,
    pub blocker: bool,
    pub gpu: bool,
    pub sandbox: bool,
    pub restore_session: bool,
    pub dark: bool,
    /// Sekmeler üstte değil solda
    pub side_tabs: bool,
    pub searches: Vec<(String, String)>,
}

pub fn parse_settings(text: &str) -> Settings {
    let mut s = Settings {
        limits: Limits { max_awake: 3, idle_secs: 300, ram_mb: 700 },
        page_mb: 300,
        load_in_background: false,
        blocker: true,
        gpu: false,
        sandbox: true,
        restore_session: true,
        dark: true,
        side_tabs: false,
        searches: Vec::new(),
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let (key, value) = (key.trim(), value.trim());
        if key == "ara" {
            set_search(&mut s.searches, "", value);
            continue;
        }
        if let Some(name) = key.strip_prefix("ara.") {
            set_search(&mut s.searches, name, value);
            continue;
        }
        let yes = value == "evet";
        let number = value.parse::<u64>();
        match (key, number) {
            ("uyanik_sekme_siniri", Ok(n)) => s.limits.max_awake = n.clamp(1, 1000) as usize,
            ("bosta_uyut_dakika", Ok(n)) => s.limits.idle_secs = n.min(100_000) * 60,
            ("ram_siniri_mb", Ok(n)) => s.limits.ram_mb = n,
            // WebKit'in düzgün çalışabildiği aralık
            ("sayfa_siniri_mb", Ok(n)) => s.page_mb = n.clamp(100, 16_000) as u32,
            ("arka_planda_yukle", _) => s.load_in_background = yes,
            ("engelleyici", _) => s.blocker = yes,
            ("gpu", _) => s.gpu = yes,
            ("korumali_alan", _) => s.sandbox = yes,
            ("oturumu_geri_yukle", _) => s.restore_session = yes,
            ("koyu_tema", _) => s.dark = yes,
            ("yan_sekmeler", _) => s.side_tabs = yes,
            _ => {}
        }
    }
    s
}

fn set_search(searches: &mut Vec<(String, String)>, name: &str, template: &str) {
    if !template.contains("%s") {
        return;
    }
    searches.retain(|(existing, _)| existing != name);
    searches.push((name.to_string(), template.to_string()));
}

/// Adres + başlık. Dosyada satır başına `adres<TAB>başlık`.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub url: String,
    pub title: String,
}

pub fn parse_pages(text: &str) -> Vec<Page> {
    let mut pages = Vec::new();
    for line in text.lines() {
        let (url, title) = line.split_once('\t').unwrap_or((line, ""));
        if !url.trim().is_empty() {
            pages.push(Page { url: url.trim().to_string(), title: title.trim().to_string() });
        }
    }
    pages
}

pub fn format_pages(pages: &[Page]) -> String {
    let mut out = String::new();
    for page in pages {
        out.push_str(&clean(&page.url));
        out.push('\t');
        out.push_str(&clean(&page.title));
        out.push('\n');
    }
    out
}

fn clean(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

/// Ziyareti geçmişin sonuna taşır; en yeni en sondadır.
pub fn visit(history: &mut Vec<Page>, url: &str, title: &str) {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    let mut title = title.to_string();
    if let Some(i) = history.iter().rposition(|page| page.url == url) {
        let old = history.remove(i);
        if title.is_empty() {
            title = old.title;
        }
    }
    history.push(Page { url: url.to_string(), title });
    if history.len() > HISTORY_LIMIT {
        let extra = history.len() - HISTORY_LIMIT;
        history.drain(..extra);
    }
}

/// Yazılana uyan adresler: önce yer imleri, sonra en yeni ziyaretler.
/// Her kelime adreste ya da başlıkta geçmelidir.
pub fn suggest(typed: &str, bookmarks: &[Page], history: &[Page], limit: usize) -> Vec<Page> {
    let typed = typed.trim().to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    let mut found: Vec<Page> = Vec::new();
    if words.is_empty() || typed.starts_with('>') {
        return found;
    }
    // İlk turda ana makine adı yazılanla başlayanlar, ikincide geri kalanlar
    for prefix_round in [true, false] {
        for page in bookmarks.iter().chain(history.iter().rev()) {
            if found.len() >= limit {
                return found;
            }
            let host = crate::address::host_of(&page.url).to_lowercase();
            let host = host.strip_prefix("www.").unwrap_or(host.as_str());
            if prefix_round && !host.starts_with(typed.as_str()) {
                continue;
            }
            let text = format!("{} {}", page.url, page.title).to_lowercase();
            let hit = words.iter().all(|word| text.contains(*word));
            if hit && !found.iter().any(|p| p.url == page.url) {
                found.push(page.clone());
            }
        }
    }
    found
}

pub struct Paths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl Paths {
    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn find() -> Paths {
        Paths {
            config: base("XDG_CONFIG_HOME", ".config").join("tuy"),
            data: base("XDG_DATA_HOME", ".local/share").join("tuy"),
            cache: base("XDG_CACHE_HOME", ".cache").join("tuy"),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn find() -> Paths {
        // Boş değişken adı: bu klasörlerin ortam değişkeni yoktur
        let data = base("", "Library/Application Support").join("Tuy");
        Paths { config: data.clone(), data, cache: base("", "Library/Caches").join("Tuy") }
    }

    #[cfg(windows)]
    pub fn find() -> Paths {
        let local = base("LOCALAPPDATA", "AppData/Local").join("Tuy");
        Paths { config: base("APPDATA", "AppData/Roaming").join("Tuy"), data: local.clone(), cache: local.join("onbellek") }
    }

    pub fn create(&self) {
        for dir in [&self.config, &self.data, &self.cache] {
            if let Err(error) = fs::create_dir_all(dir) {
                eprintln!("tuy: {} oluşturulamadı: {error}", dir.display());
            }
            // Çerezleri, geçmişi ve kayıtlı API isteğini başka kullanıcılar okuyamasın
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
            }
        }
        let settings = self.settings();
        if !settings.exists() {
            save(&settings, DEFAULT_SETTINGS);
        }
    }

    pub fn settings(&self) -> PathBuf {
        self.config.join("ayarlar.conf")
    }
    pub fn blocklist(&self) -> PathBuf {
        self.config.join("engelle.txt")
    }
    pub fn bookmarks(&self) -> PathBuf {
        self.data.join("yer-imleri.tsv")
    }
    pub fn history(&self) -> PathBuf {
        self.data.join("gecmis.tsv")
    }
    pub fn notes(&self) -> PathBuf {
        self.data.join("notlar.txt")
    }
    /// API istemcisindeki son istek, cURL komutu olarak
    pub fn request(&self) -> PathBuf {
        self.data.join("son-istek.sh")
    }
    #[cfg(not(gtk))]
    pub fn saved_requests(&self) -> PathBuf {
        self.data.join("istekler.json")
    }
    #[cfg(not(gtk))]
    pub fn variables(&self) -> PathBuf {
        self.data.join("degiskenler.txt")
    }
    pub fn session(&self) -> PathBuf {
        self.data.join("oturum.tsv")
    }
}

fn base(variable: &str, fallback: &str) -> PathBuf {
    match std::env::var(variable) {
        Ok(dir) if PathBuf::from(&dir).is_absolute() => PathBuf::from(dir),
        _ => home().join(fallback),
    }
}

pub fn home() -> PathBuf {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var(name).map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir())
}

pub fn load(path: &PathBuf) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// Önce yan dosyaya yazar: yarıda kesilse bile eski dosya bozulmaz.
pub fn save(path: &PathBuf, text: &str) {
    let temporary = path.with_extension("yeni");
    let result = fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = result {
        eprintln!("tuy: {} yazılamadı: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(url: &str, title: &str) -> Page {
        Page { url: url.to_string(), title: title.to_string() }
    }

    #[test]
    fn default_file_matches_built_in_defaults() {
        let from_file = parse_settings(DEFAULT_SETTINGS);
        let built_in = parse_settings("");
        assert_eq!(from_file.limits.max_awake, built_in.limits.max_awake);
        assert_eq!(from_file.limits.idle_secs, built_in.limits.idle_secs);
        assert_eq!(from_file.limits.ram_mb, built_in.limits.ram_mb);
        assert_eq!(from_file.page_mb, built_in.page_mb);
        assert_eq!(from_file.load_in_background, built_in.load_in_background);
        assert_eq!(from_file.blocker, built_in.blocker);
        assert_eq!(from_file.gpu, built_in.gpu);
        assert_eq!(from_file.sandbox, built_in.sandbox);
        assert_eq!(from_file.restore_session, built_in.restore_session);
        assert_eq!(from_file.dark, built_in.dark);
        assert_eq!(from_file.side_tabs, built_in.side_tabs);
        assert!(from_file.searches.iter().any(|(name, _)| name == "gh"));
        assert!(from_file.searches.iter().any(|(name, _)| name.is_empty()));
    }

    #[test]
    fn reads_and_clamps_settings() {
        let s = parse_settings("uyanik_sekme_siniri = 0\nsayfa_siniri_mb=5\n# x = 1\ngpu = evet\nara.x = https://x/%s\nara.y = yanlis\nbozuk\nram_siniri_mb = abc");
        assert_eq!(s.limits.max_awake, 1);
        assert_eq!(s.page_mb, 100);
        assert!(s.gpu);
        assert_eq!(s.limits.ram_mb, 700);
        assert_eq!(s.searches, vec![("x".to_string(), "https://x/%s".to_string())]);
    }

    #[test]
    fn pages_round_trip() {
        let pages = vec![page("https://a.b/", "Bir\tiki\nüç"), page("https://c.d/", "")];
        let back = parse_pages(&format_pages(&pages));
        assert_eq!(back, vec![page("https://a.b/", "Bir iki üç"), page("https://c.d/", "")]);
    }

    #[test]
    fn history_moves_and_limits() {
        let mut history = Vec::new();
        visit(&mut history, "https://a/", "A");
        visit(&mut history, "https://b/", "B");
        visit(&mut history, "https://a/", "");
        visit(&mut history, "about:blank", "");
        assert_eq!(history, vec![page("https://b/", "B"), page("https://a/", "A")]);
        for i in 0..HISTORY_LIMIT + 5 {
            visit(&mut history, &format!("https://x/{i}"), "");
        }
        assert_eq!(history.len(), HISTORY_LIMIT);
    }

    #[test]
    fn suggestions() {
        let bookmarks = vec![page("https://docs.rs/", "Docs.rs")];
        let history = vec![
            page("https://github.com/a", "a deposu"),
            page("https://www.gitlab.com/", "GitLab"),
            page("https://x.y/git", "git notları"),
        ];
        let urls = |typed: &str| -> Vec<String> {
            suggest(typed, &bookmarks, &history, 8).into_iter().map(|p| p.url).collect()
        };
        assert_eq!(urls("git"), vec!["https://www.gitlab.com/", "https://github.com/a", "https://x.y/git"]);
        assert_eq!(urls("DOCS"), vec!["https://docs.rs/"]);
        assert_eq!(urls("github depo"), vec!["https://github.com/a"]);
        assert!(urls(">ram").is_empty());
        assert!(urls(" ").is_empty());
    }
}
