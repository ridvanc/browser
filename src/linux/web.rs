//! WebKit: bellek ayarları, görünüm oluşturma ve sayfadan gelen olaylar.

use super::app::{App, Tab, app, close_later, defer, now};
use super::ffi::*;
use super::ui;
use crate::{address, blocker, store};
use std::path::PathBuf;

const TRACKER: &str = include_str!("../../assets/takip.js");
const JSON_VIEW: &str = include_str!("../../assets/json.js");

const READER: &str = include_str!("../../assets/oku.js");
const NIGHT: &str = include_str!("../../assets/gece.css");

const ERROR_PAGE: &str = include_str!("../../assets/hata.html");

const MOBILE_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Mobile/15E148 Safari/604.1";

/// Fare ve klavye değiştiricileri (GdkModifierType)
pub const SHIFT: u32 = 1;
pub const CONTROL: u32 = 4;
pub const ALT: u32 = 8;

// --- Ortak bağlam ---

/// Kullanıcının bütün sekmelerinin paylaştığı bağlam: çerezleri, depoları, önbelleği.
/// İlk sayfasında kurulur: boş pencere ağ süreci bile açmaz.
fn context(app: &App, user: u32) -> P {
    let known = app.contexts.borrow().iter().find(|(id, _)| *id == user).map(|(_, context)| *context);
    known.unwrap_or_else(|| {
        let context = create_context(app, user);
        app.contexts.borrow_mut().push((user, context));
        context
    })
}

/// Kullanıcının veri ve önbellek klasörü.
pub fn folders(app: &App, user: u32) -> (PathBuf, PathBuf) {
    let of = |base: &PathBuf| if user == 0 { base.clone() } else { base.join("kullanicilar").join(user.to_string()) };
    (of(&app.paths.data), of(&app.paths.cache))
}

/// RAM'i kısan WebKit ayarları burada.
fn create_context(app: &App, user: u32) -> P {
    let (data, cache) = folders(app, user);
    unsafe {
        // Sınıra yaklaşan süreç önbelleklerini ve JS çöpünü boşaltır.
        // Öldürme eşiği 0'dır: sayfa hiçbir zaman zorla kapatılmaz.
        let web_pressure = pressure(app.settings.page_mb);
        // Ağ süreci bütün kullanıcıların ortağıdır, ayarı ilk bağlamdan önce verilir
        if app.contexts.borrow().is_empty() {
            let network_pressure = pressure(100);
            webkit_website_data_manager_set_memory_pressure_settings(network_pressure);
            webkit_memory_pressure_settings_free(network_pressure);
        }

        let manager = if app.private {
            webkit_website_data_manager_new_ephemeral()
        } else {
            data_manager_new(
                c("base-data-directory").as_ptr(),
                c(&data.join("webkit").to_string_lossy()).as_ptr(),
                c("base-cache-directory").as_ptr(),
                c(&cache.join("webkit").to_string_lossy()).as_ptr(),
                NULL,
            )
        };
        webkit_website_data_manager_set_itp_enabled(manager, 1);
        if !app.private {
            let cookies = webkit_website_data_manager_get_cookie_manager(manager);
            let _ = std::fs::create_dir_all(&data);
            let file = c(&data.join("cerezler.sqlite").to_string_lossy());
            webkit_cookie_manager_set_persistent_storage(cookies, file.as_ptr(), 1);
        }
        let context = new_with_2(
            webkit_web_context_get_type(),
            c("website-data-manager").as_ptr(),
            manager,
            c("memory-pressure-settings").as_ptr(),
            web_pressure,
            NULL,
        );
        webkit_memory_pressure_settings_free(web_pressure);
        // 0 = DOCUMENT_VIEWER: ziyaret edilen sayfalar bellekte tutulmaz
        webkit_web_context_set_cache_model(context, 0);
        if app.settings.sandbox {
            if sandbox_works() {
                webkit_web_context_set_sandbox_enabled(context, 1);
            } else {
                eprintln!("tuy: bubblewrap çalışmıyor, sayfalar korumalı alan olmadan açılacak");
            }
        }
        on3(context, c("download-started").as_ptr(), on_download, app.data(), NULL, 0);
        if !app.private {
            let icons = c(&cache.join("simgeler").to_string_lossy());
            webkit_web_context_set_favicon_database_directory(context, icons.as_ptr());
        }
        context
    }
}

fn pressure(limit_mb: u32) -> P {
    unsafe {
        let settings = webkit_memory_pressure_settings_new();
        webkit_memory_pressure_settings_set_memory_limit(settings, limit_mb);
        webkit_memory_pressure_settings_set_kill_threshold(settings, 0.0);
        webkit_memory_pressure_settings_set_strict_threshold(settings, 0.5);
        webkit_memory_pressure_settings_set_conservative_threshold(settings, 0.3);
        webkit_memory_pressure_settings_set_poll_interval(settings, 5.0);
        settings
    }
}

/// WebKit, korumalı alanı kuramazsa sayfa açamaz. Önceden (bir kez) denemek o durumu yakalar.
fn sandbox_works() -> bool {
    static WORKS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WORKS.get_or_init(try_sandbox)
}

fn try_sandbox() -> bool {
    let run = |command: &str| {
        let mut status = 1;
        // Çıktıyı yutmak için sh; komutlar sabit metindir
        let ok = unsafe { g_spawn_command_line_sync(c(command).as_ptr(), NULL, NULL, &mut status, NULL) };
        ok != 0 && status == 0
    };
    run("sh -c 'bwrap --ro-bind / / --unshare-all --proc /proc --dev /dev true 2>/dev/null'")
        && run("sh -c 'xdg-dbus-proxy --version >/dev/null 2>&1'")
}

// --- Reklam engelleyici ---

pub fn load_filter(app: &App) {
    if !app.settings.blocker {
        return;
    }
    let id = blocker::identifier(&filter_rules(app));
    unsafe {
        let store = webkit_user_content_filter_store_new(c(&app.paths.cache.join("kurallar").to_string_lossy()).as_ptr());
        webkit_user_content_filter_store_load(store, c(&id).as_ptr(), NULL, on_filter_loaded, app.data());
    }
}

fn filter_rules(app: &App) -> String {
    let own = store::load(&app.paths.blocklist());
    blocker::rules(&blocker::domains(&[blocker::BUILT_IN, &own]))
}

extern "C" fn on_filter_loaded(store: P, result: P, data: P) {
    let app = app(data);
    unsafe {
        let filter = webkit_user_content_filter_store_load_finish(store, result, NULL);
        if !filter.is_null() {
            use_filter(app, filter);
            g_object_unref(store);
            return;
        }
        // Henüz derlenmemiş: derle ve sakla
        let rules = filter_rules(app);
        let bytes = g_bytes_new(rules.as_ptr(), rules.len());
        let id = c(&blocker::identifier(&rules));
        webkit_user_content_filter_store_save(store, id.as_ptr(), bytes, NULL, on_filter_saved, data);
        g_bytes_unref(bytes);
    }
}

extern "C" fn on_filter_saved(store: P, result: P, data: P) {
    unsafe {
        let filter = webkit_user_content_filter_store_save_finish(store, result, std::ptr::null_mut());
        if filter.is_null() {
            eprintln!("tuy: engelleme kuralları derlenemedi");
        } else {
            use_filter(app(data), filter);
        }
        g_object_unref(store);
    }
}

/// Kurallar geç hazır olursa açık sekmelere de eklenir.
fn use_filter(app: &App, filter: P) {
    app.filter.set(filter);
    let tabs = app.tabs.borrow().clone();
    for tab in tabs {
        if !tab.view.is_null() && tab.blocker {
            unsafe { webkit_user_content_manager_add_filter(content_of(tab.view), filter) };
        }
    }
}

// --- Görünüm ---

fn content_of(view: P) -> P {
    unsafe { webkit_web_view_get_user_content_manager(view) }
}

/// Sekmenin sayfasını oluşturur. `related`, `window.open` çağıran sayfadır (yoksa null).
pub fn create_view(app: &App, id: u64, related: P) -> P {
    let Some(tab) = app.tab(id) else { return NULL };
    let data = app.data();
    unsafe {
        let content = webkit_user_content_manager_new();
        let world = c("tuy");
        for (source, frames) in [(TRACKER, 0), (JSON_VIEW, 1)] {
            let script = webkit_user_script_new_for_world(c(source).as_ptr(), frames, 1, world.as_ptr(), NULL, NULL);
            webkit_user_content_manager_add_script(content, script);
            webkit_user_script_unref(script);
        }
        on3(content, c("script-message-received::tuy").as_ptr(), on_message, data, NULL, 0);
        webkit_user_content_manager_register_script_message_handler_in_world(content, world.as_ptr(), world.as_ptr());
        if tab.blocker && !app.filter.get().is_null() {
            webkit_user_content_manager_add_filter(content, app.filter.get());
        }

        if tab.night {
            add_night(content);
        }

        let settings = webkit_settings_new();
        apply_settings(settings, &tab, app.settings.gpu);
        let (key, value) =
            if related.is_null() { ("web-context", context(app, tab.user)) } else { ("related-view", related) };
        let view = new_with_3(
            webkit_web_view_get_type(),
            c(key).as_ptr(),
            value,
            c("settings").as_ptr(),
            settings,
            c("user-content-manager").as_ptr(),
            content,
            NULL,
        );
        g_object_unref(settings);
        g_object_unref(content);

        notify(view, "title", on_title, data);
        notify(view, "uri", on_uri, data);
        notify(view, "favicon", on_icon, data);
        notify(view, "estimated-load-progress", on_progress, data);
        on2(view, c("close").as_ptr(), on_close, data, NULL, 0);
        on3_int(view, c("load-changed").as_ptr(), on_load, data, NULL, 0);
        on3_int(view, c("web-process-terminated").as_ptr(), on_terminated, data, NULL, 0);
        on4_int(view, c("mouse-target-changed").as_ptr(), on_hover, data, NULL, 0);
        ask2(view, c("enter-fullscreen").as_ptr(), on_fullscreen, data, NULL, 0);
        ask2(view, c("leave-fullscreen").as_ptr(), on_leave_fullscreen, data, NULL, 0);
        ask4_int(view, c("decide-policy").as_ptr(), on_policy, data, NULL, 0);
        ask5_failed(view, c("load-failed").as_ptr(), on_failed, data, NULL, 0);
        ask5_tls(view, c("load-failed-with-tls-errors").as_ptr(), on_tls_error, data, NULL, 0);
        make3(view, c("create").as_ptr(), on_create, data, NULL, 0);
        let find = webkit_web_view_get_find_controller(view);
        on2(find, c("failed-to-find-text").as_ptr(), ui::on_not_found, data, NULL, 0);
        on3_int(find, c("found-text").as_ptr(), ui::on_found, data, NULL, 0);

        app.change(id, |t| t.view = view);
        set_width(view, tab.width);
        webkit_web_view_set_zoom_level(view, tab.zoom);
        gtk_box_pack_start(tab.page, view, 1, 1, 0);
        gtk_widget_show(view);
        view
    }
}

/// Özellik değişimini dinler. Ortadaki argüman GParamSpec'tir.
fn notify(object: P, property: &str, f: extern "C" fn(P, P, P), data: P) {
    unsafe { on3(object, c(&format!("notify::{property}")).as_ptr(), f, data, NULL, 0) };
}

fn apply_settings(settings: P, tab: &Tab, gpu: bool) {
    unsafe {
        webkit_settings_set_enable_page_cache(settings, 0);
        webkit_settings_set_enable_developer_extras(settings, 1);
        webkit_settings_set_enable_smooth_scrolling(settings, gpu as i32);
        webkit_settings_set_enable_webgl(settings, gpu as i32);
        // 0 = gerektiğinde, 2 = asla. GPU yığını sayfa başına en büyük sabit maliyettir.
        webkit_settings_set_hardware_acceleration_policy(settings, if gpu { 0 } else { 2 });
        webkit_settings_set_enable_javascript(settings, tab.js as i32);
        webkit_settings_set_auto_load_images(settings, tab.images as i32);
        if tab.mobile {
            webkit_settings_set_user_agent(settings, c(MOBILE_AGENT).as_ptr());
        } else {
            webkit_settings_set_user_agent(settings, std::ptr::null());
        }
    }
}

/// Sekmenin değişen ayarlarını açık sayfaya uygular ve yeniden yükler.
pub fn reapply(app: &App, id: u64) {
    let Some(tab) = app.tab(id) else { return };
    if tab.view.is_null() {
        return;
    }
    unsafe {
        apply_settings(webkit_web_view_get_settings(tab.view), &tab, app.settings.gpu);
        let content = content_of(tab.view);
        webkit_user_content_manager_remove_all_filters(content);
        if tab.blocker && !app.filter.get().is_null() {
            webkit_user_content_manager_add_filter(content, app.filter.get());
        }
        set_width(tab.view, tab.width);
        webkit_web_view_reload(tab.view);
    }
}

/// Duyarlı tasarım denemek için sayfayı dar bir sütuna alır. 0 = tam genişlik.
pub fn set_width(view: P, width: i32) {
    unsafe {
        gtk_widget_set_halign(view, if width > 0 { 3 } else { 0 });
        gtk_widget_set_size_request(view, if width > 0 { width } else { -1 }, -1);
    }
}

/// Geçmişi ve kaydırma konumunu küçük bir bayt dizisine alır.
pub fn save_state(view: P) -> P {
    unsafe {
        let state = webkit_web_view_get_session_state(view);
        if state.is_null() {
            return NULL;
        }
        let bytes = webkit_web_view_session_state_serialize(state);
        webkit_web_view_session_state_unref(state);
        bytes
    }
}

pub fn restore_state(view: P, bytes: P) -> bool {
    unsafe {
        let state = webkit_web_view_session_state_new(bytes);
        if state.is_null() {
            return false;
        }
        webkit_web_view_restore_session_state(view, state);
        webkit_web_view_session_state_unref(state);
        let item = webkit_back_forward_list_get_current_item(webkit_web_view_get_back_forward_list(view));
        if item.is_null() {
            return false;
        }
        webkit_web_view_go_to_back_forward_list_item(view, item);
        true
    }
}

// --- Sayfadan gelen olaylar ---

extern "C" fn on_message(content: P, result: P, data: P) {
    let app = app(data);
    let message = unsafe { take_text(jsc_value_to_string(webkit_javascript_result_get_js_value(result))) };
    let tabs = app.tabs.borrow().clone();
    for tab in tabs {
        if !tab.view.is_null() && content_of(tab.view) == content {
            app.change(tab.id, |t| t.dirty = message == "kirli");
        }
    }
}

extern "C" fn on_title(view: P, _: P, data: P) {
    let app = app(data);
    let Some(tab) = app.tab_of_view(view) else { return };
    let title = text(unsafe { webkit_web_view_get_title(view) });
    if title.is_empty() {
        return;
    }
    app.change(tab.id, |t| t.title = title.clone());
    remember(app, &tab.url, &title);
    ui::refresh_label(app, tab.id);
    if tab.id == app.active.get() {
        ui::refresh_toolbar(app, false);
    }
}

extern "C" fn on_icon(view: P, _: P, data: P) {
    let app = app(data);
    let Some(tab) = app.tab_of_view(view) else { return };
    let surface = unsafe { webkit_web_view_get_favicon(view) };
    if !surface.is_null() {
        app.change(tab.id, |t| t.has_icon = true);
        ui::set_icon(tab.icon, surface);
    }
}

extern "C" fn on_uri(view: P, _: P, data: P) {
    let app = app(data);
    let Some(tab) = app.tab_of_view(view) else { return };
    let url = text(unsafe { webkit_web_view_get_uri(view) });
    if url.is_empty() || url == tab.url {
        return;
    }
    // Başka siteye geçince eski simge kalmasın
    let moved = address::host_of(&url) != address::host_of(&tab.url);
    app.change(tab.id, |t| {
        t.url = url;
        t.has_icon = t.has_icon && !moved;
    });
    if tab.id == app.active.get() {
        ui::refresh_toolbar(app, false);
    }
}

extern "C" fn on_progress(view: P, _: P, data: P) {
    let app = app(data);
    if view == app.active_view() {
        ui::refresh_progress(app);
    }
}

extern "C" fn on_load(view: P, event: i32, data: P) {
    let app = app(data);
    let Some(tab) = app.tab_of_view(view) else { return };
    // 2 = sayfa gelmeye başladı, 3 = bitti
    if event == 2 {
        app.change(tab.id, |t| {
            t.dirty = false;
            if t.text.is_empty() {
                t.title = String::new();
            }
        });
        remember(app, &tab.url, "");
        ui::refresh_label(app, tab.id);
    }
    if event == 3 {
        ui::measure_soon(app);
    }
    if tab.id == app.active.get() {
        ui::refresh_toolbar(app, false);
    }
}

fn remember(app: &App, url: &str, title: &str) {
    if !app.private {
        store::visit(&mut app.history.borrow_mut(), url, title, store::unix_now());
        app.history_changed.set(true);
    }
}

extern "C" fn on_close(view: P, data: P) {
    let app = app(data);
    if let Some(tab) = app.tab_of_view(view) {
        close_later(app, tab.id);
    }
}

extern "C" fn on_terminated(view: P, _reason: i32, data: P) {
    let app = app(data);
    let Some(tab) = app.tab_of_view(view) else { return };
    lost_fullscreen(app, view);
    // Yüklenir yüklenmez yine ölen sayfa durmadan denenmesin
    let (last, when) = app.crash.replace((tab.id, now()));
    let again = last == tab.id && now() - when < 20;
    let active = tab.id == app.active.get();
    if active && again {
        return ui::status(app, "Sayfa yine beklenmedik şekilde kapandı. F5 ile yeniden yükleyebilirsin.", 15);
    }
    if active {
        ui::status(app, "Sayfa beklenmedik şekilde kapandı, yeniden yükleniyor", 7);
    }
    // Arkadaki sekme uyumuş sayılır, seçilince sayfası gelir. Ötekiler yeni görünümle hemen gelir: çöken
    // görünüm eski durumunda kalır (ör. kendini hâlâ tam ekranda sanır)
    let wake = active || (tab.keep_awake && !again);
    defer(app, &format!("{}{}", tab.id, if wake { "+" } else { "" }), |app, job| {
        let id = job.trim_end_matches('+').parse::<u64>().unwrap_or(0);
        app.drop_view(id);
        // Arkadaki sekme bu arada öne gelmiş olabilir
        if job.ends_with('+') || id == app.active.get() {
            app.wake(id);
        }
        if id == app.active.get() && !app.active_view().is_null() {
            unsafe { gtk_widget_grab_focus(app.active_view()) };
        }
    });
}

extern "C" fn on_hover(_view: P, hit: P, _modifiers: u32, data: P) {
    let app = app(data);
    let link = text(unsafe { webkit_hit_test_result_get_link_uri(hit) });
    if link.is_empty() {
        ui::end_hover(app);
    } else {
        ui::hover(app, &link);
    }
}

extern "C" fn on_fullscreen(view: P, data: P) -> i32 {
    let app = app(data);
    app.full.set(view);
    app.entered_full.set((view, now()));
    ui::show_bars(app, false);
    0
}

extern "C" fn on_leave_fullscreen(_view: P, data: P) -> i32 {
    app(data).full.set(NULL);
    ui::show_bars(app(data), true);
    0
}

/// Tam ekrandaki sayfa kapandı ya da çöktü: motor pencereyi öyle bırakır.
pub fn lost_fullscreen(app: &App, view: P) {
    if !view.is_null() && view == app.full.get() {
        app.full.set(NULL);
        ui::show_bars(app, true);
        unsafe { gtk_window_unfullscreen(app.ui.get().window) };
    }
}

pub fn leave_fullscreen(view: P) {
    if !view.is_null() {
        run_script(view, "document.exitFullscreen()");
    }
}

extern "C" fn on_create(view: P, _action: P, data: P) -> P {
    let app = app(data);
    match app.tab_of_view(view) {
        Some(tab) => app.open_related(&tab),
        None => NULL,
    }
}

extern "C" fn on_policy(view: P, decision: P, kind: i32, data: P) -> i32 {
    let app = app(data);
    unsafe {
        // 2 = sunucunun yanıtı: gösteremediğimiz türleri indir
        if kind == 2 {
            if webkit_response_policy_decision_is_mime_type_supported(decision) != 0 {
                return 0;
            }
            webkit_policy_decision_download(decision);
            return 1;
        }
        let action = webkit_navigation_policy_decision_get_navigation_action(decision);
        let url = text(webkit_uri_request_get_uri(webkit_navigation_action_get_request(action)));
        let clicked = webkit_navigation_action_is_user_gesture(action) != 0;

        // mailto:, vscode: gibi bağlantılar sistemdeki uygulamaya gider
        let scheme = url.split(':').next().unwrap_or("").to_ascii_lowercase();
        let ours = ["http", "https", "file", "about", "data", "blob", "javascript", "webkit", "ws", "wss", ""];
        if !ours.contains(&scheme.as_str()) {
            webkit_policy_decision_ignore(decision);
            if clicked {
                gtk_show_uri_on_window(app.ui.get().window, c(&url).as_ptr(), 0, NULL);
            }
            return 1;
        }

        // Orta tık ya da Ctrl+tık: arka planda yeni sekme
        let middle = webkit_navigation_action_get_mouse_button(action) == 2;
        let control = webkit_navigation_action_get_modifiers(action) & CONTROL != 0;
        if clicked && (middle || (control && webkit_navigation_action_get_mouse_button(action) == 1)) {
            webkit_policy_decision_ignore(decision);
            let shift = webkit_navigation_action_get_modifiers(action) & SHIFT != 0;
            app.open_for(app.tab_of_view(view).map_or(0, |t| t.user), &url, shift);
            return 1;
        }
    }
    0
}

extern "C" fn on_failed(view: P, _event: i32, uri: S, error: P, data: P) -> i32 {
    let app = app(data);
    let url = text(uri);
    let Some(tab) = app.tab_of_view(view) else { return 0 };
    // GError { u32 alan, i32 kod, char *ileti }
    let (domain, code) = unsafe { (text(g_quark_to_string(*(error as *const u32))), *(error as *const i32).add(1)) };
    // Durdurulan yükleme ya da indirmeye dönen bağlantı hata değildir
    if domain.contains("PolicyError") || (domain.contains("NetworkError") && code == 302) {
        return 0;
    }
    let host = address::host_of(&url).to_string();
    let closed = match address::port_of(&url) {
        Some(port) => address::is_loopback(&host) && !crate::ram::is_listening(port),
        None => false,
    };
    let (title, detail) = if closed {
        app.wait_for_server(tab.id, &url);
        ("Sunucu kapalı", "Ayağa kalkınca bu sayfa kendiliğinden yüklenecek.".to_string())
    } else {
        ("Sayfa açılamadı", text(unsafe { *(error as *const S).add(1) }))
    };
    let page = ERROR_PAGE
        .replace("{baslik}", title)
        .replace("{ayrinti}", &escape(&detail))
        .replace("{adres}", &escape(&url));
    unsafe { webkit_web_view_load_alternate_html(view, c(&page).as_ptr(), c(&url).as_ptr(), std::ptr::null()) };
    1
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Kendinden imzalı sertifika yalnızca bu makinenin kendi adresleri için kabul edilir.
extern "C" fn on_tls_error(view: P, uri: S, certificate: P, _errors: u32, data: P) -> i32 {
    let app = app(data);
    let url = text(uri);
    let host = address::host_of(&url);
    let user = app.tab_of_view(view).map_or(0, |t| t.user);
    if !address::is_loopback(host) {
        ui::status(app, "Sertifika geçersiz: bağlantı güvenli değil, sayfa açılmadı.", 15);
        return 0;
    }
    unsafe {
        webkit_web_context_allow_tls_certificate_for_host(context(app, user), certificate, c(host).as_ptr());
        webkit_web_view_load_uri(view, c(&url).as_ptr());
    }
    1
}

// --- İndirme ---

extern "C" fn on_download(_context: P, download: P, data: P) {
    unsafe {
        ask3_text(download, c("decide-destination").as_ptr(), on_destination, data, NULL, 0);
        on2(download, c("finished").as_ptr(), on_download_finished, data, NULL, 0);
        on3(download, c("failed").as_ptr(), on_download_failed, data, NULL, 0);
    }
}

pub fn download_dir() -> std::path::PathBuf {
    // 2 = G_USER_DIRECTORY_DOWNLOAD
    let dir = text(unsafe { g_get_user_special_dir(2) });
    if dir.is_empty() {
        std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string()))
    } else {
        std::path::PathBuf::from(dir)
    }
}

extern "C" fn on_destination(download: P, suggested: S, data: P) -> i32 {
    let dir = download_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(free_name(&text(suggested), |name| dir.join(name).exists()));
    ui::status(app(data), &format!("İndiriliyor: {}", path.display()), 5);
    unsafe { webkit_download_set_destination(download, c(&path.to_string_lossy()).as_ptr()) };
    1
}

/// Klasör dışına çıkamayan ve var olan dosyayı ezmeyen ad: "a.zip" -> "a (1).zip".
fn free_name<F: Fn(&str) -> bool>(suggested: &str, taken: F) -> String {
    let name = suggested.rsplit('/').next().unwrap_or("").trim_start_matches('.').trim();
    let name = if name.is_empty() { "indirilen" } else { name };
    if !taken(name) {
        return name.to_string();
    }
    let (stem, extension) = match name.split_once('.') {
        Some((stem, extension)) => (stem, format!(".{extension}")),
        None => (name, String::new()),
    };
    let mut n = 1;
    loop {
        let candidate = format!("{stem} ({n}){extension}");
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

extern "C" fn on_download_finished(download: P, data: P) {
    let app = app(data);
    let path = text(unsafe { webkit_download_get_destination(download) });
    // Başarısız indirme de "finished" ile biter; onun iletisi ezilmesin
    let path = path.strip_prefix("file://").map(address::decode).unwrap_or(path);
    if std::path::Path::new(&path).exists() {
        ui::status(app, &format!("İndirildi: {path}"), 8);
    }
}

extern "C" fn on_download_failed(_download: P, _error: P, data: P) {
    ui::status(app(data), "İndirme tamamlanamadı", 8);
}

// --- Site verisi ---

// Yer imi ve geçmiş dışında, sitenin bıraktığı her şey (WEBKIT_WEBSITE_DATA_ALL)
const ALL_DATA: u32 = (1 << 14) - 1;

/// Yalnızca açık sitenin çerez, önbellek ve depolarını siler, sonra sayfayı yeniler.
pub fn clear_site(app: &App) {
    let user = app.active_tab().map_or(0, |t| t.user);
    unsafe {
        let manager = webkit_web_context_get_website_data_manager(context(app, user));
        webkit_website_data_manager_fetch(manager, ALL_DATA, NULL, on_site_data, app.data());
    }
}

/// Kullanıcının bütün sitelerdeki çerez ve depolarını siler; arkada yürür.
pub fn clear_user(app: &App, user: u32) {
    unsafe {
        let manager = webkit_web_context_get_website_data_manager(context(app, user));
        webkit_website_data_manager_clear(manager, ALL_DATA, 0, NULL, NULL, NULL);
    }
}

extern "C" fn on_site_data(manager: P, result: P, data: P) {
    let app = app(data);
    let Some(tab) = app.active_tab() else { return };
    let host = address::host_of(&tab.url).to_string();
    unsafe {
        let all = webkit_website_data_manager_fetch_finish(manager, result, NULL);
        let mut mine = NULL;
        let mut node = all;
        while !node.is_null() {
            // GList { data, next, prev }
            let item = *(node as *const P);
            let name = text(webkit_website_data_get_name(item));
            if belongs(&host, &name) {
                mine = g_list_append(mine, item);
            }
            node = *(node as *const P).add(1);
        }
        if mine.is_null() {
            ui::status(app, &format!("{host}: silinecek veri yok"), 5);
        } else {
            webkit_website_data_manager_remove(manager, ALL_DATA, mine, NULL, NULL, NULL);
            ui::status(app, &format!("{host}: çerezler ve site verisi silindi"), 5);
            if !tab.view.is_null() {
                webkit_web_view_reload_bypass_cache(tab.view);
            }
        }
        g_list_free(mine);
        node = all;
        while !node.is_null() {
            webkit_website_data_unref(*(node as *const P));
            node = *(node as *const P).add(1);
        }
        g_list_free(all);
    }
}

/// "docs.github.com" sayfasındayken "github.com" kaydı da o siteye aittir.
fn belongs(host: &str, name: &str) -> bool {
    !name.is_empty() && (host == name || host.ends_with(&format!(".{name}")))
}

// --- Sayfa araçları ---

fn add_night(content: P) {
    unsafe {
        // 1 = yalnızca ana çerçeve, 0 = kullanıcı düzeyi
        let sheet = webkit_user_style_sheet_new(c(NIGHT).as_ptr(), 1, 0, NULL, NULL);
        webkit_user_content_manager_add_style_sheet(content, sheet);
        webkit_user_style_sheet_unref(sheet);
    }
}

pub fn set_night(view: P, on: bool) {
    if view.is_null() {
        return;
    }
    let content = content_of(view);
    if on {
        add_night(content);
    } else {
        unsafe { webkit_user_content_manager_remove_all_style_sheets(content) };
    }
}

pub fn read_mode(view: P) {
    run_script(view, READER);
}

/// Betiği sayfanınkilerden ayrı dünyada çalıştırır.
fn run_script(view: P, script: &str) {
    unsafe { webkit_web_view_evaluate_javascript(view, c(script).as_ptr(), -1, c("tuy").as_ptr(), std::ptr::null(), NULL, NULL, NULL) };
}

/// Sayfanın tamamını (yalnızca görünen kısmını değil) PNG olarak kaydeder.
pub fn screenshot(app: &App) {
    let view = app.active_view();
    if !view.is_null() {
        // 1 = bütün belge
        unsafe { webkit_web_view_get_snapshot(view, 1, 0, NULL, on_snapshot, app.data()) };
    }
}

extern "C" fn on_snapshot(view: P, result: P, data: P) {
    let app = app(data);
    unsafe {
        let surface = webkit_web_view_get_snapshot_finish(view, result, NULL);
        if surface.is_null() {
            ui::status(app, "Ekran görüntüsü alınamadı (sayfa çok uzun olabilir)", 6);
            return;
        }
        let dir = download_dir();
        let _ = std::fs::create_dir_all(&dir);
        let host = address::host_of(&text(webkit_web_view_get_uri(view))).replace(['[', ']', ':'], "");
        let path = dir.join(free_name(&format!("ekran-{host}.png"), |name| dir.join(name).exists()));
        let failed = cairo_surface_write_to_png(surface, c(&path.to_string_lossy()).as_ptr()) != 0;
        cairo_surface_destroy(surface);
        if failed {
            ui::status(app, "Ekran görüntüsü yazılamadı", 6);
        } else {
            ui::status(app, &format!("Kaydedildi: {}", path.display()), 8);
        }
    }
}

// --- Kaynak kodu ---

pub fn show_source(app: &App) {
    let view = app.active_view();
    if view.is_null() {
        return;
    }
    unsafe {
        let resource = webkit_web_view_get_main_resource(view);
        if !resource.is_null() {
            webkit_web_resource_get_data(resource, NULL, on_source, app.data());
        }
    }
}

extern "C" fn on_source(resource: P, result: P, data: P) {
    let app = app(data);
    let source = unsafe {
        let mut len = 0usize;
        let bytes = webkit_web_resource_get_data_finish(resource, result, &mut len, NULL);
        if bytes.is_null() {
            return;
        }
        let copy = String::from_utf8_lossy(std::slice::from_raw_parts(bytes, len)).to_string();
        g_free(bytes as P);
        copy
    };
    let host = address::host_of(&text(unsafe { webkit_web_resource_get_uri(resource) })).to_string();
    app.show_text(&format!("Kaynak: {host}"), &source);
}

pub fn reload(app: &App, bypass_cache: bool) {
    let view = app.active_view();
    if view.is_null() {
        return;
    }
    app.change(app.active.get(), |t| t.last_used = now());
    unsafe {
        if bypass_cache { webkit_web_view_reload_bypass_cache(view) } else { webkit_web_view_reload(view) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_names() {
        assert_eq!(free_name("a.zip", |_| false), "a.zip");
        assert_eq!(free_name("a.tar.gz", |n| n == "a.tar.gz"), "a (1).tar.gz");
        assert_eq!(free_name("../../.bashrc", |_| false), "bashrc");
        assert_eq!(free_name("", |_| false), "indirilen");
        assert_eq!(free_name("x", |n| n == "x" || n == "x (1)"), "x (2)");
    }

    #[test]
    fn site_data_belongs_to_host() {
        assert!(belongs("docs.github.com", "github.com"));
        assert!(belongs("github.com", "github.com"));
        assert!(!belongs("github.com", "hub.com"));
        assert!(!belongs("github.com", ""));
    }
}
