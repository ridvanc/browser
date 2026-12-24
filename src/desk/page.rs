//! Tek bir web sayfasının görünümü: kurulumu, sayfadan gelen olaylar ve motora özel ayarlar.

use super::tap::Tap;
use super::{Event, Tab};
use crate::address;
use crate::store::Settings;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const TRACKER: &str = include_str!("../../assets/takip.js");
const PAGE: &str = include_str!("../../assets/masa/sayfa.js");
const JSON_VIEW: &str = include_str!("../../assets/json.js");

const MOBILE_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Mobile/15E148 Safari/604.1";
/// WKWebView kendini Safari diye tanıtmaz; bazı siteler o zaman "desteklenmeyen tarayıcı" der
#[cfg(target_os = "macos")]
const MAC_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Safari/605.1.15";

pub struct Page {
    pub view: WebView,
    pub shown: bool,
    #[allow(dead_code)]
    blocker: Rc<Cell<bool>>,
    tap: Tap,
    #[cfg(target_os = "macos")]
    _delegate: objc2::rc::Retained<mac::Delegate>,
}

/// Görünümlerin ortak ortamı.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Host {
    pub context: WebContext,
    pub private: bool,
    pub gpu: bool,
    pub dark: bool,
    pub domains: Rc<Vec<String>>,
    #[cfg(target_os = "linux")]
    pub fixed: gtk::Fixed,
}

impl Host {
    /// Aynı ortamı paylaşan (Windows'ta aynı tarayıcı sürecine giren) yeni görünüm kurucusu.
    /// Bütün görünümlerin bağımsız değişkenleri aynı olmalıdır, yoksa WebView2 açılmaz.
    pub fn builder(&mut self) -> WebViewBuilder<'_> {
        let builder = WebViewBuilder::new_with_web_context(&mut self.context).with_incognito(self.private).with_devtools(true);
        #[cfg(windows)]
        let builder = {
            use wry::WebViewBuilderExtWindows;
            // Sayfaların "prefers-color-scheme" tercihi Windows'a değil bizim temamıza uysun
            let theme = if self.dark { wry::Theme::Dark } else { wry::Theme::Light };
            builder.with_theme(theme).with_browser_accelerator_keys(false).with_additional_browser_args(win::arguments(self.gpu))
        };
        builder
    }

    #[cfg(target_os = "linux")]
    pub fn build(fixed: &gtk::Fixed, builder: WebViewBuilder, _window: &Window) -> wry::Result<WebView> {
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(fixed)
    }

    pub fn open(&mut self, window: &Window, proxy: &EventLoopProxy<Event>, tab: &Tab, settings: &Settings, bounds: Rect) -> wry::Result<Page> {
        let id = tab.id;
        let blocker = Rc::new(Cell::new(tab.blocker && settings.blocker));
        let send = |proxy: &EventLoopProxy<Event>| {
            let proxy = proxy.clone();
            move |event: Event| {
                let _ = proxy.send_event(event);
            }
        };
        #[cfg(target_os = "linux")]
        let fixed = self.fixed.clone();
        #[cfg(any(windows, target_os = "macos"))]
        let domains = self.domains.clone();

        let mut builder = self
            .builder()
            .with_bounds(bounds)
            .with_initialization_script_for_main_only(tracker(), false)
            .with_initialization_script(PAGE.replace("/*JSON*/", JSON_VIEW));
        if tab.mobile {
            builder = builder.with_user_agent(MOBILE_AGENT);
        }
        #[cfg(target_os = "macos")]
        if !tab.mobile {
            builder = builder.with_user_agent(MAC_AGENT);
        }
        if !tab.js {
            builder = builder.with_javascript_disabled();
        }

        let post = send(proxy);
        builder = builder.with_ipc_handler(move |request| {
            // Sayfa da buraya yazabilir: metin güvenilmezdir, bkz. Desk::page_said
            if request.body().len() < 4096 {
                post(Event::Page(id, request.body().clone()));
            }
        });
        let post = send(proxy);
        builder = builder.with_document_title_changed_handler(move |title| post(Event::Title(id, title)));
        let post = send(proxy);
        builder = builder.with_on_page_load_handler(move |event, url| {
            post(Event::Loading(id, matches!(event, PageLoadEvent::Finished), url));
        });
        let post = send(proxy);
        builder = builder.with_navigation_handler(move |url| {
            let scheme = url.split(':').next().unwrap_or("").to_ascii_lowercase();
            let ours = ["http", "https", "file", "about", "data", "blob", "javascript", "edge", "chrome-error", ""];
            if ours.contains(&scheme.as_str()) {
                return true;
            }
            post(Event::External(url));
            false
        });
        let post = send(proxy);
        builder = builder.with_new_window_req_handler(move |url, features| {
            // Boyut isteyen pencere (ör. "Google ile giriş") açanına bağlı kalmalı: ayrı pencere olur
            if features.size.is_some() {
                return NewWindowResponse::Allow;
            }
            post(Event::Open { opener: id, url, background: false });
            NewWindowResponse::Deny
        });
        let post = send(proxy);
        builder = builder.with_download_started_handler(move |url, path| {
            *path = free_path(&url, path);
            post(Event::Note(format!("İndiriliyor: {}", path.display()), 5));
            true
        });
        let post = send(proxy);
        builder = builder.with_download_completed_handler(move |_url, path, done| {
            post(Event::Note(
                match (done, path) {
                    (true, Some(path)) => format!("İndirildi: {}", path.display()),
                    (true, None) => "İndirildi".to_string(),
                    (false, _) => "İndirme tamamlanamadı".to_string(),
                },
                8,
            ));
        });

        #[cfg(target_os = "linux")]
        let view = Host::build(&fixed, builder, window)?;
        #[cfg(not(target_os = "linux"))]
        let view = builder.build_as_child(window)?;

        let mut tap = Tap::new(id, proxy);
        #[cfg(windows)]
        if let Err(error) = win::prepare(&view, id, proxy, &blocker, &domains, tap.sender()) {
            let _ = proxy.send_event(Event::Note(format!("WebView2 ayarlanamadı: {error}"), 8));
        }
        #[cfg(target_os = "macos")]
        let _delegate = {
            let _ = domains;
            mac::set_rules(&view, blocker.get());
            mac::Delegate::attach(&view, id, proxy.clone(), tap.sender())
        };

        // İlk istek de listeye girsin
        tap.set(&view, tab.is_watched());
        let page = Page {
            view,
            shown: true,
            blocker,
            tap,
            #[cfg(target_os = "macos")]
            _delegate,
        };
        if tab.zoom != 1.0 {
            let _ = page.view.zoom(tab.zoom);
        }
        page.load(&tab.url);
        Ok(page)
    }
}

impl Page {
    pub fn load(&self, url: &str) {
        #[cfg(target_os = "macos")]
        if url.starts_with("file:") {
            mac::load_file(&self.view, url);
            return;
        }
        let _ = self.view.load_url(url);
    }

    pub fn run(&self, script: &str) {
        let _ = self.view.evaluate_script(script);
    }

    pub fn show(&mut self, on: bool) {
        if self.shown == on {
            return;
        }
        self.shown = on;
        let _ = self.view.set_visible(on);
        #[cfg(windows)]
        {
            use wry::{MemoryUsageLevel, WebViewExtWindows};
            // Görünmeyen sayfa önbelleklerini bırakır, betikleri çalışmayı sürdürür
            let _ = self.view.set_memory_usage_level(if on { MemoryUsageLevel::Normal } else { MemoryUsageLevel::Low });
        }
    }

    pub fn reload(&self, everything: bool) {
        #[cfg(windows)]
        if everything {
            win::call(&self.view, "Page.reload", r#"{"ignoreCache":true}"#, |_| {});
            return;
        }
        #[cfg(target_os = "macos")]
        if everything {
            mac::reload_from_origin(&self.view);
            return;
        }
        let _ = everything;
        let _ = self.view.reload();
    }

    /// Ağ olaylarını (`Event::Net`) açar ya da kapatır.
    pub fn watch_net(&mut self, on: bool) {
        self.tap.set(&self.view, on);
    }

    /// Betiği çalıştırır, sonucunu JSON metni olarak verir.
    pub fn ask(&self, script: &str, done: impl Fn(String) + Send + 'static) {
        let _ = self.view.evaluate_script_with_callback(script, done);
    }

    /// Ses çalan sekme uyutulmaz.
    pub fn is_playing(&self) -> bool {
        #[cfg(windows)]
        return win::is_playing(&self.view);
        #[cfg(target_os = "macos")]
        return mac::is_playing(&self.view);
        #[cfg(target_os = "linux")]
        false
    }

    pub fn set_blocker(&self, on: bool) {
        self.blocker.set(on);
        #[cfg(target_os = "macos")]
        mac::set_rules(&self.view, on);
    }

    /// Siteye gönderilen çerezleri siler; bitince `done` çağrılır.
    pub fn clear_cookies(&self, url: &str, done: impl Fn() + 'static) {
        #[cfg(windows)]
        if let Err(error) = win::clear_cookies(&self.view, address::host_of(url), done) {
            eprintln!("tuy: çerezler alınamadı: {error}");
        }
        #[cfg(target_os = "macos")]
        mac::clear_cookies(&self.view, address::host_of(url), done);
        #[cfg(target_os = "linux")]
        {
            for cookie in self.view.cookies_for_url(url).unwrap_or_default() {
                let _ = self.view.delete_cookie(&cookie);
            }
            done();
        }
    }

    /// Görünümün tamamını PNG olarak yazar; sonucu `done` alır. `size`: sayfanın eni ve boyu.
    #[allow(unused_variables)]
    pub fn screenshot(&self, path: PathBuf, size: (f64, f64), done: impl Fn(bool) + 'static) {
        #[cfg(windows)]
        win::screenshot(&self.view, path, size, done);
        #[cfg(target_os = "macos")]
        mac::screenshot(&self.view, path, done);
        #[cfg(target_os = "linux")]
        done(false);
    }
}

fn tracker() -> String {
    TRACKER.replace("window.webkit.messageHandlers.tuy.postMessage", "window.ipc?.postMessage")
}

pub fn download_dir() -> PathBuf {
    crate::store::home().join("Downloads")
}

/// İndirilen dosyanın, var olanın üstüne yazmayan yolu.
pub fn free_path(url: &str, suggested: &std::path::Path) -> PathBuf {
    let from_url = address::decode(url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or(""));
    let name = suggested.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(from_url);
    free_name(&download_dir(), &name)
}

pub fn free_name(dir: &std::path::Path, name: &str) -> PathBuf {
    let clean: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let clean = clean.trim_matches([' ', '.']);
    let clean = if clean.is_empty() { "indirilen" } else { clean };
    let (stem, extension) = match clean.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (clean, String::new()),
    };
    let mut path = dir.join(clean);
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{stem} ({n}){extension}"));
        n += 1;
    }
    path
}

// --- WebView2 ---

#[cfg(windows)]
pub mod win {
    use super::*;
    use crate::blocker;
    use crate::desk::net::Seen;
    use crate::desk::{keys, system};
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::{
        AcceleratorKeyPressedEventHandler, CallDevToolsProtocolMethodCompletedHandler, GetCookiesCompletedHandler,
        NavigationCompletedEventHandler, ServerCertificateErrorDetectedEventHandler, SourceChangedEventHandler, WebResourceRequestedEventHandler, take_pwstr,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
    use windows::core::{HSTRING, Interface, PWSTR, w};
    use wry::WebViewExtWindows;

    pub fn arguments(gpu: bool) -> String {
        // İlk satır wry'ın kendi varsayılanıdır
        let mut all = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection".to_string();
        if !gpu {
            all.push_str(" --disable-gpu");
        }
        if let Ok(extra) = std::env::var("TUY_WEBVIEW2") {
            all.push_str(&format!(" {extra}"));
        }
        all
    }

    /// Kısayolları web görünümünden önce yakalar.
    pub fn catch_keys(view: &WebView, proxy: &EventLoopProxy<Event>) -> windows::core::Result<()> {
        let proxy = proxy.clone();
        let mut token = 0i64;
        let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let (mut kind, mut code) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0u32);
            unsafe {
                args.KeyEventKind(&mut kind)?;
                args.VirtualKey(&mut code)?;
            }
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN {
                return Ok(());
            }
            let down = |key: u16| unsafe { GetKeyState(key as i32) } < 0;
            if let Some(action) = keys::action(down(VK_CONTROL.0), down(VK_SHIFT.0), down(VK_MENU.0), &keys::name(code)) {
                unsafe { args.SetHandled(true)? };
                let _ = proxy.send_event(Event::Run(action.to_string()));
            }
            Ok(())
        }));
        unsafe { view.controller().add_AcceleratorKeyPressed(&handler, &mut token) }
    }

    pub fn prepare(view: &WebView, id: u64, proxy: &EventLoopProxy<Event>, blocker: &Rc<Cell<bool>>, domains: &Rc<Vec<String>>, seen: Rc<dyn Fn(Seen)>) -> windows::core::Result<()> {
        catch_keys(view, proxy)?;
        let core = view.webview();
        let mut token = 0i64;

        // Yalnızca listedeki alan adları için sorulur; öteki istekler buraya hiç uğramaz.
        // Yeni arayüz, başka kaynaktan gelen çerçeveleri ve işçileri de kapsar.
        let newer = core.cast::<ICoreWebView2_22>().ok();
        for domain in domains.iter() {
            // Kaba eleme: alt alan adlarını ve portlu adresleri de yakalar. Kararı aşağıdaki işleyici verir
            let pattern = HSTRING::from(format!("*://*{domain}*"));
            unsafe {
                match &newer {
                    Some(core) => core.AddWebResourceRequestedFilterWithRequestSourceKinds(
                        &pattern,
                        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
                    )?,
                    None => core.AddWebResourceRequestedFilter(&pattern, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?,
                }
            }
        }
        let environment = view.environment();
        let (blocker, domains) = (blocker.clone(), domains.clone());
        let handler = WebResourceRequestedEventHandler::create(Box::new(move |core, args| {
            let (Some(core), Some(args)) = (core, args) else { return Ok(()) };
            unsafe {
                let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
                args.ResourceContext(&mut context)?;
                let (mut uri, mut source) = (PWSTR::null(), PWSTR::null());
                args.Request()?.Uri(&mut uri)?;
                core.Source(&mut source)?;
                let (uri, source) = (take_pwstr(uri), take_pwstr(source));
                let host = address::host_of(&uri);
                let third_party = !blocker::blocks(&domains, address::host_of(&source));
                if blocker.get() && third_party && context != COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT && blocker::blocks(&domains, host) {
                    let response = environment.CreateWebResourceResponse(None, 403, w!("Engellendi"), w!(""))?;
                    args.SetResponse(&response)?;
                    seen(Seen::Blocked { url: uri });
                }
            }
            Ok(())
        }));
        unsafe { core.add_WebResourceRequested(&handler, &mut token)? };

        // Tek sayfalık uygulamanın yeni adresi, sayfanın bildiriminden sonra buraya düşer
        let post = proxy.clone();
        let handler = SourceChangedEventHandler::create(Box::new(move |_, _| {
            let _ = post.send_event(Event::Moved(id));
            Ok(())
        }));
        unsafe { core.add_SourceChanged(&handler, &mut token)? };

        // Kapalı yerel sunucuda Edge'in hata sayfası yerine kendi ekranımız çıkar
        let post = proxy.clone();
        let handler = NavigationCompletedEventHandler::create(Box::new(move |core, args| {
            let (Some(core), Some(args)) = (core, args) else { return Ok(()) };
            let mut done = windows::core::BOOL::default();
            let mut source = PWSTR::null();
            unsafe {
                args.IsSuccess(&mut done)?;
                core.Source(&mut source)?;
            }
            let url = take_pwstr(source);
            let port = address::port_of(&url).filter(|_| address::is_loopback(address::host_of(&url)));
            if !done.as_bool() && port.is_some_and(|port| !system::is_listening(port)) {
                let _ = post.send_event(Event::Failed(id, url, String::new()));
            }
            Ok(())
        }));
        unsafe { core.add_NavigationCompleted(&handler, &mut token)? };

        // Kendinden imzalı sertifika yalnızca bu makinenin kendi adreslerinde kabul edilir
        let handler = ServerCertificateErrorDetectedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut uri = PWSTR::null();
            unsafe { args.RequestUri(&mut uri)? };
            if address::is_loopback(address::host_of(&take_pwstr(uri))) {
                unsafe { args.SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_ALWAYS_ALLOW)? };
            }
            Ok(())
        }));
        unsafe { core.cast::<ICoreWebView2_14>()?.add_ServerCertificateErrorDetected(&handler, &mut token) }
    }

    /// Siteye gönderilen çerezleri siler. wry'nin silmesi `Domain=` ile konanları bulamaz: baştaki noktayı atar.
    pub fn clear_cookies(view: &WebView, host: &str, done: impl Fn() + 'static) -> windows::core::Result<()> {
        let manager = unsafe { view.webview().cast::<ICoreWebView2_2>()?.CookieManager()? };
        let (keeper, host) = (manager.clone(), host.to_string());
        let handler = GetCookiesCompletedHandler::create(Box::new(move |_, list| {
            let remove = |list: &ICoreWebView2CookieList| {
                let mut count = 0;
                unsafe { list.Count(&mut count)? };
                for i in 0..count {
                    let mut domain = PWSTR::null();
                    let cookie = unsafe { list.GetValueAtIndex(i)? };
                    unsafe { cookie.Domain(&mut domain)? };
                    if address::cookie_applies(&host, &take_pwstr(domain)) {
                        unsafe { keeper.DeleteCookie(&cookie)? };
                    }
                }
                Ok(())
            };
            let result = list.as_ref().map_or(Ok(()), remove);
            done(); // çerez silinemese de depolar silinsin
            result
        }));
        unsafe { manager.GetCookies(windows::core::PCWSTR::null(), &handler) }
    }

    pub fn is_playing(view: &WebView) -> bool {
        let mut playing = windows::core::BOOL::default();
        let core = view.webview().cast::<ICoreWebView2_8>();
        core.is_ok_and(|core| unsafe { core.IsDocumentPlayingAudio(&mut playing) }.is_ok()) && playing.as_bool()
    }

    /// Chrome DevTools komutu; yanıtı JSON metnidir, hata olursa boştur.
    pub fn call(view: &WebView, method: &str, arguments: &str, done: impl Fn(String) + 'static) {
        let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, answer| {
            done(if result.is_ok() { answer } else { String::new() });
            Ok(())
        }));
        let _ = unsafe { view.webview().CallDevToolsProtocolMethod(&HSTRING::from(method), &HSTRING::from(arguments), &handler) };
    }

    pub fn screenshot(view: &WebView, path: PathBuf, size: (f64, f64), done: impl Fn(bool) + 'static) {
        let arguments = serde_json::json!({
            "format": "png",
            "captureBeyondViewport": true,
            "clip": { "x": 0, "y": 0, "width": size.0, "height": size.1, "scale": 1 },
        });
        call(view, "Page.captureScreenshot", &arguments.to_string(), move |answer| {
            let answer: serde_json::Value = serde_json::from_str(&answer).unwrap_or_default();
            let bytes = answer["data"].as_str().and_then(crate::tools::unbase64);
            done(bytes.is_some_and(|bytes| std::fs::write(&path, bytes).is_ok()));
        });
    }
}

// --- WKWebView ---

#[cfg(target_os = "macos")]
pub mod mac {
    use super::*;
    use crate::desk::net::Seen;
    use block2::{DynBlock, RcBlock};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel};
    use objc2::{DefinedClass, Encoding, MainThreadMarker, MainThreadOnly, RefEncode, define_class, msg_send};
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage};
    use objc2_foundation::{
        NSArray, NSDictionary, NSError, NSHTTPCookie, NSString, NSURL, NSURLAuthenticationChallenge, NSURLAuthenticationMethodServerTrust,
        NSURLCredential, NSURLSessionAuthChallengeDisposition,
    };
    use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKNavigation, WKNavigationDelegate, WKWebView};
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use wry::WebViewExtMacOS;

    thread_local! {
        static RULES: RefCell<Option<Retained<WKContentRuleList>>> = const { RefCell::new(None) };
    }

    /// Engelleme kurallarını derler (WebKit sonucu diskte saklar); bitince `Event::RulesReady` gelir.
    pub fn compile_rules(rules: &str, proxy: &EventLoopProxy<Event>) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(mtm) }) else { return };
        let id = NSString::from_str(&crate::blocker::identifier(rules));
        let (rules, name, again, post) = (NSString::from_str(rules), id.clone(), store.clone(), proxy.clone());
        let found = RcBlock::new(move |list: *mut WKContentRuleList, _error: *mut NSError| {
            if keep_rules(list, &post) {
                return;
            }
            let post = post.clone();
            let compiled = RcBlock::new(move |list: *mut WKContentRuleList, _error: *mut NSError| {
                if !keep_rules(list, &post) {
                    let _ = post.send_event(Event::Note("Engelleme kuralları derlenemedi".to_string(), 8));
                }
            });
            unsafe { again.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(Some(&name), Some(&rules), Some(&compiled)) };
        });
        unsafe { store.lookUpContentRuleListForIdentifier_completionHandler(Some(&id), Some(&found)) };
    }

    fn keep_rules(list: *mut WKContentRuleList, proxy: &EventLoopProxy<Event>) -> bool {
        let Some(list) = (unsafe { Retained::retain(list) }) else { return false };
        RULES.with(|rules| *rules.borrow_mut() = Some(list));
        let _ = proxy.send_event(Event::RulesReady);
        true
    }

    pub fn set_rules(view: &WebView, on: bool) {
        let manager = view.manager();
        RULES.with(|rules| unsafe {
            manager.removeAllContentRuleLists();
            if let (true, Some(list)) = (on, rules.borrow().as_ref()) {
                manager.addContentRuleList(list);
            }
        });
    }

    /// Siteye gönderilen çerezleri siler. wry'nin silmesi `Domain=` ile konanları bulamaz: baştaki noktayı atar.
    pub fn clear_cookies(view: &WebView, host: &str, done: impl Fn() + 'static) {
        let store = unsafe { view.webview().configuration().websiteDataStore().httpCookieStore() };
        let (keeper, host, done) = (store.clone(), host.to_string(), Rc::new(done));
        let handler = RcBlock::new(move |all: NonNull<NSArray<NSHTTPCookie>>| {
            let all = unsafe { all.as_ref() }.to_vec();
            let ours: Vec<_> = all.into_iter().filter(|c| address::cookie_applies(&host, &c.domain().to_string())).collect();
            if ours.is_empty() {
                return done();
            }
            let left = Rc::new(Cell::new(ours.len()));
            for cookie in &ours {
                let (left, done) = (left.clone(), done.clone());
                let deleted = RcBlock::new(move || {
                    left.set(left.get() - 1);
                    if left.get() == 0 {
                        done();
                    }
                });
                unsafe { keeper.deleteCookie_completionHandler(cookie, Some(&deleted)) };
            }
        });
        unsafe { store.getAllCookies(&handler) };
    }

    pub fn is_playing(view: &WebView) -> bool {
        let view = view.webview();
        // Genel arayüzde karşılığı yok; Safari'nin sekme hoparlörü de buna bakar
        view.respondsToSelector(objc2::sel!(_isPlayingAudio)) && unsafe { msg_send![&view, _isPlayingAudio] }
    }

    pub fn reload_from_origin(view: &WebView) {
        unsafe { view.webview().reloadFromOrigin() };
    }

    /// Yerel sayfa, yanındaki betik ve resimleri de okuyabilsin.
    pub fn load_file(view: &WebView, url: &str) {
        let Some(file) = NSURL::URLWithString(&NSString::from_str(url)) else { return };
        let Some(folder) = file.URLByDeletingLastPathComponent() else { return };
        unsafe { view.webview().loadFileURL_allowingReadAccessToURL(&file, &folder) };
    }

    pub fn screenshot(view: &WebView, path: PathBuf, done: impl Fn(bool) + 'static) {
        let handler = RcBlock::new(move |image: *mut NSImage, _error: *mut NSError| {
            let png = unsafe { image.as_ref() }.and_then(|image| {
                let tiff = image.TIFFRepresentation()?;
                let bitmap = NSBitmapImageRep::imageRepWithData(&tiff)?;
                unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }
            });
            done(png.is_some_and(|png| std::fs::write(&path, png.to_vec()).is_ok()));
        });
        unsafe { view.webview().takeSnapshotWithConfiguration_completionHandler(None, &handler) };
    }

    /// `SecTrustRef`, yalnızca bir çağrıdan ötekine taşınır.
    #[repr(C)]
    struct Trust([u8; 0]);
    unsafe impl RefEncode for Trust {
        const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("__SecTrust", &[]));
    }

    pub struct Inside {
        id: u64,
        proxy: EventLoopProxy<Event>,
        seen: Rc<dyn Fn(Seen)>,
        /// wry'ın kendi temsilcisi: burada karşılanmayan her çağrı ona gider
        inner: Retained<ProtocolObject<dyn WKNavigationDelegate>>,
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "TuyNavigationDelegate"]
        #[ivars = Inside]
        pub struct Delegate;

        unsafe impl NSObjectProtocol for Delegate {
            #[unsafe(method(respondsToSelector:))]
            fn responds(&self, selector: Sel) -> bool {
                let own: bool = unsafe { msg_send![super(self), respondsToSelector: selector] };
                own || self.ivars().inner.respondsToSelector(selector)
            }
        }

        impl Delegate {
            #[unsafe(method(forwardingTargetForSelector:))]
            fn forward(&self, _selector: Sel) -> *mut AnyObject {
                Retained::as_ptr(&self.ivars().inner).cast_mut().cast()
            }

            /// Kural listesine takılan istek; motor yoksa hiç çağırmaz.
            #[unsafe(method(_webView:contentRuleListWithIdentifier:performedAction:forURL:))]
            fn blocked(&self, _view: &WKWebView, _list: &NSString, _action: &AnyObject, url: &NSURL) {
                let url = url.absoluteString().map(|url| url.to_string()).unwrap_or_default();
                (self.ivars().seen)(Seen::Blocked { url });
            }
        }

        unsafe impl WKNavigationDelegate for Delegate {
            #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
            fn failed(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>, error: &NSError) {
                // -999: durduruldu, 102: indirmeye döndü
                if error.code() == -999 || error.code() == 102 {
                    return;
                }
                let key = NSString::from_str("NSErrorFailingURLStringKey");
                let url = error.userInfo().objectForKey(&key).and_then(|url| url.downcast::<NSString>().ok());
                let url = url.map(|url| url.to_string()).unwrap_or_default();
                let event = Event::Failed(self.ivars().id, url, error.localizedDescription().to_string());
                let _ = self.ivars().proxy.send_event(event);
            }

            #[unsafe(method(webView:didReceiveAuthenticationChallenge:completionHandler:))]
            fn challenged(
                &self,
                _view: &WKWebView,
                challenge: &NSURLAuthenticationChallenge,
                answer: &DynBlock<dyn Fn(NSURLSessionAuthChallengeDisposition, *mut NSURLCredential)>,
            ) {
                let space = challenge.protectionSpace();
                // Kendinden imzalı sertifika yalnızca bu makinenin kendi adreslerinde kabul edilir
                let server = unsafe { space.authenticationMethod().isEqualToString(NSURLAuthenticationMethodServerTrust) };
                if server && address::is_loopback(&space.host().to_string()) {
                    unsafe {
                        let trust: *const Trust = msg_send![&space, serverTrust];
                        if !trust.is_null() {
                            let credential: Retained<NSURLCredential> = msg_send![objc2::class!(NSURLCredential), credentialForTrust: trust];
                            answer.call((NSURLSessionAuthChallengeDisposition::UseCredential, Retained::as_ptr(&credential).cast_mut()));
                            return;
                        }
                    }
                }
                answer.call((NSURLSessionAuthChallengeDisposition::PerformDefaultHandling, std::ptr::null_mut()));
            }
        }
    );

    impl Delegate {
        /// wry'ın temsilcisinin önüne geçer: hata ve sertifika olayları wry'da yoktur.
        pub fn attach(view: &WebView, id: u64, proxy: EventLoopProxy<Event>, seen: Rc<dyn Fn(Seen)>) -> Retained<Delegate> {
            let mtm = MainThreadMarker::new().expect("arayüz ana iş parçacığında çalışır");
            let web = view.webview();
            let inner = unsafe { web.navigationDelegate() }.expect("wry temsilcisini kurmuş olmalı");
            let this = Delegate::alloc(mtm).set_ivars(Inside { id, proxy, seen, inner });
            let this: Retained<Delegate> = unsafe { msg_send![super(this), init] };
            unsafe { web.setNavigationDelegate(Some(ProtocolObject::from_ref(&*this))) };
            this
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_names_are_safe_and_free() {
        let dir = std::env::temp_dir().join(format!("tuy-ad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_name(&dir, "../../a:b.txt"), dir.join("_.._a_b.txt"));
        assert_eq!(free_name(&dir, ".."), dir.join("indirilen"));
        std::fs::write(dir.join("a.tar.gz"), "").unwrap();
        assert_eq!(free_name(&dir, "a.tar.gz"), dir.join("a.tar (1).gz"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tracker_speaks_to_this_window() {
        assert!(tracker().contains("window.ipc?.postMessage(dirty"));
    }
}
