//! Windows ve macOS arayüzü. Sayfaları sistemin kendi motoru çizer: WebView2 ya da WKWebView.
//!
//! Pencerede tek bir hafif web görünümü (`assets/masa/`) araç çubuğunu, sekmeleri ve yerel ekranları
//! çizer; her uyanık sekme onun üstünde ayrı bir görünümdür. Arayüz buraya JSON dizisi yollar,
//! buradan ona durumun tamamı gider (`tuy.durum`). Bütün kararlar bu taraftadır.

mod console;
mod cookies;
mod fake;
mod http;
mod identity;
mod import;
mod keys;
mod library;
mod logins;
mod suggest;
#[cfg(target_os = "macos")]
mod menu;
mod net;
mod omnibox;
mod page;
mod popup;
mod saved;
mod split;
mod system;
mod tap;
mod user;
mod vault;

use crate::address::{self, Input};
use crate::curl::{self, Request};
use crate::sleep::{self, Limits, TabState};
use crate::store::{self, Page as Entry, Paths, Settings, unix_now as now};
use crate::users::Users;
use crate::watch::{self, Watch};
use crate::{blocker, catalog, tools};
use console::Said;
use cookies::{Change, Key};
use identity::Identity;
use library::Download;
use page::{Host, Page};
use saved::Saved;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};
use split::{Split, kind};
use system::Share;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event as Native, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{ResizeDirection, Theme, Window, WindowBuilder};
use wry::{Rect, WebView};

const HELP: &str = include_str!("../../assets/yardim.txt");
const READER: &str = include_str!("../../assets/oku.js");
const DEPOT: &str = include_str!("../../assets/masa/depo.js");
const NIGHT: &str = include_str!("../../assets/gece.css");

/// Düz metin gösteren sekme (yardım, sayfa kaynağı). Oturuma yazılmaz.
const TEXT_PAGE: &str = "tuy:metin";

/// Bu arayüzde olmayan komutlar
const MISSING: &[&str] = &["resim"];

/// Sayfalardan başka uygulamaya geçebilen adresler; her biri yine de sorulur.
const EXTERNAL: &[&str] = &[
    "mailto", "tel", "sms", "facetime", "vscode", "vscode-insiders", "cursor", "zed", "jetbrains", "slack", "zoommtg", "msteams",
    "discord", "tg", "whatsapp", "figma", "notion", "linear", "x-github-client", "docker-desktop", "postman", "spotify",
];

#[cfg_attr(not(windows), allow(dead_code))] // bazı olayları yalnızca WebView2 ya da WKWebView yollar
pub enum Event {
    /// Kendi arayüzümüzden: ["ad", değer...]
    Ui(String),
    /// Sayfadan; güvenilmez
    Page(u64, String),
    /// Sayfadaki giriş formundan: (sekme, motorun bildirdiği adres, güvenilmez metin)
    Login(u64, String, String),
    #[allow(dead_code)] // Linux'ta dosya penceresi yok
    Import(PathBuf),
    ForgetCopied,
    /// Öneri listesinden (bkz. `suggest`)
    Suggest(String),
    /// Önerilen şifre alanlara yazıldı: (sekme, bilgi)
    Made(u64, Box<vault::Login>),
    Title(u64, String),
    /// (sekme, bitti mi, adres)
    Loading(u64, bool, String),
    /// Adres, yükleme olmadan değişmiş olabilir
    Moved(u64),
    Failed(u64, String, String),
    Open { opener: u64, url: String, background: bool },
    External(String),
    Run(String),
    Note(String, u32),
    /// Listeden seçilen istek, sitenin çerezleri eklenmiş olarak API istemcisine gider
    ToApi(Box<Request>),
    #[allow(dead_code)] // Linux'ta dosya penceresi yok
    Bookmarks(PathBuf),
    /// Arama motorunun önerileri: (kaçıncı yazış, öneriler)
    Hints(u64, Vec<String>),
    /// Aranan metnin sayfada kaç kez geçtiği
    Found(String, u64),
    /// İndiren görünümün sekmesi (arayüzse 0), adres, dosya
    DownloadStarted(u64, String, PathBuf),
    DownloadDone(String, bool),
    DownloadTick,
    /// Sayfa tam ekran istedi ya da bıraktı
    Full(u64, bool),
    /// Görünümün süreci öldü: çöktü ya da sistem belleğini geri aldı. Arayüzün numarası 0'dır
    Crashed(u64),
    /// Motorun ana süreci kapandı, bütün görünümler gitti
    #[cfg(windows)]
    EngineGone,
    #[cfg(windows)]
    Processes(Vec<system::Known>),
    Answer(Value),
    Servers(Vec<(u16, String)>),
    /// İzlenen klasör tarandı: (klasör, içeriğinin özeti)
    Scanned(PathBuf, u64),
    Arguments(Vec<String>),
    State(mpsc::Sender<String>),
    Source(String, String),
    /// Tam sayfa ekran görüntüsü: (sekme, "en,boy")
    Capture(u64, String),
    CaptureReady(u64),
    Captured,
    /// İzlenen sekmenin ağ olayı
    Net(u64, net::Seen),
    /// Sayfanın kendi ağ kaydı; `true`: izleyici yeni açıldı
    NetPast(u64, bool, String),
    /// Yayındaki son sürüm; öğrenilemediyse `None`
    Latest(Option<String>),
    #[cfg(not(target_os = "linux"))]
    Color(Result<[u8; 3], String>),
    /// İzlenen sekmenin konsol satırı
    Said(u64, Said),
    /// Konsola yazılan metnin türü belli oldu (bkz. `console::kind`)
    #[cfg(not(windows))]
    Evaluate(u64, String, String),
    /// Sayfanın depoları okundu, sıra çerezlerde
    Depot(u64, String),
    DepotReady(u64, Value),
    DepotChanged(u64),
    /// Çekmecede birikenleri arayüze yolla
    ShowDrawer,
    /// Çerezler silindi, sekme yeni kimliğiyle açılabilir
    Wake(u64),
    /// Silinen kullanıcının verileri de diskten gitti
    Erased(u32),
    /// Sitenin çerezleri silindi, sıra sayfanın depolarında
    CookiesCleared(u64),
    #[allow(dead_code)] // yalnızca macOS
    RulesReady,
    Tick,
}

pub struct Tab {
    pub id: u64,
    /// Kimin çerezleri ve site verileriyle açık (bkz. `users`)
    pub user: u32,
    pub url: String,
    title: String,
    icon: String,
    /// Sayfanın bildirdiği renk, "rrggbb" ya da boş. Arayüz yalnızca tonunu kullanır
    tint: String,
    /// `TEXT_PAGE` içeriği
    text: String,
    page: Option<Page>,
    /// Açılamadıysa (başlık, ayrıntı)
    failed: Option<(String, String)>,
    created: u64,
    /// İçinde en az bir sayfa açıldı: indirme başlatan boş sekmeden ayırmak için
    had_page: bool,
    last_used: u64,
    loading: bool,
    dirty: bool,
    keep_awake: bool,
    pub js: bool,
    pub blocker: bool,
    pub mobile: bool,
    pub zoom: f64,
    night: bool,
    /// 0 = pencere kadar
    width: f64,
    /// Eni telefon kimliği verdi, kimlik değişince geri alınır
    phone_width: bool,
    /// Sayfanın kurulduğu andaki `Desk::identity_turn`
    identity_turn: u32,
    scroll: u32,
    /// Yükleme bitince dönülecek yer
    return_to: u32,
    /// İlgili bölüm açıkken bu sekmenin istekleri ve konsolu
    net: Option<net::Log>,
    console: Option<console::Log>,
    /// Sayfada giriş formu varsa bu sitede kullanılabilecek kayıtlı kullanıcı adları
    logins: Option<Vec<String>>,
    /// Giriş düğmesine basıldığında formda yazan; sayfa değişirse kaydetmek için sorulur
    candidate: Option<logins::Question>,
}

impl Tab {
    fn new(id: u64, url: &str, title: &str) -> Tab {
        Tab {
            id,
            user: 0,
            url: url.to_string(),
            title: title.to_string(),
            icon: String::new(),
            tint: String::new(),
            text: String::new(),
            page: None,
            failed: None,
            created: now(),
            had_page: false,
            last_used: now(),
            loading: false,
            dirty: false,
            keep_awake: false,
            js: true,
            blocker: true,
            mobile: false,
            zoom: 1.0,
            night: false,
            width: 0.0,
            phone_width: false,
            identity_turn: 0,
            scroll: 0,
            return_to: 0,
            net: None,
            console: None,
            logins: None,
            candidate: None,
        }
    }

    /// (ağ, konsol)
    pub fn is_watched(&self) -> (bool, bool) {
        (self.net.is_some(), self.console.is_some())
    }
}

/// Etkin sekmenin yanında aynı adresi başka genişlikte gösteren geçici görünümler.
struct Compare {
    tab: u64,
    url: String,
    others: Vec<Page>,
}

/// Yan yana gösterilen genişlikler. Sonuncusu sekmenin kendi görünümüdür.
const SIDE_BY_SIDE: [f64; 3] = [390.0, 768.0, 1280.0];
/// Üstlerindeki yazının yüksekliği ve aralarındaki boşluk
const LABELS: f64 = 26.0;
const GAP: f64 = 8.0;

/// (ölçek, sütunların soldan uzaklığı ve eni). Sığmıyorsa sayfalar küçültülür, büyütülmez.
fn columns(available: f64) -> (f64, Vec<(f64, f64)>) {
    let gaps = GAP * (SIDE_BY_SIDE.len() - 1) as f64;
    let total: f64 = SIDE_BY_SIDE.iter().sum();
    let scale = ((available - gaps) / total).clamp(0.1, 1.0);
    let mut left = ((available - gaps - total * scale) / 2.0).max(0.0);
    let columns = SIDE_BY_SIDE.iter().map(|width| {
        let column = (left, width * scale);
        left += column.1 + GAP;
        column
    });
    (scale, columns.collect())
}

struct Desk {
    // Bırakılma sırası önemli: görünümler pencereden önce kapanır
    tabs: Vec<Tab>,
    compare: Option<Compare>,
    split: Option<Split>,
    ui: WebView,
    host: Host,
    window: Window,
    proxy: EventLoopProxy<Event>,
    settings: Settings,
    paths: Paths,
    private: bool,
    active: u64,
    next_id: u64,
    users: Users,
    /// Bir kullanıcının verilerini silmekte olan görünmez görünümler
    clearing: Vec<(Instant, WebView)>,
    /// Üçüncü sütunu kullanıcının numarasıdır
    closed: Vec<Entry>,
    bookmarks: Vec<Entry>,
    history: Vec<Entry>,
    history_changed: bool,
    session: String,
    waiting: Vec<(u64, u16)>,
    watching: Option<Watch>,
    scanning: bool,
    servers: Vec<(u16, String)>,
    /// Sayfanın çevresindeki boşluklar: sol, üst, sağ, alt, geçici kayma
    insets: [f64; 6],
    #[cfg(windows)]
    processes: Vec<system::Known>,
    side: bool,
    ram: Vec<Share>,
    ready: bool,
    pushed: String,
    /// Kullanıcıya sorulan dış adres
    offer: String,
    find: String,
    /// Sayfaların art arda açtığı sekmeler: (saniye, adet)
    burst: page::Burst,
    capturing: bool,
    /// Bu penceredeki sahte yanıtlar; her sekmede geçerlidir
    fakes: Vec<fake::Rule>,
    /// Gerçek yanıtı istenen adres
    asked_real: String,
    /// Ekrandan son alınan renk, `--durum` için
    color: String,
    /// API istemcisinin son yanıtının ilk satırı, `--durum` için
    answer: String,
    /// Alttaki çekmecede görünen bölüm: "", "ag", "konsol", "depo"
    drawer: String,
    /// Çekmece açıldığından beri açılmış, kayıt tutan bölümler
    net_on: bool,
    console_on: bool,
    /// Biriken satırlar arayüze gönderilmek üzere
    drawer_waiting: bool,
    /// Sayfa değişince eski kayıtlar silinmesin
    keep: bool,
    /// Depo bölümünde görünenlerin özeti: (tür, ad, değerin başı)
    depot: Vec<(&'static str, String, String)>,
    vault: vault::Vault,
    /// Sistem şifrelerin anahtarını vermedi
    vault_refused: bool,
    identity: Identity,
    /// Kimlik kaç kez değişti
    identity_turn: u32,
    question: Option<logins::Question>,
    suggest: Option<suggest::Suggestion>,
    /// Panoya konan şifre
    copied: Option<(String, Instant)>,
    /// İçe aktarılan, şifrelerin açık yazdığı dosya
    imported: Option<PathBuf>,
    import_result: String,
    /// Bu bilgisayardaki tarayıcıların yer imi dosyaları: (ad, yer)
    sources: Vec<(String, PathBuf)>,
    downloads: Vec<Download>,
    /// Son açılan sağ tık menüsü; ekrandayken bırakılamaz
    menu: Option<muda::Menu>,
    menu_rows: Vec<popup::Entry>,
    /// Adres kutusunda yazılı metin, önerileri ve listesi
    typed: String,
    typing: Arc<AtomicU64>,
    hints: Vec<String>,
    rows: Vec<Value>,
    /// Ağ listesinden bir istek en son ne zaman tekrar gönderildi
    repeated: Option<Instant>,
    full_window: bool,
    /// Tam ekran isteyen sekme, yoksa 0
    full_page: u64,
    /// Sayfası çöken sekmeler ve son çökme anları
    crashes: BTreeMap<u64, Instant>,
    last_tick: Instant,
    quit: bool,
    /// Sekmesi kapanmış ama indirmesi süren görünümler: görünüm silinirse indirme de yarıda kalır
    finishing: Vec<(u64, Page)>,
    /// İndirme sürerken kapatmak istendi, soruldu
    asked_to_leave: Option<Instant>,
    closed_down: bool,
}

fn is_native(url: &str) -> bool {
    address::is_native(url) || url == TEXT_PAGE || Desk::own_kind(url)
}

/// Pencerenin CSS pikseli olarak içi.
fn inner_size(window: &Window) -> (u32, u32) {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    (size.width as u32, size.height as u32)
}

/// Şeması ve sondaki bölüsü atılmış adres.
fn short(url: &str) -> &str {
    url.split_once("://").map(|(_, rest)| rest).unwrap_or(url).trim_end_matches('/')
}

/// Kapalıysa beklenebilecek yerel sunucunun portu.
fn local_port(url: &str) -> Option<u16> {
    address::port_of(url).filter(|_| address::is_loopback(address::host_of(url)))
}

pub fn run(arguments: &[String], private: bool) {
    let paths = Paths::find();
    paths.create();
    let settings = store::parse_settings(&store::load(&paths.settings()));

    let directory = std::env::current_dir().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
    let mut requests = Vec::new();
    for argument in arguments.iter().skip(1).filter(|a| !a.starts_with("--")) {
        if argument.starts_with('>') {
            requests.push(argument.clone());
        } else if let Some(url) = address::target(argument, &directory, &settings.searches) {
            requests.push(url);
        }
    }
    if arguments.iter().any(|a| a == "--durum") {
        match system::send(&paths, &["durum".to_string()]) {
            Some(state) => println!("{state}"),
            None => std::process::exit(1),
        }
        return;
    }
    if !private && system::send(&paths, &requests).is_some() {
        return;
    }

    let mut events = EventLoopBuilder::<Event>::with_user_event();
    #[cfg(windows)]
    {
        use tao::platform::windows::EventLoopBuilderExtWindows;
        events.with_theme(Some(if settings.dark { Theme::Dark } else { Theme::Light }));
    }
    let events = events.build();
    let proxy = events.create_proxy();

    let window = WindowBuilder::new()
        .with_title(if private { "Tüy (gizli)" } else { "Tüy" })
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .with_min_inner_size(LogicalSize::new(560.0, 360.0))
        .with_theme(Some(if settings.dark { Theme::Dark } else { Theme::Light }))
        .with_background_color(if settings.dark { (0x18, 0x1b, 0x21, 255) } else { (0xe8, 0xea, 0xef, 255) });
    #[cfg(target_os = "macos")]
    let window = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        window.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true)
            // Pencere düğmeleri 46 piksellik üst satırın ortasına gelsin
            .with_traffic_light_inset(LogicalPosition::new(14.0, 25.0))
    };
    #[cfg(windows)]
    let window = {
        use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
        // Başlık çubuğu yoktur: sekmeler pencerenin tepesinde durur, düğmeleri arayüz çizer
        window.with_window_icon(tao::window::Icon::from_resource(1, None).ok()).with_decorations(false).with_undecorated_shadow(true)
    };
    let window = match window.build(&events) {
        Ok(window) => window,
        Err(error) => fatal(&format!("Pencere açılamadı: {error}")),
    };
    #[cfg(target_os = "macos")]
    let _menu = menu::install(&proxy);
    #[cfg(not(target_os = "macos"))]
    popup::listen(&proxy);

    if !private {
        let door = proxy.clone();
        system::listen(&paths, move |lines| {
            if lines.first().map(|l| l.as_str()) != Some("durum") {
                let _ = door.send_event(Event::Arguments(lines));
                return String::new();
            }
            let (sender, receiver) = mpsc::channel();
            let _ = door.send_event(Event::State(sender));
            receiver.recv_timeout(Duration::from_secs(4)).unwrap_or_default()
        });
    }

    let mut desk = Desk::new(window, proxy, settings, paths, private);
    if desk.settings.restore_session && !private {
        desk.restore();
    }
    desk.arguments(&requests);

    events.run(move |event, _, flow| {
        // Ağ olayları ekranın geri kalanını değiştirmez, yüzlercesi art arda gelebilir
        let quiet = matches!(event, Native::UserEvent(Event::Net(..) | Event::NetPast(..) | Event::Said(..) | Event::ShowDrawer));
        match event {
            Native::NewEvents(StartCause::ResumeTimeReached { .. }) => desk.tick(),
            Native::UserEvent(event) => desk.handle(event),
            Native::WindowEvent { event: WindowEvent::CloseRequested, .. } => desk.leave(),
            Native::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => desk.place(),
            // macOS'te Tüy varsayılan tarayıcıysa ya da simgesine dosya bırakılırsa
            Native::Opened { urls } => desk.arguments(&urls.iter().map(|u| u.to_string()).collect::<Vec<_>>()),
            Native::LoopDestroyed => desk.close_down(),
            _ => {}
        }
        if !quiet {
            desk.push();
        }
        if desk.quit {
            desk.close_down();
            *flow = ControlFlow::Exit;
            return;
        }
        // Bekleyen iş varken saniyede bir, yoksa on saniyede bir uyan
        let step = if desk.waiting.is_empty() && desk.watching.is_none() { 10 } else { 1 };
        *flow = ControlFlow::WaitUntil(desk.last_tick + Duration::from_secs(step));
    });
}

/// Pencere yokken görülebilecek tek yer: Windows'ta ileti kutusu, ötekilerde hata çıktısı.
fn fatal(message: &str) -> ! {
    eprintln!("tuy: {message}");
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
        use windows::core::{HSTRING, w};
        MessageBoxW(None, &HSTRING::from(message), w!("Tüy"), MB_ICONERROR);
    }
    std::process::exit(1)
}

/// Arayüzün tamamı tek belgede; dışarıdan betik ya da stil yükleyemez.
fn interface(dark: bool) -> String {
    include_str!("../../assets/masa/masa.html")
        .replace("/*STIL*/", include_str!("../../assets/masa/masa.css"))
        .replace("/*BETIK*/", include_str!("../../assets/masa/masa.js"))
        .replace("<!--SIMGE-->", include_str!("../../assets/tuy.svg"))
        .replace("{tema}", if dark { "koyu" } else { "acik" })
        .replace("{sistem}", std::env::consts::OS)
}

/// JSON metni, betiğin içine güvenle yazılabilir JavaScript değeridir.
fn script(function: &str, value: &Value) -> String {
    format!("tuy.{function}({value})")
}

impl Desk {
    fn new(window: Window, proxy: EventLoopProxy<Event>, settings: Settings, paths: Paths, private: bool) -> Desk {
        let domains = blocker::domains(&[blocker::BUILT_IN, &store::load(&paths.blocklist())]);
        #[cfg(target_os = "macos")]
        if settings.blocker {
            page::mac::compile_rules(&blocker::rules(&domains), &proxy);
        }
        #[cfg(target_os = "linux")]
        let fixed = {
            use gtk::prelude::*;
            use tao::platform::unix::WindowExtUnix;
            let fixed = gtk::Fixed::new();
            window.default_vbox().expect("tao penceresinin kutusu vardır").pack_start(&fixed, true, true, 0);
            fixed.show_all();
            fixed
        };
        let domains = if settings.blocker { domains } else { Vec::new() };
        let mut host = Host::new(
            &paths.data,
            private,
            &settings,
            domains,
            #[cfg(target_os = "linux")]
            fixed,
        );
        let users = Users::parse(&store::load(&paths.users()));
        if !private {
            users.removed().iter().for_each(|user| host.erase(*user, &proxy));
        }

        let html = interface(settings.dark);
        let post = proxy.clone();
        let started = proxy.clone();
        #[cfg(target_os = "linux")]
        let fixed = host.fixed.clone();
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let builder = host
            .builder(0)
            .with_bounds(Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: size.into() })
            .with_background_color(if settings.dark { (0x18, 0x1b, 0x21, 255) } else { (0xe8, 0xea, 0xef, 255) })
            .with_custom_protocol("tuy".to_string(), move |_, _| {
                wry::http::Response::builder()
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(html.clone().into_bytes().into())
                    .expect("sabit yanıt")
            })
            // Arayüz kendi belgesinden başka yere gidemez
            .with_navigation_handler(|url| url.starts_with("tuy://") || url.starts_with("http://tuy.arayuz/"))
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            // Linux'ta indirme işleyicileri ortaktır ve ilk eklenen kazanır: wry'nin varsayılanı klasörü değiştirmez
            .with_download_started_handler(move |url, path| {
                *path = page::free_path(&url, path);
                let _ = started.send_event(Event::DownloadStarted(0, url, path.clone()));
                true
            })
            .with_ipc_handler(move |request| {
                let _ = post.send_event(Event::Ui(request.body().clone()));
            })
            .with_url("tuy://arayuz/");
        #[cfg(target_os = "macos")]
        let builder = page::mac::catch_crash(builder, 0, &proxy);
        #[cfg(target_os = "linux")]
        let ui = Host::build(&fixed, builder, &window);
        #[cfg(not(target_os = "linux"))]
        let ui = builder.build_as_child(&window);
        let ui = match ui {
            Ok(ui) => ui,
            Err(error) if cfg!(windows) => fatal(&format!(
                "Microsoft Edge WebView2 açılamadı.\n\nKurulu değilse: https://go.microsoft.com/fwlink/p/?LinkId=2124703\n\n{error}"
            )),
            Err(error) => fatal(&format!("Arayüz açılamadı: {error}")),
        };
        #[cfg(windows)]
        let _ = page::win::catch_keys(&ui, &proxy).and_then(|()| page::win::catch_crash(&ui, 0, &proxy));
        #[cfg(target_os = "linux")]
        page::catch_crash(&ui, 0, &proxy);

        let side = settings.side_tabs;
        let mut known = Identity::parse(&store::load(&paths.identity()));
        if known.fresh {
            known.renew(inner_size(&window), system::random_u32);
            if !private {
                store::save(&paths.identity(), &known.text());
            }
        }
        Desk {
            tabs: Vec::new(),
            compare: None,
            split: None,
            ui,
            host,
            window,
            proxy,
            private,
            active: 0,
            next_id: 1,
            users,
            clearing: Vec::new(),
            closed: Vec::new(),
            bookmarks: store::parse_pages(&store::load(&paths.bookmarks())),
            history: if private { Vec::new() } else { store::parse_pages(&store::load(&paths.history())) },
            history_changed: false,
            session: String::new(),
            waiting: Vec::new(),
            watching: None,
            scanning: false,
            servers: Vec::new(),
            insets: [8.0, 46.0, 8.0, 40.0, 0.0, 12.0],
            #[cfg(windows)]
            processes: Vec::new(),
            side,
            ram: Vec::new(),
            ready: false,
            pushed: String::new(),
            offer: String::new(),
            find: String::new(),
            burst: page::Burst::default(),
            capturing: false,
            drawer: String::new(),
            fakes: Vec::new(),
            asked_real: String::new(),
            color: String::new(),
            answer: String::new(),
            net_on: false,
            console_on: false,
            drawer_waiting: false,
            keep: false,
            depot: Vec::new(),
            vault: vault::Vault::new(&paths.data),
            vault_refused: false,
            identity: known,
            identity_turn: 0,
            question: None,
            suggest: None,
            copied: None,
            imported: None,
            import_result: String::new(),
            sources: Vec::new(),
            downloads: if private { Vec::new() } else { Desk::load_downloads(&paths) },
            menu: None,
            menu_rows: Vec::new(),
            typed: String::new(),
            typing: Arc::default(),
            hints: Vec::new(),
            rows: Vec::new(),
            repeated: None,
            full_window: false,
            full_page: 0,
            crashes: BTreeMap::new(),
            last_tick: Instant::now().checked_sub(Duration::from_secs(8)).unwrap_or_else(Instant::now),
            quit: false,
            finishing: Vec::new(),
            asked_to_leave: None,
            closed_down: false,
            settings,
            paths,
        }
    }

    fn tell_ui(&self, function: &str, value: &Value) {
        let _ = self.ui.evaluate_script(&script(function, value));
    }

    fn note(&self, text: &str, secs: u32) {
        self.tell_ui("bildir", &json!([text, secs]));
    }

    /// Düğmeli bildirim: (yazı, çalışacak komut)
    fn note_with(&self, text: &str, secs: u32, actions: &[(&str, String)]) {
        self.tell_ui("bildir", &json!([text, secs, actions]));
    }

    // --- Sekmeler ---

    fn tab(&mut self, id: u64) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    fn current(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active)
    }

    fn current_page(&self) -> Option<&Page> {
        self.current().and_then(|t| t.page.as_ref())
    }

    /// Yeni sekme; `opener` varsa onun yanına, yoksa sona.
    fn add(&mut self, url: &str, title: &str, opener: u64, user: u32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let tab = Tab { user, ..Tab::new(id, url, title) };
        let at = self.tabs.iter().position(|t| t.id == opener).map(|i| i + 1).unwrap_or(self.tabs.len());
        self.tabs.insert(at, tab);
        self.keep_together(0);
        id
    }

    fn open(&mut self, url: &str) -> u64 {
        let id = self.add(url, "", 0, 0);
        self.select(id);
        id
    }

    fn select(&mut self, id: u64) {
        if self.tab(id).is_some() {
            self.activate(id);
            self.focus();
        }
    }

    /// Sekmeyi etkin yapar; klavye odağına dokunmaz.
    fn activate(&mut self, id: u64) {
        for seen in [Some(self.active), self.partner()].into_iter().flatten() {
            if let Some(tab) = self.tab(seen) {
                tab.last_used = now();
            }
        }
        if self.active != id {
            self.forget_typed();
        }
        self.active = id;
        self.find.clear();
        if self.full_page != 0 && self.full_page != id {
            self.full_page = 0;
            self.update_full();
        }
        // Sonradan kurulan ya da gösterilen sayfa listenin üstüne biner: her sekmede yenisi kurulur
        self.suggest = None;
        self.wake(id);
        self.follow();
        self.place();
        if self.current().is_some_and(|t| t.url.is_empty()) {
            self.look_for_servers();
        }
    }

    fn focus(&self) {
        match (self.current_page(), self.current()) {
            (Some(page), _) => {
                let _ = page.view.focus();
            }
            (None, Some(tab)) if tab.url == address::API_PAGE => self.focus_ui("istek"),
            (None, Some(tab)) if tab.url.is_empty() => self.focus_ui("adres"),
            (None, Some(tab)) if Desk::own_kind(&tab.url) => self.focus_ui("yonetim"),
            _ => {}
        }
    }

    fn focus_ui(&self, field: &str) {
        let _ = self.ui.focus();
        self.tell_ui("odak", &json!(field));
    }

    /// Sekmenin görünümünü kurar. Uyuyan sekme kaldığı yerden devam eder.
    fn wake(&mut self, id: u64) {
        let bounds = self.bounds(id);
        let Some(at) = self.tabs.iter().position(|t| t.id == id) else { return };
        let tab = &self.tabs[at];
        if tab.page.is_some() || tab.failed.is_some() || is_native(&tab.url) {
            return;
        }
        if let Some(port) = local_port(&tab.url).filter(|port| !system::is_listening(*port)) {
            self.wait_for_server(id, port);
            return;
        }
        let (net_on, console_on) = (self.net_on && id == self.active, self.console_on && id == self.active);
        let (phone, turn) = (self.identity.phone_width(), self.identity_turn);
        let tab = &mut self.tabs[at];
        tab.identity_turn = turn;
        match phone {
            Some(width) if tab.phone_width || tab.width == 0.0 => (tab.width, tab.phone_width) = (width, true),
            None if tab.phone_width => (tab.width, tab.phone_width) = (0.0, false),
            _ => {}
        }
        tab.net = net_on.then(|| net::Log::new(&tab.url));
        tab.console = console_on.then(console::Log::new);
        let tab = &self.tabs[at];
        match self.host.open(&self.window, &self.proxy, tab, &self.settings, &self.identity, fake::script(&self.fakes).as_deref(), bounds) {
            Ok(page) => {
                let tab = &mut self.tabs[at];
                tab.page = Some(page);
                tab.loading = true;
                tab.return_to = tab.scroll;
            }
            Err(error) => self.tabs[at].failed = Some(("Sayfa açılamadı".to_string(), error.to_string())),
        }
    }

    /// Görünümü yok eder; geriye adres, başlık ve kaydırma yeri kalır.
    fn sleep(&mut self, id: u64) {
        if let Some(tab) = self.tab(id) {
            tab.page = None;
            tab.loading = false;
            tab.dirty = false;
        }
    }

    fn load(&mut self, id: u64, url: &str) {
        let Some(tab) = self.tab(id) else { return };
        if is_native(url) && tab.page.is_some() {
            self.open(url);
            return;
        }
        tab.url = url.to_string();
        tab.title.clear();
        tab.icon.clear();
        tab.failed = None;
        tab.scroll = 0;
        tab.return_to = 0;
        self.waiting.retain(|w| w.0 != id);
        let closed = local_port(url).filter(|port| !system::is_listening(*port));
        let tab = self.tab(id).expect("yukarıda bulundu");
        match (&tab.page, closed) {
            (_, Some(port)) => self.wait_for_server(id, port),
            (Some(page), None) => {
                page.load(url);
                tab.loading = true;
            }
            (None, None) => self.wake(id),
        }
        self.show_drawer();
        self.place();
        if id == self.active {
            self.focus();
        }
    }

    /// Ayarı görünüm kurulurken verilen sekmeyi yeniden kurar.
    fn rebuild(&mut self, id: u64) {
        let Some(tab) = self.tab(id) else { return };
        if let Some(page) = tab.page.take() {
            self.let_go(id, page);
            self.wake(id);
            self.place();
        }
    }

    /// Uyutulursa bir şey kaybolur: yazı, ses, indirme, geliştirici araçları.
    fn is_busy(&self, tab: &Tab) -> bool {
        tab.dirty || tab.keep_awake || self.is_downloading(tab.id) || tab.page.as_ref().is_some_and(|p| p.view.is_devtools_open() || p.is_playing())
    }

    /// Kimlik görünüm kurulurken verilir: açık sekme yeniden kurulur, ötekiler uyur ve seçilince yenisiyle gelir.
    fn set_identity(&mut self, new: Identity, wipe: bool) {
        let change = new.change(&self.identity);
        self.identity = new;
        if !self.private {
            store::save(&self.paths.identity(), &self.identity.text());
        }
        let Some(change) = change else { return };
        self.identity_turn += 1;
        self.end_compare();
        let active = self.active;
        let awake: Vec<(u64, bool)> = self.tabs.iter().filter(|t| t.page.is_some()).map(|t| (t.id, if t.id == active { t.dirty } else { self.is_busy(t) })).collect();
        let mut left = 0;
        for (id, busy) in awake {
            match busy {
                true => left += 1,
                false if id == active && !wipe => self.rebuild(id),
                false => {
                    // Etkin sekmede indirme sürüyor olabilir: görünümü bitene kadar saklanır
                    if let Some(page) = self.tab(id).and_then(|t| t.page.take()) {
                        self.let_go(id, page);
                    }
                    self.sleep(id);
                }
            }
        }
        if wipe {
            // Silme arkada yürür; sayfa eski çerezlerle açılmasın diye biraz beklenir
            if let Err(error) = self.clear_everyone() {
                return self.note(&format!("Çerezler silinemedi: {error}"), 8);
            }
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(700));
                let _ = proxy.send_event(Event::Wake(active));
            });
        }
        let wiped = if wipe { ". Çerezler silindi" } else { "" };
        match left {
            0 => self.note(&format!("{change}{wiped}"), 4),
            _ if self.current().is_some_and(|t| t.page.is_some() && t.identity_turn != self.identity_turn) => {
                self.note_with(&format!("{change}{wiped}. Bu sayfada yazdıkların var, silinmesin diye yenilenmedi"), 12, &[("Yenile", "yenile".to_string())])
            }
            _ => self.note(&format!("{change}{wiped}. {left} sekme eskisiyle kaldı (yazı, ses ya da indirme var), yenileyince geçer"), 9),
        }
        if !wipe {
            // Bölünmüş ekranın öteki yarısı da uyumuştu
            self.place();
        }
        self.soon(1200);
    }

    /// `>kimlik …`
    fn identity_command(&mut self, argument: &str) {
        let (name, value) = argument.split_once(' ').map(|(name, value)| (name, value.trim())).unwrap_or((argument, ""));
        let mut new = self.identity.clone();
        match name {
            "" => {
                let _ = self.ui.focus();
                return self.tell_ui("panel", &json!("kimlik"));
            }
            "yeni" => {
                new.renew(inner_size(&self.window), system::random_u32);
                let wipe = new.wipe;
                return self.set_identity(new, wipe);
            }
            "gercek" => new.clear(),
            "her-acilista" => new.fresh = !new.fresh,
            "cerez-sil" => new.wipe = !new.wipe,
            // Dilin ve dilimin gerçekten var olduğuna motor bakar, `kimlik-yaz` ile döner
            "dil" | "saat" => return self.tell_ui("kimlikSina", &json!([name, value])),
            _ if value.is_empty() && new.set_device(name, inner_size(&self.window), system::random_u32) => {}
            _ => return self.note("Örnek: >kimlik yeni · >kimlik iphone · >kimlik dil ja-JP · >kimlik saat Asia/Tokyo · >kimlik gercek", 8),
        }
        self.set_identity(new, false);
    }

    fn close(&mut self, id: u64) {
        let Some(at) = self.tabs.iter().position(|t| t.id == id) else { return };
        let mut tab = self.tabs.remove(at);
        self.waiting.retain(|w| w.0 != id);
        let other = self.leave_split(id);
        if !is_native(&tab.url) && !self.private {
            self.closed.push(Entry { extra: Desk::user_mark(tab.user), ..Entry::new(&tab.url, &tab.title) });
            if self.closed.len() > 20 {
                self.closed.remove(0);
            }
        }
        if let Some(page) = tab.page.take() {
            self.let_go(id, page);
        }
        if self.tabs.is_empty() {
            self.leave();
            if !self.quit {
                self.open("");
            }
        } else if self.active == id {
            // Bölünmüş ekranda kapanan yarının yerini öteki alır
            let next = other.unwrap_or(self.tabs[at.min(self.tabs.len() - 1)].id);
            self.select(next);
        } else if other.is_some() {
            self.place();
        }
    }

    fn wait_for_server(&mut self, id: u64, port: u16) {
        if let Some(page) = self.tab(id).and_then(|tab| tab.page.take()) {
            self.let_go(id, page);
        }
        if let Some(tab) = self.tab(id) {
            tab.loading = false;
            tab.failed = Some(("Sunucu kapalı".to_string(), "Ayağa kalkınca bu sayfa kendiliğinden yüklenecek.".to_string()));
        }
        self.waiting.retain(|w| w.0 != id);
        self.waiting.push((id, port));
    }

    // --- Yerleşim ---

    /// Sayfaya ayrılan yer: sol, üst, en, boy
    fn area(&self) -> (f64, f64, f64, f64) {
        let size = self.window.inner_size().to_logical::<f64>(self.window.scale_factor());
        let [left, top, right, bottom, shift, _] = self.insets;
        // GTK, taşan görünüm için pencereyi büyütür; ötekilerde taşan kısım görünmez
        let hidden = if cfg!(target_os = "linux") { shift } else { 0.0 };
        (left, top + shift, (size.width - left - right).max(50.0), (size.height - top - bottom - hidden).max(50.0))
    }

    /// Sekmenin sayfası pencerenin neresinde durur
    fn bounds(&self, id: u64) -> Rect {
        let (left, top, across, down) = self.area();
        let (start, across) = self.half_of(id, across);
        let left = left + start;
        let width = self.tabs.iter().find(|t| t.id == id).map_or(0.0, |t| t.width);
        let used = if width > 0.0 { width.min(across) } else { across };
        Rect { position: LogicalPosition::new(left + (across - used) / 2.0, top).into(), size: LogicalSize::new(used, down).into() }
    }

    fn column_bounds(&self) -> (f64, Vec<Rect>) {
        let (left, top, across, down) = self.area();
        let (scale, columns) = columns(across);
        let rect = |(x, width): &(f64, f64)| Rect {
            position: LogicalPosition::new(left + x, top + LABELS).into(),
            size: LogicalSize::new(*width, (down - LABELS).max(50.0)).into(),
        };
        (scale, columns.iter().map(rect).collect())
    }

    // --- Yan yana genişlikler ---

    fn start_compare(&mut self) {
        let (scale, bounds) = self.column_bounds();
        let Some(tab) = self.current().filter(|t| t.page.is_some()) else {
            self.note("Önce bir site aç", 4);
            return;
        };
        let (of, url, user, js, blocker) = (tab.id, tab.url.clone(), tab.user, tab.js, tab.blocker);
        self.suggest = None;
        let mut others = Vec::new();
        for bounds in &bounds[..bounds.len() - 1] {
            let id = self.next_id;
            self.next_id += 1;
            let copy = Tab { user, js, blocker, zoom: scale, ..Tab::new(id, &url, "") };
            match self.host.open(&self.window, &self.proxy, &copy, &self.settings, &self.identity, fake::script(&self.fakes).as_deref(), *bounds) {
                Ok(page) => others.push(page),
                Err(error) => return self.note(&format!("Açılamadı: {error}"), 7),
            }
        }
        self.compare = Some(Compare { tab: of, url, others });
        self.place();
    }

    fn end_compare(&mut self) {
        let Some(compare) = self.compare.take() else { return };
        if let Some(Tab { page: Some(page), zoom, .. }) = self.tab(compare.tab) {
            let _ = page.view.zoom(*zoom);
        }
        self.place();
    }

    /// Sekme değiştiyse öteki genişlikleri kapatır, sayfa değiştiyse onları da oraya götürür.
    fn follow_compare(&mut self) {
        let Some(compare) = &self.compare else { return };
        let Some(tab) = self.current().filter(|t| t.id == compare.tab && t.page.is_some() && t.failed.is_none()) else {
            self.end_compare();
            return;
        };
        if !tab.loading && tab.url != compare.url {
            let url = tab.url.clone();
            if let Some(compare) = &mut self.compare {
                compare.others.iter().for_each(|page| page.load(&url));
                compare.url = url;
            }
        }
    }

    fn place(&mut self) {
        let size = self.window.inner_size().to_logical::<f64>(self.window.scale_factor());
        let _ = self.ui.set_bounds(Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: size.into() });
        self.follow_suggestion();
        if self.capturing {
            return;
        }
        let active = self.active;
        let partner = self.partner();
        if let Some(id) = partner {
            self.wake(id);
        }
        let (corner, factor) = (self.insets[5], self.window.scale_factor());
        let beside = partner.map(|id| self.bounds(id));
        let mut bounds = self.bounds(active);
        let mut scale = None;
        let (shrink, columns) = self.column_bounds();
        if let Some(compare) = self.compare.as_mut().filter(|c| c.tab == active) {
            for (page, column) in compare.others.iter_mut().zip(&columns) {
                page.round(*column, corner, factor);
                let _ = page.view.zoom(shrink);
                let _ = page.view.set_bounds(*column);
            }
            bounds = columns[columns.len() - 1];
            scale = Some(shrink);
        }
        for tab in &mut self.tabs {
            let Some(page) = &mut tab.page else { continue };
            if tab.id == active {
                if let Some(scale) = scale {
                    let _ = page.view.zoom(tab.zoom * scale);
                }
                let _ = page.view.set_bounds(bounds);
                page.round(bounds, corner, factor);
            } else if let Some(bounds) = beside.filter(|_| Some(tab.id) == partner) {
                let _ = page.view.set_bounds(bounds);
                page.round(bounds, corner, factor);
            }
            page.show(tab.id == active || Some(tab.id) == partner);
        }
    }

    /// Etkin sayfanın penceredeki yeri (sol, üst, en, boy) ve yakınlığı
    fn page_frame(&self) -> ([f64; 4], f64) {
        let tab = self.current();
        let (scale, bounds) = match self.compare.as_ref().filter(|c| c.tab == self.active) {
            Some(_) => {
                let (scale, columns) = self.column_bounds();
                (scale, columns[columns.len() - 1])
            }
            None => (1.0, self.bounds(self.active)),
        };
        let factor = self.window.scale_factor();
        let (at, size) = (bounds.position.to_logical::<f64>(factor), bounds.size.to_logical::<f64>(factor));
        ([at.x, at.y, size.width, size.height], scale * tab.map_or(1.0, |t| t.zoom))
    }

    // --- RAM ---

    fn total_mb(&self) -> u64 {
        self.ram.iter().map(|share| share.kb).sum::<u64>() / 1024
    }

    fn measure(&mut self) {
        // Hangi süreçte hangi sitenin olduğu sonradan gelir (Event::Processes), sayılar beklemez
        #[cfg(windows)]
        page::win::ask_processes(&self.ui, &self.proxy);
        self.count_memory();
    }

    fn count_memory(&mut self) {
        let awake = || self.tabs.iter().filter_map(|t| t.page.as_ref().map(|page| (t, page)));
        #[cfg(not(windows))]
        let views: Vec<(u64, &WebView)> =
            [(0, &self.ui)].into_iter().chain(awake().map(|(tab, page)| (tab.id, &page.view))).chain(self.suggestion_view().map(|view| (0, view))).collect();
        #[cfg(not(windows))]
        let found = system::measure(&views);
        #[cfg(windows)]
        let found = {
            let tabs: Vec<(u64, &str)> = awake().map(|(tab, _)| (tab.id, tab.url.as_str())).collect();
            system::measure(|pid| system::owner(&self.processes, pid, &tabs))
        };
        let site = |id| self.tabs.iter().find(|t: &&Tab| t.id == id).map_or(String::new(), |t| address::site_name(&t.url));
        self.ram = system::shares(found, site);
    }

    fn sleep_by(&mut self, limits: Limits, used_mb: u64) -> usize {
        let states: Vec<TabState> = self
            .tabs
            .iter()
            .map(|t| TabState {
                id: t.id,
                awake: t.page.is_some(),
                active: self.is_visible(t.id),
                busy: self.is_busy(t),
                last_used: t.last_used,
            })
            .collect();
        let chosen = sleep::choose(&states, limits, now(), used_mb);
        for id in &chosen {
            self.sleep(*id);
        }
        if !chosen.is_empty() {
            self.soon(1200);
        }
        chosen.len()
    }

    /// Bellek göstergesini bekletmeden tazeler.
    fn soon(&self, millis: u64) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(millis));
            let _ = proxy.send_event(Event::Tick);
        });
    }

    fn tick(&mut self) {
        self.last_tick = Instant::now();
        self.forget_old_question();
        self.drop_old_suggestion();
        self.end_clearing();
        for (id, port) in self.waiting.clone() {
            if system::is_listening(port) {
                let url = self.tab(id).map(|t| t.url.clone()).unwrap_or_default();
                self.load(id, &url);
            }
        }
        self.scan();
        self.measure();
        self.sleep_by(self.settings.limits, self.total_mb());
        if self.current().is_some_and(|t| t.url.is_empty()) || self.partner().is_some_and(|id| self.tabs.iter().any(|t| t.id == id && t.url.is_empty())) {
            self.look_for_servers();
        }
        self.save();
    }

    /// İzlenen klasörü arkada tarar: ağ klasöründe (Windows'tan WSL'e bakmak gibi) saniyeler sürebilir.
    fn scan(&mut self) {
        self.watching = self.watching.take().filter(|watching| self.tabs.iter().any(|t| t.id == watching.tab));
        let Some(watching) = self.watching.as_ref().filter(|_| !self.scanning) else { return };
        let (directory, proxy) = (watching.directory.clone(), self.proxy.clone());
        self.scanning = true;
        std::thread::spawn(move || {
            let mark = watch::mark(&directory);
            let _ = proxy.send_event(Event::Scanned(directory, mark));
        });
    }

    fn scanned(&mut self, directory: PathBuf, mark: u64) {
        self.scanning = false;
        let Some(watching) = self.watching.as_mut().filter(|watching| watching.directory == directory) else { return };
        let changed = watching.mark.replace(mark).is_some_and(|before| before != mark);
        let id = watching.tab;
        if let Some(page) = self.tab(id).and_then(|t| t.page.as_ref()).filter(|_| changed) {
            page.reload(true);
        }
    }

    fn look_for_servers(&self) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let _ = proxy.send_event(Event::Servers(system::dev_servers()));
        });
    }

    // --- Kayıt ---

    fn save(&mut self) {
        if self.private {
            return;
        }
        if self.history_changed {
            self.history_changed = false;
            store::save_quick(&self.paths.history(), &store::format_pages(&self.history));
        }
        let mut pages = Vec::new();
        for tab in self.tabs.iter().filter(|t| !t.url.is_empty() && t.url != TEXT_PAGE) {
            // "*" etkin sekmeyi gösterir
            let star = if tab.id == self.active { "*" } else { "" };
            pages.push(Entry { extra: Desk::user_mark(tab.user), ..Entry::new(&format!("{star}{}", tab.url), &tab.title) });
        }
        let session = store::format_pages(&pages);
        if session != self.session {
            store::save_quick(&self.paths.session(), &session);
            self.session = session;
        }
    }

    fn restore(&mut self) {
        let mut active = 0;
        for entry in store::parse_pages(&store::load(&self.paths.session())) {
            let (url, was_active) = match entry.url.strip_prefix('*') {
                Some(url) => (url, true),
                None => (entry.url.as_str(), false),
            };
            let user = self.users.settle(entry.extra.parse::<u32>().unwrap_or(0));
            let id = self.add(url, &entry.title, 0, user);
            if was_active || active == 0 {
                active = id;
            }
        }
        self.active = active;
        self.save_users();
    }

    fn close_down(&mut self) {
        if std::mem::replace(&mut self.closed_down, true) {
            return;
        }
        self.save();
        self.forget_copied(true);
        if !self.private {
            system::close_door(&self.paths);
        }
        self.tabs.clear();
        self.finishing.clear();
        self.clearing.clear();
        self.host.close();
        self.quit = true;
    }

    /// Programı kapatır; indirme sürüyorsa önce sorar.
    fn leave(&mut self) {
        let asked = self.asked_to_leave.is_some_and(|at| at.elapsed() < Duration::from_secs(12));
        self.quit = asked || !self.has_downloads();
        if !self.quit {
            self.asked_to_leave = Some(Instant::now());
            self.note_with("İndirme sürüyor. Kapatırsan yarım kalır", 12, &[("Yine de kapat", "cik".to_string())]);
        }
    }

    // --- Olaylar ---

    /// Komut satırından ya da ikinci çağrıdan gelen adresler ve `>komut`lar.
    fn arguments(&mut self, lines: &[String]) {
        for line in lines.iter().filter(|l| !l.is_empty()) {
            match line.strip_prefix('>') {
                Some(command) => {
                    if self.current().is_none() {
                        self.open("");
                    }
                    self.run(command.trim());
                }
                None => {
                    self.open(line);
                }
            }
        }
        if self.tabs.is_empty() || (lines.is_empty() && self.ready) {
            self.open("");
        } else if lines.is_empty() {
            self.select(self.active);
        }
        self.window.set_minimized(false);
        self.window.set_focus();
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Ui(text) => {
                if let Ok(Value::Array(parts)) = serde_json::from_str::<Value>(&text) {
                    self.ui_said(&parts);
                }
            }
            Event::Page(id, text) => self.page_said(id, &text),
            Event::Login(id, url, text) => self.login_said(id, &url, &text),
            Event::Import(path) => self.import_logins(path),
            Event::ForgetCopied => self.forget_copied(false),
            Event::Suggest(text) => self.suggestion_said(&text),
            Event::Made(id, login) if id == self.active => self.made_said(*login),
            Event::Made(..) => {}
            Event::Title(id, title) => {
                let private = self.private;
                let Some(tab) = self.tab(id) else { return };
                if title.is_empty() || tab.page.is_none() {
                    return;
                }
                tab.title = title.clone();
                tab.had_page = true;
                let url = tab.url.clone();
                if !private {
                    store::visit(&mut self.history, &url, &title, now());
                    self.history_changed = true;
                }
            }
            Event::Moved(id) => self.page_said(id, "adres"),
            Event::Loading(id, finished, url) => self.loading(id, finished, &url),
            Event::Failed(id, url, detail) => {
                let Some(tab) = self.tab(id) else { return };
                if !url.is_empty() {
                    tab.url = url;
                }
                let url = tab.url.clone();
                if let Some(port) = local_port(&url).filter(|port| !system::is_listening(*port)) {
                    self.wait_for_server(id, port);
                } else {
                    if let Some(page) = self.tab(id).and_then(|tab| tab.page.take()) {
                        self.let_go(id, page);
                    }
                    if let Some(tab) = self.tab(id) {
                        tab.loading = false;
                        tab.failed = Some(("Sayfa açılamadı".to_string(), detail));
                    }
                }
            }
            Event::Open { opener, url, background } => self.open_from_page(opener, &url, background),
            Event::External(url) => {
                let scheme = url.split(':').next().unwrap_or("").to_ascii_lowercase();
                if EXTERNAL.contains(&scheme.as_str()) {
                    self.tell_ui("sor", &json!(url));
                    self.offer = url;
                } else {
                    self.note(&format!("Bu sayfa \"{scheme}:\" adresi açmak istedi; izin verilmedi."), 6);
                }
            }
            Event::Run(command) => self.run(&command),
            Event::Note(text, secs) => self.note(&text, secs),
            Event::ToApi(request) => {
                self.run("api");
                self.fill_request(&request);
            }
            Event::Bookmarks(path) => self.import_bookmarks(path),
            Event::Hints(turn, hints) => self.hints_came(turn, hints),
            Event::Found(of, count) => {
                if of == self.find {
                    self.tell_ui("bulunan", &json!(count));
                }
            }
            Event::DownloadStarted(id, url, path) => self.download_started(id, url, path),
            Event::DownloadDone(url, done) => self.download_done(&url, done),
            Event::DownloadTick => self.download_tick(),
            Event::Full(id, on) => self.page_full(id, on),
            Event::Crashed(id) => self.crashed(id),
            #[cfg(windows)]
            Event::EngineGone => {
                use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};
                self.save();
                // Kapanırken Windows motoru bizden önce durdurabilir
                if self.quit || unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 {
                    std::process::exit(0);
                }
                let tabs = if self.private { "" } else { ": sekmelerin geri gelir" };
                fatal(&format!("Microsoft Edge WebView2 beklenmedik şekilde kapandı.\n\nTüy'ü yeniden aç{tabs}."));
            }
            #[cfg(windows)]
            Event::Processes(known) => {
                self.processes = known;
                self.count_memory();
            }
            Event::Answer(answer) => {
                self.answer = answer["durum"].as_str().unwrap_or("").to_string();
                self.tell_ui("yanit", &answer);
            }
            Event::Servers(servers) => self.servers = servers,
            Event::Arguments(lines) => self.arguments(&lines),
            Event::State(sender) => {
                self.measure();
                let _ = sender.send(self.state());
            }
            Event::Source(url, text) => self.show_text(&url, &text),
            Event::Net(id, seen) => {
                if let Some(log) = self.tab(id).and_then(|t| t.net.as_mut()) {
                    log.see(seen);
                    self.show_drawer();
                }
            }
            Event::NetPast(id, first, answer) => {
                if let Some(log) = self.tab(id).and_then(|t| t.net.as_mut()) {
                    log.fill(&answer, first);
                    self.show_drawer();
                }
            }
            #[cfg(not(target_os = "linux"))]
            Event::Color(Ok(color)) => {
                let text = crate::tools::describe_color(color);
                self.color = text.split(' ').next().unwrap_or("").to_string();
                self.copy(&self.color);
                self.note(&format!("{text} · ilki panoya kopyalandı"), 8);
            }
            #[cfg(not(target_os = "linux"))]
            Event::Color(Err(reason)) => self.note(&reason, 5),
            Event::Latest(latest) => {
                let own = env!("CARGO_PKG_VERSION");
                match latest {
                    Some(version) if !http::is_newer(&version, own) => return self.note(&format!("Güncelsin: {own}"), 5),
                    Some(version) => self.note(&format!("Yeni sürüm var: {version} (sendeki {own}). İndirip eskisinin üstüne kur"), 12),
                    None => self.note(&format!("Sürüm buradan öğrenilemedi, yayın sayfası açıldı. Sendeki: {own}"), 12),
                }
                self.open(http::RELEASES);
            }
            Event::Said(id, said) => self.hear(id, said),
            #[cfg(not(windows))]
            Event::Evaluate(id, source, kind) => self.evaluate_as(id, source, &kind),
            Event::Depot(id, answer) => self.show_depot(id, &answer),
            Event::DepotReady(id, all) => {
                if id == self.active && self.drawer == "depo" {
                    let start = |value: &Value| value.as_str().unwrap_or("").chars().take(80).collect::<String>();
                    self.depot.clear();
                    for cookie in all["cerez"].as_array().into_iter().flatten() {
                        self.depot.push(("cerez", start(&cookie["ad"]), start(&cookie["deger"])));
                    }
                    for kind in ["yerel", "oturum"] {
                        self.depot.extend(all[kind].as_array().into_iter().flatten().map(|row| (kind, start(&row[0]), start(&row[1]))));
                    }
                    self.tell_ui("depo", &all);
                }
            }
            Event::DepotChanged(id) if id == self.active && self.drawer == "depo" => self.read_depot(),
            Event::DepotChanged(_) => {}
            Event::ShowDrawer => self.send_drawer(),
            Event::Wake(id) => {
                self.wake(id);
                self.place();
            }
            Event::Erased(user) => {
                self.users.forget(user);
                self.save_users();
            }
            Event::CookiesCleared(id) => self.clear_storage(id),
            Event::Capture(id, size) => self.capture(id, &size),
            Event::CaptureReady(id) => self.capture_now(id, (0.0, 0.0)),
            Event::Captured => {
                self.capturing = false;
                self.place();
            }
            Event::RulesReady => {
                let on = self.settings.blocker;
                for tab in &self.tabs {
                    if let Some(page) = &tab.page {
                        page.set_blocker(on && tab.blocker);
                    }
                }
            }
            Event::Scanned(directory, mark) => self.scanned(directory, mark),
            Event::Tick => {
                self.drop_old_suggestion();
                self.measure();
                self.sleep_by(self.settings.limits, self.total_mb());
            }
        }
    }

    fn loading(&mut self, id: u64, finished: bool, url: &str) {
        let (private, keep) = (self.private, self.keep);
        let Some(tab) = self.tab(id) else { return };
        let Some(page) = &tab.page else { return };
        tab.loading = !finished;
        if finished {
            if tab.return_to > 0 {
                page.run(&format!("scrollTo(0, {})", tab.return_to));
                tab.return_to = 0;
            }
            if tab.night {
                page.run(&night(true));
            }
            self.soon(1200);
            if self.drawer == "depo" && id == self.active {
                self.read_depot();
            }
            return;
        }
        // Windows'ta konsolun kendi akışındaki olay siler: böylece ilk satırlar kaybolmaz
        if let Some(log) = tab.console.as_mut().filter(|_| !keep && !cfg!(windows)) {
            log.clear();
        }
        if let Some(log) = tab.net.as_mut().filter(|_| !keep && !url.is_empty() && url != "about:blank") {
            log.navigated(url);
        }
        tab.dirty = false;
        tab.logins = None;
        self.login_went_through(id);
        if id == self.active {
            self.suggest = None;
        }
        let Some(tab) = self.tab(id) else { return };
        if url.is_empty() || url == "about:blank" || url.starts_with("chrome-error:") {
            return;
        }
        if address::host_of(url) != address::host_of(&tab.url) {
            tab.icon.clear();
        }
        if tab.url != url {
            tab.title.clear();
        }
        if tab.return_to == 0 {
            tab.scroll = 0;
        }
        tab.url = url.to_string();
        if !private {
            store::visit(&mut self.history, url, "", now());
            self.history_changed = true;
        }
    }

    /// Süreci ölen sayfa ekrandaysa yeniden yüklenir, arkadaysa uyumuş sayılır.
    fn crashed(&mut self, id: u64) {
        // Yüklenir yüklenmez yine ölen sayfa durmadan denenmesin
        let again = self.crashes.insert(id, Instant::now()).is_some_and(|last| last.elapsed() < Duration::from_secs(20));
        if id == 0 {
            if again {
                std::thread::sleep(Duration::from_secs(1));
            }
            // Arayüz yüklenince "hazir" der, her şey ona baştan gönderilir
            self.ready = false;
            let _ = self.ui.reload();
            return;
        }
        if self.full_page == id {
            self.page_full(id, false);
        }
        let visible = self.is_visible(id);
        let Some(tab) = self.tab(id) else {
            // Yan yana açılan genişliklerden biri
            let others = self.compare.iter().flat_map(|c| &c.others);
            return others.filter(|page| page.id == id && !again).for_each(|page| page.reload(false));
        };
        if !visible && (again || !tab.keep_awake) {
            return self.sleep(id);
        }
        let Some(page) = &tab.page else { return };
        tab.dirty = false;
        tab.loading = !again;
        if !again {
            tab.return_to = tab.scroll;
            page.reload(false);
        }
        match (visible, again) {
            (true, true) => self.note("Sayfa yine beklenmedik şekilde kapandı. F5 ile yeniden yükleyebilirsin", 12),
            (true, false) => self.note("Sayfa beklenmedik şekilde kapandı, yeniden yüklendi", 7),
            _ => {}
        }
    }

    /// Sayfanın yazdıkları. Sayfa da aynı yoldan yazabildiği için hiçbiri yetki vermez.
    fn page_said(&mut self, id: u64, text: &str) {
        if let Some(value) = text.strip_prefix("govde:") {
            let answer: Value = serde_json::from_str(value).unwrap_or_default();
            if !self.asked_real.is_empty() && answer[0].as_str() == Some(self.asked_real.as_str()) {
                self.asked_real.clear();
                self.tell_ui("sahteGovde", &answer);
            }
            return;
        }
        let (name, value) = text.split_once(':').unwrap_or((text, ""));
        // Bölünmüş ekranda öteki yarıya basıldı. Yalan söyleyen sayfa en çok kendi yarısını etkin gösterir
        if name == "odak" {
            if self.partner() == Some(id) {
                self.activate(id);
            }
            return;
        }
        let Some(tab) = self.tab(id) else { return };
        let Some(page) = &tab.page else { return };
        match name {
            "kirli" => tab.dirty = true,
            "temiz" => tab.dirty = false,
            "kaydir" => tab.scroll = value.parse::<u32>().unwrap_or(0).min(10_000_000),
            // Adresi sayfadan değil görünümün kendisinden öğreniyoruz
            "adres" => {
                if let Ok(url) = page.view.url() {
                    if !url.is_empty() && url != "about:blank" {
                        tab.url = url;
                    }
                }
            }
            "simge" => {
                let usable = ["http://", "https://", "data:image/"].iter().any(|start| value.starts_with(start));
                tab.icon = if usable { value.to_string() } else { String::new() };
                tab.had_page |= usable;
            }
            "renk" if value.is_empty() || (value.len() == 6 && value.bytes().all(|b| b.is_ascii_hexdigit())) => tab.tint = value.to_string(),
            "arka" => self.open_from_page(id, value, true),
            "sahte" => {
                let said: Value = serde_json::from_str(value).unwrap_or_default();
                let text = |i: usize| said[i].as_str().unwrap_or("").to_string();
                let (status, bytes, took) = (said[2].as_u64().unwrap_or(0) as u16, said[3].as_u64().unwrap_or(0), said[4].as_f64().unwrap_or(0.0));
                if let Some(log) = tab.net.as_mut() {
                    log.see(net::Seen::Faked { method: text(0), url: text(1), status, bytes, took });
                    self.show_drawer();
                }
            }
            // Yalnızca kullanıcı az önce tekrar gönder dediyse; metin sayfadan geldiği için gösterilmez
            "tekrar" if self.repeated.take().is_some_and(|at| at.elapsed() < Duration::from_secs(60)) => {
                self.note("Tekrar gönderilemedi: site bu isteğe izin vermedi ya da sunucuya ulaşılamadı. API istemcisinde açıp oradan gönderebilirsin", 9);
            }
            "konsol" => {
                if let Some(said) = console::from_page(value) {
                    self.hear(id, said);
                }
            }
            _ => {}
        }
    }

    fn open_from_page(&mut self, opener: u64, url: &str, background: bool) {
        let (user, from_disk) = self.tab(opener).map_or((0, false), |t| (t.user, t.url.starts_with("file:")));
        // Diskteki sayfayı yalnızca diskteki sayfa açabilir
        let allowed = ["http://", "https://", "about:"].iter().any(|start| url.starts_with(start)) || (from_disk && url.starts_with("file:"));
        if !allowed || !self.burst.allows() {
            return;
        }
        let id = self.add(url, "", opener, user);
        if background {
            if self.settings.load_in_background {
                self.wake(id);
                self.place();
            }
        } else {
            self.select(id);
        }
    }

    fn ui_said(&mut self, parts: &[Value]) {
        let text = |i: usize| parts.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let number = |i: usize| parts.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0);
        let flag = |i: usize| parts.get(i).and_then(|v| v.as_bool()).unwrap_or(false);
        let request = || Request { method: text(1), url: text(2), headers: text(3), body: text(4) };
        match text(0).as_str() {
            "hazir" => {
                self.ready = true;
                self.pushed.clear();
                if !self.private {
                    let last = curl::parse(&store::load(&self.paths.request()));
                    if let Some(last) = last {
                        self.fill_request(&last);
                    }
                }
                self.show_saved();
                self.show_fakes();
                self.show_notes();
                if !self.drawer.is_empty() {
                    self.tell_ui("cekmeceAc", &json!(self.drawer));
                }
                self.place();
                self.focus();
                self.soon(1500);
            }
            "alan" => {
                for i in 0..6 {
                    self.insets[i] = number(i + 1).clamp(0.0, 10_000.0);
                }
                self.place();
            }
            "git" => self.submit(&text(1)),
            "kimlik-yaz" => {
                let mut new = self.identity.clone();
                let known = if text(1) == "dil" { new.set_language(&text(2)) } else { new.set_zone(&text(2)) };
                match known {
                    true => self.set_identity(new, false),
                    false => self.note(&format!("Tanınmadı: {}", text(2)), 5),
                }
            }
            "yaz" => self.typed(&text(1)),
            "tus" => {
                if let Some(action) = keys::action(flag(1), flag(2), flag(3), &text(4)) {
                    self.run(action);
                }
            }
            "komut" => self.run(&text(1)),
            "sekme" => self.select(number(1) as u64),
            "kapat" => self.close(number(1) as u64),
            "sayfaya" => self.focus(),
            "istek" => self.send_request(request()),
            "curl-kopyala" => match self.expand(&request()) {
                Ok(request) => {
                    self.copy(&curl::format(&request));
                    self.note("cURL komutu panoya kopyalandı", 4);
                }
                Err(name) => self.note(&format!("Değişken tanımlı değil: {name}"), 6),
            },
            "istek-kaydet" => {
                let (name, request) = (text(5).trim().to_string(), request());
                if self.change_saved(|saved| saved.put(&name, request)) {
                    self.note(&format!("Kaydedildi: {name}"), 3);
                }
            }
            "istek-sil" => _ = self.change_saved(|saved| saved.requests.retain(|(name, _)| *name != text(1))),
            "istek-ac" => self.open_saved(&text(1), false),
            "ortam" => _ = self.change_saved(|saved| saved.environment = text(1)),
            "degiskenler" => {
                store::save(&self.paths.variables(), &text(1));
                self.show_saved();
            }
            "curl-coz" => {
                if let Some(parsed) = curl::parse(&text(1)) {
                    self.fill_request(&parsed);
                }
            }
            "bul" => {
                let changed = self.find != text(1);
                self.find = text(1);
                self.find_again(flag(2));
                if changed {
                    self.count_found();
                }
            }
            "cekmece" => self.open_drawer(&text(1)),
            "ag-ayrinti" => {
                if let Some(details) = self.net().and_then(|log| log.details(number(1) as u64)) {
                    self.tell_ui("agAyrinti", &details);
                }
            }
            "ag-yap" => self.net_action(&text(1), number(2) as u64),
            "kayit-tut" => self.keep = flag(1),
            "konsol-calistir" => self.evaluate(text(1).trim()),
            "konsol-temizle" => {
                let id = self.active;
                self.tab(id).and_then(|t| t.console.as_mut()).into_iter().for_each(|log| log.clear());
                self.show_drawer();
            }
            "depo-yaz" => self.change_depot(&text(1), Key { name: text(2), domain: text(4), path: text(5) }, Some(text(3))),
            "depo-sil" => self.change_depot(&text(1), Key { name: text(2), domain: text(3), path: text(4) }, None),
            "depo-oku" => self.read_depot(),
            "sahte-yaz" => {
                let rule = fake::Rule::new(&text(1), &self.full_address(&text(2)), number(3) as u16, number(4) as u32, &text(5));
                self.change_fakes(|rules| fake::put(rules, rule));
            }
            "sahte-ac" => self.change_fakes(|rules| rules.iter_mut().filter(|r| r.method == text(1) && r.url == text(2)).for_each(|r| r.on = flag(3))),
            "sahte-sil" => self.change_fakes(|rules| rules.retain(|r| r.method != text(1) || r.url != text(2))),
            "sahte-getir" => {
                self.asked_real = self.full_address(&text(1));
                if let Some(page) = self.current_page() {
                    let _ = page.view.evaluate_script(&fake::ask_real(&self.asked_real));
                }
            }
            "sifre-yanit" => self.answer_question(&text(1), Some(&text(2))),
            "sifre-listele" => self.show_logins(),
            "sifre-doldur" => self.fill_login(Some((text(1).as_str(), text(2).as_str())).filter(|_| parts.len() > 2)),
            "oneri-kapat" => self.hide_suggestion(),
            "sifre-yap" => self.login_action(&text(1), &text(2), &text(3)),
            "sifre-sor-yine" => self.ask_again(&text(1)),
            "sifre-al" => self.choose_import(),
            "sifre-dosya-sil" => self.delete_imported(),
            "not-oku" => self.show_notes(),
            "not-yaz" => store::save(&self.paths.notes(), &format!("{}\n", text(1))),
            "dis" => {
                // Yalnızca az önce sorulan adres açılabilir
                let url = std::mem::take(&mut self.offer);
                if !url.is_empty() {
                    system::open_external(&url);
                }
            }
            "oran" => self.set_ratio(number(1)),
            "yanina" => self.open_beside(number(1) as u64),
            // Mesaj gelene kadar düğme bırakıldıysa sürüklenecek bir şey kalmamıştır
            "surukle" | "kenar" if !system::button_down() => {}
            "surukle" => {
                let _ = self.window.drag_window();
            }
            "kucult" => self.window.set_minimized(true),
            "pencere-kapat" => self.leave(),
            "kenar" => {
                let edge = match number(1) {
                    n if n < 0.0 => ResizeDirection::NorthWest,
                    n if n > 0.0 => ResizeDirection::NorthEast,
                    _ => ResizeDirection::North,
                };
                let _ = self.window.drag_resize_window(edge);
            }
            "buyut" => self.window.set_maximized(!self.window.is_maximized()),
            name => _ = self.library_said(name, parts),
        }
    }

    /// Adres çubuğundan ya da öneri satırından gelen metin.
    fn submit(&mut self, text: &str) {
        if let Some(id) = text.strip_prefix("sekme:") {
            self.select(id.parse::<u64>().unwrap_or(0));
            return;
        }
        match address::interpret(text, &self.settings.searches) {
            Input::Empty => self.focus(),
            Input::Url(url) => self.load(self.active, &url),
            Input::Command(command) => self.run(&command),
        }
    }

    // --- Ağ izleyici ---

    fn net(&self) -> Option<&net::Log> {
        self.current().and_then(|t| t.net.as_ref())
    }

    /// Çekmecenin bölümü değişti. Açılan bölüm, çekmece kapanana dek kayıt tutar.
    fn open_drawer(&mut self, name: &str) {
        self.drawer = name.to_string();
        match name {
            "" => (self.net_on, self.console_on) = (false, false),
            "ag" => self.net_on = true,
            "konsol" => self.console_on = true,
            _ => {}
        }
        self.depot.clear();
        self.follow();
    }

    /// Çekmece ya da etkin sekme değişti: dinlemeyi açar, kapanan bölümün kayıtlarını siler.
    fn follow(&mut self) {
        let (net_on, console_on, active) = (self.net_on, self.console_on, self.active);
        let proxy = self.proxy.clone();
        for tab in &mut self.tabs {
            if !net_on && tab.net.take().is_some() {
                tab.page.iter_mut().for_each(|page| page.watch_net(false));
            }
            if !console_on && tab.console.take().is_some() {
                tab.page.iter_mut().for_each(|page| page.watch_console(false));
            }
            if tab.id != active {
                continue;
            }
            tab.net.iter_mut().for_each(|log| log.resend());
            tab.console.iter_mut().for_each(|log| log.resend());
            let Some(page) = &mut tab.page else { continue };
            if net_on && tab.net.is_none() {
                tab.net = Some(net::Log::new(&tab.url));
                page.watch_net(true);
                let proxy = proxy.clone();
                page.ask(net::PAST, move |answer| {
                    let _ = proxy.send_event(Event::NetPast(active, true, answer));
                });
            }
            if console_on && tab.console.is_none() {
                tab.console = Some(console::Log::new());
                page.watch_console(true);
            }
        }
        if self.drawer == "depo" {
            self.read_depot();
        }
        self.show_drawer();
    }

    /// Olaylar art arda gelir: arayüze saniyede en çok dört kez gidilir.
    fn show_drawer(&mut self) {
        if self.drawer.is_empty() || std::mem::replace(&mut self.drawer_waiting, true) {
            return;
        }
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            let _ = proxy.send_event(Event::ShowDrawer);
        });
    }

    fn send_drawer(&mut self) {
        self.drawer_waiting = false;
        let (active, proxy) = (self.active, self.proxy.clone());
        let section = self.drawer.clone();
        let Some(tab) = self.tab(active) else { return };
        let changes = match section.as_str() {
            "ag" => match &mut tab.net {
                Some(log) => {
                    if let (true, Some(page)) = (log.is_missing_sizes(), &tab.page) {
                        page.ask(net::PAST, move |answer| {
                            let _ = proxy.send_event(Event::NetPast(active, false, answer));
                        });
                    }
                    log.changes()
                }
                None => Some(json!({ "bastan": true, "satirlar": [] })),
            },
            "konsol" => tab.console.as_mut().and_then(|log| log.changes()),
            _ => None,
        };
        if let Some(changes) = changes {
            self.tell_ui(&section, &changes);
        }
    }

    // --- Konsol ---

    fn hear(&mut self, id: u64, said: Said) {
        // Kayıt korunuyorsa sayfa değişince de `console.clear()` ile de silinmez
        if said == Said::Cleared && self.keep {
            return;
        }
        if let Some(log) = self.tab(id).and_then(|t| t.console.as_mut()) {
            log.hear(said);
            self.show_drawer();
        }
    }

    /// Yazılan ifadeyi etkin sayfada çalıştırır; sonucu konsola düşer.
    fn evaluate(&mut self, source: &str) {
        if self.current_page().is_none() {
            self.note("Önce bir site aç", 4);
            return;
        }
        if !self.console_on {
            self.console_on = true;
            self.follow();
        }
        let id = self.active;
        self.hear(id, Said::Line { level: "giris", text: source.to_string(), source: String::new() });
        let (proxy, source) = (self.proxy.clone(), source.to_string());
        let Some(page) = self.current_page() else { return };
        #[cfg(windows)]
        page.evaluate(&source, move |answer| {
            let _ = proxy.send_event(Event::Said(id, console::evaluated(&answer)));
        });
        #[cfg(not(windows))]
        page.ask(&console::kind(&source), move |answer| {
            let kind = serde_json::from_str::<String>(&answer).unwrap_or("ifade".to_string());
            let _ = proxy.send_event(Event::Evaluate(id, source.clone(), kind));
        });
    }

    #[cfg(not(windows))]
    fn evaluate_as(&mut self, id: u64, source: String, kind: &str) {
        let proxy = self.proxy.clone();
        let line = |level, text: &str| Said::Line { level, text: text.to_string(), source: String::new() };
        let Some(page) = self.tab(id).and_then(|t| t.page.as_ref()) else { return };
        match kind {
            // Sonucu sayfadaki betik yollar
            "ifade" => page.ask(&console::expression(&source), move |answer| {
                if answer != "1" {
                    let _ = proxy.send_event(Event::Said(id, line("error", "Çalıştırılamadı")));
                }
            }),
            "deyim" => page.ask(&console::statement(&source), move |answer| {
                let said = if answer == "1" { line("sonuc", "undefined") } else { line("error", "Çalışırken hata verdi") };
                let _ = proxy.send_event(Event::Said(id, said));
            }),
            error => self.hear(id, line("error", error)),
        }
    }

    // --- Renk seçici ---

    /// Ekranın herhangi bir yerinden renk alır; sistemin kendi büyüteci kullanılır.
    fn pick_color(&mut self) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let proxy = self.proxy.clone();
            let done = move |answer: Result<[u8; 3], String>| {
                let _ = proxy.send_event(Event::Color(answer));
            };
            system::pick_color(done);
            self.note("Renk almak için ekranda bir yere tıkla, vazgeçmek için Esc", 6);
        }
        #[cfg(target_os = "linux")]
        self.note("Ekrandan renk alma yalnızca Windows ve macOS'te var. Çevirmek için: >renk #ee6633", 6);
    }

    // --- Sahte yanıtlar ---

    /// "/api/x" açık siteye, ":3000/x" bu makineye aittir; `*` olduğu gibi kalır.
    fn full_address(&self, text: &str) -> String {
        let (text, page) = (text.trim(), self.current().map(|t| t.url.as_str()).unwrap_or(""));
        if text.starts_with('/') {
            let host = page.find("://").map(|i| i + 3).unwrap_or(0);
            let end = page[host..].find(['/', '?', '#']).map(|i| host + i).unwrap_or(page.len());
            return format!("{}{text}", &page[..end]);
        }
        match address::interpret(text, &[]) {
            Input::Url(url) if !text.starts_with('*') => url,
            _ => text.to_string(),
        }
    }

    fn change_fakes(&mut self, change: impl FnOnce(&mut Vec<fake::Rule>)) {
        change(&mut self.fakes);
        let script = fake::script(&self.fakes);
        let others = self.compare.iter_mut().flat_map(|c| &mut c.others);
        for page in self.tabs.iter_mut().filter_map(|t| t.page.as_mut()).chain(others) {
            page.set_fake(script.as_deref());
        }
        self.show_fakes();
    }

    fn show_fakes(&self) {
        self.tell_ui("sahteler", &self.fakes.iter().map(|rule| rule.json()).collect::<Value>());
    }

    // --- Çerezler ve sayfa depoları ---

    fn read_depot(&self) {
        let (id, proxy) = (self.active, self.proxy.clone());
        if let Some(page) = self.current_page() {
            page.ask(DEPOT, move |answer| {
                let _ = proxy.send_event(Event::Depot(id, answer));
            });
        }
    }

    fn show_depot(&mut self, id: u64, answer: &str) {
        if id != self.active || self.drawer != "depo" {
            return;
        }
        let Some(tab) = self.current() else { return };
        let (Some(page), url) = (&tab.page, tab.url.clone()) else { return };
        let stores: Value = serde_json::from_str::<String>(answer).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        let (proxy, address) = (self.proxy.clone(), url.clone());
        cookies::read(&page.view, &url, move |mut list| {
            list.sort_by(|a, b| (&a.name, &a.domain).cmp(&(&b.name, &b.domain)));
            let list: Vec<Value> = list.iter().map(|cookie| cookie.json()).collect();
            let _ = proxy.send_event(Event::DepotReady(id, json!({ "adres": &address, "cerez": list, "yerel": &stores[0], "oturum": &stores[1] })));
        });
    }

    /// `kind`: cerez, yerel, oturum. Değer yoksa siler.
    fn change_depot(&mut self, kind: &str, key: Key, value: Option<String>) {
        if key.name.is_empty() {
            self.note("Örnek: >cerez dil=tr", 5);
            return;
        }
        let (id, proxy) = (self.active, self.proxy.clone());
        let done = move || {
            let _ = proxy.send_event(Event::DepotChanged(id));
        };
        let Some(tab) = self.current() else { return };
        let Some(page) = &tab.page else {
            self.note("Önce bir site aç", 4);
            return;
        };
        if kind == "cerez" {
            let change = value.map(|value| Change::Set(key.clone(), value)).unwrap_or(Change::Delete(key));
            cookies::change(&page.view, &tab.url, change, done);
            return;
        }
        let store = if kind == "oturum" { "sessionStorage" } else { "localStorage" };
        let action = match value {
            Some(value) => format!("setItem({}, {})", json!(key.name), json!(value)),
            None => format!("removeItem({})", json!(key.name)),
        };
        let proxy = self.proxy.clone();
        page.ask(&format!("(() => {{ try {{ {store}.{action}; return ''; }} catch (hata) {{ return String(hata); }} }})()"), move |answer| {
            if let Some(error) = serde_json::from_str::<String>(&answer).ok().filter(|error| !error.is_empty()) {
                let _ = proxy.send_event(Event::Note(error, 6));
            }
            done();
        });
    }

    fn net_action(&mut self, action: &str, n: u64) {
        if action == "temizle" {
            let id = self.active;
            if let Some(log) = self.tab(id).and_then(|t| t.net.as_mut()) {
                log.clear();
            }
            self.show_drawer();
            return;
        }
        let Some(request) = self.net().and_then(|log| log.request(n)) else { return };
        match action {
            "adres" => {
                self.copy(&request.url);
                self.note("Adres panoya kopyalandı", 3);
            }
            "curl" => {
                self.copy(&curl::format(&request));
                self.note("cURL komutu panoya kopyalandı (çerezler eklenmedi)", 4);
            }
            "api" => {
                // API istemcisi sayfanın dışındadır: oturumu, sitenin çerezleri başlık olarak eklenince taşınır
                let Some(page) = self.current_page() else { return };
                let (proxy, url) = (self.proxy.clone(), request.url.clone());
                cookies::read(&page.view, &url, move |list| {
                    let request = Request { headers: net::with_cookies(&request.headers, &request.url, &list), ..request.clone() };
                    let _ = proxy.send_event(Event::ToApi(Box::new(request)));
                });
            }
            "tekrar" => {
                let script = self.net().map(|log| log.repeat(n));
                match (script, self.current_page()) {
                    (Some(Ok(script)), Some(page)) => {
                        page.run(&script);
                        self.repeated = Some(Instant::now());
                        // Yeni satır gelince seçilsin
                        self.tell_ui("agTekrar", &json!([request.method, request.url]));
                    }
                    (Some(Err(reason)), _) => self.note(reason, 8),
                    _ => self.note("Önce bir site aç", 4),
                }
            }
            "sahte" => self.tell_ui("agSahte", &json!(n)),
            "sekme" => self.open_from_page(self.active, &request.url, false),
            _ => {}
        }
    }

    // --- API istemcisi ---

    fn fill_request(&self, request: &Request) {
        let body = curl::pretty_json(&request.body).unwrap_or(request.body.clone());
        self.tell_ui("istek", &json!([request.method, request.url, request.headers, body, ""]));
    }

    fn show_notes(&self) {
        self.tell_ui("notlar", &json!(store::load(&self.paths.notes()).trim_end_matches('\n')));
    }

    fn saved(&self) -> Result<Saved, String> {
        Saved::parse(&store::load(&self.paths.saved_requests()))
    }

    fn show_saved(&self) {
        let (saved, error) = match self.saved() {
            Ok(saved) => (saved, None),
            Err(error) => (Saved::default(), Some(format!("istekler.json okunamadı, elle düzeltilmeli: {error}"))),
        };
        let text = store::load(&self.paths.variables());
        let values: serde_json::Map<String, Value> =
            saved::variables(&text, &saved.environment).into_iter().map(|(name, value)| (name, value.into())).collect();
        let requests: Vec<Value> = saved.requests.iter().map(|(name, r)| json!({ "ad": name, "yontem": r.method, "adres": r.url })).collect();
        self.tell_ui(
            "kayitlar",
            &json!({ "istekler": requests, "ortam": saved.environment, "ortamlar": saved::environments(&text), "degerler": values, "metin": text, "hata": error }),
        );
    }

    /// Her değişiklikte dosya yeniden okunur: gizli pencere de aynı dosyayı kullanır.
    fn change_saved(&self, change: impl FnOnce(&mut Saved)) -> bool {
        let saved = self.saved();
        let readable = saved.is_ok();
        if let Ok(mut saved) = saved {
            change(&mut saved);
            store::save(&self.paths.saved_requests(), &saved.format());
        }
        self.show_saved();
        readable
    }

    fn open_saved(&mut self, name: &str, send: bool) {
        let saved = self.saved().unwrap_or_default();
        let Some((name, request)) = saved.find(name) else {
            let names: Vec<&str> = saved.requests.iter().map(|(name, _)| name.as_str()).collect();
            let text = if names.is_empty() { "Kayıtlı istek yok".to_string() } else { format!("Kayıtlı istekler: {}", names.join(", ")) };
            self.note(&text, 6);
            return;
        };
        // Dosya elle değiştirilmiş olabilir
        self.show_saved();
        self.tell_ui("istek", &json!([request.method, request.url, request.headers, request.body, name]));
        self.run("api");
        if send {
            self.tell_ui("gonder", &json!(null));
        }
    }

    /// Değişkenleri doldurulmuş, gönderilmeye hazır istek; tanımsız değişkende onun adı.
    fn expand(&self, request: &Request) -> Result<Request, String> {
        let environment = self.saved().unwrap_or_default().environment;
        let variables = saved::variables(&store::load(&self.paths.variables()), &environment);
        Ok(self.complete(saved::expand(request, &variables)?))
    }

    fn complete(&self, mut request: Request) -> Request {
        // ":3000/x" ve "api.site.com/x" adres çubuğundaki gibi yazılabilir
        if let Input::Url(url) = address::interpret(&request.url, &[]) {
            request.url = url;
        }
        request.headers = request.headers.trim().to_string();
        request.body = request.body.trim().to_string();
        curl::with_content_type(request)
    }

    fn send_request(&self, request: Request) {
        if request.url.trim().is_empty() {
            let _ = self.proxy.send_event(Event::Answer(http::problem("Adres boş")));
            return;
        }
        if !self.private {
            let kept = Request { headers: curl::without_cookies(&request.headers), ..request.clone() };
            store::save_quick(&self.paths.request(), &curl::format(&kept));
        }
        let proxy = self.proxy.clone();
        let request = match self.expand(&request) {
            Ok(request) => request,
            Err(name) => {
                let _ = proxy.send_event(Event::Answer(http::problem(&format!("Değişken tanımlı değil: {name}"))));
                return;
            }
        };
        std::thread::spawn(move || {
            let _ = proxy.send_event(Event::Answer(http::send(&request)));
        });
    }

    // --- Komutlar ---

    fn run(&mut self, command: &str) {
        let (name, argument) = command.split_once(' ').unwrap_or((command, ""));
        let argument = argument.trim();
        let id = self.active;
        match name {
            "yeni" => {
                self.open(argument);
            }
            "git" => self.load(id, argument),
            "dur" => {
                if let Some(Tab { page: Some(page), loading, .. }) = self.tab(id) {
                    page.stop();
                    *loading = false;
                }
            }
            "sekme-is" => self.tab_action(argument),
            "kullanici" => self.open_as(id, argument),
            "kullanici-adi" => self.rename_user(argument),
            "kullanici-sil" => self.remove_user(id, argument),
            "ag-is" | "indirme" => {
                let (action, n) = argument.split_once(' ').unwrap_or((argument, ""));
                let n = n.parse::<u64>().unwrap_or(0);
                if name == "ag-is" { self.net_action(action, n) } else { self.download_action(action, n) }
            }
            "gecmis" => self.open_own("tuy:gecmis"),
            "indirilenler" => self.open_own("tuy:indirilenler"),
            "indirme-klasoru" => system::open_external(&page::download_dir().to_string_lossy()),
            "yer-imleri" => self.open_bookmarks(argument),
            "yer-imi-sil" => {
                self.change_bookmarks(|all| all.retain(|b| b.url != argument));
            }
            "yer-imi-al" => self.bring_bookmarks(argument),
            "cubuk" => {
                let on = !self.settings.bookmark_bar;
                self.change_setting("yer_imi_cubugu", if on { "evet" } else { "hayir" });
                if on && self.bookmarks.is_empty() {
                    self.note("Yer imi çubuğu açık. İlk yer imini ekleyince görünür (Ctrl+D)", 6);
                }
            }
            "tam-ekran" => self.toggle_full(),
            "tarama-sil" => {
                self.open_own("tuy:gecmis");
                self.push();
                self.tell_ui("taramaSil", &json!(null));
            }
            "gizli" => {
                let program = std::env::current_exe().unwrap_or(PathBuf::from("tuy"));
                if std::process::Command::new(program).arg("--gizli").spawn().is_err() {
                    self.note("Gizli pencere açılamadı", 5);
                }
            }
            "kapat" => self.close(id),
            "cik" => self.leave(),
            "geri-al" => {
                if let Some(entry) = self.closed.pop() {
                    let id = self.add(&entry.url, &entry.title, 0, entry.extra.parse::<u32>().unwrap_or(0));
                    self.select(id);
                }
            }
            "sekme" => {
                let n = argument.parse::<usize>().unwrap_or(1).max(1);
                // 9 her zaman son sekmedir
                let at = if n == 9 { self.tabs.len() } else { n };
                if let Some(id) = self.tabs.get(at - 1).map(|t| t.id) {
                    self.select(id);
                }
            }
            "sonraki" | "onceki" => {
                let step = if name == "sonraki" { 1 } else { self.tabs.len() - 1 };
                let at = self.tabs.iter().position(|t| t.id == id).unwrap_or(0);
                let next = self.tabs[(at + step) % self.tabs.len()].id;
                self.select(next);
            }
            "adres" => self.focus_ui("adres"),
            "komut" => self.focus_ui(">"),
            "bul" => self.focus_ui("bul"),
            "bul-sonraki" => self.find_again(false),
            "bul-onceki" => self.find_again(true),
            "ram" => {
                self.measure();
                self.tell_ui("panel", &json!("ram"));
            }
            "not" => {
                let _ = self.ui.focus();
                self.tell_ui("panel", &json!("not"));
            }
            "menu" => self.tell_ui("panel", &json!("menu")),
            "sifre" => {
                let _ = self.ui.focus();
                self.tell_ui("panel", &json!("sifre"));
            }
            "sifre-al" if argument.is_empty() => self.choose_import(),
            "sifre-al" => self.import_logins(store::from_home(argument)),
            // Sorudaki "Kaydet" düğmesinin klavye karşılığı
            "sifre-kaydet" => self.answer_question("kaydet", None),
            "doldur" => self.fill_login(None),
            "yan" => self.side = !self.side,
            "geri" => {
                let _ = self.current_page().map(|p| p.view.go_back());
            }
            "ileri" => {
                let _ = self.current_page().map(|p| p.view.go_forward());
            }
            // Kimlik değiştiğinde içinde yazı olan sekme yerinde kalmıştı
            "yenile" | "yenile-tam" if self.current().is_some_and(|t| t.page.is_some() && t.identity_turn != self.identity_turn) => self.rebuild(self.active),
            "yenile" | "yenile-tam" => match self.current() {
                Some(Tab { page: Some(page), .. }) => {
                    let others = self.compare.iter().flat_map(|c| &c.others);
                    std::iter::once(page).chain(others).for_each(|page| page.reload(name == "yenile-tam"));
                }
                Some(tab) if !is_native(&tab.url) => {
                    let url = tab.url.clone();
                    self.load(id, &url);
                }
                _ => {}
            },
            "yer-imi" => self.toggle_bookmark(),
            "yazdir" => {
                let _ = self.current_page().map(|p| p.view.print());
            }
            "gelistirici" => {
                if let Some(page) = self.current_page() {
                    if page.view.is_devtools_open() && !cfg!(windows) {
                        page.view.close_devtools();
                    } else {
                        page.view.open_devtools();
                    }
                }
            }
            "yakinlik" => {
                if let Some(Tab { page: Some(page), zoom, .. }) = self.tab(id) {
                    *zoom = match argument {
                        "+" => *zoom * 1.1,
                        "-" => *zoom / 1.1,
                        _ => 1.0,
                    }
                    .clamp(0.3, 4.0);
                    let _ = page.view.zoom(*zoom);
                    let shown = format!("%{:.0}", *zoom * 100.0);
                    self.place();
                    self.note(&shown, 2);
                }
            }
            "api" => {
                if let Some(request) = curl::parse(argument) {
                    self.fill_request(&request);
                }
                match (self.tabs.iter().find(|t| t.url == address::API_PAGE).map(|t| t.id), self.current()) {
                    (Some(open), _) => self.select(open),
                    (None, Some(tab)) if tab.url.is_empty() => self.load(id, address::API_PAGE),
                    _ => {
                        self.open(address::API_PAGE);
                    }
                }
            }
            "sahte" if argument == "sil" => {
                self.change_fakes(|rules| rules.clear());
                self.note("Sahte yanıtlar silindi, istekler yine sunucuya gidiyor", 5);
            }
            "sahte" => match fake::Rule::parse(argument) {
                Some(mut rule) => {
                    rule.url = self.full_address(&rule.url);
                    self.note(&format!("Sahte yanıt açık: {} {}", rule.method, rule.url), 6);
                    self.change_fakes(|rules| fake::put(rules, rule));
                }
                None => self.tell_ui("sahteAc", &json!(null)),
            },
            "istek" => self.open_saved(argument, true),
            "ortam" => {
                let all = saved::environments(&store::load(&self.paths.variables()));
                match all.iter().find(|name| store::plain(name) == store::plain(argument)) {
                    Some(name) => {
                        self.change_saved(|saved| saved.environment = name.clone());
                        self.note(&format!("Ortam: {name}"), 3);
                    }
                    None if all.is_empty() => self.note("Ortam yok. API istemcisindeki Değişkenler bölümünde [yerel] gibi bir başlık aç", 7),
                    None => self.note(&format!("Ortamlar: {}", all.join(", ")), 6),
                }
            }
            "konsol" if !argument.is_empty() => {
                self.evaluate(argument);
                self.tell_ui("cekmeceAc", &json!("konsol"));
            }
            "ag" | "konsol" | "depo" => self.tell_ui("cekmece", &json!(name)),
            "cerez" | "yerel" => {
                let (key, value) = argument.split_once('=').unwrap_or((argument, ""));
                let key = Key { name: key.trim().to_string(), domain: String::new(), path: String::new() };
                self.change_depot(name, key, Some(value.trim().to_string()).filter(|value| !value.is_empty()));
            }
            "izle" => self.watch(argument),
            "ekran" => {
                if let Some(page) = self.current_page() {
                    let proxy = self.proxy.clone();
                    let size = "Math.max(document.documentElement.clientWidth, 1) + ',' + Math.max(document.documentElement.scrollHeight, 1)";
                    let _ = page.view.evaluate_script_with_callback(size, move |answer| {
                        let _ = proxy.send_event(Event::Capture(id, answer));
                    });
                }
            }
            "oku" => {
                if let Some(page) = self.current_page() {
                    page.run(READER);
                    self.note("Okuma görünümü. Yenileyince eski haline döner.", 4);
                }
            }
            "gece" => {
                if let Some(tab) = self.tab(id) {
                    tab.night = !tab.night;
                    let on = tab.night;
                    if let Some(page) = &tab.page {
                        page.run(&night(on));
                    }
                    self.tell(on, "Sayfa koyulaştırıldı", "Sayfanın kendi renkleri");
                }
            }
            "uyut" => {
                let count = self.sleep_by(Limits { max_awake: 0, idle_secs: 0, ram_mb: 0 }, 0);
                self.note(&format!("{count} sekme uyutuldu"), 4);
            }
            "uyanik" => {
                if let Some(tab) = self.tab(id) {
                    tab.keep_awake = !tab.keep_awake;
                    let on = tab.keep_awake;
                    self.tell(on, "Bu sekme uyutulmayacak", "Bu sekme yine uyutulabilir");
                }
            }
            "js" => {
                if let Some(tab) = self.tab(id) {
                    tab.js = !tab.js;
                    let on = tab.js;
                    self.rebuild(id);
                    self.tell(on, "JavaScript açık", "JavaScript kapalı (bu sekmede)");
                }
            }
            "engelleyici" => {
                let allowed = self.settings.blocker;
                if let Some(tab) = self.tab(id) {
                    tab.blocker = !tab.blocker;
                    let on = tab.blocker;
                    if let Some(page) = &tab.page {
                        page.set_blocker(on && allowed);
                        page.reload(false);
                    }
                    self.tell(on, "Engelleyici açık", "Engelleyici kapalı (bu sekmede)");
                }
            }
            "mobil" => {
                if let Some(tab) = self.tab(id) {
                    tab.mobile = !tab.mobile;
                    tab.width = if tab.mobile { 390.0 } else { 0.0 };
                    tab.phone_width = false;
                    let on = tab.mobile;
                    self.rebuild(id);
                    self.tell(on, "Telefon gibi: 390 px, iPhone kimliği", "Masaüstü görünümü");
                }
            }
            "kimlik" => self.identity_command(argument),
            "renk" if argument.is_empty() => self.pick_color(),
            "bol" => self.toggle_split(),
            "yan-yana" if self.compare.is_some() => self.end_compare(),
            "yan-yana" => self.start_compare(),
            "genislik" => match argument.parse::<u32>() {
                Ok(width) if width == 0 || (200..=4000).contains(&width) => self.set_width(width as f64),
                _ => self.note("Örnek: >genislik 375 (0 = tam genişlik)", 6),
            },
            "genislik-dongu" => {
                const WIDTHS: [f64; 4] = [0.0, 390.0, 768.0, 1024.0];
                let width = self.current().map(|t| t.width).unwrap_or(0.0);
                let at = WIDTHS.iter().position(|w| *w == width).unwrap_or(0);
                self.set_width(WIDTHS[(at + 1) % WIDTHS.len()]);
            }
            "temizle" => self.clear_site(),
            "kaynak" => {
                let url = self.current().map(|t| t.url.clone()).unwrap_or_default();
                if let Some(page) = self.current_page() {
                    let proxy = self.proxy.clone();
                    let _ = page.view.evaluate_script_with_callback("document.documentElement.outerHTML", move |answer| {
                        let text = serde_json::from_str::<String>(&answer).unwrap_or(answer);
                        let _ = proxy.send_event(Event::Source(url.clone(), text));
                    });
                }
            }
            "ayarlar" => self.open_own("tuy:ayarlar"),
            "ayar-dosyasi" => open_file(&self.paths.settings()),
            "engelle" => {
                let path = self.paths.blocklist();
                if !path.exists() {
                    store::save(&path, "# Satır başına bir alan adı. Yeniden başlatınca geçerli olur.\n");
                }
                open_file(&path);
            }
            "guncelle" => {
                self.note("Yeni sürüm aranıyor…", 5);
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let _ = proxy.send_event(Event::Latest(http::latest_version()));
                });
            }
            "yardim" | "" => self.show_text("Yardım", &help(cfg!(target_os = "macos"))),
            _ if MISSING.contains(&name) => self.note("Bu komut şimdilik yalnızca Linux sürümünde var", 5),
            _ => match tools::run(name, argument, now()) {
                Some(Ok(result)) => {
                    self.copy(&result);
                    self.note(&format!("{result}\n(panoya kopyalandı)"), 12);
                }
                Some(Err(error)) => self.note(&error, 6),
                None => self.note(&format!("\"{name}\" diye bir komut yok. >yardim"), 5),
            },
        }
    }

    fn tell(&self, on: bool, on_text: &str, off_text: &str) {
        self.note(if on { on_text } else { off_text }, 4);
    }

    fn copy(&self, text: &str) {
        let done = clipboard().and_then(|mut board| board.set_text(text));
        if let Err(error) = done {
            self.note(&format!("Panoya yazılamadı: {error}"), 5);
        }
    }

    fn find_again(&self, backwards: bool) {
        if let (Some(page), false) = (self.current_page(), self.find.is_empty()) {
            // window.find sayfanın sonunda başa döner
            page.run(&format!("window.find({}, false, {backwards}, true)", json!(self.find)));
        }
    }

    fn count_found(&self) {
        let Some(page) = self.current_page().filter(|_| !self.find.is_empty()) else { return };
        let (proxy, of) = (self.proxy.clone(), self.find.clone());
        let count = format!("(document.body?.innerText ?? '').toLowerCase().split({}.toLowerCase()).length - 1", json!(of));
        page.ask(&count, move |answer| {
            let count = answer.parse::<f64>().unwrap_or(0.0) as u64;
            let _ = proxy.send_event(Event::Found(of.clone(), count));
        });
    }

    fn set_width(&mut self, width: f64) {
        self.end_compare();
        let id = self.active;
        if let Some(tab) = self.tab(id) {
            tab.width = width;
            tab.phone_width = false;
        }
        self.place();
        self.note(&if width == 0.0 { "Tam genişlik".to_string() } else { format!("{width} px") }, 3);
    }

    fn toggle_bookmark(&mut self) {
        let Some(tab) = self.current().filter(|t| !is_native(&t.url)) else { return };
        let entry = Entry::new(&tab.url, &tab.title);
        let url = entry.url.clone();
        if self.change_bookmarks(|all| store::toggle(all, entry)) {
            self.note_with("Yer imlerine eklendi", 6, &[("Düzenle", format!("yer-imleri {url}"))]);
        } else {
            self.note("Yer iminden çıkarıldı", 4);
        }
    }

    fn show_text(&mut self, title: &str, text: &str) {
        let id = self.add(TEXT_PAGE, title, self.active, 0);
        if let Some(tab) = self.tab(id) {
            tab.text = text.to_string();
        }
        self.select(id);
    }

    /// `>izle klasör`; klasör yazılmazsa açık yerel dosyanın klasörü.
    fn watch(&mut self, argument: &str) {
        if self.watching.take().is_some() {
            self.note("Klasör izleme durdu", 4);
            return;
        }
        let directory = if argument.is_empty() {
            let file = self.current().and_then(|t| address::file_path(&t.url)).unwrap_or_default();
            PathBuf::from(file).parent().map(|p| p.to_path_buf()).unwrap_or_default()
        } else {
            store::from_home(argument)
        };
        if !directory.is_dir() {
            self.note("Örnek: >izle ~/proje/src", 6);
            return;
        }
        self.note(&format!("İzleniyor: {}. Dosya değişince bu sekme yenilenecek. Durdurmak için yine >izle", directory.display()), 6);
        self.watching = Some(Watch { tab: self.active, directory, mark: None });
        self.scan();
    }

    /// Yalnızca açık sitenin çerezlerini ve sayfa içi depolarını siler.
    fn clear_site(&self) {
        let (Some(page), Some(tab)) = (self.current_page(), self.current()) else { return };
        let (proxy, id) = (self.proxy.clone(), tab.id);
        cookies::change(&page.view, &tab.url, Change::Clear, move || {
            let _ = proxy.send_event(Event::CookiesCleared(id));
        });
    }

    fn clear_storage(&self, id: u64) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == id) else { return };
        let Some(page) = &tab.page else { return };
        // Güvenli sayılmayan http sayfasında `caches` ve `serviceWorker` yoktur: her adım ayrı denenir
        page.run(
            "(async () => {
              for (const step of [
                () => localStorage.clear(),
                () => sessionStorage.clear(),
                async () => { for (const key of await caches.keys()) await caches.delete(key); },
                async () => { for (const db of await indexedDB.databases()) indexedDB.deleteDatabase(db.name); },
                async () => { for (const worker of await navigator.serviceWorker.getRegistrations()) await worker.unregister(); },
              ]) try { await step(); } catch (error) {}
              location.reload();
            })()",
        );
        self.note(&format!("{}: çerezler ve depolar silindi", address::host_of(&tab.url)), 5);
    }

    // --- Ekran görüntüsü ---

    fn capture(&mut self, id: u64, size: &str) {
        let size = size.trim_matches('"').split_once(',').and_then(|(w, h)| Some((w.parse::<f64>().ok()?, h.parse::<f64>().ok()?)));
        // Çok uzun sayfada motorların sınırı aşılmasın
        let Some((width, height)) = size.map(|(w, h)| (w, h.min(16_000.0))) else { return };
        self.end_compare();
        if cfg!(target_os = "macos") {
            // WKWebView yalnızca görünen yeri çeker: görünüm kısa süre sayfa boyuna uzatılır
            let mut bounds = self.bounds(self.active);
            bounds.size = LogicalSize::new(width, height).into();
            self.capturing = true;
            if let Some(page) = self.tab(id).and_then(|t| t.page.as_mut()) {
                page.round(bounds, 0.0, 1.0);
                let _ = page.view.set_bounds(bounds);
            }
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(700));
                let _ = proxy.send_event(Event::CaptureReady(id));
            });
        } else {
            self.capture_now(id, (width, height));
        }
    }

    fn capture_now(&mut self, id: u64, size: (f64, f64)) {
        let proxy = self.proxy.clone();
        let Some(tab) = self.tab(id) else {
            self.capturing = false;
            return;
        };
        let host = address::host_of(&tab.url).replace(['[', ']', ':'], "");
        let path = page::free_name(&page::download_dir(), &format!("ekran-{host}.png"));
        let Some(page) = &tab.page else {
            self.capturing = false;
            return;
        };
        let shown = path.display().to_string();
        page.screenshot(path, size, move |done| {
            let text = if done { format!("Kaydedildi: {shown}") } else { "Ekran görüntüsü alınamadı".to_string() };
            let _ = proxy.send_event(Event::Note(text, 8));
            let _ = proxy.send_event(Event::Captured);
        });
    }

    // --- Arayüze giden durum ---

    fn name(&self, tab: &Tab) -> String {
        if tab.url == address::API_PAGE {
            "API istemcisi".to_string()
        } else if tab.url.is_empty() {
            "Yeni sekme".to_string()
        } else if let Some(name) = Desk::own_name(&tab.url) {
            name.to_string()
        } else if !tab.title.is_empty() {
            tab.title.clone()
        } else {
            short(&tab.url).to_string()
        }
    }

    fn push(&mut self) {
        if !self.ready || self.quit {
            return;
        }
        self.follow_compare();
        let Some(tab) = self.current() else { return };
        let kind = kind(tab);
        let split = self.split_state();
        let tabs: Vec<Value> = self
            .tabs
            .iter()
            .map(|t| {
                let native = is_native(&t.url);
                json!({
                    "id": t.id,
                    "ad": self.name(t),
                    "adres": if native { "" } else { &t.url },
                    "simge": t.icon,
                    "renk": t.tint,
                    "yerel": native,
                    "uyuyor": t.page.is_none() && !native && !self.is_visible(t.id),
                    "uyanik": t.keep_awake,
                    "yukleniyor": t.loading,
                    "kullanici": self.user_state(t.user),
                })
            })
            .collect();
        let used = self.total_mb();
        let limit = if self.settings.limits.ram_mb > 0 { self.settings.limits.ram_mb } else { 700 };
        let level = if used * 10 < limit * 6 { "" } else if used <= limit { "orta" } else { "kotu" };
        let home = kind == "bos" || split["tur"] == "bos";
        let cards = |entries: &mut dyn Iterator<Item = &Entry>| -> Vec<Value> {
            entries.take(8).map(|e| json!([e.title, short(&e.url), e.url])).collect()
        };
        let state = json!({
            "sekmeler": tabs,
            "etkin": self.active,
            "tur": kind,
            "adres": if tab.url == TEXT_PAGE { "" } else { &tab.url },
            "metin": if kind == "metin" { &tab.text } else { "" },
            "hata": tab.failed.as_ref().filter(|_| kind == "hata").map(|f| json!([f.0, f.1])),
            "geri": tab.page.as_ref().is_some_and(|p| p.view.can_go_back().unwrap_or(false)),
            "ileri": tab.page.as_ref().is_some_and(|p| p.view.can_go_forward().unwrap_or(false)),
            "yer_imi": self.bookmarks.iter().any(|b| b.url == tab.url),
            "gizli": self.private,
            "ayar": { "js": tab.js, "engelleyici": tab.blocker && self.settings.blocker, "mobil": tab.mobile, "gece": tab.night, "uyanik": tab.keep_awake },
            "kimlik": self.identity.state(),
            "genislik": tab.width,
            "yakinlik": (tab.zoom * 100.0).round(),
            // Her sütun: genişlik, soldan uzaklık, ekrandaki en
            "kiyas": self.compare.as_ref().map(|_| columns(self.area().2).1.iter().zip(SIDE_BY_SIDE).map(|(c, w)| json!([w, c.0, c.1])).collect::<Value>()),
            "bolme": split,
            "buyuk": cfg!(windows) && self.window.is_maximized(),
            "renk": self.settings.color,
            "yan": self.side,
            "koyu": self.settings.dark,
            "cubuk": self.bar_state(),
            "indirme": self.download_state(),
            // 1: pencere (F11), 2: sayfadaki video. macOS'in tam ekranında araç çubuğu durur
            "tam": if self.full_page != 0 { 2 } else if self.full_window && !cfg!(target_os = "macos") { 1 } else { 0 },
            "sifre": tab.logins.as_ref().filter(|users| kind == "sayfa" && !users.is_empty()),
            "ram": used,
            "ram_sinif": level,
            "surecler": self.ram.iter().map(|share| json!([share.name, share.kb / 1024, share.kind, share.tab])).collect::<Vec<_>>(),
            "sunucular": if home { json!(self.servers) } else { json!([]) },
            "yer_imleri": if home { cards(&mut self.bookmarks.iter()) } else { Vec::new() },
            "ziyaretler": if home { cards(&mut self.history.iter().rev()) } else { Vec::new() },
            "komutlar": self.commands(),
        });
        let text = script("durum", &state);
        if text != self.pushed {
            let _ = self.ui.evaluate_script(&text);
            let suffix = if self.private { "Tüy (gizli)" } else { "Tüy" };
            let name = self.current().map(|t| self.name(t)).unwrap_or_default();
            self.window.set_title(&format!("{name} — {suffix}"));
            self.pushed = text;
        }
    }

    fn commands(&self) -> Vec<Value> {
        catalog::LIST.iter().filter(|c| !MISSING.contains(&c.0)).map(|c| json!([c.0, c.1, c.2])).collect()
    }

    /// `tuy --durum` çıktısı.
    fn state(&self) -> String {
        let tabs: Vec<Value> = self
            .tabs
            .iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "adres": t.url,
                    "baslik": t.title,
                    "etkin": t.id == self.active,
                    "kullanici": self.user_state(t.user)[2],
                    "bellekte": t.page.is_some(),
                    "yukleniyor": t.loading,
                    "dolu_form": t.dirty,
                    "renk": t.tint,
                    "kaydirma": t.scroll,
                    "yas": now().saturating_sub(t.created),
                    "hata": t.failed.as_ref().map(|f| format!("{}: {}", f.0, f.1)),
                })
            })
            .collect();
        json!({
            "surum": env!("CARGO_PKG_VERSION"),
            "motor": wry::webview_version().unwrap_or_default(),
            "kimlik": self.identity.state(),
            "ram_mb": self.total_mb(),
            "surecler": self.ram.iter().map(|share| json!([share.name, share.kb / 1024, share.kind])).collect::<Vec<_>>(),
            "sekmeler": tabs,
            "cekmece": self.drawer,
            "ag": self.net().map(|log| log.all()),
            "konsol": self.current().and_then(|t| t.console.as_ref()).map(|log| log.all()),
            "depo": self.depot,
            "yanit": self.answer,
            "renk": self.color,
            "sifre": self.login_state(),
            "pencere": self.window.inner_position().map(|at| json!([at.x, at.y, self.window.scale_factor(), inner_size(&self.window).0, inner_size(&self.window).1])).unwrap_or_default(),
            "kiyas": self.compare.as_ref().map(|c| c.others.len() + 1),
            "bolme": self.partner().and_then(|id| self.tabs.iter().position(|t| t.id == id)),
            "buyuk": self.window.is_maximized(),
            "yonetim": self.library_state(),
            "sahte": self.fakes.iter().map(|rule| rule.json()).collect::<Value>(),
        })
        .to_string()
    }
}

fn night(on: bool) -> String {
    // Sayfanın güvenlik kuralı (CSP) <style> etiketini engelleyebilir, kurulan stil dosyasını engellemez
    format!(
        "(() => {{
           const key = Symbol.for('tuy-gece'), old = document[key];
           if (old) document.adoptedStyleSheets = document.adoptedStyleSheets.filter((sheet) => sheet !== old);
           document.getElementById('tuy-gece')?.remove();
           if (!{on}) return;
           const css = {};
           try {{
             const sheet = new CSSStyleSheet();
             sheet.replaceSync(css);
             document.adoptedStyleSheets = [...document.adoptedStyleSheets, document[key] = sheet];
           }} catch (error) {{
             document.documentElement.append(Object.assign(document.createElement('style'), {{ id: 'tuy-gece', textContent: css }}));
           }}
         }})()",
        json!(NIGHT)
    )
}

/// Yardım metni, bu arayüzde olmayan komutlar çıkarılmış ve macOS'te ⌘ tuşlarıyla.
fn help(mac: bool) -> String {
    let text = catalog::without(HELP, MISSING);
    if !mac {
        return text;
    }
    text.replace("Ctrl+Shift+Delete", "⇧⌘⌫").replace("Ctrl+H", "⌘Y").replace("(F11)", "(⌃⌘F)").replace("(Ctrl+M)", "(⌥⌘M)").replace("Ctrl+Shift+", "⇧⌘").replace("Ctrl+", "⌘")
}

/// Ayar dosyasını metin düzenleyicide açar.
fn open_file(path: &std::path::Path) {
    #[cfg(windows)]
    let done = std::process::Command::new("notepad.exe").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let done = std::process::Command::new("/usr/bin/open").arg("-t").arg(path).spawn();
    #[cfg(target_os = "linux")]
    let done = std::process::Command::new("xdg-open").arg(path).spawn();
    if let Err(error) = done {
        eprintln!("tuy: {} açılamadı: {error}", path.display());
    }
}

/// Linux'ta pano, onu yazan nesne kapanınca boşalır: biri program boyunca açık tutulur.
fn clipboard() -> Result<arboard::Clipboard, arboard::Error> {
    #[cfg(target_os = "linux")]
    {
        static KEPT: std::sync::OnceLock<Option<std::sync::Mutex<arboard::Clipboard>>> = std::sync::OnceLock::new();
        KEPT.get_or_init(|| arboard::Clipboard::new().ok().map(std::sync::Mutex::new));
    }
    arboard::Clipboard::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_cannot_break_out_of_the_script() {
        let text = script("bildir", &json!(["\"); alert(1); //\n\u{2028}", 3]));
        assert!(text.starts_with(r#"tuy.bildir(["\"); alert(1); //\n"#));
        assert!(!text.contains('\n'));
    }

    #[test]
    fn interface_is_complete() {
        let html = interface(true);
        for left in ["/*STIL*/", "/*BETIK*/", "<!--SIMGE-->", "{tema}", "{sistem}"] {
            assert!(!html.contains(left), "{left}");
        }
    }

    #[test]
    fn help_matches_the_platform() {
        assert!(HELP.contains(">resim ") && !help(false).contains(">resim "));
        assert!(help(false).contains("Ctrl+Shift+N"));
        assert!(help(true).contains("⇧⌘N") && !help(true).contains("Ctrl"));
    }

    #[test]
    fn only_local_servers_are_waited_for() {
        assert_eq!(local_port("http://localhost:3000/x"), Some(3000));
        assert_eq!(local_port("https://example.com/"), None);
    }
}
