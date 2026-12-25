//! Kayıtlı şifreler. Hepsi tek bir şifreli dosyada durur (XChaCha20-Poly1305); anahtarı işletim sistemi saklar:
//! macOS'te Anahtar Zinciri, Windows'ta oturuma bağlı DPAPI. Bellekte yalnızca anahtar tutulur.

use crate::address;
use chacha20poly1305::aead::{Aead, Generate, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Dosyanın başı; biçim değişirse sayı artar
const MAGIC: &[u8] = b"TUY1";
const NONCE: usize = 24;

#[derive(Debug, Clone, PartialEq)]
pub struct Login {
    /// `https://ornek.com`, varsayılandan farklıysa portuyla
    pub site: String,
    pub user: String,
    pub password: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Book {
    pub logins: Vec<Login>,
    /// Şifresinin kaydı bir daha sorulmayacak siteler
    pub never: Vec<String>,
}

/// İçe aktarmanın sonucu
#[derive(Debug, Default, PartialEq)]
pub struct Import {
    pub added: usize,
    pub same: usize,
    /// Tüy'de başka şifresi olan kayıtlar; Tüy'deki kalır
    pub different: usize,
    /// Şifresi olmayan ya da site yerine uygulamaya ait satırlar
    pub skipped: usize,
}

/// Adresin şifrelerde kullanılan hali. Şifre yalnızca http(s) sitelerine aittir.
pub fn site_of(url: &str) -> Option<String> {
    let url = url.trim();
    let (scheme, _) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let (host, port) = (address::host_of(url).to_lowercase(), address::port_of(url));
    if host.is_empty() || host.contains(|c: char| c.is_whitespace() || c == '\\') {
        return None;
    }
    let usual = if scheme == "http" { 80 } else { 443 };
    Some(match port.filter(|port| *port != usual) {
        Some(port) => format!("{scheme}://{host}:{port}"),
        None => format!("{scheme}://{host}"),
    })
}

/// `saved` sitesinin şifresi `page` sitesine yazılabilir mi? Baştaki "www." ve http'den https'e geçiş dışında
/// aynı olmalıdır; alt alan adları ayrı sitedir. https şifresi http'ye hiç yazılmaz.
fn belongs(saved: &str, page: &str) -> bool {
    let split = |site: &str| {
        let (scheme, host) = site.split_once("://").unwrap_or(("", site));
        (scheme.to_string(), host.strip_prefix("www.").unwrap_or(host).to_string())
    };
    let ((from, saved), (to, page)) = (split(saved), split(page));
    saved == page && !saved.is_empty() && (from == to || (from == "http" && to == "https"))
}

/// Aynı kuruluşun öteki alan adı mı (`giris.ornek.com` ile `ornek.com`)? Bu kayıtlar yalnızca önerilir: hangi siteye
/// ait oldukları gösterilir, kullanıcı seçmeden yazılmaz. Ortak barındırma adları (`a.github.io`) ayrı sayılır.
fn akin(saved: &str, page: &str) -> bool {
    let split = |site: &str| {
        let (scheme, host) = site.split_once("://")?;
        let (host, port) = host.split_once(':').unwrap_or((host, ""));
        let domain = psl::domain(host.as_bytes()).filter(|domain| domain.suffix().is_known())?;
        let domain = std::str::from_utf8(domain.as_bytes()).ok()?.to_string();
        host.parse::<std::net::Ipv4Addr>().is_err().then(|| (scheme.to_string(), domain, port.to_string()))
    };
    let (Some(saved), Some(page)) = (split(saved), split(page)) else { return false };
    saved.1 == page.1 && saved.2 == page.2 && (saved.0 == page.0 || (saved.0 == "http" && page.0 == "https"))
}

impl Book {
    fn parse(text: &str) -> Result<Book, String> {
        let all: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
        let text = |value: &Value| value.as_str().unwrap_or("").to_string();
        let logins = all["sifreler"].as_array().ok_or("\"sifreler\" listesi yok")?;
        Ok(Book {
            logins: logins.iter().map(|one| Login { site: text(&one[0]), user: text(&one[1]), password: text(&one[2]) }).collect(),
            never: all["sorma"].as_array().into_iter().flatten().map(text).collect(),
        })
    }

    fn format(&self) -> String {
        let logins: Vec<Value> = self.logins.iter().map(|l| json!([l.site, l.user, l.password])).collect();
        json!({ "sifreler": logins, "sorma": self.never }).to_string()
    }

    /// Bu sayfaya yazılabilecek kayıtlar; tam adresi tutanlar önce gelir.
    pub fn of(&self, page: &str) -> Vec<&Login> {
        let mut found: Vec<&Login> = self.logins.iter().filter(|login| belongs(&login.site, page)).collect();
        found.sort_by_key(|login| login.site != page);
        found
    }

    /// Bu sayfada önerilecek kayıtlar: önce sitenin kendisininkiler, sonra aynı alan adınınkiler.
    pub fn offers(&self, page: &str) -> Vec<&Login> {
        let mut found = self.of(page);
        let others: Vec<&Login> = self.logins.iter().filter(|login| !belongs(&login.site, page) && akin(&login.site, page)).collect();
        found.extend(others);
        found
    }

    /// Önerilen şifre kullanıcı adı yazılmadan kaydedildiyse, giriş yapılınca adını alır.
    pub fn name(&mut self, site: &str, user: &str, password: &str) -> bool {
        let nameless = self.logins.iter_mut().find(|l| l.site == site && l.user.is_empty() && l.password == password);
        match nameless.filter(|_| !user.is_empty()) {
            Some(login) => {
                login.user = user.to_string();
                true
            }
            None => false,
        }
    }

    pub fn find(&self, site: &str, user: &str) -> Option<&Login> {
        self.logins.iter().find(|login| login.site == site && login.user == user)
    }

    /// Sayfada kullanılan bu bilgi için ne sorulmalı? `None`: zaten kayıtlı ya da sorulması istenmiyor.
    /// `Some(true)`: kayıtlı şifre değişmiş.
    pub fn question(&self, site: &str, user: &str, password: &str) -> Option<bool> {
        let known = self.of(site);
        if password.is_empty() || self.never.iter().any(|other| other == site) {
            return None;
        }
        // Kullanıcı adı okunamadıysa şifreden tanı
        if known.iter().any(|login| login.password == password && (login.user == user || user.is_empty())) {
            return None;
        }
        Some(known.iter().any(|login| login.user == user))
    }

    pub fn put(&mut self, login: Login) {
        // Aynı sitenin "www."lı ya da eski http kaydı da güncellenir, ikincisi açılmaz
        let old = self.find(&login.site, &login.user).or(self.of(&login.site).into_iter().find(|old| old.user == login.user)).map(|old| (old.site.clone(), old.user.clone()));
        match old.and_then(|(site, user)| self.logins.iter_mut().find(|l| l.site == site && l.user == user)) {
            Some(old) => old.password = login.password,
            None => self.logins.push(login),
        }
    }

    /// Tüy'de olan kayıt değişmez: dosya eski olabilir.
    pub fn import(&mut self, rows: Vec<Option<Login>>) -> Import {
        let mut done = Import::default();
        for row in rows {
            let Some(login) = row else {
                done.skipped += 1;
                continue;
            };
            match self.find(&login.site, &login.user) {
                Some(old) if old.password == login.password => done.same += 1,
                Some(_) => done.different += 1,
                None => {
                    self.logins.push(login);
                    done.added += 1;
                }
            }
        }
        done
    }
}

/// Chrome'un (ve Edge, Brave, Firefox, Safari'nin) dışa aktardığı CSV. Kullanılamayan satır `None` olur.
pub fn from_csv(text: &str) -> Result<Vec<Option<Login>>, String> {
    let mut rows = csv(text.trim_start_matches('\u{feff}')).into_iter();
    let names: Vec<String> = rows.next().unwrap_or_default().iter().map(|name| name.trim().to_lowercase()).collect();
    let column = |name: &str| names.iter().position(|other| other == name).ok_or(format!("Bu bir şifre dosyası değil: \"{name}\" sütunu yok"));
    let (url, user, password) = (column("url")?, column("username")?, column("password")?);
    let rows = rows.filter(|row| row.iter().any(|cell| !cell.is_empty())).map(|row| {
        let cell = |i: usize| row.get(i).cloned().unwrap_or_default();
        site_of(&cell(url)).filter(|_| !cell(password).is_empty()).map(|site| Login { site, user: cell(user), password: cell(password) })
    });
    Ok(rows.collect())
}

/// RFC 4180: tırnak içindeki virgül ve satır sonu değerin parçasıdır, `""` tek tırnaktır.
fn csv(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            _ if quoted => cell.push(c),
            '"' if cell.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut cell)),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            _ => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// Kayıt formları için şifre: karışan harfler (l, I, 0, O) yok, büyük harf, küçük harf ve rakam hep var.
/// Alan `longest` karakterden fazlasını almıyorsa ona uyar.
pub fn strong(longest: usize) -> String {
    const SIGNS: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let grouped = longest >= 20;
    let count = if grouped { 18 } else { longest.max(8) };
    loop {
        let mut signs = Vec::new();
        while signs.len() < count {
            // Her işaretin olasılığı eşit olsun diye artan değerler atılır
            let fair = (256 / SIGNS.len() * SIGNS.len()) as u16;
            signs.extend(Key::generate().iter().filter(|b| u16::from(**b) < fair).map(|b| SIGNS[usize::from(*b) % SIGNS.len()]));
        }
        signs.truncate(count);
        let has = |test: fn(&u8) -> bool| signs.iter().any(test);
        if has(u8::is_ascii_lowercase) && has(u8::is_ascii_uppercase) && has(u8::is_ascii_digit) {
            let groups: Vec<String> = signs.chunks(if grouped { 6 } else { count }).map(|part| String::from_utf8_lossy(part).to_string()).collect();
            return groups.join("-");
        }
    }
}

pub struct Vault {
    file: PathBuf,
    key: Option<Key>,
}

impl Vault {
    pub fn new(directory: &Path) -> Vault {
        Vault { file: directory.join("sifreler.bin"), key: None }
    }

    /// Hiç şifre kaydedilmediyse sistemden anahtar istemeye gerek yok.
    pub fn exists(&self) -> bool {
        self.file.exists()
    }

    pub fn read(&mut self) -> Result<Book, String> {
        let bytes = match fs::read(&self.file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Book::default()),
            Err(error) => return Err(format!("Şifre dosyası okunamadı: {error}")),
        };
        let broken = || format!("Şifre dosyası açılamadı: {}", self.file.display());
        let body = bytes.strip_prefix(MAGIC).filter(|body| body.len() > NONCE).ok_or_else(broken)?;
        let key = match self.key {
            Some(key) => key,
            None => key::load(&self.file)?.ok_or("Şifrelerin anahtarı sistemde bulunamadı")?,
        };
        let nonce = XNonce::try_from(&body[..NONCE]).map_err(|_| broken())?;
        let text = XChaCha20Poly1305::new(&key).decrypt(&nonce, &body[NONCE..]).map_err(|_| broken())?;
        self.key = Some(key);
        Book::parse(&String::from_utf8(text).map_err(|_| broken())?)
    }

    /// Dosya her seferinde yeniden okunur (gizli pencere de aynısını kullanır). Okunamıyorsa üstüne yazılmaz.
    pub fn change<T>(&mut self, change: impl FnOnce(&mut Book) -> T) -> Result<T, String> {
        let mut book = self.read()?;
        let answer = change(&mut book);
        let key = match self.key {
            Some(key) => key,
            None => match key::load(&self.file)? {
                Some(key) => key,
                None => {
                    let key = Key::generate();
                    key::save(&self.file, &key)?;
                    key
                }
            },
        };
        let nonce = XNonce::generate();
        let sealed = XChaCha20Poly1305::new(&key).encrypt(&nonce, book.format().as_bytes()).map_err(|_| "Şifreler şifrelenemedi")?;
        write(&self.file, &[MAGIC, nonce.as_slice(), &sealed].concat()).map_err(|error| format!("Şifre dosyası yazılamadı: {error}"))?;
        self.key = Some(key);
        Ok(answer)
    }
}

/// Yan dosyaya yazıp yerine koyar; yalnızca kullanıcının kendisi okuyabilir.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let temporary = path.with_extension("yeni");
    let _ = fs::remove_file(&temporary);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}

fn to_key(bytes: &[u8]) -> Result<Key, String> {
    Key::try_from(bytes).map_err(|_| "Şifrelerin anahtarı bozuk".to_string())
}

/// Anahtar Zinciri'ndeki "Tüy Şifre Anahtarı" kaydı.
#[cfg(target_os = "macos")]
mod key {
    use super::*;
    use security_framework::passwords::{get_generic_password, set_generic_password};

    const SERVICE: &str = "Tüy Şifre Anahtarı";
    const ACCOUNT: &str = "Tuy";
    const NOT_FOUND: i32 = -25300;

    pub fn load(_file: &Path) -> Result<Option<Key>, String> {
        match get_generic_password(SERVICE, ACCOUNT) {
            Ok(bytes) => to_key(&bytes).map(Some),
            Err(error) if error.code() == NOT_FOUND => Ok(None),
            Err(error) => Err(format!("Anahtar Zinciri izin vermedi: {error}")),
        }
    }

    pub fn save(_file: &Path, key: &Key) -> Result<(), String> {
        set_generic_password(SERVICE, ACCOUNT, key.as_slice()).map_err(|error| format!("Anahtar Zinciri'ne yazılamadı: {error}"))
    }
}

/// Şifre dosyasının yanında, DPAPI ile kilitli anahtar: yalnızca bu Windows kullanıcısı açabilir.
#[cfg(windows)]
mod key {
    use super::*;
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};

    fn guard(bytes: &[u8], lock: bool) -> Result<Vec<u8>, String> {
        let input = CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr() as *mut u8 };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            let done = if lock {
                CryptProtectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output)
            } else {
                CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output)
            };
            done.map_err(|error| format!("Windows şifrelerin anahtarını açmadı: {error}"))?;
            let answer = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(Some(HLOCAL(output.pbData.cast())));
            Ok(answer)
        }
    }

    pub fn load(file: &Path) -> Result<Option<Key>, String> {
        match fs::read(file.with_extension("anahtar")) {
            Ok(bytes) => to_key(&guard(&bytes, false)?).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("Şifrelerin anahtarı okunamadı: {error}")),
        }
    }

    pub fn save(file: &Path, key: &Key) -> Result<(), String> {
        write(&file.with_extension("anahtar"), &guard(key.as_slice(), true)?).map_err(|error| format!("Şifrelerin anahtarı yazılamadı: {error}"))
    }
}

/// Linux'ta bu arayüz yalnızca geliştirme içindir: anahtar korumasız, şifre dosyasının yanında durur.
#[cfg(target_os = "linux")]
mod key {
    use super::*;

    pub fn load(file: &Path) -> Result<Option<Key>, String> {
        match fs::read(file.with_extension("anahtar")) {
            Ok(bytes) => to_key(&bytes).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("Şifrelerin anahtarı okunamadı: {error}")),
        }
    }

    pub fn save(file: &Path, key: &Key) -> Result<(), String> {
        write(&file.with_extension("anahtar"), key.as_slice()).map_err(|error| format!("Şifrelerin anahtarı yazılamadı: {error}"))
    }
}

const FILL: &str = include_str!("../../assets/masa/doldur.js");

/// Şifreyi giriş alanlarına yazan betik. Sayfa o arada değiştiyse hiçbir şey yazmaz.
pub fn fill(page_site: &str, login: &Login) -> String {
    format!("({})({}, {}, {})", FILL.trim().trim_end_matches(';'), json!(page_site), json!(login.user), json!(login.password))
}

/// Önerilen yeni şifreyi, yeni şifre alanlarının hepsine yazan betik.
pub fn fill_new(page_site: &str, password: &str) -> String {
    format!("({})({}, \"\", {}, true)", FILL.trim().trim_end_matches(';'), json!(page_site), json!(password))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(site: &str, user: &str, password: &str) -> Login {
        Login { site: site.into(), user: user.into(), password: password.into() }
    }

    #[test]
    fn addresses_become_sites() {
        assert_eq!(site_of("https://Ornek.com/giris?x=1#a").as_deref(), Some("https://ornek.com"));
        assert_eq!(site_of("http://localhost:3000/").as_deref(), Some("http://localhost:3000"));
        assert_eq!(site_of("https://a.test:443/").as_deref(), Some("https://a.test"));
        assert_eq!(site_of("https://ad:gizli@a.test/").as_deref(), Some("https://a.test"));
        assert_eq!(site_of("http://[::1]:80/x").as_deref(), Some("http://[::1]"));
        for bad in ["android://imza==@com.uygulama/", "file:///a", "a.test", "https://", "javascript://a.test/"] {
            assert_eq!(site_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn passwords_stay_on_their_own_site() {
        assert!(belongs("https://a.test", "https://a.test") && belongs("https://www.a.test", "https://a.test") && belongs("http://a.test", "https://www.a.test"));
        assert!(!belongs("https://a.test", "http://a.test"));
        assert!(!belongs("https://a.test", "https://giris.a.test") && !belongs("https://a.test", "https://a.test.kotu.test"));
        assert!(!belongs("http://localhost:3000", "http://localhost:4000") && !belongs("https://a.test", "https://a.test:8443"));
        assert!(!belongs("", ""));
    }

    #[test]
    fn related_sites_are_only_offered() {
        for (saved, page) in [("https://giris.ornek.com", "https://ornek.com"), ("https://ornek.com.tr", "https://hesap.ornek.com.tr"), ("http://a.ornek.com", "https://b.ornek.com")] {
            assert!(akin(saved, page) && !belongs(saved, page), "{saved} {page}");
        }
        for (saved, page) in [
            ("https://a.github.io", "https://b.github.io"),
            ("https://a.com.tr", "https://b.com.tr"),
            ("https://a.ornek.com", "http://ornek.com"),
            ("https://ornek.com:8443", "https://a.ornek.com"),
            ("http://192.168.1.5", "http://10.0.1.5"),
            ("http://localhost:3000", "http://localhost:4000"),
            ("https://a.sirket.internal", "https://b.sirket.internal"),
            ("https://ornek.com", "https://ornek.com.kotu.net"),
            ("https://[::1]", "https://[::1]"),
        ] {
            assert!(!akin(saved, page), "{saved} {page}");
        }
        let book = Book { logins: vec![login("https://giris.ornek.com", "ali", "1"), login("https://ornek.com", "veli", "2"), login("https://baska.com", "x", "3")], never: vec![] };
        let users: Vec<&str> = book.offers("https://www.ornek.com").iter().map(|l| l.user.as_str()).collect();
        assert_eq!(users, ["veli", "ali"]);
    }

    #[test]
    fn strong_passwords_are_strong() {
        let made = strong(64);
        assert!(made.len() == 20 && made.matches('-').count() == 2 && made != strong(64));
        assert_eq!((strong(12).len(), strong(12).contains('-'), strong(3).len()), (12, false, 8));
        for _ in 0..200 {
            let made = strong(8);
            assert!(made.bytes().any(|b| b.is_ascii_uppercase()) && made.bytes().any(|b| b.is_ascii_lowercase()) && made.bytes().any(|b| b.is_ascii_digit()), "{made}");
        }
        let mut book = Book { logins: vec![login("https://a.test", "", "1")], never: vec![] };
        assert!(!book.name("https://a.test", "ali", "2") && !book.name("https://a.test", "", "1") && book.name("https://a.test", "ali", "1"));
        assert_eq!(book.logins, [login("https://a.test", "ali", "1")]);
    }

    #[test]
    fn chrome_file_is_read() {
        let text = "\u{feff}name,url,username,password,note\r\n\
            a.test,https://a.test/giris,ali,\"vir,gül \"\"tırnak\"\"\nsatır\",\r\n\
            uyg,android://x@com.uyg/,ali,123,\r\n\
            bos,https://b.test/,veli,,\r\n\
            c,http://c.test:8080/,,ş=ğ\\n,\"not, notu\"\r\n\r\n";
        let rows = from_csv(text).unwrap();
        assert_eq!(rows, [Some(login("https://a.test", "ali", "vir,gül \"tırnak\"\nsatır")), None, None, Some(login("http://c.test:8080", "", "ş=ğ\\n"))]);
        // Firefox başka sırayla yazar
        assert_eq!(from_csv("\"url\",\"username\",\"password\"\n\"https://a.test\",\"u\",\"p\"").unwrap(), [Some(login("https://a.test", "u", "p"))]);
        assert!(from_csv("ad,fiyat\n1,2").is_err() && from_csv("").is_err());
    }

    #[test]
    fn import_keeps_what_is_already_here() {
        let mut book = Book { logins: vec![login("https://a.test", "ali", "yeni")], never: vec![] };
        let rows = vec![Some(login("https://a.test", "ali", "eski")), Some(login("https://a.test", "veli", "1")), Some(login("https://a.test", "veli", "1")), None];
        assert_eq!(book.import(rows), Import { added: 1, same: 1, different: 1, skipped: 1 });
        assert_eq!(book.find("https://a.test", "ali").unwrap().password, "yeni");
    }

    #[test]
    fn questions_are_asked_only_when_needed() {
        let mut book = Book { logins: vec![login("https://www.a.test", "ali", "1")], never: vec!["https://b.test".into()] };
        assert_eq!(book.question("https://a.test", "ali", "1"), None);
        assert_eq!(book.question("https://a.test", "", "1"), None);
        assert_eq!(book.question("https://a.test", "ali", "2"), Some(true));
        assert_eq!(book.question("https://a.test", "veli", "1"), Some(false));
        assert_eq!(book.question("https://b.test", "ali", "1"), None);
        assert_eq!(book.question("https://a.test", "ali", ""), None);
        book.put(login("https://a.test", "ali", "2"));
        assert_eq!(book.logins, [login("https://www.a.test", "ali", "2")]);
        book.put(login("https://a.test", "veli", "3"));
        assert_eq!(book.of("https://a.test").iter().map(|l| l.user.as_str()).collect::<Vec<_>>(), ["veli", "ali"]);
    }

    // macOS'te gerçek Anahtar Zinciri'ne yazmamak için yalnızca öteki sistemlerde
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn file_is_sealed_and_never_overwritten_when_unreadable() {
        let directory = std::env::temp_dir().join(format!("tuy-kasa-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let mut vault = Vault::new(&directory);
        assert!(!vault.exists() && vault.read().unwrap() == Book::default());
        vault.change(|book| book.put(login("https://a.test", "ali", "çokgizli"))).unwrap();
        let bytes = fs::read(&vault.file).unwrap();
        assert!(!bytes.windows(5).any(|part| part == b"gizli" || part == b"a.tes"));

        // Yeni açılan pencere anahtarı sistemden alır
        let mut other = Vault::new(&directory);
        assert_eq!(other.read().unwrap().logins, [login("https://a.test", "ali", "çokgizli")]);
        other.change(|book| book.never.push("https://b.test".into())).unwrap();
        assert_ne!(fs::read(&vault.file).unwrap()[4..28], bytes[4..28], "aynı sayı iki kez kullanılmamalı");
        assert_eq!(vault.read().unwrap().never, ["https://b.test"]);

        // Bozulan dosya ve kaybolan anahtar hata verir, üstüne yazılmaz
        let mut bytes = fs::read(&vault.file).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&vault.file, &bytes).unwrap();
        assert!(vault.change(|_| ()).is_err());
        assert_eq!(fs::read(&vault.file).unwrap(), bytes);
        fs::remove_file(vault.file.with_extension("anahtar")).unwrap();
        assert!(Vault::new(&directory).change(|_| ()).is_err());
        assert_eq!(fs::read(&vault.file).unwrap(), bytes);
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn fill_script_carries_values_as_text() {
        let script = fill("https://a.test", &login("https://a.test", "a\"b", "</script>'\\"));
        assert!(script.contains(r#""a\"b", "</script>'\\""#) && script.starts_with('('));
    }
}
