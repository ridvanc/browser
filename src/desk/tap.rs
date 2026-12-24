//! Bir sayfanın ağ olaylarını motorun kendisinden dinler. Kapalıyken motor bu olayları hiç üretmez.
//! Sayfaya betik eklenmez: sayfa izlendiğini göremez, kayıtları da değiştiremez.

use super::Event;
use super::net::Seen;
use std::cell::Cell;
use std::rc::Rc;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

pub struct Tap {
    id: u64,
    proxy: EventLoopProxy<Event>,
    on: Rc<Cell<bool>>,
    /// Dinleyiciler bir kez kurulur, sonra `on` ile açılıp kapanır
    ready: bool,
    #[cfg(target_os = "macos")]
    delegate: Option<objc2::rc::Retained<mac::Listener>>,
}

impl Tap {
    pub fn new(id: u64, proxy: &EventLoopProxy<Event>) -> Tap {
        Tap {
            id,
            proxy: proxy.clone(),
            on: Rc::new(Cell::new(false)),
            ready: false,
            #[cfg(target_os = "macos")]
            delegate: None,
        }
    }

    /// Olayları, yalnızca izleyici açıkken iletir.
    pub fn sender(&self) -> Rc<dyn Fn(Seen)> {
        let (id, proxy, on) = (self.id, self.proxy.clone(), self.on.clone());
        Rc::new(move |seen| {
            if on.get() {
                let _ = proxy.send_event(Event::Net(id, seen));
            }
        })
    }

    pub fn set(&mut self, view: &WebView, on: bool) {
        if self.on.replace(on) == on {
            return;
        }
        if !self.ready {
            self.ready = true;
            let send = self.sender();
            #[cfg(target_os = "linux")]
            linux::listen(view, &send);
            #[cfg(windows)]
            if let Err(error) = win::listen(view, &send) {
                let _ = self.proxy.send_event(Event::Note(format!("Ağ izleyici başlatılamadı: {error}"), 8));
            }
            #[cfg(target_os = "macos")]
            {
                self.delegate = Some(mac::Listener::new(send));
            }
        }
        #[cfg(windows)]
        win::enable(view, on);
        #[cfg(target_os = "macos")]
        if !mac::attach(view, self.delegate.as_deref().filter(|_| on)) && on {
            let _ = self.proxy.send_event(Event::Note("Bu macOS sürümünde yalnızca sayfanın kendi kaydı gösterilebiliyor".to_string(), 8));
        }
    }
}

/// Programın başından beri geçen milisaniye.
#[cfg(not(windows))]
fn time() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1000.0
}

// --- WebKitGTK (yalnızca geliştirme) ---

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use gtk::glib::prelude::ObjectExt;
    use webkit2gtk::{URIRequest, URIRequestExt, URIResponse, URIResponseExt, WebResourceExt, WebViewExt};
    use wry::WebViewExtUnix;

    /// Tür adı yazılmasın diye makro: soup kitaplığı doğrudan bağımlılık değildir.
    macro_rules! lines {
        ($headers:expr) => {{
            let mut out = String::new();
            if let Some(headers) = $headers {
                headers.foreach(|name, value| out.push_str(&format!("{name}: {value}\n")));
            }
            out
        }};
    }

    pub fn listen(view: &WebView, send: &Rc<dyn Fn(Seen)>) {
        let send = send.clone();
        let next = Cell::new(0u64);
        view.webview().connect_resource_load_started(move |_, resource, request| {
            next.set(next.get() + 1);
            let key = Rc::new(next.get().to_string());
            let method = request.http_method().map(|m| m.to_string()).unwrap_or_default();
            let url = request.uri().map(|u| u.to_string()).unwrap_or_default();
            let sent = |url: String, method: String, headers| Seen::Sent {
                key: key.to_string(), method, url, kind: String::new(), headers, body: String::new(), time: time(),
            };
            send(sent(url, method, lines!(request.http_headers())));

            let (post, name) = (send.clone(), key.clone());
            // Hazır bağlayıcı, yönlendirme yokken boş gelen yanıtta programı çökertiyor
            resource.connect_local("sent-request", false, move |values| {
                let request = values[1].get::<URIRequest>().ok()?;
                let before = values[2].get::<Option<URIResponse>>().ok()??;
                let status = before.status_code() as u16;
                post(Seen::Redirected { key: name.to_string(), status, headers: lines!(before.http_headers()), time: time() });
                let method = request.http_method().map(|m| m.to_string()).unwrap_or_default();
                let url = request.uri().map(|u| u.to_string()).unwrap_or_default();
                let headers = lines!(request.http_headers());
                post(Seen::Sent { key: name.to_string(), method, url, kind: String::new(), headers, body: String::new(), time: time() });
                None
            });
            let (post, name) = (send.clone(), key.clone());
            resource.connect_response_notify(move |resource| {
                let Some(response) = resource.response() else { return };
                post(Seen::Answered {
                    key: name.to_string(),
                    status: response.status_code() as u16,
                    mime: response.mime_type().map(|m| m.to_string()).unwrap_or_default(),
                    headers: lines!(response.http_headers()),
                    cached: false,
                    bytes: Some(response.content_length()).filter(|n| *n > 0),
                });
            });
            let (post, name) = (send.clone(), key.clone());
            resource.connect_finished(move |_| post(Seen::Done { key: name.to_string(), bytes: None, time: time() }));
            let (post, name) = (send.clone(), key.clone());
            resource.connect_failed(move |_, error| post(Seen::Failed { key: name.to_string(), reason: error.message().to_string(), time: time() }));
        });
    }
}

// --- WebView2 ---

#[cfg(windows)]
mod win {
    use super::*;
    use crate::desk::page;
    use serde_json::Value;
    use webview2_com::{DevToolsProtocolEventReceivedEventHandler, take_pwstr};
    use windows::core::{HSTRING, PWSTR};
    use wry::WebViewExtWindows;

    pub fn enable(view: &WebView, on: bool) {
        // Yanıt gövdelerini tarayıcı sürecinde biriktirmesin
        let limits = r#"{"maxTotalBufferSize":65536,"maxResourceBufferSize":65536,"maxPostDataSize":65536}"#;
        let (method, arguments) = if on { ("Network.enable", limits) } else { ("Network.disable", "{}") };
        page::win::call(view, method, arguments, |_| {});
    }

    pub fn listen(view: &WebView, send: &Rc<dyn Fn(Seen)>) -> windows::core::Result<()> {
        for name in ["requestWillBeSent", "responseReceived", "loadingFinished", "loadingFailed"] {
            let receiver = unsafe { view.webview().GetDevToolsProtocolEventReceiver(&HSTRING::from(format!("Network.{name}")))? };
            let send = send.clone();
            let handler = DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut text = PWSTR::null();
                unsafe { args.ParameterObjectAsJson(&mut text)? };
                if let Ok(event) = serde_json::from_str::<Value>(&take_pwstr(text)) {
                    super::chrome(name, &event).into_iter().for_each(|seen| send(seen));
                }
                Ok(())
            }));
            let mut token = 0i64;
            unsafe { receiver.add_DevToolsProtocolEventReceived(&handler, &mut token)? };
        }
        Ok(())
    }
}

/// DevTools protokolündeki `Network.*` olayının karşılığı.
#[cfg(any(windows, test))]
fn chrome(name: &str, event: &serde_json::Value) -> Vec<Seen> {
    let text = |value: &serde_json::Value| value.as_str().unwrap_or("").to_string();
    let lines = |headers: &serde_json::Value| {
        let mut out = String::new();
        for (name, value) in headers.as_object().into_iter().flatten() {
            // Aynı adlı başlıklar satır sonuyla birleşik gelir
            for value in value.as_str().unwrap_or("").lines() {
                out.push_str(&format!("{name}: {value}\n"));
            }
        }
        out
    };
    let key = text(&event["requestId"]);
    let time = event["timestamp"].as_f64().unwrap_or(0.0) * 1000.0;
    let bytes = event["encodedDataLength"].as_f64().map(|n| n as u64);
    match name {
        "requestWillBeSent" => {
            let mut out = Vec::new();
            let before = &event["redirectResponse"];
            if before.is_object() {
                let status = before["status"].as_u64().unwrap_or(0) as u16;
                out.push(Seen::Redirected { key: key.clone(), status, headers: lines(&before["headers"]), time });
            }
            let request = &event["request"];
            out.push(Seen::Sent {
                key,
                method: text(&request["method"]),
                url: text(&request["url"]),
                kind: text(&event["type"]),
                headers: lines(&request["headers"]),
                body: text(&request["postData"]),
                time,
            });
            out
        }
        "responseReceived" => {
            let response = &event["response"];
            vec![Seen::Answered {
                key,
                status: response["status"].as_u64().unwrap_or(0) as u16,
                mime: text(&response["mimeType"]),
                headers: lines(&response["headers"]),
                cached: ["fromDiskCache", "fromPrefetchCache"].iter().any(|name| response[*name].as_bool() == Some(true)),
                bytes: None,
            }]
        }
        "loadingFinished" => vec![Seen::Done { key, bytes, time }],
        "loadingFailed" => {
            let reason = if event["canceled"].as_bool() == Some(true) { "durduruldu".to_string() } else { text(&event["errorText"]) };
            vec![Seen::Failed { key, reason, time }]
        }
        _ => Vec::new(),
    }
}

// --- WKWebView ---

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_foundation::{NSDictionary, NSError, NSHTTPURLResponse, NSString, NSURLRequest, NSURLResponse};
    use objc2_web_kit::WKWebView;
    use wry::WebViewExtMacOS;

    /// Safari'nin eklentileri için kullandığı temsilci. Genel arayüzde yoktur; bu yüzden varlığı sorulur.
    pub fn attach(view: &WebView, listener: Option<&Listener>) -> bool {
        let view = view.webview();
        if !view.respondsToSelector(sel!(_setResourceLoadDelegate:)) {
            return false;
        }
        let _: () = unsafe { msg_send![&view, _setResourceLoadDelegate: listener] };
        true
    }

    fn key(load: &NSObject) -> String {
        if !load.respondsToSelector(sel!(resourceLoadID)) {
            return String::new();
        }
        let id: u64 = unsafe { msg_send![load, resourceLoadID] };
        id.to_string()
    }

    fn lines<K: objc2::Message, V: objc2::Message>(headers: &NSDictionary<K, V>) -> String {
        let headers: &NSDictionary<AnyObject, AnyObject> = unsafe { std::mem::transmute(headers) };
        let mut out = String::new();
        for name in headers.allKeys() {
            let value = headers.objectForKey(&name).and_then(|v| v.downcast::<NSString>().ok());
            if let (Some(value), Ok(name)) = (value, name.downcast::<NSString>()) {
                out.push_str(&format!("{name}: {value}\n"));
            }
        }
        out
    }

    fn sent(key: String, request: &NSURLRequest) -> Seen {
        let body = request.HTTPBody().map(|data| String::from_utf8_lossy(&data.to_vec()).to_string());
        Seen::Sent {
            key,
            method: request.HTTPMethod().map(|m| m.to_string()).unwrap_or_default(),
            url: request.URL().and_then(|u| u.absoluteString()).map(|u| u.to_string()).unwrap_or_default(),
            kind: String::new(),
            headers: request.allHTTPHeaderFields().map(|h| lines(&h)).unwrap_or_default(),
            body: body.unwrap_or_default(),
            time: time(),
        }
    }

    fn head(response: &NSURLResponse) -> (u16, String) {
        match response.downcast_ref::<NSHTTPURLResponse>() {
            Some(http) => (http.statusCode().clamp(0, 999) as u16, lines(&http.allHeaderFields())),
            None => (0, String::new()),
        }
    }

    pub struct Inside {
        send: Rc<dyn Fn(Seen)>,
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "TuyResourceListener"]
        #[ivars = Inside]
        pub struct Listener;

        unsafe impl NSObjectProtocol for Listener {}

        impl Listener {
            #[unsafe(method(webView:resourceLoad:didSendRequest:))]
            fn sent(&self, _view: &WKWebView, load: &NSObject, request: &NSURLRequest) {
                (self.ivars().send)(sent(key(load), request));
            }

            #[unsafe(method(webView:resourceLoad:didPerformHTTPRedirection:newRequest:))]
            fn redirected(&self, _view: &WKWebView, load: &NSObject, response: &NSURLResponse, request: &NSURLRequest) {
                let (status, headers) = head(response);
                (self.ivars().send)(Seen::Redirected { key: key(load), status, headers, time: time() });
                (self.ivars().send)(sent(key(load), request));
            }

            #[unsafe(method(webView:resourceLoad:didReceiveResponse:))]
            fn answered(&self, _view: &WKWebView, load: &NSObject, response: &NSURLResponse) {
                let (status, headers) = head(response);
                let cached = load.respondsToSelector(sel!(loadedFromCache)) && unsafe { msg_send![load, loadedFromCache] };
                (self.ivars().send)(Seen::Answered {
                    key: key(load),
                    status,
                    mime: response.MIMEType().map(|m| m.to_string()).unwrap_or_default(),
                    headers,
                    cached,
                    bytes: u64::try_from(response.expectedContentLength()).ok(),
                });
            }

            #[unsafe(method(webView:resourceLoad:didCompleteWithError:response:))]
            fn finished(&self, _view: &WKWebView, load: &NSObject, error: Option<&NSError>, _response: Option<&NSURLResponse>) {
                (self.ivars().send)(match error {
                    None => Seen::Done { key: key(load), bytes: None, time: time() },
                    Some(error) if error.code() == -999 => Seen::Failed { key: key(load), reason: "durduruldu".to_string(), time: time() },
                    Some(error) => Seen::Failed { key: key(load), reason: error.localizedDescription().to_string(), time: time() },
                });
            }
        }
    );

    impl Listener {
        pub fn new(send: Rc<dyn Fn(Seen)>) -> Retained<Listener> {
            let mtm = MainThreadMarker::new().expect("arayüz ana iş parçacığında çalışır");
            let this = Listener::alloc(mtm).set_ivars(Inside { send });
            unsafe { msg_send![super(this), init] }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_devtools_events() {
        let first = json!({ "requestId": "7", "timestamp": 1.5, "type": "Fetch",
            "request": { "url": "https://a.com/x", "method": "POST", "headers": { "A": "1", "B": "2\n3" }, "postData": "k=v" },
            "redirectResponse": { "status": 307, "headers": {} } });
        let seen = chrome("requestWillBeSent", &first);
        assert!(matches!(&seen[0], Seen::Redirected { key, status: 307, .. } if key == "7"));
        assert!(matches!(&seen[1], Seen::Sent { method, headers, body, time, .. }
            if method == "POST" && headers == "A: 1\nB: 2\nB: 3\n" && body == "k=v" && *time == 1500.0));
        let answer = json!({ "requestId": "7", "response": { "status": 200, "mimeType": "text/css", "headers": {}, "fromDiskCache": true } });
        assert!(matches!(&chrome("responseReceived", &answer)[0], Seen::Answered { status: 200, cached: true, .. }));
        assert!(matches!(&chrome("loadingFinished", &json!({ "requestId": "7", "timestamp": 2, "encodedDataLength": 9.0 }))[0], Seen::Done { bytes: Some(9), .. }));
        assert!(matches!(&chrome("loadingFailed", &json!({ "canceled": true }))[0], Seen::Failed { reason, .. } if reason == "durduruldu"));
        assert!(chrome("baska", &json!({})).is_empty());
    }
}
