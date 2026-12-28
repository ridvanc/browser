//! Kimlik: sitelerin gördüğü cihaz, dil, saat dilimi ve çizim izi ("parmak izi").
//! Kapalıyken sayfaya hiçbir şey eklenmez.

use serde_json::{Value, json};

const SCRIPT: &str = include_str!("../../assets/masa/kimlik.js");

const CHROME: &str = "159.0.8154.112";
const FIREFOX: &str = "162.0";
/// Safari 26'dan beri kimlikteki sistem sürümü sabittir, yalnızca `Version/` ilerler
const SAFARI: &str = "27.3";

/// (WebGL üreticisi, WebGL adı, panelde görünen)
type Card = (&'static str, &'static str, &'static str);

pub struct Device {
    pub name: &'static str,
    pub title: &'static str,
    platform: &'static str,
    browser: Browser,
    phone: bool,
    /// CSS pikseli olarak ekranlar ve işletim sisteminin kendi çubuğunun yüksekliği
    screens: &'static [(u32, u32)],
    bar: u32,
    cores: &'static [u32],
    memory: &'static [u32],
    cards: &'static [Card],
}

#[derive(Clone, Copy, PartialEq)]
enum Browser {
    Chrome,
    Safari,
    Firefox,
}

const APPLE: &[Card] = &[("Apple Inc.", "Apple GPU", "Apple GPU")];

pub const DEVICES: &[Device] = &[
    Device {
        name: "windows",
        title: "Windows · Chrome",
        platform: "Win32",
        browser: Browser::Chrome,
        phone: false,
        screens: &[(1920, 1080), (1536, 864), (2560, 1440), (1366, 768), (1600, 900), (1707, 1067), (2048, 1152)],
        bar: 48,
        cores: &[4, 8, 8, 12, 16, 20],
        memory: &[8, 16, 16, 32],
        cards: &[
            ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00003EA0) Direct3D11 vs_5_0 ps_5_0, D3D11)", "Intel UHD 620"),
            ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 630 (0x00003E9B) Direct3D11 vs_5_0 ps_5_0, D3D11)", "Intel UHD 630"),
            ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) Iris(R) Xe Graphics (0x00009A49) Direct3D11 vs_5_0 ps_5_0, D3D11)", "Intel Iris Xe"),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce GTX 1650 (0x00001F82) Direct3D11 vs_5_0 ps_5_0, D3D11)", "GTX 1650"),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002503) Direct3D11 vs_5_0 ps_5_0, D3D11)", "RTX 3060"),
            ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 4060 (0x00002882) Direct3D11 vs_5_0 ps_5_0, D3D11)", "RTX 4060"),
            ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon(TM) Graphics (0x00001638) Direct3D11 vs_5_0 ps_5_0, D3D11)", "AMD Radeon"),
            ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6600 (0x000073FF) Direct3D11 vs_5_0 ps_5_0, D3D11)", "RX 6600"),
        ],
    },
    Device {
        name: "mac",
        title: "Mac · Safari",
        platform: "MacIntel",
        browser: Browser::Safari,
        phone: false,
        screens: &[(1512, 982), (1440, 900), (1470, 956), (1728, 1117), (1680, 1050), (1920, 1080), (2560, 1440)],
        bar: 34,
        // Safari sekizden çoğunu söylemez, belleği hiç söylemez
        cores: &[8],
        memory: &[],
        cards: APPLE,
    },
    Device {
        name: "linux",
        title: "Linux · Firefox",
        platform: "Linux x86_64",
        browser: Browser::Firefox,
        phone: false,
        screens: &[(1920, 1080), (2560, 1440), (1366, 768), (1600, 900), (1920, 1200)],
        bar: 32,
        cores: &[4, 8, 12, 16],
        memory: &[],
        cards: &[
            ("Intel", "Intel(R) HD Graphics, or similar", "Intel HD"),
            ("AMD", "Radeon R9 200 Series, or similar", "Radeon R9"),
            ("NVIDIA Corporation", "NVIDIA GeForce GTX 980, or similar", "GTX 980"),
        ],
    },
    Device {
        name: "iphone",
        title: "iPhone · Safari",
        platform: "iPhone",
        browser: Browser::Safari,
        phone: true,
        screens: &[(393, 852), (390, 844), (402, 874), (430, 932), (440, 956)],
        bar: 0,
        cores: &[4],
        memory: &[],
        cards: APPLE,
    },
    Device {
        name: "android",
        title: "Android · Chrome",
        platform: "Linux armv81",
        browser: Browser::Chrome,
        phone: true,
        screens: &[(412, 915), (360, 800), (393, 873), (384, 832), (412, 892)],
        bar: 0,
        cores: &[8],
        memory: &[4, 8],
        cards: &[
            ("Google Inc. (Qualcomm)", "ANGLE (Qualcomm, Adreno (TM) 740, OpenGL ES 3.2)", "Adreno 740"),
            ("Google Inc. (Qualcomm)", "ANGLE (Qualcomm, Adreno (TM) 619, OpenGL ES 3.2)", "Adreno 619"),
            ("Google Inc. (ARM)", "ANGLE (ARM, Mali-G715, OpenGL ES 3.2)", "Mali-G715"),
            ("Google Inc. (ARM)", "ANGLE (ARM, Mali-G68, OpenGL ES 3.2)", "Mali-G68"),
        ],
    },
];

/// "Yeni kimlik" ilk kez istendiğinde bu bilgisayara benzeyen cihaz seçilir: motorla en iyi o uyuşur.
pub const HOME: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "macos") {
    "mac"
} else {
    "linux"
};

pub fn device(name: &str) -> Option<&'static Device> {
    DEVICES.iter().find(|device| device.name == name)
}

/// Android'in örnek modelleri; masaüstü ve iPhone model söylemez
const MODELS: &[&str] = &["SM-S918B", "Pixel 8", "SM-A546B", "2312DRA50G"];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Identity {
    /// `DEVICES` adı; boşsa gerçek cihaz
    device: String,
    /// Ekran, çekirdek, ekran kartı ve çizim izi bundan türer
    seed: u32,
    /// Kimlik seçildiğinde pencerenin boyu: ekran ondan küçük olamaz
    window: (u32, u32),
    /// `en-US`; boşsa gerçek dil
    language: String,
    /// `Asia/Tokyo`; boşsa gerçek saat dilimi
    zone: String,
    /// Tüy her açıldığında yeni kimlik
    pub fresh: bool,
    /// "Yeni kimlik" çerezleri de siler
    pub wipe: bool,
}

impl Identity {
    pub fn parse(text: &str) -> Identity {
        let saved: Value = serde_json::from_str(text).unwrap_or_default();
        let read = |key: &str| saved[key].as_str().unwrap_or("").to_string();
        Identity {
            device: Some(read("cihaz")).filter(|name| device(name).is_some()).unwrap_or_default(),
            seed: saved["tohum"].as_u64().unwrap_or(0) as u32,
            window: (saved["pencere"][0].as_u64().unwrap_or(0) as u32, saved["pencere"][1].as_u64().unwrap_or(0) as u32),
            language: Some(read("dil")).filter(|name| is_language(name)).unwrap_or_default(),
            zone: Some(read("saat")).filter(|name| is_zone(name)).unwrap_or_default(),
            fresh: saved["her_acilista"].as_bool().unwrap_or(false),
            wipe: saved["cerez_sil"].as_bool().unwrap_or(false),
        }
    }

    pub fn text(&self) -> String {
        let saved = json!({ "cihaz": self.device, "tohum": self.seed, "pencere": self.window, "dil": self.language, "saat": self.zone, "her_acilista": self.fresh, "cerez_sil": self.wipe });
        serde_json::to_string_pretty(&saved).unwrap_or_default() + "\n"
    }

    /// Sitelerin göreceği değişikliğin bildirimi. `None`: site için bir şey değişmedi, sayfalar yenilenmez.
    pub fn change(&self, old: &Identity) -> Option<String> {
        let device = self.device != old.device || (self.seed != old.seed && !self.device.is_empty());
        if !device && self.language == old.language && self.zone == old.zone {
            return None;
        }
        Some(match () {
            _ if !self.is_on() => "Gerçek kimliğine döndün".to_string(),
            _ if device => format!("Yeni kimlik: {}", self.title()),
            _ if self.language != old.language => format!("Sitelerin göreceği dil: {}", if self.language.is_empty() { "gerçek" } else { &self.language }),
            _ => format!("Sitelerin göreceği saat dilimi: {}", if self.zone.is_empty() { "gerçek" } else { &self.zone }),
        })
    }

    pub fn is_on(&self) -> bool {
        !self.device.is_empty() || !self.language.is_empty() || !self.zone.is_empty()
    }

    /// Aynı türden başka bir cihaz. Panelde değiştiği görünsün diye özeti de farklı olana kadar dener.
    pub fn renew(&mut self, window: (u32, u32), mut random: impl FnMut() -> u32) {
        self.window = window;
        if self.device.is_empty() {
            self.device = HOME.to_string();
        }
        let before = (self.seed, self.summary());
        for _ in 0..20 {
            self.seed = random().max(1);
            if self.seed != before.0 && self.summary() != before.1 {
                break;
            }
        }
    }

    pub fn set_device(&mut self, name: &str, window: (u32, u32), random: impl FnOnce() -> u32) -> bool {
        if !name.is_empty() && device(name).is_none() {
            return false;
        }
        self.device = name.to_string();
        self.window = window;
        if self.seed == 0 {
            self.seed = random().max(1);
        }
        true
    }

    pub fn set_language(&mut self, name: &str) -> bool {
        let known = name.is_empty() || is_language(name);
        if known {
            self.language = name.to_string();
        }
        known
    }

    pub fn set_zone(&mut self, name: &str) -> bool {
        let known = name.is_empty() || is_zone(name);
        if known {
            self.zone = name.to_string();
        }
        known
    }

    /// Her şey gerçeğine döner; tohum kalır ki eski kimliğe geri geçilebilsin.
    pub fn clear(&mut self) {
        *self = Identity { seed: self.seed, wipe: self.wipe, ..Identity::default() };
    }

    /// Telefon görünümündeki sekme, masaüstü kimliğinde de telefondur.
    fn seen(&self, mobile: bool) -> Option<&'static Device> {
        let own = device(&self.device)?;
        if mobile && !own.phone { device("iphone") } else { Some(own) }
    }

    fn pick<T: Copy>(&self, from: &[T], salt: u32) -> Option<T> {
        let mut hash = (self.seed ^ salt.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b);
        hash = (hash ^ (hash >> 15)).wrapping_mul(0xc2b2_ae35);
        from.get((hash ^ (hash >> 13)) as usize % from.len().max(1)).copied()
    }

    fn screen(&self, own: &Device) -> (u32, u32) {
        let (width, height) = if own.phone { (0, 0) } else { self.window };
        let fits: Vec<(u32, u32)> = own.screens.iter().copied().filter(|s| s.0 >= width && s.1 >= height + own.bar).collect();
        let largest = own.screens.iter().copied().max_by_key(|s| s.0);
        self.pick(&fits, 1).or(largest).unwrap_or((1920, 1080))
    }

    /// Telefon kimliğinde sayfanın eni.
    pub fn phone_width(&self) -> Option<f64> {
        let own = device(&self.device).filter(|own| own.phone)?;
        Some(self.screen(own).0 as f64)
    }

    /// Sunucuya giden tarayıcı kimliği; `None` ise değişmez.
    pub fn agent(&self, mobile: bool) -> Option<String> {
        self.seen(mobile).map(agent)
    }

    fn languages(&self, mobile: bool) -> Vec<String> {
        if self.language.is_empty() {
            return Vec::new();
        }
        let safari = match self.seen(mobile) {
            Some(own) => own.browser == Browser::Safari,
            None => cfg!(not(windows)),
        };
        let mut all = vec![self.language.clone()];
        if !safari {
            let short = self.language.split('-').next().unwrap_or("");
            for next in [short, "en-US", "en"] {
                if !all.iter().any(|had| had == next) && !(short == "en" && next == "en-US") {
                    all.push(next.to_string());
                }
            }
        }
        all
    }

    /// Sayfaya eklenecek betik; kimlik kapalıysa `None`.
    pub fn script(&self, mobile: bool) -> Option<String> {
        if !self.is_on() {
            return None;
        }
        let device = self.seen(mobile).map(|own| {
            let agent = agent(own);
            let firefox = own.browser == Browser::Firefox;
            let (width, height) = self.screen(own);
            let (vendor, renderer, _) = self.pick(own.cards, 4).unwrap_or(APPLE[0]);
            json!({
                "ajan": agent,
                "surum": if firefox { "5.0 (X11)" } else { agent.trim_start_matches("Mozilla/") },
                "platform": own.platform,
                "uretici": match own.browser { Browser::Chrome => "Google Inc.", Browser::Safari => "Apple Computer, Inc.", Browser::Firefox => "" },
                "firefox": firefox,
                "cekirdek": self.pick(own.cores, 2),
                "bellek": self.pick(own.memory, 3),
                "telefon": own.phone,
                "ekran": [width, height, own.bar],
                "gl": if firefox { [vendor_of(own), renderer] } else { ["WebKit", "WebKit WebGL"] },
                "kart": [vendor, renderer],
                "ipucu": self.hints(own),
            })
        });
        let all = json!({ "cihaz": device, "tohum": self.seed, "dil": self.language, "diller": self.languages(mobile), "saat": self.zone });
        Some(SCRIPT.replace("/*KIMLIK*/", &all.to_string()))
    }

    /// Chrome'un `Sec-CH-UA` başlıklarında ve `navigator.userAgentData`da verdiği bilgi.
    fn hints(&self, own: &Device) -> Option<Value> {
        if own.browser != Browser::Chrome {
            return None;
        }
        let full = chrome();
        let short = full.split('.').next().unwrap_or("");
        let brands = |version: &str, other: &str| json!([{ "brand": "Google Chrome", "version": version }, { "brand": "Not/A)Brand", "version": other }, { "brand": "Chromium", "version": version }]);
        let (platform, version, architecture, model) = match own.phone {
            true => ("Android", self.pick(&["14.0.0", "15.0.0", "16.0.0"], 5), "", self.pick(MODELS, 6)),
            false => ("Windows", self.pick(&["10.0.0", "15.0.0", "19.0.0"], 5), "x86", None),
        };
        Some(json!({
            "brands": brands(short, "8"),
            "fullVersionList": brands(&full, "8.0.0.0"),
            "uaFullVersion": full,
            "platform": platform,
            "platformVersion": version,
            "architecture": architecture,
            "bitness": if own.phone { "" } else { "64" },
            "model": model.unwrap_or(""),
            "mobile": own.phone,
            "wow64": false,
        }))
    }

    /// WebView2'ye `Emulation.setUserAgentOverride` ile verilecekler: istek başlıkları da kimliğe uysun.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn headers(&self, mobile: bool) -> Option<Value> {
        let own = self.seen(mobile);
        if own.is_none() && self.language.is_empty() {
            return None;
        }
        // Kimlik boşsa Chromium yalnızca dili değiştirir
        let mut all = json!({ "userAgent": own.map(agent).unwrap_or_default() });
        if !self.language.is_empty() {
            all["acceptLanguage"] = json!(self.languages(mobile).join(","));
        }
        if let Some(own) = own {
            all["platform"] = json!(own.platform);
            if let Some(mut hints) = self.hints(own) {
                hints["fullVersion"] = hints["uaFullVersion"].take();
                hints.as_object_mut().map(|hints| hints.remove("uaFullVersion"));
                all["userAgentMetadata"] = hints;
            }
        }
        Some(all)
    }

    /// "1920×1080 · 8 çekirdek · Intel UHD 620"
    fn summary(&self) -> String {
        let Some(own) = device(&self.device) else { return String::new() };
        let (width, height) = self.screen(own);
        let cores = self.pick(own.cores, 2).unwrap_or(0);
        let card = self.pick(own.cards, 4).map(|card| card.2).unwrap_or("");
        format!("{width}×{height} · {cores} çekirdek · {card}")
    }

    /// Bildirimde ve panelde görünen ad.
    pub fn title(&self) -> &'static str {
        device(&self.device).map(|own| own.title).unwrap_or("Gerçek cihaz")
    }

    /// Arayüzün paneli.
    pub fn state(&self) -> Value {
        json!({
            "acik": self.is_on(),
            "cihaz": self.device,
            "baslik": self.title(),
            "ozet": self.summary(),
            "iz": if self.device.is_empty() { String::new() } else { format!("{:04X}", self.seed >> 16 ^ self.seed & 0xffff) },
            "dil": self.language,
            "saat": self.zone,
            "her_acilista": self.fresh,
            "cerez_sil": self.wipe,
        })
    }
}

/// Windows'ta motorun kendi sürümü: tarayıcı güncellenince kimlik de eskimez.
fn chrome() -> String {
    let engine = if cfg!(windows) { wry::webview_version().unwrap_or_default() } else { String::new() };
    match engine.split('.').next().filter(|major| major.parse::<u32>().is_ok()) {
        Some(major) if !CHROME.starts_with(&format!("{major}.")) => format!("{major}.0.0.0"),
        _ => CHROME.to_string(),
    }
}

fn agent(own: &Device) -> String {
    let chrome = chrome();
    let chrome = chrome.split('.').next().unwrap_or("");
    match own.name {
        "windows" => format!("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{chrome}.0.0.0 Safari/537.36"),
        "android" => format!("Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{chrome}.0.0.0 Mobile Safari/537.36"),
        "mac" => format!("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/{SAFARI} Safari/605.1.15"),
        "iphone" => format!("Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/{SAFARI} Mobile/15E148 Safari/604.1"),
        _ => format!("Mozilla/5.0 (X11; Linux x86_64; rv:{FIREFOX}) Gecko/20100101 Firefox/{FIREFOX}"),
    }
}

/// Kimlik kapalıyken telefon görünümünün kimliği.
pub fn iphone() -> String {
    device("iphone").map(agent).unwrap_or_default()
}

fn vendor_of(own: &Device) -> &'static str {
    if own.browser == Browser::Firefox { "Mozilla" } else { "WebKit" }
}

/// `tr`, `en-US`, `zh-Hant-TW`. Gerçekten var mı, arayüz bakar.
fn is_language(name: &str) -> bool {
    let mut parts = name.split('-');
    let first = parts.next().unwrap_or("");
    (2..=3).contains(&first.len())
        && name.len() <= 16
        && first.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|part| (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// `Europe/Istanbul`, `UTC`, `America/Argentina/Buenos_Aires`. Gerçekten var mı, arayüz bakar.
fn is_zone(name: &str) -> bool {
    (name == "UTC" || name.contains('/')) && name.len() <= 40 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_+-".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(name: &str, seed: u32) -> Identity {
        Identity { device: name.to_string(), seed, ..Identity::default() }
    }

    fn config(identity: &Identity, mobile: bool) -> Value {
        let script = identity.script(mobile).unwrap();
        let line = script.lines().find(|line| line.contains("const { cihaz, tohum")).unwrap();
        serde_json::from_str(line.split_once(" = ").unwrap().1.trim_end_matches(';')).unwrap()
    }

    #[test]
    fn real_identity_adds_nothing() {
        let real = Identity::default();
        assert!(!real.is_on() && real.script(false).is_none() && real.agent(false).is_none() && real.headers(false).is_none());
        // Telefon görünümü kimlik kapalıyken eskisi gibi çalışır
        assert!(real.script(true).is_none() && real.agent(true).is_none());
    }

    #[test]
    fn every_device_is_consistent() {
        for own in DEVICES {
            for seed in 1..60 {
                let identity = with(own.name, seed);
                let all = config(&identity, false);
                let seen = &all["cihaz"];
                let agent = seen["ajan"].as_str().unwrap();
                assert_eq!(agent.contains("Chrome/"), own.browser == Browser::Chrome, "{agent}");
                assert_eq!(agent.contains("Firefox/"), seen["firefox"] == true);
                assert_eq!(agent.contains("Mobile"), own.phone);
                assert_eq!(seen["ipucu"].is_null(), own.browser != Browser::Chrome);
                assert_eq!(seen["bellek"].is_null(), own.browser != Browser::Chrome);
                assert!(own.cores.contains(&(seen["cekirdek"].as_u64().unwrap() as u32)));
                assert!(own.cards.iter().any(|card| card.1 == seen["kart"][1]));
                assert!(own.screens.iter().any(|s| s.0 == seen["ekran"][0] && s.1 == seen["ekran"][1]));
                assert_eq!(identity.phone_width().is_some(), own.phone);
                assert_eq!(identity.headers(false).unwrap()["userAgent"], agent);
            }
        }
    }

    #[test]
    fn same_seed_is_the_same_device() {
        assert_eq!(with("windows", 7).script(false), with("windows", 7).script(false));
        assert_ne!(with("windows", 7).script(false), with("windows", 8).script(false));
        let kinds: std::collections::HashSet<String> = (1..200).map(|seed| with("windows", seed).summary()).collect();
        assert!(kinds.len() > 60, "{}", kinds.len());
    }

    #[test]
    fn new_identity_is_visibly_new() {
        let mut seeds = 0;
        let mut next = || {
            seeds += 1;
            seeds
        };
        let mut identity = Identity::default();
        identity.renew((1200, 820), &mut next);
        assert_eq!(identity.device, HOME);
        for _ in 0..30 {
            let (before, seed) = (identity.summary(), identity.seed);
            identity.renew((1200, 820), &mut next);
            assert!(identity.summary() != before && identity.seed != seed);
            let (width, height) = identity.screen(device(HOME).unwrap());
            assert!(width >= 1200 && height > 820);
        }
        identity.set_device("iphone", (0, 0), || 1);
        identity.renew((1200, 820), &mut next);
        assert_eq!(identity.device, "iphone");
        identity.clear();
        assert!(!identity.is_on() && identity.seed != 0);
    }

    #[test]
    fn screen_is_never_smaller_than_the_window() {
        let mut identity = with("windows", 5);
        identity.window = (2300, 1200);
        assert_eq!(identity.screen(device("windows").unwrap()), (2560, 1440));
        identity.window = (5000, 3000);
        assert_eq!(identity.screen(device("windows").unwrap()), (2560, 1440));
        assert!(identity.screen(device("iphone").unwrap()).0 < 500);
    }

    #[test]
    fn phone_view_keeps_a_phone() {
        let all = config(&with("windows", 3), true);
        assert_eq!(all["cihaz"]["platform"], "iPhone");
        assert_eq!(config(&with("android", 3), true)["cihaz"]["platform"], "Linux armv81");
        assert!(with("mac", 3).agent(true).unwrap().contains("iPhone"));
    }

    #[test]
    fn language_and_zone() {
        let mut identity = Identity::default();
        assert!(identity.set_language("ja-JP") && identity.set_zone("Asia/Tokyo"));
        assert!(!identity.set_language("EN_us") && !identity.set_language("\"});") && !identity.set_zone("Tokyo") && !identity.set_zone("a/b'"));
        let all = config(&identity, false);
        assert!(all["cihaz"].is_null());
        assert_eq!((&all["dil"], &all["saat"]), (&json!("ja-JP"), &json!("Asia/Tokyo")));
        assert_eq!(identity.headers(false).unwrap()["userAgent"], "");
        identity.set_device("windows", (0, 0), || 1);
        assert_eq!(identity.headers(false).unwrap()["acceptLanguage"], "ja-JP,ja,en-US,en");
        identity.set_language("en-GB");
        assert_eq!(identity.languages(false), ["en-GB", "en"]);
        identity.set_language("tr");
        assert_eq!(identity.languages(false), ["tr", "en-US", "en"]);
        identity.set_device("mac", (0, 0), || 1);
        assert_eq!(identity.languages(false), ["tr"]);
    }

    #[test]
    fn saved_file_round_trips_and_is_checked() {
        let mut identity = with("android", 4_000_000_000);
        identity.set_language("de-DE");
        identity.set_zone("Europe/Berlin");
        identity.fresh = true;
        assert_eq!(Identity::parse(&identity.text()), identity);
        assert_eq!(Identity::parse("bozuk"), Identity::default());
        assert_eq!(Identity::parse(r#"{"cihaz":"tost","dil":"</script>","saat":"x","tohum":"a"}"#), Identity::default());
        let mut other = identity.clone();
        other.fresh = false;
        other.wipe = true;
        assert!(identity.change(&other).is_none());
        other.seed = 1;
        assert_eq!(identity.change(&other).unwrap(), "Yeni kimlik: Android · Chrome");
        other.clear();
        assert_eq!(other.change(&identity).unwrap(), "Gerçek kimliğine döndün");
    }

    #[test]
    fn interface_offers_every_device() {
        let interface = include_str!("../../assets/masa/masa.js");
        for own in DEVICES {
            assert!(interface.contains(&format!("[\"{}\", ", own.name)), "{}", own.name);
        }
    }
}
