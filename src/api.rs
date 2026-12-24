//! API istemcisi: Postman'in en çok kullanılan kısmı, ek süreç açmadan.
//! HTTP için WebKit'in zaten yüklediği libsoup kullanılır.

use crate::app::{App, app};
use crate::curl::{self, Request};
use crate::ffi::*;
use crate::ui::{HORIZONTAL, VERTICAL, add_class, label};
use crate::{address, store, ui, web};
use std::cell::Cell;

const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

/// Bundan uzun yanıtın yalnızca başı gösterilir
const SHOWN_BYTES: usize = 1_000_000;

struct Screen {
    app: P,
    method: P,
    url: P,
    headers: P,
    body: P,
    status: P,
    response_headers: P,
    response: P,
    started: Cell<i64>,
    message: Cell<P>,
    /// Ekran kapansa da yoldaki yanıtlar gelene kadar bu kutu yaşamalı
    pending: Cell<u32>,
    closed: Cell<bool>,
}

fn screen<'a>(data: P) -> &'a Screen {
    unsafe { &*(data as *const Screen) }
}

fn release(data: P) {
    let done = {
        let screen = screen(data);
        screen.closed.get() && screen.pending.get() == 0
    };
    if done {
        drop(unsafe { Box::from_raw(data as *mut Screen) });
    }
}

pub fn build(app: &App) -> P {
    unsafe {
        let column = gtk_box_new(VERTICAL, 10);
        add_class(column, "panel");

        let bar = gtk_box_new(HORIZONTAL, 8);
        let method = gtk_combo_box_text_new();
        for name in METHODS {
            gtk_combo_box_text_append_text(method, c(name).as_ptr());
        }
        let url = gtk_entry_new();
        gtk_entry_set_placeholder_text(url, c(":3000/api/... ya da DevTools'tan kopyalanan cURL komutunu yapıştır").as_ptr());
        let send = gtk_button_new_with_label(c("Gönder").as_ptr());
        add_class(send, "birincil");
        gtk_widget_set_tooltip_text(send, c("Enter; gövdede Ctrl+Enter").as_ptr());
        let copy = gtk_button_new_with_label(c("cURL kopyala").as_ptr());
        gtk_box_pack_start(bar, method, 0, 0, 0);
        gtk_box_pack_start(bar, url, 1, 1, 0);
        gtk_box_pack_start(bar, send, 0, 0, 0);
        gtk_box_pack_start(bar, copy, 0, 0, 0);
        gtk_box_pack_start(column, bar, 0, 0, 0);

        let split = gtk_paned_new(HORIZONTAL);
        let left = gtk_box_new(VERTICAL, 6);
        let right = gtk_box_new(VERTICAL, 6);
        gtk_box_pack_start(left, label("Başlıklar (Ad: değer)", "bolum"), 0, 0, 0);
        let headers = text_box(left, true, 110);
        gtk_box_pack_start(left, label("Gövde", "bolum"), 0, 0, 0);
        let body = text_box(left, true, -1);
        let status = label("Yanıt burada görünecek", "bolum");
        gtk_box_pack_start(right, status, 0, 0, 0);
        let response_headers = text_box(right, false, 110);
        let response = text_box(right, false, -1);
        gtk_paned_pack1(split, left, 1, 0);
        gtk_paned_pack2(split, right, 1, 0);
        gtk_widget_set_margin_end(left, 6);
        gtk_widget_set_margin_start(right, 6);
        gtk_widget_set_size_request(left, 300, -1);
        gtk_widget_set_size_request(right, 300, -1);
        let width = gtk_widget_get_allocated_width(app.ui.get().notebook);
        gtk_paned_set_position(split, if width > 700 { width * 45 / 100 } else { 540 });
        gtk_box_pack_start(column, split, 1, 1, 0);

        let data = Box::into_raw(Box::new(Screen {
            app: app.data(),
            method,
            url,
            headers,
            body,
            status,
            response_headers,
            response,
            started: Cell::new(0),
            message: Cell::new(NULL),
            pending: Cell::new(0),
            closed: Cell::new(false),
        })) as P;
        on2(send, c("clicked").as_ptr(), on_send, data, NULL, 0);
        on2(url, c("activate").as_ptr(), on_send, data, NULL, 0);
        on2(url, c("changed").as_ptr(), on_url_typed, data, NULL, 0);
        on2(copy, c("clicked").as_ptr(), on_copy, data, NULL, 0);
        ask3(body, c("key-press-event").as_ptr(), on_body_key, data, NULL, 0);
        ask3(headers, c("key-press-event").as_ptr(), on_body_key, data, NULL, 0);
        on2(column, c("destroy").as_ptr(), on_destroy, data, NULL, 0);

        let last = if app.private { None } else { curl::parse(&store::load(&app.paths.request())) };
        fill(screen(data), &last.unwrap_or(Request {
            method: "GET".to_string(),
            headers: "Accept: application/json".to_string(),
            ..Request::default()
        }));
        g_object_set_data(column, c("ekran").as_ptr(), data);
        column
    }
}

pub fn focus(root: P) {
    unsafe {
        let data = g_object_get_data(root, c("ekran").as_ptr());
        if !data.is_null() {
            gtk_widget_grab_focus(screen(data).url);
        }
    }
}

/// Adres çubuğuna yapıştırılan cURL komutunu forma döker.
pub fn paste(root: P, command: &str) {
    let data = unsafe { g_object_get_data(root, c("ekran").as_ptr()) };
    if let (false, Some(request)) = (data.is_null(), curl::parse(command)) {
        fill(screen(data), &request);
    }
}

/// Kaydırmalı metin kutusu; metin alanının kendisini döndürür. `height` -1 ise kalan yeri kaplar.
fn text_box(parent: P, editable: bool, height: i32) -> P {
    unsafe {
        let view = gtk_text_view_new();
        gtk_text_view_set_editable(view, editable as i32);
        gtk_text_view_set_wrap_mode(view, 3);
        let scroll = gtk_scrolled_window_new(NULL, NULL);
        add_class(scroll, "cerceve");
        gtk_widget_set_size_request(scroll, -1, height);
        gtk_container_add(scroll, view);
        let grow = (height < 0) as i32;
        gtk_box_pack_start(parent, scroll, grow, grow, 0);
        view
    }
}

pub fn set_text(view: P, message: &str) {
    unsafe { gtk_text_buffer_set_text(gtk_text_view_get_buffer(view), c(message).as_ptr(), -1) };
}

pub fn get_text(view: P) -> String {
    unsafe {
        let buffer = gtk_text_view_get_buffer(view);
        // GtkTextIter 80 bayttır; pay bırakıyoruz
        let (mut start, mut end) = ([0u64; 16], [0u64; 16]);
        let (first, last) = (start.as_mut_ptr() as P, end.as_mut_ptr() as P);
        gtk_text_buffer_get_bounds(buffer, first, last);
        take_text(gtk_text_buffer_get_text(buffer, first, last, 0))
    }
}

fn fill(screen: &Screen, request: &Request) {
    let method = METHODS.iter().position(|m| *m == request.method).unwrap_or(0);
    let body = curl::pretty_json(&request.body).unwrap_or(request.body.clone());
    unsafe {
        gtk_combo_box_set_active(screen.method, method as i32);
        gtk_entry_set_text(screen.url, c(&request.url).as_ptr());
    }
    set_text(screen.headers, &request.headers);
    set_text(screen.body, &body);
}

fn read(screen: &Screen) -> Request {
    let typed = text(unsafe { gtk_entry_get_text(screen.url) });
    // ":3000/x" ve "api.site.com/x" adres çubuğundaki gibi yazılabilir
    let url = match address::interpret(&typed, &[]) {
        address::Input::Url(url) => url,
        _ => typed,
    };
    curl::with_content_type(Request {
        method: unsafe { take_text(gtk_combo_box_text_get_active_text(screen.method)) },
        url,
        headers: get_text(screen.headers).trim().to_string(),
        body: get_text(screen.body).trim().to_string(),
    })
}

extern "C" fn on_url_typed(entry: P, data: P) {
    let typed = text(unsafe { gtk_entry_get_text(entry) });
    if let Some(request) = curl::parse(&typed) {
        // "changed" içinde metni değiştirmek GTK'yı şaşırtır; olay bitince yap
        let job = Box::new((data, request));
        let screen = screen(data);
        screen.pending.set(screen.pending.get() + 1);
        unsafe { g_idle_add(on_fill_later, Box::into_raw(job) as P) };
    }
}

extern "C" fn on_fill_later(data: P) -> i32 {
    let job = unsafe { Box::from_raw(data as *mut (P, Request)) };
    let screen = screen(job.0);
    screen.pending.set(screen.pending.get() - 1);
    if !screen.closed.get() {
        fill(screen, &job.1);
    }
    release(job.0);
    0
}

extern "C" fn on_copy(_: P, data: P) {
    let screen = screen(data);
    ui::copy(&curl::format(&read(screen)));
    ui::status(app(screen.app), "cURL komutu panoya kopyalandı", 3);
}

extern "C" fn on_body_key(_view: P, event: P, data: P) -> i32 {
    let (mut key, mut state) = (0u32, 0u32);
    unsafe {
        gdk_event_get_keyval(event, &mut key);
        gdk_event_get_state(event, &mut state);
    }
    // Ctrl+Enter (0xff0d) ya da sayısal Enter (0xff8d)
    if state & web::CONTROL != 0 && (key == 0xff0d || key == 0xff8d) {
        on_send(NULL, data);
        return 1;
    }
    0
}

extern "C" fn on_destroy(_: P, data: P) {
    screen(data).closed.set(true);
    release(data);
}

fn show_status(screen: &Screen, message: &str, class: &str) {
    unsafe {
        gtk_label_set_text(screen.status, c(message).as_ptr());
        let style = gtk_widget_get_style_context(screen.status);
        for old in ["iyi", "orta", "kotu"] {
            gtk_style_context_remove_class(style, c(old).as_ptr());
        }
        gtk_style_context_add_class(style, c(class).as_ptr());
    }
}

extern "C" fn on_send(_: P, data: P) {
    let screen = screen(data);
    let app = app(screen.app);
    let request = read(screen);
    unsafe {
        let message = if request.url.starts_with("http") {
            soup_message_new(c(&request.method).as_ptr(), c(&request.url).as_ptr())
        } else {
            NULL
        };
        if message.is_null() {
            show_status(screen, "Adres geçersiz", "kotu");
            return;
        }
        if !app.private {
            store::save(&app.paths.request(), &curl::format(&request));
        }
        if !request.body.is_empty() {
            let bytes = g_bytes_new(request.body.as_ptr(), request.body.len());
            soup_message_set_request_body_from_bytes(message, std::ptr::null(), bytes);
            g_bytes_unref(bytes);
        }
        let headers = soup_message_get_request_headers(message);
        for (name, value) in curl::header_lines(&request.headers) {
            soup_message_headers_replace(headers, c(&name).as_ptr(), c(&value).as_ptr());
        }
        ask4_tls(message, c("accept-certificate").as_ptr(), on_certificate, NULL, NULL, 0);
        show_status(screen, "Gönderiliyor…", "bolum");
        screen.started.set(g_get_monotonic_time());
        // Yeni istek gidince eskisinin geç gelen yanıtı gösterilmez
        screen.message.set(message);
        screen.pending.set(screen.pending.get() + 1);
        let job = Box::into_raw(Box::new((data, message))) as P;
        soup_session_send_and_read_async(app.http(), message, 0, NULL, on_answer, job);
    }
}

/// Kendinden imzalı sertifika burada da yalnızca bu makine için kabul edilir.
extern "C" fn on_certificate(message: P, _certificate: P, _errors: u32, _data: P) -> i32 {
    let url = unsafe { take_text(g_uri_to_string(soup_message_get_uri(message))) };
    address::is_loopback(address::host_of(&url)) as i32
}

extern "C" fn on_answer(session: P, result: P, job: P) {
    let job = unsafe { Box::from_raw(job as *mut (P, P)) };
    let (data, message) = *job;
    let screen = screen(data);
    screen.pending.set(screen.pending.get() - 1);
    unsafe {
        let mut error = NULL;
        let bytes = soup_session_send_and_read_finish(session, result, &mut error);
        if !screen.closed.get() && screen.message.get() == message {
            if bytes.is_null() {
                show_status(screen, &format!("Bağlanılamadı: {}", error_text(error)), "kotu");
                set_text(screen.response_headers, "");
                set_text(screen.response, "");
            } else {
                show_answer(screen, message, bytes);
            }
        }
        if !bytes.is_null() {
            g_bytes_unref(bytes);
        }
        if !error.is_null() {
            g_error_free(error);
        }
        g_object_unref(message);
    }
    release(data);
}

/// GError { u32 alan; i32 kod; char *ileti }
fn error_text(error: P) -> String {
    if error.is_null() { String::new() } else { text(unsafe { *(error as *const S).add(1) }) }
}

fn show_answer(screen: &Screen, message: P, bytes: P) {
    unsafe {
        let millis = (g_get_monotonic_time() - screen.started.get()) / 1000;
        let code = soup_message_get_status(message);
        let reason = text(soup_message_get_reason_phrase(message));
        let mut len = 0usize;
        let start = g_bytes_get_data(bytes, &mut len);
        let class = if code < 300 { "iyi" } else if code < 400 { "orta" } else { "kotu" };
        show_status(screen, &format!("{code} {reason}   ·   {millis} ms   ·   {}", size(len)), class);

        let lines = Box::into_raw(Box::new(String::new()));
        soup_message_headers_foreach(soup_message_get_response_headers(message), on_header, lines as P);
        let lines = Box::from_raw(lines);
        set_text(screen.response_headers, lines.trim_end());

        let all: &[u8] = if start.is_null() { &[] } else { std::slice::from_raw_parts(start, len) };
        set_text(screen.response, &readable(all));
    }
}

extern "C" fn on_header(name: S, value: S, lines: P) {
    let lines = unsafe { &mut *(lines as *mut String) };
    lines.push_str(&format!("{}: {}\n", text(name), text(value)));
}

fn size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

fn readable(bytes: &[u8]) -> String {
    if bytes.iter().take(4096).any(|b| *b == 0) {
        return format!("(ikili veri, {})", size(bytes.len()));
    }
    if bytes.len() > SHOWN_BYTES {
        let start = String::from_utf8_lossy(&bytes[..SHOWN_BYTES]).to_string();
        return format!("{start}\n\n… yanıtın yalnızca başı gösteriliyor ({})", size(bytes.len()));
    }
    let text = String::from_utf8_lossy(bytes).to_string();
    curl::pretty_json(&text).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_are_readable() {
        assert_eq!(readable(b"[1]"), "[\n  1\n]");
        assert_eq!(readable("düz".as_bytes()), "düz");
        assert_eq!(readable(b"\x89PNG\0\0"), "(ikili veri, 6 B)");
        assert!(readable(&vec![b'a'; SHOWN_BYTES + 5]).contains("yalnızca başı"));
        assert_eq!(size(1536), "1.5 KB");
    }
}
