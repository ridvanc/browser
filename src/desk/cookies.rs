//! Sitenin çerezleri: listeleme, değiştirme, silme. Motorların kendi nesneleriyle çalışır, çünkü wry
//! `Domain=` ile konan çerezin başındaki noktayı atar ve onu bir daha bulamaz.

use crate::address;
use serde_json::{Value, json};
use wry::WebView;

#[derive(Debug, Clone, Default)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    /// Unix zamanı; yoksa oturum çerezidir
    pub expires: Option<f64>,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: String,
}

impl Cookie {
    pub fn json(&self) -> Value {
        json!({
            "ad": self.name, "deger": self.value, "alan": self.domain, "yol": self.path, "biter": self.expires,
            "guvenli": self.secure, "http": self.http_only, "site": self.same_site,
        })
    }
}

/// Bir çerezi belirleyen üçlü: ad, alan adı, yol.
#[derive(Debug, Clone)]
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub struct Key {
    pub name: String,
    pub domain: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub enum Change {
    /// Siteye gönderilenlerin hepsini sil
    Clear,
    Delete(Key),
    /// Varsa yalnızca değeri değişir; yoksa bu siteye özel bir oturum çerezi konur
    Set(Key, String),
}

/// `url`'ye gönderilen çerezler.
pub fn read(view: &WebView, url: &str, done: impl Fn(Vec<Cookie>) + 'static) {
    #[cfg(windows)]
    if let Err(error) = win::read(view, address::host_of(url), done) {
        eprintln!("tuy: çerezler alınamadı: {error}");
    }
    #[cfg(target_os = "macos")]
    mac::read(view, address::host_of(url), done);
    #[cfg(target_os = "linux")]
    done(linux::read(view, url));
}

/// Değişiklik bitince `done` çağrılır; olmazsa da çağrılır ki arayüz beklemesin.
pub fn change(view: &WebView, url: &str, change: Change, done: impl Fn() + 'static) {
    #[cfg(windows)]
    if let Err(error) = win::change(view, address::host_of(url), change, done) {
        eprintln!("tuy: çerez değiştirilemedi: {error}");
    }
    #[cfg(target_os = "macos")]
    mac::change(view, address::host_of(url), change, done);
    #[cfg(target_os = "linux")]
    {
        linux::change(view, url, change);
        done();
    }
}

#[cfg(not(target_os = "linux"))]
fn applies(host: &str, key: &Key, change: &Change) -> bool {
    address::cookie_applies(host, &key.domain)
        && match change {
            Change::Clear => true,
            Change::Delete(wanted) | Change::Set(wanted, _) => {
                // Yalnızca adı biliniyorsa (`>cerez ad=değer`) alan adına bakılmaz
                wanted.name == key.name && (wanted.domain.is_empty() || (wanted.domain == key.domain && wanted.path == key.path))
            }
        }
}

// --- WebView2 ---

#[cfg(windows)]
mod win {
    use super::*;
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::{GetCookiesCompletedHandler, take_pwstr};
    use windows::core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, Result};
    use wry::WebViewExtWindows;

    fn manager(view: &WebView) -> Result<ICoreWebView2CookieManager> {
        unsafe { view.webview().cast::<ICoreWebView2_2>()?.CookieManager() }
    }

    fn text(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
        let mut out = PWSTR::null();
        read(&mut out)?;
        Ok(take_pwstr(out))
    }

    fn flag(read: impl FnOnce(*mut BOOL) -> Result<()>) -> Result<bool> {
        let mut out = BOOL::default();
        read(&mut out)?;
        Ok(out.as_bool())
    }

    fn key(cookie: &ICoreWebView2Cookie) -> Result<Key> {
        unsafe { Ok(Key { name: text(|p| cookie.Name(p))?, domain: text(|p| cookie.Domain(p))?, path: text(|p| cookie.Path(p))? }) }
    }

    fn describe(cookie: &ICoreWebView2Cookie) -> Result<Cookie> {
        let Key { name, domain, path } = key(cookie)?;
        unsafe {
            let (mut expires, mut site) = (0f64, COREWEBVIEW2_COOKIE_SAME_SITE_KIND::default());
            cookie.Expires(&mut expires)?;
            cookie.SameSite(&mut site)?;
            let same_site = match site {
                COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX => "Lax",
                COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT => "Strict",
                _ => "None",
            };
            Ok(Cookie {
                name,
                value: text(|p| cookie.Value(p))?,
                domain,
                path,
                expires: Some(expires).filter(|_| !flag(|p| cookie.IsSession(p)).unwrap_or(true)),
                secure: flag(|p| cookie.IsSecure(p))?,
                http_only: flag(|p| cookie.IsHttpOnly(p))?,
                same_site: same_site.to_string(),
            })
        }
    }

    fn each(list: &ICoreWebView2CookieList, mut visit: impl FnMut(ICoreWebView2Cookie) -> Result<()>) -> Result<()> {
        let mut count = 0;
        unsafe { list.Count(&mut count)? };
        for i in 0..count {
            visit(unsafe { list.GetValueAtIndex(i)? })?;
        }
        Ok(())
    }

    pub fn read(view: &WebView, host: &str, done: impl Fn(Vec<Cookie>) + 'static) -> Result<()> {
        let host = host.to_string();
        let handler = GetCookiesCompletedHandler::create(Box::new(move |_, list| {
            let mut all = Vec::new();
            let result = list.as_ref().map_or(Ok(()), |list| {
                each(list, |cookie| {
                    all.push(describe(&cookie)?);
                    Ok(())
                })
            });
            all.retain(|cookie| address::cookie_applies(&host, &cookie.domain));
            done(all);
            result
        }));
        unsafe { manager(view)?.GetCookies(PCWSTR::null(), &handler) }
    }

    pub fn change(view: &WebView, host: &str, change: Change, done: impl Fn() + 'static) -> Result<()> {
        let manager = manager(view)?;
        let (keeper, host) = (manager.clone(), host.to_string());
        let handler = GetCookiesCompletedHandler::create(Box::new(move |_, list| {
            let mut found = false;
            let result = list.as_ref().map_or(Ok(()), |list| {
                each(list, |cookie| {
                    if !applies(&host, &key(&cookie)?, &change) {
                        return Ok(());
                    }
                    found = true;
                    match &change {
                        Change::Set(_, value) => unsafe {
                            cookie.SetValue(&HSTRING::from(value))?;
                            keeper.AddOrUpdateCookie(&cookie)
                        },
                        _ => unsafe { keeper.DeleteCookie(&cookie) },
                    }
                })
            });
            if let (false, Change::Set(key, value)) = (found, &change) {
                let (name, value, host, path) = (HSTRING::from(&key.name), HSTRING::from(value), HSTRING::from(&host), HSTRING::from("/"));
                unsafe { keeper.AddOrUpdateCookie(&keeper.CreateCookie(&name, &value, &host, &path)?)? };
            }
            done();
            result
        }));
        unsafe { manager.GetCookies(PCWSTR::null(), &handler) }
    }
}

// --- WKWebView ---

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_foundation::{
        NSArray, NSDictionary, NSHTTPCookie, NSHTTPCookieDomain, NSHTTPCookieName, NSHTTPCookiePath, NSHTTPCookiePropertyKey, NSHTTPCookieValue,
        NSMutableDictionary, NSString,
    };
    use objc2_web_kit::WKHTTPCookieStore;
    use std::cell::Cell;
    use std::ptr::NonNull;
    use std::rc::Rc;
    use wry::WebViewExtMacOS;

    fn store(view: &WebView) -> Retained<WKHTTPCookieStore> {
        unsafe { view.webview().configuration().websiteDataStore().httpCookieStore() }
    }

    fn key(cookie: &NSHTTPCookie) -> Key {
        Key { name: cookie.name().to_string(), domain: cookie.domain().to_string(), path: cookie.path().to_string() }
    }

    pub fn read(view: &WebView, host: &str, done: impl Fn(Vec<Cookie>) + 'static) {
        let host = host.to_string();
        let handler = RcBlock::new(move |all: NonNull<NSArray<NSHTTPCookie>>| {
            let ours = unsafe { all.as_ref() }.to_vec().into_iter().filter(|c| address::cookie_applies(&host, &c.domain().to_string()));
            done(
                ours.map(|c| Cookie {
                    name: c.name().to_string(),
                    value: c.value().to_string(),
                    domain: c.domain().to_string(),
                    path: c.path().to_string(),
                    expires: c.expiresDate().map(|date| date.timeIntervalSince1970()),
                    secure: c.isSecure(),
                    http_only: c.isHTTPOnly(),
                    same_site: c.sameSitePolicy().map(|policy| policy.to_string()).unwrap_or_default(),
                })
                .collect(),
            );
        });
        unsafe { store(view).getAllCookies(&handler) };
    }

    /// Eski çerezin bütün özellikleri, yeni değeriyle.
    fn with_value(cookie: Option<&NSHTTPCookie>, host: &str, name: &str, value: &str) -> Option<Retained<NSHTTPCookie>> {
        let all: Retained<NSMutableDictionary<NSHTTPCookiePropertyKey, AnyObject>> = NSMutableDictionary::new();
        if let Some(old) = cookie.and_then(|cookie| cookie.properties()) {
            all.addEntriesFromDictionary(&old);
        }
        let put = |key: &NSHTTPCookiePropertyKey, text: &str| {
            let text = NSString::from_str(text);
            let text: &AnyObject = &text;
            let _: () = unsafe { objc2::msg_send![&all, setObject: text, forKey: key] };
        };
        unsafe {
            put(NSHTTPCookieValue, value);
            if cookie.is_none() {
                put(NSHTTPCookieName, name);
                put(NSHTTPCookieDomain, host);
                put(NSHTTPCookiePath, "/");
            }
            let all: &NSDictionary<NSHTTPCookiePropertyKey, AnyObject> = &all;
            NSHTTPCookie::cookieWithProperties(all)
        }
    }

    pub fn change(view: &WebView, host: &str, change: Change, done: impl Fn() + 'static) {
        let store = store(view);
        let (keeper, host, done) = (store.clone(), host.to_string(), Rc::new(done));
        let handler = RcBlock::new(move |all: NonNull<NSArray<NSHTTPCookie>>| {
            let all = unsafe { all.as_ref() }.to_vec();
            let ours: Vec<_> = all.into_iter().filter(|c| applies(&host, &key(c), &change)).collect();
            if let Change::Set(key, value) = &change {
                let done = done.clone();
                let finished = RcBlock::new(move || done());
                match with_value(ours.first().map(|c| &**c), &host, &key.name, value) {
                    Some(cookie) => unsafe { keeper.setCookie_completionHandler(&cookie, Some(&finished)) },
                    None => finished.call(()),
                }
                return;
            }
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
}

// --- WebKitGTK (yalnızca geliştirme): wry'nin kendi arayüzü ---

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use wry::cookie::Cookie as Native;

    pub fn read(view: &WebView, url: &str) -> Vec<Cookie> {
        let all = view.cookies_for_url(url).unwrap_or_default();
        all.iter()
            .map(|c| Cookie {
                name: c.name().to_string(),
                value: c.value().to_string(),
                domain: c.domain().unwrap_or("").to_string(),
                path: c.path().unwrap_or("/").to_string(),
                expires: c.expires_datetime().map(|t| t.unix_timestamp() as f64),
                secure: c.secure().unwrap_or(false),
                http_only: c.http_only().unwrap_or(false),
                same_site: c.same_site().map(|s| s.to_string()).unwrap_or_default(),
            })
            .collect()
    }

    pub fn change(view: &WebView, url: &str, change: Change) {
        for mut cookie in view.cookies_for_url(url).unwrap_or_default() {
            match &change {
                Change::Clear => _ = view.delete_cookie(&cookie),
                Change::Delete(key) if cookie.name() == key.name => _ = view.delete_cookie(&cookie),
                Change::Set(key, value) if cookie.name() == key.name => {
                    cookie.set_value(value.clone());
                    let _ = view.set_cookie(&cookie);
                    return;
                }
                _ => {}
            }
        }
        if let Change::Set(key, value) = change {
            let cookie = Native::build((key.name, value)).domain(address::host_of(url).to_string()).path("/").build();
            let _ = view.set_cookie(&cookie);
        }
    }
}
