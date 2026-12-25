//! Şifreleri kaydetme, doldurma ve başka tarayıcıdan alma. Saklama ve eşleştirme `vault` içindedir.

use super::vault::{self, Book, Login};
use super::*;

/// Kaydedilsin mi diye sorulan bilgi
pub struct Question {
    login: Login,
    asked: Instant,
}

/// Yanıtlanmayan soru bu kadar sonra düşer, şifre bellekte kalmaz.
const QUESTION_LIFE: Duration = Duration::from_secs(300);
/// Kopyalanan şifre panodan bu kadar sonra silinir.
const CLIPBOARD_LIFE: Duration = Duration::from_secs(60);
/// Giriş düğmesinden bu kadar sonrasına dek sayfa değişirse giriş yapılmış sayılır.
const CANDIDATE_LIFE: Duration = Duration::from_secs(15);
const LARGEST_IMPORT: u64 = 20 * 1024 * 1024;

/// Kullanıcıya gösterilen hali. Şifresiz bağlantı görünsün diye "http://" yalnızca bu makinede atılır.
pub fn shown(site: &str) -> &str {
    let host = if address::is_loopback(address::host_of(site)) { site.trim_start_matches("http://") } else { site };
    host.trim_start_matches("https://").trim_start_matches("www.")
}

impl Desk {
    /// Kendiliğinden yapılan okumalar. Sistem anahtarı vermezse, kullanıcı şifrelere kendisi dokunana dek yeniden sorulmaz.
    pub fn quiet_book(&mut self) -> Option<Book> {
        if !self.vault.exists() {
            return Some(Book::default());
        }
        if self.vault_refused {
            return None;
        }
        match self.vault.read() {
            Ok(book) => Some(book),
            Err(error) => {
                self.vault_refused = true;
                self.note(&error, 8);
                None
            }
        }
    }

    /// Kullanıcının istediği işlemler. Hata olursa söyler.
    pub fn change_book<T>(&mut self, change: impl FnOnce(&mut Book) -> T) -> Option<T> {
        self.vault_refused = false;
        match self.vault.change(change) {
            Ok(answer) => {
                self.find_logins();
                Some(answer)
            }
            Err(error) => {
                self.note(&error, 10);
                None
            }
        }
    }

    fn read_book(&mut self) -> Result<Book, String> {
        self.vault_refused = false;
        self.vault.read()
    }

    /// Giriş formu görünen sekmelerde kullanılabilecek kullanıcı adlarını bulur.
    fn find_logins(&mut self) {
        if !self.tabs.iter().any(|t| t.logins.is_some()) {
            return;
        }
        let Some(book) = self.quiet_book() else { return };
        for tab in self.tabs.iter_mut().filter(|t| t.logins.is_some()) {
            let site = vault::site_of(&tab.url).unwrap_or_default();
            tab.logins = Some(book.offers(&site).iter().map(|login| login.user.clone()).collect());
        }
    }

    /// Sayfadaki `giris.js` yazdı. `url` iletinin geldiği sayfadır ve motordan gelir, metin ise güvenilmezdir:
    /// sayfa en fazla kendi sitesi için yanlış bir soru sordurabilir.
    pub fn login_said(&mut self, id: u64, url: &str, text: &str) {
        let Some(site) = vault::site_of(url) else { return };
        let Some(tab) = self.tab(id).filter(|t| t.page.is_some()) else { return };
        if text == "giris" {
            tab.logins = Some(Vec::new());
            self.find_logins();
            return;
        }
        let (kind, text) = text.split_once(':').unwrap_or((text, ""));
        if kind == "alan" {
            return self.field_said(id, &site, text);
        }
        let said: Value = serde_json::from_str(text).unwrap_or_default();
        let part = |i: usize| said[i].as_str().unwrap_or("").to_string();
        let login = Login { site, user: part(0).trim().to_string(), password: part(1) };
        if kind == "aday" {
            tab.candidate = Some(Question { login, asked: Instant::now() });
            return;
        }
        tab.candidate = None;
        self.ask_to_save(login);
    }

    /// Sayfa değişti: az önce giriş düğmesine basıldıysa bilgi kaydedilsin mi diye sorulur.
    pub fn login_went_through(&mut self, id: u64) {
        let candidate = self.tab(id).and_then(|tab| tab.candidate.take());
        if let Some(Question { login, .. }) = candidate.filter(|c| c.asked.elapsed() < CANDIDATE_LIFE) {
            self.ask_to_save(login);
        }
    }

    pub fn ask_to_save(&mut self, mut login: Login) {
        if self.private || login.password.is_empty() || self.question.as_ref().is_some_and(|q| q.login == login) {
            return;
        }
        let Some(book) = self.quiet_book() else { return };
        // Ad alanı olmayan şifre değiştirme sayfası: sitede tek hesap varsa odur
        if let ("", [only]) = (login.user.as_str(), &book.of(&login.site)[..]) {
            login.user = only.user.clone();
        }
        if book.logins.iter().any(|old| old.site == login.site && old.user.is_empty() && old.password == login.password) && !login.user.is_empty() {
            self.change_book(|book| book.name(&login.site, &login.user, &login.password));
            return;
        }
        let Some(changed) = book.question(&login.site, &login.user, &login.password) else { return };
        self.tell_ui("sifreSor", &json!([shown(&login.site), login.user, changed]));
        self.question = Some(Question { login, asked: Instant::now() });
    }

    /// "kaydet", "asla" ya da "hayir". Kullanıcı adı soruda düzeltilmiş olabilir.
    pub fn answer_question(&mut self, answer: &str, user: Option<&str>) {
        self.tell_ui("sifreSor", &json!(null));
        let Some(Question { mut login, .. }) = self.question.take() else { return };
        let name = shown(&login.site).to_string();
        match answer {
            "kaydet" => {
                if let Some(user) = user {
                    login.user = user.trim().to_string();
                }
                if self.change_book(|book| book.put(login)).is_some() {
                    self.note(&format!("{name} şifresi kaydedildi"), 4);
                }
            }
            "asla" => {
                if self.change_book(|book| book.never.push(login.site)).is_some() {
                    self.note(&format!("{name} için bir daha sorulmayacak"), 4);
                }
            }
            _ => {}
        }
    }

    pub fn forget_old_question(&mut self) {
        if self.question.as_ref().is_some_and(|q| q.asked.elapsed() > QUESTION_LIFE) {
            self.answer_question("hayir", None);
        }
        for tab in &mut self.tabs {
            tab.candidate.take_if(|c| c.asked.elapsed() > CANDIDATE_LIFE);
        }
    }

    /// `chosen`: kaydın sitesi ve kullanıcı adı. Verilmediyse ve hangisi olduğu belli değilse seçmek için panel açılır.
    pub fn fill_login(&mut self, chosen: Option<(&str, &str)>) {
        // Adres görünümün kendisinden alınır: sekmede yazan eski kalmış olabilir
        let Some(site) = self.current_page().and_then(|page| page.view.url().ok()).and_then(|url| vault::site_of(&url)) else {
            self.note("Önce şifresini dolduracağın siteyi aç", 5);
            return;
        };
        let book = match self.read_book() {
            Ok(book) => book,
            Err(error) => return self.note(&error, 10),
        };
        // Yazılabilecek kayıtlar burada yeniden bulunur: seçim, sayfa değiştikten sonra gelmiş olabilir
        let offers = book.offers(&site);
        let known: Vec<&Login> = match chosen {
            Some((from, user)) => offers.iter().copied().filter(|login| login.site == from && login.user == user).collect(),
            None => book.of(&site),
        };
        match known[..] {
            [] if chosen.is_none() && !offers.is_empty() => self.tell_ui("sifreAc", &json!(null)),
            [] => self.note(&format!("{} için kayıtlı şifre yok", shown(&site)), 5),
            [login] => {
                if let Some(page) = self.current_page() {
                    let proxy = self.proxy.clone();
                    page.ask(&vault::fill(&site, login), move |answer| {
                        let text = match answer.trim_matches('"') {
                            "sa" | "s" => return,
                            "a" => "Kullanıcı adı yazıldı. Şifre adımına geçince yeniden doldur",
                            _ => "Bu sayfada giriş alanı bulunamadı",
                        };
                        let _ = proxy.send_event(Event::Note(text.to_string(), 6));
                    });
                    self.focus();
                }
            }
            _ => self.tell_ui("sifreAc", &json!(null)),
        }
    }

    /// Paneldeki liste. Şifrelerin kendisi gönderilmez.
    pub fn show_logins(&mut self) {
        let site = self.current().and_then(|t| vault::site_of(&t.url)).unwrap_or_default();
        let (book, error) = match self.read_book() {
            Ok(book) => (book, None),
            Err(error) => (Book::default(), Some(error)),
        };
        let here = book.offers(&site);
        let rows: Vec<Value> = book.logins.iter().map(|login| json!([login.site, login.user, here.contains(&login)])).collect();
        let file = self.imported.as_ref().and_then(|path| path.file_name()).map(|name| name.to_string_lossy().to_string());
        self.tell_ui("sifreler", &json!({ "kayitlar": rows, "sorma": book.never, "hata": error, "dosya": file, "sonuc": self.import_result }));
    }

    /// Paneldeki düğmeler: "goster", "kopyala", "ad-kopyala", "sil"
    pub fn login_action(&mut self, action: &str, site: &str, user: &str) {
        if action == "sil" {
            self.change_book(|book| book.logins.retain(|login| login.site != site || login.user != user));
            return self.show_logins();
        }
        let login = match self.read_book() {
            Ok(book) => book.find(site, user).cloned(),
            Err(error) => return self.note(&error, 10),
        };
        let Some(login) = login else { return self.show_logins() };
        match action {
            "goster" => self.tell_ui("sifreGoster", &json!([login.site, login.user, login.password])),
            "ad-kopyala" => {
                self.copy(&login.user);
                self.note("Kullanıcı adı kopyalandı", 3);
            }
            "kopyala" => self.copy_secret(login.password),
            _ => {}
        }
    }

    pub fn ask_again(&mut self, site: &str) {
        self.change_book(|book| book.never.retain(|other| other != site));
        self.show_logins();
    }

    /// Pano geçmişine girmez ve bir dakika sonra silinir.
    fn copy_secret(&mut self, secret: String) {
        let done = super::clipboard().and_then(|mut board| {
            let set = board.set();
            #[cfg(target_os = "macos")]
            let set = arboard::SetExtApple::exclude_from_history(set);
            #[cfg(windows)]
            let set = arboard::SetExtWindows::exclude_from_cloud(arboard::SetExtWindows::exclude_from_history(set));
            set.text(secret.clone())
        });
        if let Err(error) = done {
            return self.note(&format!("Panoya yazılamadı: {error}"), 5);
        }
        self.copied = Some((secret, Instant::now()));
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(CLIPBOARD_LIFE);
            let _ = proxy.send_event(Event::ForgetCopied);
        });
        self.note("Şifre kopyalandı, bir dakika sonra panodan silinecek", 5);
    }

    /// Bu arada başka şey kopyalandıysa panoya dokunulmaz.
    pub fn forget_copied(&mut self, now: bool) {
        // Sonradan kopyalanan şifrenin kendi süresi var
        if !now && self.copied.as_ref().is_some_and(|(_, when)| when.elapsed() + Duration::from_secs(1) < CLIPBOARD_LIFE) {
            return;
        }
        let Some((secret, _)) = self.copied.take() else { return };
        if let Ok(mut board) = super::clipboard() {
            if board.get_text().is_ok_and(|text| text == secret) {
                let _ = board.clear();
            }
        }
    }

    // --- Chrome'dan alma ---

    pub fn choose_import(&mut self) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let choice = rfd::AsyncFileDialog::new().set_title("Şifre dosyasını seç").add_filter("CSV", &["csv"]).set_parent(&self.window).pick_file();
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                if let Some(file) = pollster::block_on(choice) {
                    let _ = proxy.send_event(Event::Import(file.path().to_path_buf()));
                }
            });
        }
        #[cfg(target_os = "linux")]
        self.note("Dosyanın yolunu yaz: >sifre-al ~/Downloads/sifreler.csv", 6);
    }

    pub fn import_logins(&mut self, path: PathBuf) {
        match self.import(&path) {
            Ok(result) => {
                self.import_result = result;
                self.imported = Some(path);
            }
            Err(error) => self.note(&format!("Şifreler alınamadı: {error}"), 10),
        }
        self.tell_ui("sifreAc", &json!(null));
        self.show_logins();
    }

    fn import(&mut self, path: &std::path::Path) -> Result<String, String> {
        let size = std::fs::metadata(path).map_err(|error| error.to_string())?.len();
        if size > LARGEST_IMPORT {
            return Err("dosya çok büyük".to_string());
        }
        let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
        let text = String::from_utf8(bytes).map_err(|_| "dosya UTF-8 değil")?;
        let rows = vault::from_csv(&text)?;
        self.vault_refused = false;
        let done = self.vault.change(|book| book.import(rows))?;
        self.find_logins();
        let mut parts = vec![format!("{} şifre alındı.", done.added)];
        if done.same > 0 {
            parts.push(format!("{} tanesi zaten vardı.", done.same));
        }
        if done.different > 0 {
            parts.push(format!("{} tanesinin Tüy'de başka şifresi vardı, Tüy'deki kaldı.", done.different));
        }
        if done.skipped > 0 {
            parts.push(format!("{} satır atlandı: şifresiz ya da telefon uygulamasına ait.", done.skipped));
        }
        Ok(parts.join(" "))
    }

    /// Yalnızca az önce içe aktarılan dosyayı siler.
    pub fn delete_imported(&mut self) {
        let Some(path) = self.imported.take() else { return };
        match std::fs::remove_file(&path) {
            Ok(()) => self.import_result = "Dosya silindi.".to_string(),
            Err(error) => {
                self.note(&format!("Dosya silinemedi, kendin sil: {} ({error})", path.display()), 12);
                self.imported = Some(path);
            }
        }
        self.show_logins();
    }

    /// `--durum` için; site ve kullanıcı adları yazılmaz.
    pub fn login_state(&self) -> Value {
        json!({
            "sayfada": self.current().and_then(|t| t.logins.as_ref()).map(Vec::len),
            "soru": self.question.is_some(),
            "dosya": self.imported.is_some(),
            "oneri": self.suggestion_state(),
        })
    }
}
