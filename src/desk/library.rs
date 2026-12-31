//! Tüy'ün kendi sayfaları (geçmiş, yer imleri, indirilenler, ayarlar), sağ tık menüleri ve tam ekran.
//! Hepsini arayüz görünümü çizer: açıkken ek süreç başlatmazlar.

use super::popup::{self, Entry as Row, item, item_if};
use super::*;
use std::rc::Rc;
use tao::window::Fullscreen;

pub struct Download {
    id: u64,
    /// İndiren sekme
    tab: u64,
    url: String,
    path: PathBuf,
    when: u64,
    /// iniyor, bitti, hata
    state: &'static str,
    bytes: u64,
    /// Bilinmiyorsa 0
    total: u64,
}

const DOWNLOADS: usize = 100;
/// Çubukta en çok bu kadar düğme çizilir, gerisi "»" menüsünde
const BAR: usize = 60;

/// Arayüzden değiştirilebilen ayarlar
const SETTINGS: &[&str] = &[
    "uyanik_sekme_siniri", "bosta_uyut_dakika", "ram_siniri_mb", "arka_planda_yukle", "ekran_karti", "engelleyici", "oturumu_geri_yukle", "koyu_tema",
    "yan_sekmeler", "yer_imi_cubugu", "arama_onerileri", "ara", "arayuz_rengi",
];

/// Açılınca çalışan dosyalar buradan başlatılmaz, klasörü gösterilir.
const RUNS: &[&str] = &[
    "exe", "msi", "msix", "appx", "bat", "cmd", "com", "scr", "pif", "ps1", "vbs", "vbe", "js", "jse", "wsf", "hta", "lnk", "reg", "jar", "cpl", "url",
    "app", "pkg", "dmg", "command", "tool", "terminal", "workflow", "scpt", "sh", "run", "appimage", "deb", "rpm", "desktop",
];

fn is_program(path: &std::path::Path) -> bool {
    let extension = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    extension.is_empty() || RUNS.contains(&extension.as_str())
}

impl Download {
    fn name(&self) -> String {
        self.path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
    }

    fn json(&self) -> Value {
        json!({
            "id": self.id, "ad": self.name(), "yer": address::host_of(&self.url), "adres": self.url, "zaman": self.when, "durum": self.state,
            "bayt": self.bytes, "toplam": self.total, "var": self.state == "iniyor" || self.path.exists(), "program": is_program(&self.path),
        })
    }
}

/// Çubuktaki klasörün menüsü; "İş/Belgeler" ikinci düzeyde açılır.
fn folder_rows(bookmarks: &[Entry], folder: &str) -> Vec<Row> {
    let inside = format!("{folder}/");
    let mut rows: Vec<Row> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for page in bookmarks {
        if let Some(child) = page.extra.strip_prefix(&inside).map(|rest| rest.split('/').next().unwrap_or(rest)) {
            if !seen.contains(&child) {
                seen.push(child);
                rows.push(Row::Folder(child.to_string(), folder_rows(bookmarks, &format!("{inside}{child}"))));
            }
        } else if page.extra == folder {
            rows.push(item(if page.title.is_empty() { short(&page.url) } else { &page.title }, &format!("git {}", page.url)));
        }
    }
    rows
}

/// Çubuğun düğmeleri: [ad, adres] ya da klasörse [ad, null]
fn bar(bookmarks: &[Entry]) -> Vec<Value> {
    let mut seen: Vec<&str> = Vec::new();
    let mut buttons = Vec::new();
    for page in bookmarks {
        if page.extra.is_empty() {
            buttons.push(json!([if page.title.is_empty() { short(&page.url) } else { &page.title }, page.url]));
            continue;
        }
        let folder = page.extra.split('/').next().unwrap_or("");
        if !seen.contains(&folder) {
            seen.push(folder);
            buttons.push(json!([folder, null]));
        }
    }
    buttons
}

fn page_name(url: &str) -> &str {
    url.trim_start_matches("tuy:")
}

impl Desk {
    // --- Kendi sayfalarımız ---

    pub fn open_own(&mut self, url: &str) {
        let open = self.tabs.iter().find(|t| t.url == url).map(|t| t.id);
        match (open, self.current()) {
            (Some(id), _) => self.select(id),
            (None, Some(tab)) if tab.url.is_empty() => self.load(tab.id, url),
            _ => _ = self.open(url),
        }
        self.show_own();
    }

    /// Açık olan kendi sayfamızın içeriğini yeniden yollar.
    pub fn show_own(&mut self) {
        let Some(url) = self.current().map(|t| t.url.clone()).filter(|url| address::OWN_PAGES.contains(&url.as_str())) else { return };
        let rows = |pages: &mut dyn Iterator<Item = &Entry>| pages.map(|p| json!([p.url, p.title, p.extra])).collect::<Vec<_>>();
        match page_name(&url) {
            "gecmis" => self.tell_ui("gecmis", &json!(rows(&mut self.history.iter().rev()))),
            "yer-imleri" => {
                self.sources = import::sources(&store::home());
                let sources: Vec<&String> = self.sources.iter().map(|(name, _)| name).collect();
                self.tell_ui("imler", &json!({ "imler": rows(&mut self.bookmarks.iter()), "kaynaklar": sources }));
            }
            "indirilenler" => self.show_downloads(),
            _ => self.show_settings(),
        }
    }

    pub fn own_kind(url: &str) -> bool {
        address::OWN_PAGES.contains(&url)
    }

    pub fn own_name(url: &str) -> Option<&'static str> {
        match page_name(url) {
            _ if !Desk::own_kind(url) => None,
            "gecmis" => Some("Geçmiş"),
            "yer-imleri" => Some("Yer imleri"),
            "indirilenler" => Some("İndirilenler"),
            _ => Some("Ayarlar"),
        }
    }

    /// Arayüzün kendi sayfalarından gelenler. Tanımadığına `false` der.
    pub fn library_said(&mut self, name: &str, parts: &[Value]) -> bool {
        let text = |i: usize| parts.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let number = |i: usize| parts.get(i).and_then(|v| v.as_u64()).unwrap_or(0);
        let flag = |i: usize| parts.get(i).and_then(|v| v.as_bool()).unwrap_or(false);
        match name {
            "yonetim" => self.show_own(),
            "gecmis-sil" => {
                self.history.retain(|page| page.url != text(1));
                self.history_changed = true;
                self.show_own();
            }
            "tarama-sil" => self.clear_browsing(flag(1), flag(2), flag(3)),
            "imi-yaz" => self.write_bookmark(&text(1), &text(2), &text(3), &text(4)),
            "imi-sil" => self.change_bookmarks(|all| all.retain(|page| page.url != text(1))),
            "klasor-sil" => {
                let (folder, inside) = (text(1), format!("{}/", text(1)));
                self.change_bookmarks(|all| all.retain(|page| page.extra != folder && !page.extra.starts_with(&inside)));
            }
            "imi-al" => match parts.get(1).and_then(|v| v.as_u64()).and_then(|at| self.sources.get(at as usize)) {
                Some((_, path)) => self.import_bookmarks(path.clone()),
                None => self.choose_bookmarks(),
            },
            "imi-menu" => self.bookmark_menu(&text(1)),
            "klasor" => {
                let rows = folder_rows(&self.bookmarks, &text(1));
                self.show_menu(rows);
            }
            // Çubuğa sığmayanlar: görünen son düğmeden sonrası
            "cubuk-gerisi" => {
                let hidden: Vec<Row> = bar(&self.bookmarks)
                    .iter()
                    .skip(number(1) as usize)
                    .map(|button| match (button[0].as_str().unwrap_or(""), button[1].as_str()) {
                        (title, Some(url)) => item(title, &format!("git {url}")),
                        (folder, None) => Row::Folder(folder.to_string(), folder_rows(&self.bookmarks, folder)),
                    })
                    .collect();
                self.show_menu(hidden);
            }
            "indirme" => self.download_action(&text(1), number(2)),
            "ayar" => self.change_setting(&text(1), &text(2)),
            "sekme-menu" => self.tab_menu(number(1)),
            "ag-menu" => self.net_menu(number(1)),
            "tasi" => {
                let Some(from) = self.tabs.iter().position(|t| t.id == number(1)) else { return true };
                let tab = self.tabs.remove(from);
                self.tabs.insert((number(2) as usize).min(self.tabs.len()), tab);
                self.keep_together(number(1));
            }
            _ => return false,
        }
        true
    }

    // --- Sağ tık menüleri ---

    fn show_menu(&mut self, rows: Vec<Row>) {
        if rows.is_empty() {
            return;
        }
        self.menu = popup::show(&self.window, &rows);
        self.menu_rows = rows;
    }

    fn tab_menu(&mut self, id: u64) {
        let Some(at) = self.tabs.iter().position(|t| t.id == id) else { return };
        let tab = &self.tabs[at];
        let (site, awake) = (!is_native(&tab.url), tab.page.is_some());
        let run = |name: &str| format!("sekme-is {name} {id}");
        let mut rows = vec![item("Yeni sekme", "yeni"), Row::Line];
        if site {
            rows.push(item("Yenile", &run("yenile")));
        }
        rows.push(match self.partner() {
            Some(other) if other == id || self.active == id => item("Bölmeyi kaldır", "bol"),
            _ if self.active == id => item("Ekranı böl", "bol"),
            _ => item("Yanımda aç (ekranı böl)", &run("yanina")),
        });
        rows.push(item("Sekmeyi çoğalt", &run("cogalt")));
        rows.push(self.user_row(id));
        if site {
            rows.push(item_if(awake && !self.is_visible(id), "Uyut (belleği boşalt)", &run("uyut")));
            rows.push(item(if tab.keep_awake { "Uyutulabilsin" } else { "Hiç uyutma" }, &run("uyanik")));
        }
        rows.extend([
            Row::Line,
            item("Sekmeyi kapat", &run("kapat")),
            item_if(self.tabs.len() > 1, "Diğer sekmeleri kapat", &run("oteki")),
            item_if(at + 1 < self.tabs.len(), if self.side { "Alttaki sekmeleri kapat" } else { "Sağdaki sekmeleri kapat" }, &run("sag")),
            Row::Line,
            item_if(!self.closed.is_empty(), "Kapatılan sekmeyi aç", "geri-al"),
        ]);
        self.show_menu(rows);
    }

    /// `>sekme-is kapat 5`
    pub fn tab_action(&mut self, argument: &str) {
        let (action, id) = argument.split_once(' ').unwrap_or((argument, ""));
        let id = id.parse::<u64>().unwrap_or(self.active);
        let Some(at) = self.tabs.iter().position(|t| t.id == id) else { return };
        match action {
            "yenile" => match &self.tabs[at].page {
                Some(page) => page.reload(false),
                None => self.select(id),
            },
            "cogalt" => {
                let (url, title, scroll, text) = (self.tabs[at].url.clone(), self.tabs[at].title.clone(), self.tabs[at].scroll, self.tabs[at].text.clone());
                let copy = self.add(&url, &title, id, self.tabs[at].user);
                if let Some(tab) = self.tab(copy) {
                    (tab.scroll, tab.text) = (scroll, text);
                }
                self.select(copy);
            }
            "yanina" => self.open_beside(id),
            "kullanici-adi" => {
                self.select(id);
                self.rename_user("");
            }
            "kullanici-sil" => self.remove_user(id, ""),
            "uyut" if !self.is_visible(id) => {
                self.sleep(id);
                self.soon(1200);
            }
            "uyanik" => self.tabs[at].keep_awake = !self.tabs[at].keep_awake,
            "kapat" => self.close(id),
            "oteki" | "sag" => {
                // Önce kalacak sekmeye geçilir: aradaki sekmeler tek tek uyanmasın
                if self.active != id {
                    self.select(id);
                }
                let first = if action == "sag" { at + 1 } else { 0 };
                let leaving: Vec<u64> = self.tabs[first..].iter().map(|t| t.id).filter(|other| *other != id).collect();
                leaving.into_iter().for_each(|other| self.close(other));
            }
            _ => {
                if let Some(who) = action.strip_prefix("kullanici:") {
                    self.open_as(id, who);
                }
            }
        }
    }

    fn net_menu(&mut self, n: u64) {
        let Some(request) = self.net().and_then(|log| log.request(n)) else { return };
        let run = |name: &str| format!("ag-is {name} {n}");
        let mut rows = vec![
            item("API istemcisinde aç", &run("api")),
            item("Tekrar gönder", &run("tekrar")),
            Row::Line,
            item("cURL olarak kopyala", &run("curl")),
            item("Adresi kopyala", &run("adres")),
            Row::Line,
            item("Sahte yanıt ver", &run("sahte")),
        ];
        if request.method == "GET" {
            rows.push(item("Yeni sekmede aç", &run("sekme")));
        }
        self.show_menu(rows);
    }

    fn bookmark_menu(&mut self, url: &str) {
        self.show_menu(vec![
            item("Aç", &format!("git {url}")),
            item("Yeni sekmede aç", &format!("yeni {url}")),
            Row::Line,
            item("Düzenle…", &format!("yer-imleri {url}")),
            item("Sil", &format!("yer-imi-sil {url}")),
        ]);
    }

    // --- Yer imleri ---

    pub fn change_bookmarks<T>(&mut self, change: impl FnOnce(&mut Vec<Entry>) -> T) -> T {
        let result = store::change_bookmarks(&self.paths.bookmarks(), &mut self.bookmarks, change);
        self.show_own();
        result
    }

    /// `old` boşsa yeni kayıttır.
    fn write_bookmark(&mut self, old: &str, url: &str, title: &str, folder: &str) {
        let url = match address::interpret(url, &[]) {
            Input::Url(found) if url.contains("://") || !found.starts_with("https://duckduckgo.com/?q=") => found,
            _ => return self.note("Bu bir adres değil", 4),
        };
        let folder = folder.split('/').map(|part| part.trim()).filter(|part| !part.is_empty()).collect::<Vec<_>>().join("/");
        let page = Entry { extra: folder, ..Entry::new(&url, title.trim()) };
        self.change_bookmarks(|all| {
            let at = all.iter().position(|b| b.url == old);
            all.retain(|b| b.url != old && b.url != url);
            all.insert(at.unwrap_or(all.len()).min(all.len()), page);
        });
    }

    /// Adres verilirse o kaydın düzenleme alanı açılır.
    pub fn open_bookmarks(&mut self, url: &str) {
        self.open_own("tuy:yer-imleri");
        if !url.is_empty() {
            self.push();
            self.tell_ui("imiDuzenle", &json!(url));
        }
    }

    /// `>yer-imi-al`: bulunan tek tarayıcıdan hemen alır, birden çoksa sayfasını açar.
    pub fn bring_bookmarks(&mut self, argument: &str) {
        if !argument.is_empty() {
            return self.import_bookmarks(store::from_home(argument));
        }
        self.sources = import::sources(&store::home());
        match self.sources.as_slice() {
            [(_, only)] => self.import_bookmarks(only.clone()),
            [] => {
                self.open_bookmarks("");
                self.note("Bu bilgisayarda Chrome, Edge ya da Brave yer imi bulunamadı. Tarayıcından HTML olarak dışa aktarıp dosyayı seç", 9);
            }
            _ => {
                self.open_bookmarks("");
                self.note("Hangi tarayıcıdan alınacağını seç", 5);
            }
        }
    }

    pub fn import_bookmarks(&mut self, path: PathBuf) {
        match import::read(&path) {
            Ok(found) => {
                let all = found.len();
                let added = self.change_bookmarks(|all| import::add(all, found));
                // Alınanlar hemen görünsün
                if added > 0 && !self.settings.bookmark_bar {
                    self.change_setting("yer_imi_cubugu", "evet");
                }
                let rest = if added < all { format!(", {} tanesi zaten vardı", all - added) } else { String::new() };
                self.note(&format!("{added} yer imi alındı{rest}"), 7);
            }
            Err(error) => self.note(&format!("Yer imleri alınamadı: {error}"), 8),
        }
    }

    fn choose_bookmarks(&mut self) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let choice = rfd::AsyncFileDialog::new().set_title("Yer imi dosyasını seç").add_filter("HTML", &["html", "htm"]).set_parent(&self.window).pick_file();
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                if let Some(file) = pollster::block_on(choice) {
                    let _ = proxy.send_event(Event::Bookmarks(file.path().to_path_buf()));
                }
            });
        }
        #[cfg(target_os = "linux")]
        self.note("Dosyanın yolunu yaz: >yer-imi-al ~/Downloads/bookmarks.html", 6);
    }

    pub fn bar_state(&self) -> Value {
        if !self.settings.bookmark_bar || self.bookmarks.is_empty() {
            return Value::Null;
        }
        bar(&self.bookmarks).into_iter().take(BAR).collect()
    }

    // --- İndirilenler ---

    pub fn load_downloads(paths: &Paths) -> Vec<Download> {
        let saved = store::parse_pages(&store::load(&paths.downloads()));
        let old = saved.into_iter().enumerate().map(|(i, page)| Download {
            // Bu oturumda inenlerin numarası 1000'den başlar
            id: i as u64 + 1,
            tab: 0,
            path: PathBuf::from(&page.url),
            url: page.title,
            when: page.extra.parse::<u64>().unwrap_or(0),
            state: "bitti",
            bytes: std::fs::metadata(&page.url).map(|m| m.len()).unwrap_or(0),
            total: 0,
        });
        old.take(DOWNLOADS).collect()
    }

    /// Bu sekmenin (kapanmış olabilir) süren indirmesi var mı?
    pub fn is_downloading(&self, tab: u64) -> bool {
        self.downloads.iter().any(|d| d.state == "iniyor" && d.tab == tab)
    }

    pub fn has_downloads(&self) -> bool {
        self.downloads.iter().any(|d| d.state == "iniyor")
    }

    /// Sekmesiyle işi biten görünümü siler. İndirmesi sürüyorsa boşaltıp bitene kadar saklar:
    /// WebView2 görünümle birlikte indirmeyi de keser, WKWebView bittiğini bildirmez.
    pub fn let_go(&mut self, tab: u64, mut page: Page) {
        if self.is_downloading(tab) {
            page.show(false);
            page.load("about:blank");
            self.finishing.push((tab, page));
        }
    }

    pub fn download_started(&mut self, tab: u64, url: String, path: PathBuf) {
        let id = self.downloads.iter().map(|d| d.id).max().unwrap_or(0).max(999) + 1;
        self.downloads.insert(0, Download { id, tab, url: url.clone(), path, when: now(), state: "iniyor", bytes: 0, total: 0 });
        self.downloads.truncate(DOWNLOADS);
        self.history.retain(|page| page.url != url || !page.title.is_empty());
        // Yalnızca indirmek için açılmış sekme boş kalmasın
        let opened_for_it = self.tabs.iter().find(|t| t.url == url && !t.had_page && now().saturating_sub(t.created) < 60).map(|t| t.id);
        if let Some(id) = opened_for_it.filter(|_| self.tabs.len() > 1) {
            self.close(id);
            self.closed.pop();
        }
        self.note_with(&format!("İndiriliyor: {}", self.downloads[0].name()), 5, &[]);
        self.watch_downloads();
    }

    fn watch_downloads(&self) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(700));
            let _ = proxy.send_event(Event::DownloadTick);
        });
    }

    /// Sayfa yerine dosya indiren sekme eski sayfasında kalır: adresi ve adı da ona döner.
    fn back_from_downloads(&mut self) {
        for tab in &mut self.tabs {
            let Some(page) = tab.page.as_ref().filter(|_| self.downloads.iter().any(|d| d.url == tab.url)) else { continue };
            let Ok(shown) = page.view.url() else { continue };
            if shown == tab.url || !shown.starts_with("http") {
                continue;
            }
            self.history.retain(|page| page.url != tab.url || !page.title.is_empty());
            tab.title = self.history.iter().find(|page| page.url == shown).map(|page| page.title.clone()).unwrap_or_default();
            tab.url = shown;
            tab.loading = false;
        }
    }

    /// İnen dosyaların boyutlarını tazeler.
    pub fn download_tick(&mut self) {
        self.back_from_downloads();
        let mut running = false;
        for download in self.downloads.iter_mut().filter(|d| d.state == "iniyor") {
            running = true;
            if let Some((bytes, total)) = page::download_progress(&download.url, &download.path) {
                (download.bytes, download.total) = (bytes, total);
            }
        }
        if running {
            self.watch_downloads();
            if self.current().is_some_and(|t| t.url == "tuy:indirilenler") {
                self.show_downloads();
            }
        }
    }

    pub fn download_done(&mut self, url: &str, done: bool) {
        // Aynı adres iki kez iniyorsa önce başlayan
        let Some(download) = self.downloads.iter_mut().rev().find(|d| d.state == "iniyor" && d.url == url) else { return };
        download.state = if done { "bitti" } else { "hata" };
        download.bytes = std::fs::metadata(&download.path).map(|m| m.len()).unwrap_or(download.bytes);
        let (id, name, program) = (download.id, download.name(), is_program(&download.path));
        if done {
            let mut actions = vec![("Klasörde göster", format!("indirme goster {id}"))];
            if !program {
                actions.insert(0, ("Aç", format!("indirme ac {id}")));
            }
            self.note_with(&format!("İndirildi: {name}"), 10, &actions);
        } else {
            self.note_with(&format!("İndirilemedi: {name}"), 8, &[("İndirilenler", "indirilenler".to_string())]);
        }
        self.save_downloads();
        let mut finishing = std::mem::take(&mut self.finishing);
        finishing.retain(|(tab, _)| self.is_downloading(*tab));
        self.finishing = finishing;
        self.show_own();
    }

    fn save_downloads(&self) {
        if self.private {
            return;
        }
        let done = self.downloads.iter().filter(|d| d.state == "bitti");
        let pages: Vec<Entry> = done.map(|d| Entry { extra: d.when.to_string(), ..Entry::new(&d.path.to_string_lossy(), &d.url) }).collect();
        store::save(&self.paths.downloads(), &store::format_pages(&pages));
    }

    pub fn show_downloads(&self) {
        self.tell_ui("indirilenler", &self.downloads.iter().map(|d| d.json()).collect::<Value>());
    }

    /// Araç çubuğundaki düğme: bu oturumda indirme olduysa [süren, yüzde]
    pub fn download_state(&self) -> Value {
        let recent: Vec<&Download> = self.downloads.iter().filter(|d| d.id > 999).collect();
        if recent.is_empty() {
            return Value::Null;
        }
        let running: Vec<&&Download> = recent.iter().filter(|d| d.state == "iniyor").collect();
        let (bytes, total) = running.iter().fold((0, 0), |sum, d| (sum.0 + d.bytes, sum.1 + d.total));
        let known = !running.is_empty() && running.iter().all(|d| d.total > 0);
        json!([running.len(), known.then(|| bytes * 100 / total.max(1))])
    }

    pub fn download_action(&mut self, action: &str, id: u64) {
        let Some(at) = self.downloads.iter().position(|d| d.id == id) else { return };
        let path = self.downloads[at].path.clone();
        match action {
            "ac" if !is_program(&path) => system::open_external(&path.to_string_lossy()),
            "ac" | "goster" => system::reveal(&path),
            "adres" => {
                self.copy(&self.downloads[at].url.clone());
                self.note("Adres panoya kopyalandı", 3);
            }
            "iptal" => {
                if !page::cancel_download(&self.downloads[at].url) {
                    self.note("Bu sistemde süren indirme durdurulamıyor", 5);
                }
            }
            // Dosyaya dokunmaz
            "sil" if self.downloads[at].state != "iniyor" => {
                self.downloads.remove(at);
                self.save_downloads();
            }
            _ => {}
        }
        self.show_own();
    }

    // --- Tarama verileri ---

    fn clear_browsing(&mut self, history: bool, cookies: bool, downloads: bool) {
        if history {
            self.history.clear();
            self.closed.clear();
            self.history_changed = true;
            self.save();
        }
        if downloads {
            self.downloads.retain(|d| d.state == "iniyor");
            self.save_downloads();
        }
        if cookies {
            if let Err(error) = self.clear_everyone() {
                return self.note(&format!("Çerezler silinemedi: {error}"), 8);
            }
        }
        self.show_own();
        self.note(if cookies { "Silindi. Açık sayfalardan çıkış yapmak için onları yenile" } else { "Silindi" }, 6);
    }

    // --- Ayarlar ---

    pub fn show_settings(&self) {
        let s = &self.settings;
        let search = s.searches.iter().find(|(name, _)| name.is_empty()).map(|(_, template)| template.as_str()).unwrap_or(omnibox::ENGINES[0].1);
        let engines: Vec<Value> = omnibox::ENGINES.iter().map(|engine| json!([engine.0, engine.1])).collect();
        self.tell_ui(
            "ayarlar",
            &json!({
                "ara": search, "motorlar": engines, "arama_onerileri": s.hints, "oturumu_geri_yukle": s.restore_session, "koyu_tema": s.dark, "arayuz_rengi": s.color,
                "yer_imi_cubugu": s.bookmark_bar, "yan_sekmeler": s.side_tabs, "engelleyici": s.blocker, "ekran_karti": s.card, "arka_planda_yukle": s.load_in_background,
                "uyanik_sekme_siniri": s.limits.max_awake, "bosta_uyut_dakika": s.limits.idle_secs / 60, "ram_siniri_mb": s.limits.ram_mb,
                "surum": env!("CARGO_PKG_VERSION"), "motor": wry::webview_version().unwrap_or_default(),
            }),
        );
    }

    pub fn change_setting(&mut self, key: &str, value: &str) {
        if !SETTINGS.contains(&key) || (key == "ara" && !value.contains("%s")) {
            return;
        }
        let path = self.paths.settings();
        // Harfleri çözülemeyen dosyanın üstüne yazılmaz: açıklamaları ve adresleri bozulur
        let old = match store::read(&path) {
            Ok(text) if text.contains('\u{fffd}') => Err("UTF-8 olarak kaydedilmemiş".to_string()),
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.to_string()),
            other => Ok(other.unwrap_or_default()),
        };
        let text = match old {
            Ok(old) => store::put_setting(&old, key, value),
            Err(reason) => {
                self.show_own();
                return self.note(&format!("Ayar dosyası okunamadı, değişiklik kaydedilmedi: {reason}"), 8);
            }
        };
        store::save(&path, &text);
        self.apply(store::parse_settings(&text));
        self.show_own();
    }

    /// Yeni ayarları açık pencereye uygular.
    fn apply(&mut self, new: Settings) {
        let old = std::mem::replace(&mut self.settings, new);
        let (dark, blocker) = (self.settings.dark, self.settings.blocker);
        if old.side_tabs != self.settings.side_tabs {
            self.side = self.settings.side_tabs;
        }
        if old.dark != dark {
            self.host.dark = dark;
            self.suggest = None;
            self.window.set_theme(Some(if dark { Theme::Dark } else { Theme::Light }));
            let _ = self.ui.set_background_color(if dark { (0x18, 0x1b, 0x21, 255) } else { (0xe8, 0xea, 0xef, 255) });
            #[cfg(windows)]
            {
                use wry::WebViewExtWindows;
                let theme = if dark { wry::Theme::Dark } else { wry::Theme::Light };
                for view in self.tabs.iter().filter_map(|t| t.page.as_ref()).map(|page| &page.view).chain([&self.ui]) {
                    let _ = view.set_theme(theme);
                }
            }
        }
        if old.blocker != blocker {
            let domains = blocker::domains(&[blocker::BUILT_IN, &store::load(&self.paths.blocklist())]);
            #[cfg(target_os = "macos")]
            if blocker {
                page::mac::compile_rules(&blocker::rules(&domains), &self.proxy);
            }
            self.host.domains = Rc::new(if blocker { domains } else { Vec::new() });
            for tab in &self.tabs {
                tab.page.iter().for_each(|page| page.set_blocker(blocker && tab.blocker));
            }
            self.note(if blocker { "Engelleyici açık. Açık sekmelerde yenileyince geçerli olur" } else { "Engelleyici kapalı" }, 5);
        }
        if old.card != self.settings.card {
            self.note("Tüy'ü yeniden başlatınca geçerli olur", 5);
        }
    }

    // --- Tam ekran ---

    pub fn toggle_full(&mut self) {
        // macOS'te pencerenin kendi yeşil düğmesiyle de çıkılabilir
        self.full_window = if cfg!(target_os = "macos") { self.window.fullscreen().is_none() } else { !self.full_window };
        self.update_full();
        if self.full_window && !cfg!(target_os = "macos") {
            self.note("Tam ekran. Çıkmak için F11", 4);
        }
    }

    /// Sayfadaki video ya da oyun tam ekran istedi ya da bıraktı.
    pub fn page_full(&mut self, id: u64, on: bool) {
        match on {
            true if id == self.active => self.full_page = id,
            false if id == self.full_page => self.full_page = 0,
            _ => return,
        }
        self.update_full();
    }

    pub fn update_full(&mut self) {
        let on = self.is_full();
        if on != self.window.fullscreen().is_some() {
            self.window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
        }
    }

    pub fn is_full(&self) -> bool {
        self.full_window || self.full_page != 0
    }

    // --- Adres kutusu ---

    pub fn typed(&mut self, text: &str) {
        use std::sync::atomic::Ordering;
        self.typed = text.to_string();
        let start = store::plain(text.trim());
        self.hints.retain(|hint| store::plain(hint).starts_with(&start));
        self.show_rows();
        let turn = self.typing.fetch_add(1, Ordering::Relaxed) + 1;
        if self.private || !self.settings.hints {
            return;
        }
        let Some(address) = omnibox::hint_address(text, &self.settings.searches, &self.settings.hint_template) else { return };
        let (latest, proxy) = (self.typing.clone(), self.proxy.clone());
        std::thread::spawn(move || {
            // Her harfte değil, kısa bir duraklamada sorulur
            std::thread::sleep(Duration::from_millis(180));
            if latest.load(Ordering::Relaxed) != turn {
                return;
            }
            let hints = http::read(&address).map(|answer| omnibox::read_hints(&answer)).unwrap_or_default();
            if !hints.is_empty() && latest.load(Ordering::Relaxed) == turn {
                let _ = proxy.send_event(Event::Hints(turn, hints));
            }
        });
    }

    /// Sekme değişti: yazılan öncekine aitti, yolda olan öneriler de artık gösterilmez
    pub fn forget_typed(&mut self) {
        self.typing.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.typed.clear();
        self.hints.clear();
        self.rows.clear();
    }

    pub fn hints_came(&mut self, turn: u64, hints: Vec<String>) {
        if self.typing.load(std::sync::atomic::Ordering::Relaxed) == turn {
            self.hints = hints;
            self.show_rows();
        }
    }

    fn show_rows(&mut self) {
        let open: Vec<(u64, Entry)> =
            self.tabs.iter().filter(|t| t.id != self.active && !is_native(&t.url)).map(|t| (t.id, Entry::new(&t.url, &self.users.mark(t.user, &t.title)))).collect();
        let mut rows = omnibox::rows(&self.typed, &self.settings.searches, &open, &self.bookmarks, &self.history, &self.hints);
        rows.retain(|row| row.kind != "komut" || !MISSING.contains(&row.value.trim_start_matches('>').trim()));
        let rows: Vec<Value> = rows.iter().map(|row| row.json()).collect();
        let done = store::complete(self.typed.trim_start(), &self.bookmarks, &self.history);
        self.tell_ui("oneriler", &json!({ "yazilan": self.typed, "tamam": done, "satirlar": rows }));
        self.rows = rows;
    }

    /// `tuy --durum` için
    pub fn library_state(&self) -> Value {
        let titles = |rows: &[Row]| -> Vec<Value> {
            rows.iter()
                .filter_map(|row| match row {
                    Row::Item(title, _, on) => Some(json!([title, on])),
                    Row::Folder(title, inside) => Some(json!([title, inside.len()])),
                    Row::Line => None,
                })
                .collect()
        };
        json!({
            "gecmis": self.history.len(), "yer_imleri": self.bookmarks.iter().map(|b| json!([b.url, b.title, b.extra])).collect::<Vec<_>>(),
            "indirilenler": self.downloads.iter().map(|d| json!([d.name(), d.state, d.bytes])).collect::<Vec<_>>(),
            "menu": titles(&self.menu_rows), "oneriler": self.rows, "tam": self.is_full(), "koyu": self.settings.dark, "cubuk": self.bar_state(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> Vec<Entry> {
        [("https://a/", "A", ""), ("https://b/", "B", "İş"), ("https://c/", "", "İş/Belge"), ("https://d/", "D", "İş/Belge/Eski"), ("https://e/", "E", "Ev")]
            .map(|(url, title, folder)| Entry { extra: folder.to_string(), ..Entry::new(url, title) })
            .to_vec()
    }

    #[test]
    fn bar_shows_folders_once() {
        assert_eq!(json!(bar(&saved())), json!([["A", "https://a/"], ["İş", null], ["Ev", null]]));
    }

    #[test]
    fn folders_open_inside_folders() {
        let old = Row::Folder("Eski".to_string(), vec![item("D", "git https://d/")]);
        let inner = Row::Folder("Belge".to_string(), vec![item("c", "git https://c/"), old]);
        assert_eq!(folder_rows(&saved(), "İş"), [item("B", "git https://b/"), inner]);
        assert!(folder_rows(&saved(), "Yok").is_empty());
    }

    #[test]
    fn programs_are_not_started_from_the_list() {
        let program = |name: &str| is_program(std::path::Path::new(name));
        assert!(program("kur.EXE") && program("a.pdf.bat") && program("adsiz") && program("x.dmg"));
        assert!(!program("rapor.pdf") && !program("resim.png") && !program("arsiv.tar.gz"));
    }
}
