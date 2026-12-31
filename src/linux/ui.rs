//! Pencere: araç çubuğu, sekmeler, başlangıç ekranı ve klavye kısayolları.
//! Arayüz bilerek yereldir; web ile yazılsaydı her pencere fazladan bir WebKit süreci isterdi.

use super::app::{App, Tab, Ui, app, close_later, now};
use super::ffi::*;
use super::web::{self, ALT, CONTROL, SHIFT};
use super::{api, commands, start};
use crate::{address, catalog, ram, store};

const DARK: &str = include_str!("../../assets/koyu.css");
const LIGHT: &str = include_str!("../../assets/acik.css");
const STYLE: &str = include_str!("../../assets/stil.css");
const LOGO: &str = include_str!("../../assets/tuy.svg");

/// Ayrı kullanıcıların renkleri, numara sırasıyla: ardışık olanlar birbirine benzemez
const PEOPLE: [&str; 8] = ["#e08a3c", "#2fb3a0", "#a874e8", "#e0609a", "#4a9be0", "#c9a227", "#5fb04a", "#dc5f5a"];

pub const HORIZONTAL: i32 = 0;
pub const VERTICAL: i32 = 1;

pub fn click(widget: P, signal: &str, f: extern "C" fn(P, P), app: &App) {
    unsafe { on2(widget, c(signal).as_ptr(), f, app.data(), NULL, 0) };
}

pub fn add_class(widget: P, class: &str) {
    unsafe { gtk_style_context_add_class(gtk_widget_get_style_context(widget), c(class).as_ptr()) };
}

pub fn label(text: &str, class: &str) -> P {
    unsafe {
        let label = gtk_label_new(c(text).as_ptr());
        gtk_label_set_xalign(label, 0.0);
        if !class.is_empty() {
            add_class(label, class);
        }
        label
    }
}

fn icon_button(icon: &str, tip: &str, f: extern "C" fn(P, P), app: &App) -> P {
    unsafe {
        let button = gtk_button_new_from_icon_name(c(icon).as_ptr(), 1);
        gtk_widget_set_tooltip_text(button, c(tip).as_ptr());
        gtk_widget_set_valign(button, 3);
        click(button, "clicked", f, app);
        button
    }
}

/// İçeriği ve taşıdığı metni (adres, komut) olan düğme.
pub fn button_with(child: P, class: &str, value: &str) -> P {
    unsafe {
        let button = gtk_button_new();
        gtk_container_add(button, child);
        if !class.is_empty() {
            add_class(button, class);
        }
        g_object_set_data_full(button, c("tuy").as_ptr(), g_strdup(c(value).as_ptr()) as P, free_value);
        button
    }
}

extern "C" fn free_value(value: P) {
    unsafe { g_free(value) };
}

pub fn value_of(button: P) -> String {
    text(unsafe { g_object_get_data(button, c("tuy").as_ptr()) } as S)
}

fn logo_pixbuf(size: i32) -> P {
    unsafe {
        let stream = g_memory_input_stream_new_from_data(LOGO.as_ptr(), LOGO.len() as isize, NULL);
        let pixbuf = gdk_pixbuf_new_from_stream_at_scale(stream, size, size, 1, NULL, NULL);
        g_object_unref(stream);
        pixbuf
    }
}

pub fn logo(size: i32) -> P {
    unsafe {
        let image = gtk_image_new();
        let pixbuf = logo_pixbuf(size * gtk_widget_get_scale_factor(image));
        if !pixbuf.is_null() {
            show_sharp(image, pixbuf);
        }
        image
    }
}

/// Ekran ölçeğine göre hazırlanmış resmi gösterir; `pixbuf`'ı bırakır.
fn show_sharp(image: P, pixbuf: P) {
    unsafe {
        let surface = gdk_cairo_surface_create_from_pixbuf(pixbuf, gtk_widget_get_scale_factor(image), NULL);
        gtk_image_set_from_surface(image, surface);
        cairo_surface_destroy(surface);
        g_object_unref(pixbuf);
    }
}

pub fn build_window(app: &App) {
    unsafe {
        let window = gtk_application_window_new(app.gtk);
        gtk_window_set_default_size(window, 1200, 800);
        let icon = logo_pixbuf(64);
        if !icon.is_null() {
            gtk_window_set_icon(window, icon);
            g_object_unref(icon);
        }

        let people: String = PEOPLE.iter().enumerate().map(|(i, color)| format!(".kisi.k{i} {{ color: mix(@yazi, {color}, 0.7); background: alpha({color}, 0.22); }} .kisili.k{i} {{ border-color: {color}; }}\n")).collect();
        let css = format!("{}{STYLE}{people}", if app.settings.dark { DARK } else { LIGHT });
        let provider = gtk_css_provider_new();
        gtk_css_provider_load_from_data(provider, c(&css).as_ptr(), -1, NULL);
        gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), provider, 600);
        // Sayfaların "prefers-color-scheme" tercihi de buradan gelir
        set_int(
            gtk_settings_get_default(),
            c("gtk-application-prefer-dark-theme").as_ptr(),
            app.settings.dark as i32,
            NULL,
        );

        // Başlık çubuğu aynı zamanda araç çubuğudur
        let toolbar = gtk_header_bar_new();
        gtk_header_bar_set_show_close_button(toolbar, 1);
        let back = icon_button("go-previous-symbolic", "Geri (Alt+Sol)", on_back, app);
        let forward = icon_button("go-next-symbolic", "İleri (Alt+Sağ)", on_forward, app);
        let reload = icon_button("view-refresh-symbolic", "Yenile (Ctrl+R)", on_reload, app);
        for button in [back, forward, reload] {
            gtk_header_bar_pack_start(toolbar, button);
        }
        let entry = gtk_entry_new();
        gtk_entry_set_placeholder_text(entry, c("Adres, arama, :3000 ya da >komut").as_ptr());
        gtk_entry_set_width_chars(entry, 26);
        gtk_widget_set_hexpand(entry, 1);
        click(entry, "activate", on_enter, app);
        click(entry, "changed", on_typed, app);
        let suggestions = completion(entry, app);
        let menu = icon_button("open-menu-symbolic", "Menü", on_menu, app);
        let new_tab = icon_button("list-add-symbolic", "Yeni sekme (Ctrl+T)", on_new_tab, app);
        let ram = gtk_button_new_with_label(c("… MB").as_ptr());
        add_class(ram, "ram");
        gtk_widget_set_valign(ram, 3);
        gtk_widget_set_tooltip_text(ram, c("Tarayıcının toplam RAM kullanımı (Ctrl+M)").as_ptr());
        click(ram, "clicked", on_ram, app);
        // Adres çubuğu ile sekmeler aynı satırdadır; sekmeler çoğaldıkça adres daralır
        let title_row = gtk_box_new(HORIZONTAL, 8);
        gtk_widget_set_hexpand(title_row, 1);
        gtk_box_pack_start(title_row, entry, 1, 1, 0);
        gtk_header_bar_set_custom_title(toolbar, title_row);
        for button in [menu, new_tab, ram] {
            gtk_header_bar_pack_end(toolbar, button);
        }
        gtk_window_set_titlebar(window, toolbar);

        // Sekmeler
        let notebook = gtk_notebook_new();
        gtk_notebook_set_show_border(notebook, 0);
        add_class(notebook, "serit");
        on4_int(notebook, c("switch-page").as_ptr(), on_switch, app.data(), NULL, 0);
        let content = gtk_notebook_new();
        gtk_notebook_set_show_tabs(content, 0);
        gtk_notebook_set_show_border(content, 0);
        let overlay = gtk_overlay_new();
        gtk_container_add(overlay, content);
        let status = label("", "durum");
        gtk_label_set_ellipsize(status, 2);
        gtk_label_set_max_width_chars(status, 110);
        gtk_widget_set_halign(status, 1);
        gtk_widget_set_valign(status, 2);
        gtk_widget_set_no_show_all(status, 1);
        gtk_overlay_add_overlay(overlay, status);
        gtk_overlay_set_overlay_pass_through(overlay, status, 1);

        // Not defteri
        let side = gtk_box_new(VERTICAL, 8);
        add_class(side, "yan");
        gtk_widget_set_size_request(side, 320, -1);
        gtk_box_pack_start(side, label("Notlar", "bolum"), 0, 0, 0);
        let notes = gtk_text_view_new();
        gtk_text_view_set_wrap_mode(notes, 3);
        let scroll = gtk_scrolled_window_new(NULL, NULL);
        gtk_container_add(scroll, notes);
        gtk_box_pack_start(side, scroll, 1, 1, 0);
        gtk_box_pack_start(side, label("Kendiliğinden kaydedilir", "kisayol"), 0, 0, 0);
        start_hidden(side);

        // Sayfada bul
        let find_bar = gtk_box_new(HORIZONTAL, 4);
        add_class(find_bar, "altcubuk");
        let find_entry = gtk_entry_new();
        gtk_entry_set_placeholder_text(find_entry, c("Sayfada bul").as_ptr());
        click(find_entry, "changed", on_find_typed, app);
        click(find_entry, "activate", on_find_next, app);
        gtk_box_pack_start(find_bar, find_entry, 1, 1, 0);
        let up = icon_button("go-up-symbolic", "Önceki (Shift+F3)", on_find_previous, app);
        let down = icon_button("go-down-symbolic", "Sonraki (F3)", on_find_next, app);
        let close = icon_button("window-close-symbolic", "Kapat (Esc)", on_find_close, app);
        for button in [up, down, close] {
            gtk_box_pack_start(find_bar, button, 0, 0, 0);
        }
        start_hidden(find_bar);

        let row = gtk_box_new(HORIZONTAL, 0);
        gtk_box_pack_end(row, side, 0, 0, 0);
        gtk_box_pack_end(row, overlay, 1, 1, 0);
        let strip = gtk_scrolled_window_new(NULL, NULL);
        gtk_scrolled_window_set_propagate_natural_width(strip, 1);
        gtk_container_add(strip, notebook);
        put_tabs(strip, notebook, title_row, row, app.settings.side_tabs);
        ask3(notebook, c("size-allocate").as_ptr(), on_tabs_placed, app.data(), NULL, 0);
        ask3(title_row, c("size-allocate").as_ptr(), on_title_size, app.data(), NULL, 0);
        let column = gtk_box_new(VERTICAL, 0);
        gtk_box_pack_start(column, row, 1, 1, 0);
        gtk_box_pack_start(column, find_bar, 0, 0, 0);
        gtk_container_add(window, column);

        ask3(window, c("key-press-event").as_ptr(), on_key, app.data(), NULL, 0);
        ask3(window, c("delete-event").as_ptr(), on_delete, app.data(), NULL, 0);
        app.ui.set(Ui {
            window,
            toolbar,
            back,
            forward,
            entry,
            suggestions,
            ram,
            menu,
            notebook,
            content,
            strip,
            title_row,
            row,
            side,
            notes,
            find_bar,
            find_entry,
            status,
        });
        gtk_widget_show_all(window);
        g_timeout_add_seconds(10, on_tick, app.data());
        g_timeout_add_seconds(2, on_first_tick, app.data());
    }
}

/// Sekme şeridini adres çubuğunun yanına ya da sola koyar.
fn put_tabs(strip: P, notebook: P, title_row: P, row: P, left: bool) {
    unsafe {
        g_object_ref(strip);
        let old = gtk_widget_get_parent(strip);
        if !old.is_null() {
            gtk_container_remove(old, strip);
        }
        gtk_notebook_set_tab_pos(notebook, if left { 0 } else { 2 });
        // 1 = gerekince kaydırma çubuğu, 2 = hiç, 3 = çubuksuz kaydırma
        gtk_scrolled_window_set_policy(strip, if left { 2 } else { 3 }, if left { 1 } else { 2 });
        // 3 = ortala, 0 = doldur
        gtk_widget_set_valign(strip, if left { 0 } else { 3 });
        gtk_box_pack_start(if left { row } else { title_row }, strip, 0, 1, 0);
        g_object_unref(strip);
    }
}

extern "C" fn on_title_size(row: P, _allocation: P, data: P) -> i32 {
    let app = app(data);
    let width = unsafe { gtk_widget_get_allocated_width(row) };
    if app.title_width.replace(width) != width {
        unsafe { g_idle_add(fit_later, data) };
    }
    0
}

extern "C" fn fit_later(data: P) -> i32 {
    fit_tabs(app(data));
    0
}

/// Sekmeleri adres çubuğunun yanındaki yere sığdırır. Yer azaldıkça önce başlıklar kısalır,
/// sonra etkin olmayanların kapatma düğmesi, en son da yazısı gizlenir.
pub fn fit_tabs(app: &App) {
    const ADDRESS: i32 = 250;
    const TEXT: i32 = 130;
    const ACTIVE_TEXT: i32 = 60;
    /// Sekmenin yazı dışında kapladığı yer: simge, boşluklar; ikincisinde kapatma düğmesi de var
    const SMALL: i32 = 45;
    const FULL: i32 = 72;
    const GAP: i32 = 7;
    let ui = app.ui.get();
    let tabs = app.tabs.borrow();
    if tabs.is_empty() || ui.strip.is_null() || app.quitting.get() {
        return;
    }
    let side = unsafe { gtk_notebook_get_tab_pos(ui.notebook) } == 0;
    let space = app.title_width.get() - ADDRESS;
    let count = tabs.len() as i32;
    let equal = space / count - FULL;
    let roomy = side || equal >= 45;
    let others = (space - ACTIVE_TEXT - FULL) / (count - 1).max(1) - SMALL;
    for tab in tabs.iter() {
        let active = tab.id == app.active.get();
        let text = if side {
            TEXT
        } else if roomy {
            equal.min(TEXT)
        } else if active {
            ACTIVE_TEXT
        } else {
            others.min(TEXT)
        };
        unsafe {
            // Kullanıcının adı yazıdan yer alır; sığmıyorsa yalnızca renkli çizgisi kalır
            let mut badge = 0;
            if tab.user > 0 {
                gtk_widget_show(tab.badge);
                gtk_widget_get_preferred_width(tab.badge, std::ptr::null_mut(), &mut badge);
            }
            let named = tab.user > 0 && (active || text - badge - GAP >= 28);
            if !named {
                gtk_widget_hide(tab.badge);
            }
            let text = if named { (text - badge - GAP).max(28) } else { text };
            gtk_widget_set_size_request(tab.label, text.max(28), -1);
            if text >= 28 { gtk_widget_show(tab.label) } else { gtk_widget_hide(tab.label) }
            if roomy || active { gtk_widget_show(tab.close) } else { gtk_widget_hide(tab.close) }
        }
    }
}

/// Sekmeler sığmıyorsa etkin olan görünür kalsın. Yerleşim bitince çalışır.
extern "C" fn reveal_later(data: P) -> i32 {
    let app = app(data);
    let ui = app.ui.get();
    if app.quitting.get() {
        return 0;
    }
    let tabs = app.tabs.borrow();
    if let Some(tab) = tabs.iter().find(|t| t.id == app.active.get()) {
        let (mut x, mut y) = (0, 0);
        unsafe {
            if gtk_widget_translate_coordinates(tab.label_box, ui.notebook, 0, 0, &mut x, &mut y) != 0 {
                let right = x + gtk_widget_get_allocated_width(tab.label_box);
                gtk_adjustment_clamp_page(gtk_scrolled_window_get_hadjustment(ui.strip), (x - 40).max(0) as f64, (right + 40) as f64);
            }
        }
    }
    0
}

extern "C" fn on_tabs_placed(_notebook: P, _allocation: P, data: P) -> i32 {
    unsafe { g_idle_add(reveal_later, data) };
    0
}

/// `show_all` ile açılmayan, istenince gösterilen bölüm.
fn start_hidden(widget: P) {
    unsafe {
        gtk_widget_show_all(widget);
        gtk_widget_hide(widget);
        gtk_widget_set_no_show_all(widget, 1);
    }
}

extern "C" fn on_tick(data: P) -> i32 {
    app(data).tick();
    1
}

/// Sayfa yüklenince ya da sekme uyuyunca göstergeyi bekletmeden tazeler.
pub fn measure_soon(app: &App) {
    unsafe { g_timeout_add_seconds(1, on_first_tick, app.data()) };
}

extern "C" fn on_first_tick(data: P) -> i32 {
    app(data).tick();
    0
}

extern "C" fn on_delete(_window: P, _event: P, data: P) -> i32 {
    app(data).quit();
    1
}

// --- Araç çubuğu ---

extern "C" fn on_back(_: P, data: P) {
    let view = app(data).active_view();
    if !view.is_null() {
        unsafe { webkit_web_view_go_back(view) };
    }
}

extern "C" fn on_forward(_: P, data: P) {
    let view = app(data).active_view();
    if !view.is_null() {
        unsafe { webkit_web_view_go_forward(view) };
    }
}

extern "C" fn on_reload(_: P, data: P) {
    web::reload(app(data), false);
}

extern "C" fn on_new_tab(_: P, data: P) {
    new_tab(app(data));
}

pub fn new_tab(app: &App) {
    app.open("", true);
    unsafe { gtk_widget_grab_focus(app.ui.get().entry) };
}

/// Araç çubuğunu etkin sekmeye göre günceller. Kullanıcı yazarken adresi ezmez (`force` hariç).
pub fn refresh_toolbar(app: &App, force: bool) {
    let ui = app.ui.get();
    let Some(tab) = app.active_tab() else { return };
    unsafe {
        let (mut back, mut forward) = (0, 0);
        if !tab.view.is_null() {
            back = webkit_web_view_can_go_back(tab.view);
            forward = webkit_web_view_can_go_forward(tab.view);
        }
        gtk_widget_set_sensitive(ui.back, back);
        gtk_widget_set_sensitive(ui.forward, forward);
        if force || gtk_widget_has_focus(ui.entry) == 0 {
            gtk_entry_set_text(ui.entry, c(&tab.url).as_ptr());
        }
        let (icon, tip) = security(tab.view, &tab.url);
        if icon.is_empty() {
            gtk_entry_set_icon_from_icon_name(ui.entry, 0, std::ptr::null());
        } else {
            gtk_entry_set_icon_from_icon_name(ui.entry, 0, c(icon).as_ptr());
            gtk_entry_set_icon_tooltip_text(ui.entry, 0, c(tip).as_ptr());
        }
        let title = if tab.title.is_empty() { &tab.url } else { &tab.title };
        let suffix = if app.private { "Tüy (gizli)" } else { "Tüy" };
        let title = if title.is_empty() { suffix.to_string() } else { format!("{title} — {suffix}") };
        gtk_window_set_title(ui.window, c(&title).as_ptr());
    }
    refresh_progress(app);
}

fn security(view: P, url: &str) -> (&'static str, &'static str) {
    if view.is_null() || address::is_loopback(address::host_of(url)) {
        return ("", "");
    }
    if url.starts_with("http://") {
        return ("channel-insecure-symbolic", "Bağlantı şifresiz");
    }
    if url.starts_with("https://") {
        let (mut certificate, mut errors) = (NULL, 0u32);
        let secure = unsafe { webkit_web_view_get_tls_info(view, &mut certificate, &mut errors) } != 0;
        if secure && errors == 0 {
            return ("channel-secure-symbolic", "Bağlantı güvenli");
        }
    }
    ("", "")
}

pub fn refresh_progress(app: &App) {
    let view = app.active_view();
    let progress = unsafe {
        if view.is_null() || webkit_web_view_is_loading(view) == 0 {
            0.0
        } else {
            webkit_web_view_get_estimated_load_progress(view)
        }
    };
    unsafe { gtk_entry_set_progress_fraction(app.ui.get().entry, progress) };
}

extern "C" fn on_enter(entry: P, data: P) {
    let app = app(data);
    let typed = text(unsafe { gtk_entry_get_text(entry) });
    submit(app, &typed);
}

pub fn submit(app: &App, typed: &str) {
    match address::interpret(typed, &app.settings.searches) {
        address::Input::Empty => {}
        address::Input::Url(url) => app.load(app.active.get(), &url),
        address::Input::Command(command) => {
            // Komut adres çubuğunda kalmasın
            refresh_toolbar(app, true);
            commands::run(app, &command);
        }
    }
}

/// Adres çubuğuna odaklanır; `prefix` verilirse onu yazar.
pub fn focus_entry(app: &App, prefix: &str) {
    let entry = app.ui.get().entry;
    unsafe {
        gtk_widget_grab_focus(entry);
        if prefix.is_empty() {
            gtk_editable_select_region(entry, 0, -1);
        } else {
            gtk_entry_set_text(entry, c(prefix).as_ptr());
            gtk_editable_set_position(entry, -1);
        }
    }
}

// --- Öneriler ---

const G_TYPE_STRING: usize = 16 << 2;

fn completion(entry: P, app: &App) -> P {
    unsafe {
        let types = [G_TYPE_STRING, G_TYPE_STRING];
        let model = gtk_list_store_newv(2, types.as_ptr());
        let completion = gtk_entry_completion_new();
        gtk_entry_completion_set_model(completion, model);
        gtk_entry_completion_set_text_column(completion, 0);
        gtk_entry_completion_set_minimum_key_length(completion, 1);
        gtk_entry_completion_set_match_func(completion, on_match, NULL, NULL);
        ask4(completion, c("match-selected").as_ptr(), on_suggestion, app.data(), NULL, 0);
        gtk_entry_set_completion(entry, completion);
        g_object_unref(completion);
        model
    }
}

/// Eleme `store::suggest` içinde yapıldı; listedeki her satır gösterilir.
extern "C" fn on_match(_completion: P, _key: S, _iter: P, _data: P) -> i32 {
    1
}

extern "C" fn on_typed(entry: P, data: P) {
    let app = app(data);
    let ui = app.ui.get();
    if ui.suggestions.is_null() {
        return;
    }
    unsafe { gtk_list_store_clear(ui.suggestions) };
    if unsafe { gtk_widget_has_focus(entry) } == 0 {
        return;
    }
    let typed = text(unsafe { gtk_entry_get_text(entry) });
    for (shown, value) in start::suggestions(app, &typed) {
        unsafe { store_add(ui.suggestions, NULL, -1, 0, c(&shown).as_ptr(), 1, c(&value).as_ptr(), -1) };
    }
}

extern "C" fn on_suggestion(_completion: P, model: P, iter: P, data: P) -> i32 {
    let mut value = std::ptr::null_mut();
    unsafe { model_get_text(model, iter, 1, &mut value, -1) };
    let value = take_text(value);
    let app = app(data);
    if value.starts_with('>') && value.ends_with(' ') {
        // Komut bir değer bekliyor: yazıp imleci sona koy
        focus_entry(app, &value);
    } else if let Some(id) = value.strip_prefix("sekme:") {
        refresh_toolbar(app, true);
        app.select(id.parse::<u64>().unwrap_or(0));
    } else {
        submit(app, &value);
    }
    1
}

// --- Sekme başlıkları ---

pub struct TabLabel {
    pub outer: P,
    pub row: P,
    pub icon: P,
    pub text: P,
    pub badge: P,
    pub close: P,
}

pub fn tab_label(app: &App) -> TabLabel {
    unsafe {
        let outer = gtk_event_box_new();
        // Aralık: fit_tabs içindeki GAP
        let row = gtk_box_new(HORIZONTAL, 7);
        let icon = gtk_image_new();
        let text = label("", "");
        gtk_label_set_ellipsize(text, 3);
        gtk_label_set_width_chars(text, 3);
        let badge = label("", "kisi");
        gtk_widget_set_valign(badge, 3);
        gtk_widget_set_no_show_all(badge, 1);
        let close = icon_button("window-close-symbolic", "Sekmeyi kapat (Ctrl+W)", on_tab_close, app);
        gtk_box_pack_start(row, icon, 0, 0, 0);
        gtk_box_pack_start(row, text, 1, 1, 0);
        gtk_box_pack_start(row, badge, 0, 0, 0);
        gtk_box_pack_start(row, close, 0, 0, 0);
        gtk_container_add(outer, row);
        ask3(outer, c("button-press-event").as_ptr(), on_tab_press, app.data(), NULL, 0);
        gtk_widget_show_all(outer);
        TabLabel { outer, row, icon, text, badge, close }
    }
}

pub fn refresh_label(app: &App, id: u64) {
    let Some(tab) = app.tab(id) else { return };
    let native = address::is_native(&tab.url);
    let name = if tab.url == address::API_PAGE {
        "API istemcisi"
    } else if native {
        "Yeni sekme"
    } else if !tab.title.is_empty() {
        tab.title.as_str()
    } else {
        tab.url.split_once("://").map(|(_, rest)| rest).unwrap_or(tab.url.as_str())
    };
    let asleep = tab.view.is_null() && !native;
    let shown = if tab.keep_awake { format!("● {name}") } else { name.to_string() };
    let mut tip = format!("{name}\n{}", tab.url);
    if tab.user > 0 {
        tip = format!("{}\n{}: girişi öteki sekmelerden ayrı durur", tip.trim(), app.users.borrow().name(tab.user));
    }
    if asleep {
        tip.push_str("\nUyuyor: 0 MB");
    }
    show_user(app, &tab);
    unsafe {
        gtk_label_set_text(tab.label, c(&shown).as_ptr());
        gtk_widget_set_tooltip_text(tab.label_box, c(tip.trim()).as_ptr());
        if !tab.has_icon {
            let icon = if tab.url == address::API_PAGE {
                "network-transmit-receive-symbolic"
            } else if native {
                "tab-new-symbolic"
            } else {
                "text-html-symbolic"
            };
            gtk_image_set_from_icon_name(tab.icon, c(icon).as_ptr(), 1);
        }
        for widget in [tab.label, tab.icon] {
            let style = gtk_widget_get_style_context(widget);
            if asleep {
                gtk_style_context_add_class(style, c("uyuyor").as_ptr());
            } else {
                gtk_style_context_remove_class(style, c("uyuyor").as_ptr());
            }
        }
    }
}

/// Ayrı kullanıcının sekmesi: altında renkli çizgi, içinde adı. Dar sekmede çizgi kalır.
fn show_user(app: &App, tab: &Tab) {
    unsafe {
        for (widget, class) in [(tab.label_row, "kisili"), (tab.badge, "kisi")] {
            let style = gtk_widget_get_style_context(widget);
            for i in 0..PEOPLE.len() {
                gtk_style_context_remove_class(style, c(&format!("k{i}")).as_ptr());
            }
            if tab.user > 0 {
                gtk_style_context_add_class(style, c(class).as_ptr());
                gtk_style_context_add_class(style, c(&format!("k{}", (tab.user as usize - 2) % PEOPLE.len())).as_ptr());
            } else {
                gtk_style_context_remove_class(style, c(class).as_ptr());
            }
        }
        let name = app.users.borrow().short(tab.user);
        let name = if name.chars().count() > 9 { format!("{}…", name.chars().take(8).collect::<String>()) } else { name };
        gtk_label_set_text(tab.badge, c(&name).as_ptr());
    }
}

/// Site simgesini 16 piksele küçültüp sekmeye koyar.
pub fn set_icon(image: P, surface: P) {
    unsafe {
        let (width, height) = (cairo_image_surface_get_width(surface), cairo_image_surface_get_height(surface));
        if width < 1 || height < 1 {
            return;
        }
        let full = gdk_pixbuf_get_from_surface(surface, 0, 0, width, height);
        if full.is_null() {
            return;
        }
        let size = 16 * gtk_widget_get_scale_factor(image);
        let small = gdk_pixbuf_scale_simple(full, size, size, 2);
        g_object_unref(full);
        if !small.is_null() {
            show_sharp(image, small);
        }
    }
}

extern "C" fn on_tab_close(button: P, data: P) {
    let app = app(data);
    let found = app.tabs.borrow().iter().find(|t| t.close == button).map(|t| t.id);
    if let Some(id) = found {
        close_later(app, id);
    }
}

extern "C" fn on_tab_press(outer: P, event: P, data: P) -> i32 {
    let app = app(data);
    let mut button = 0u32;
    unsafe { gdk_event_get_button(event, &mut button) };
    if button != 2 && button != 3 {
        return 0;
    }
    let found = app.tabs.borrow().iter().find(|t| t.label_box == outer).map(|t| t.id);
    match found {
        Some(id) if button == 2 => close_later(app, id),
        Some(id) => tab_menu(app, id),
        None => {}
    }
    1
}

/// Sekmenin sağ tık menüsü: sayfayı başka kullanıcıyla açmak. Komutlar etkin sekmeye işlediğinden sekme de seçilir.
fn tab_menu(app: &App, id: u64) {
    app.select(id);
    let Some(tab) = app.tab(id) else { return };
    let users = app.users.borrow().clone();
    let mut rows = vec![("Başka kullanıcıyla aç".to_string(), String::new())];
    for user in [0].into_iter().chain(users.ids()).filter(|user| *user != tab.user) {
        // Kullanıcı yokken tek satır yeter
        if !users.ids().is_empty() {
            rows.push((users.name(user), format!("kullanici {}", user.max(1))));
        }
    }
    rows.push(("Yeni kullanıcı".to_string(), "kullanici yeni".to_string()));
    if tab.user > 0 {
        let name = users.name(tab.user);
        rows.extend([(String::new(), String::new()), (format!("Adını değiştir: {name}"), "kullanici-adi".to_string()), (format!("Sil: {name}…"), "kullanici-sil".to_string())]);
    }
    let rows: Vec<(&str, &str, &str)> = rows.iter().map(|(name, command)| (name.as_str(), "", command.as_str())).collect();
    menu(app, tab.label_box, &rows);
}

extern "C" fn on_switch(_notebook: P, page: P, _index: u32, data: P) {
    let app = app(data);
    if app.quitting.get() || app.restoring.get() {
        return;
    }
    if let Some(tab) = app.tab_of_page(page) {
        app.activated(tab.id);
    }
}

fn step_tab(app: &App, step: i32) {
    let notebook = app.ui.get().notebook;
    unsafe {
        let count = gtk_notebook_get_n_pages(notebook);
        let next = (gtk_notebook_get_current_page(notebook) + step + count) % count;
        gtk_notebook_set_current_page(notebook, next);
    }
}

fn nth_tab(app: &App, n: i32) {
    let notebook = app.ui.get().notebook;
    unsafe {
        let count = gtk_notebook_get_n_pages(notebook);
        // Ctrl+9 her zaman son sekme
        let page = if n == 9 { count - 1 } else { n - 1 };
        if page < count {
            gtk_notebook_set_current_page(notebook, page);
        }
    }
}

// --- RAM göstergesi ---

pub fn show_ram(app: &App, mb: u64) {
    let button = app.ui.get().ram;
    let limit = if app.settings.limits.ram_mb > 0 { app.settings.limits.ram_mb } else { 700 };
    let class = if mb * 10 < limit * 6 {
        ""
    } else if mb <= limit {
        "orta"
    } else {
        "kotu"
    };
    unsafe {
        gtk_button_set_label(button, c(&format!("{mb} MB")).as_ptr());
        let style = gtk_widget_get_style_context(button);
        for old in ["orta", "kotu"] {
            gtk_style_context_remove_class(style, c(old).as_ptr());
        }
        if !class.is_empty() {
            gtk_style_context_add_class(style, c(class).as_ptr());
        }
    }
}

extern "C" fn on_ram(_: P, data: P) {
    ram_popover(app(data));
}

pub fn ram_popover(app: &App) {
    let processes = ram::measure(std::process::id());
    show_ram(app, ram::total_mb(&processes));
    let (mut own, mut network, mut pages, mut page_count) = (0, 0, 0, 0);
    for process in &processes {
        if process.name.starts_with("WebKitNetwork") {
            network += process.kb;
        } else if process.name.starts_with("WebKitWeb") {
            pages += process.kb;
            page_count += 1;
        } else {
            own += process.kb;
        }
    }
    let (total, asleep) = {
        let tabs = app.tabs.borrow();
        let asleep = tabs.iter().filter(|t| t.view.is_null() && !address::is_native(&t.url)).count();
        (tabs.len(), asleep)
    };
    let rows = [
        ("Arayüz".to_string(), format!("{} MB", own / 1024)),
        ("Ağ".to_string(), format!("{} MB", network / 1024)),
        (format!("Sayfalar ({page_count})"), format!("{} MB", pages / 1024)),
        (format!("Uyuyan sekme ({asleep}/{total})"), "0 MB".to_string()),
    ];
    unsafe {
        let popover = gtk_popover_new(app.ui.get().ram);
        let column = gtk_box_new(VERTICAL, 8);
        gtk_container_set_border_width(column, 12);
        gtk_box_pack_start(column, label(&format!("{} MB", ram::total_mb(&processes)), "sayi"), 0, 0, 0);
        for (name, value) in rows {
            let row = gtk_box_new(HORIZONTAL, 28);
            gtk_box_pack_start(row, label(&name, "soluk"), 1, 1, 0);
            gtk_box_pack_start(row, label(&value, ""), 0, 0, 0);
            gtk_box_pack_start(column, row, 0, 0, 0);
        }
        let button = gtk_button_new_with_label(c("Diğer sekmeleri uyut").as_ptr());
        add_class(button, "birincil");
        click(button, "clicked", on_sleep_others, app);
        gtk_box_pack_start(column, button, 0, 0, 0);
        gtk_container_add(popover, column);
        gtk_widget_show_all(column);
        on2(popover, c("closed").as_ptr(), on_popover_closed, NULL, NULL, 0);
        gtk_popover_popup(popover);
    }
}

// --- Menü ---

const MENU: [&str; 16] = [
    "yeni", "kullanici", "gizli", "", "bul", "oku", "gece", "ekran", "yazdir", "", "api", "not", "mobil", "yan", "", "yardim",
];

extern "C" fn on_menu(_: P, data: P) {
    let app = app(data);
    let rows = MENU.map(|name| catalog::LIST.iter().find(|(n, _, _)| *n == name).map_or(("", "", ""), |(name, meaning, key)| (*meaning, *key, *name)));
    menu(app, app.ui.get().menu, &rows);
}

/// `at`in altında açılan menü. Satırlar (yazı, kısayol, komut); komutu olmayan başlık, yazısı da olmayan çizgidir.
fn menu(app: &App, at: P, rows: &[(&str, &str, &str)]) {
    unsafe {
        let popover = gtk_popover_new(at);
        let column = gtk_box_new(VERTICAL, 1);
        add_class(column, "anamenu");
        for (meaning, key, command) in rows {
            if command.is_empty() {
                let line = if meaning.is_empty() { gtk_separator_new(HORIZONTAL) } else { label(meaning, "soluk") };
                gtk_box_pack_start(column, line, 0, 0, 4);
                continue;
            }
            let row = gtk_box_new(HORIZONTAL, 30);
            gtk_box_pack_start(row, label(meaning, ""), 1, 1, 0);
            gtk_box_pack_start(row, label(key, "kisayol"), 0, 0, 0);
            let button = button_with(row, "", command);
            // Önce menü kapanır, sonra komut çalışır
            on2(button, c("clicked").as_ptr(), on_menu_close, popover, NULL, 0);
            click(button, "clicked", on_menu_item, app);
            gtk_box_pack_start(column, button, 0, 0, 0);
        }
        gtk_container_add(popover, column);
        gtk_widget_show_all(column);
        on2(popover, c("closed").as_ptr(), on_popover_closed, NULL, NULL, 0);
        gtk_popover_popup(popover);
    }
}

extern "C" fn on_menu_close(_: P, popover: P) {
    unsafe { gtk_popover_popdown(popover) };
}

extern "C" fn on_menu_item(button: P, data: P) {
    commands::run(app(data), &value_of(button));
}

// --- Not defteri ---

pub fn toggle_notes(app: &App) {
    let ui = app.ui.get();
    unsafe {
        if gtk_widget_get_visible(ui.side) != 0 {
            save_notes(app);
            gtk_widget_hide(ui.side);
        } else {
            // Gizli pencere de aynı dosyaya yazar: son hâli gelsin
            let text = store::load(&app.paths.notes()).trim_end_matches('\n').to_string();
            api::set_text(ui.notes, &text);
            *app.saved_notes.borrow_mut() = text;
            gtk_widget_show(ui.side);
            gtk_widget_grab_focus(ui.notes);
        }
    }
}

pub fn save_notes(app: &App) {
    let notes = app.ui.get().notes;
    if notes.is_null() || unsafe { gtk_widget_get_visible(app.ui.get().side) } == 0 {
        return;
    }
    let written = api::get_text(notes);
    // Değişmemişse yazılmaz: öteki pencerede yazılanın üstüne eskisi binmesin
    if *app.saved_notes.borrow() != written {
        store::save(&app.paths.notes(), &format!("{written}\n"));
        *app.saved_notes.borrow_mut() = written;
    }
}

pub fn toggle_side_tabs(app: &App) {
    let ui = app.ui.get();
    let left = unsafe { gtk_notebook_get_tab_pos(ui.notebook) } == 0;
    put_tabs(ui.strip, ui.notebook, ui.title_row, ui.row, !left);
    fit_tabs(app);
}

extern "C" fn on_popover_closed(popover: P, _: P) {
    unsafe { g_idle_add(destroy_later, popover) };
}

extern "C" fn destroy_later(widget: P) -> i32 {
    unsafe { gtk_widget_destroy(widget) };
    0
}

extern "C" fn on_sleep_others(_: P, data: P) {
    commands::sleep_others(app(data));
}

// --- Durum satırı ---

pub fn status(app: &App, message: &str, secs: u64) {
    app.status_until.set(now() + secs);
    let status = app.ui.get().status;
    unsafe {
        gtk_label_set_text(status, c(message).as_ptr());
        gtk_widget_show(status);
        g_timeout_add_seconds(secs as u32 + 1, on_status_end, app.data());
    }
}

extern "C" fn on_status_end(data: P) -> i32 {
    end_hover(app(data));
    0
}

/// Bağlantının adresini gösterir; süren bir iletiyi ezmez.
pub fn hover(app: &App, link: &str) {
    if now() < app.status_until.get() {
        return;
    }
    let status = app.ui.get().status;
    unsafe {
        gtk_label_set_text(status, c(link).as_ptr());
        gtk_widget_show(status);
    }
}

pub fn end_hover(app: &App) {
    if now() >= app.status_until.get() {
        unsafe { gtk_widget_hide(app.ui.get().status) };
    }
}

pub fn copy(message: &str) {
    unsafe {
        let clipboard = gtk_clipboard_get(gdk_atom_intern_static_string(c"CLIPBOARD".as_ptr()));
        let message = c(message);
        gtk_clipboard_set_text(clipboard, message.as_ptr(), -1);
    }
}

pub fn show_bars(app: &App, on: bool) {
    let ui = app.ui.get();
    unsafe {
        if on { gtk_widget_show(ui.toolbar) } else { gtk_widget_hide(ui.toolbar) }
        gtk_notebook_set_show_tabs(ui.notebook, on as i32);
    }
}

// --- Sayfada bul ---

fn finder(app: &App) -> P {
    let view = app.active_view();
    if view.is_null() { NULL } else { unsafe { webkit_web_view_get_find_controller(view) } }
}

pub fn show_find(app: &App) {
    if app.active_view().is_null() {
        return;
    }
    let ui = app.ui.get();
    unsafe {
        gtk_widget_show(ui.find_bar);
        gtk_widget_grab_focus(ui.find_entry);
        gtk_editable_select_region(ui.find_entry, 0, -1);
    }
}

pub fn hide_find(app: &App) {
    let find = finder(app);
    unsafe {
        gtk_widget_hide(app.ui.get().find_bar);
        if !find.is_null() {
            webkit_find_controller_search_finish(find);
        }
    }
}

extern "C" fn on_find_typed(entry: P, data: P) {
    let find = finder(app(data));
    if find.is_null() {
        return;
    }
    unsafe {
        let typed = gtk_entry_get_text(entry);
        if text(typed).is_empty() {
            webkit_find_controller_search_finish(find);
        } else {
            // 1 = büyük/küçük harf ayırma, 16 = sona gelince başa dön
            webkit_find_controller_search(find, typed, 1 | 16, 1000);
        }
    }
}

extern "C" fn on_find_next(_: P, data: P) {
    let find = finder(app(data));
    if !find.is_null() {
        unsafe { webkit_find_controller_search_next(find) };
    }
}

extern "C" fn on_find_previous(_: P, data: P) {
    let find = finder(app(data));
    if !find.is_null() {
        unsafe { webkit_find_controller_search_previous(find) };
    }
}

extern "C" fn on_find_close(_: P, data: P) {
    let app = app(data);
    hide_find(app);
    let view = app.active_view();
    if !view.is_null() {
        unsafe { gtk_widget_grab_focus(view) };
    }
}

pub extern "C" fn on_found(_find: P, count: i32, data: P) {
    status(app(data), &format!("{count} eşleşme"), 2);
}

pub extern "C" fn on_not_found(_find: P, data: P) {
    status(app(data), "Eşleşme yok", 2);
}

// --- Klavye ---

extern "C" fn on_key(_window: P, event: P, data: P) -> i32 {
    let app = app(data);
    let (mut key, mut state) = (0u32, 0u32);
    unsafe {
        gdk_event_get_keyval(event, &mut key);
        gdk_event_get_state(event, &mut state);
        key = gdk_keyval_to_lower(key);
    }
    let control = state & CONTROL != 0;
    let shift = state & SHIFT != 0;
    let alt = state & ALT != 0;
    if key_action(app, key, control, shift, alt) { 1 } else { 0 }
}

fn key_action(app: &App, key: u32, control: bool, shift: bool, alt: bool) -> bool {
    let ui = app.ui.get();
    let view = app.active_view();
    let id = app.active.get();
    // Harfler keyval olarak kendi ASCII kodlarıdır
    let letter = if key < 128 { key as u8 as char } else { '\0' };
    if control && !alt {
        match (letter, shift) {
            ('t', false) => new_tab(app),
            ('t', true) => app.reopen_closed(),
            ('w', false) => close_later(app, id),
            ('l', false) => focus_entry(app, ""),
            ('k', false) => focus_entry(app, ">"),
            ('k', true) => commands::run(app, "kullanici"),
            ('r', false) => web::reload(app, false),
            ('r', true) => web::reload(app, true),
            ('f', false) => show_find(app),
            ('d', false) => app.toggle_bookmark(),
            ('u', false) => web::show_source(app),
            ('m', true) => commands::cycle_width(app),
            ('n', true) => commands::run(app, "gizli"),
            ('e', false) => commands::run(app, "api"),
            ('j', false) => commands::run(app, "indirilenler"),
            (',', false) => commands::run(app, "ayarlar"),
            ('y', true) => toggle_notes(app),
            ('b', false) => toggle_side_tabs(app),
            ('m', false) => ram_popover(app),
            ('i', true) => toggle_inspector(view),
            ('p', false) => print(app),
            ('q', false) => app.quit(),
            ('0', _) => zoom(app, 0.0),
            ('+', _) | ('=', _) => zoom(app, 1.1),
            ('-', _) => zoom(app, 1.0 / 1.1),
            ('1'..='9', false) => nth_tab(app, key as i32 - '1' as i32 + 1),
            _ => match key {
                0xff09 | 0xfe20 => step_tab(app, if shift { -1 } else { 1 }), // Tab
                0xff55 => step_tab(app, -1),                                  // PageUp
                0xff56 => step_tab(app, 1),                                   // PageDown
                0xffab => zoom(app, 1.1),                                     // sayısal +
                0xffad => zoom(app, 1.0 / 1.1),                               // sayısal -
                0xffb0 => zoom(app, 0.0),                                     // sayısal 0
                _ => return false,
            },
        }
        return true;
    }
    match key {
        0xff51 if alt => on_back(NULL, app.data()),
        0xff53 if alt => on_forward(NULL, app.data()),
        0xffc0 if shift => on_find_previous(NULL, app.data()), // F3
        0xffc0 => on_find_next(NULL, app.data()),
        0xffc2 => web::reload(app, control || shift), // F5
        0xffc9 => toggle_inspector(view),             // F12
        0xff1b => return escape(app, ui, view),
        _ => return false,
    }
    true
}

fn escape(app: &App, ui: Ui, view: P) -> bool {
    unsafe {
        if gtk_widget_has_focus(ui.find_entry) != 0 {
            on_find_close(NULL, app.data());
            return true;
        }
        if gtk_widget_has_focus(ui.entry) != 0 {
            refresh_toolbar(app, true);
            if !view.is_null() {
                gtk_widget_grab_focus(view);
            }
            return true;
        }
        if !view.is_null() && webkit_web_view_is_loading(view) != 0 {
            webkit_web_view_stop_loading(view);
            return true;
        }
    }
    false // Sayfanın kendi Esc'i çalışsın
}

fn toggle_inspector(view: P) {
    if view.is_null() {
        return;
    }
    unsafe {
        let inspector = webkit_web_view_get_inspector(view);
        if webkit_web_inspector_get_web_view(inspector).is_null() {
            webkit_web_inspector_show(inspector);
        } else {
            webkit_web_inspector_close(inspector);
        }
    }
}

fn zoom(app: &App, factor: f64) {
    let view = app.active_view();
    if view.is_null() {
        return;
    }
    let current = unsafe { webkit_web_view_get_zoom_level(view) };
    let level = if factor == 0.0 { 1.0 } else { (current * factor).clamp(0.3, 5.0) };
    unsafe { webkit_web_view_set_zoom_level(view, level) };
    app.change(app.active.get(), |t| t.zoom = level);
    status(app, &format!("%{:.0}", level * 100.0), 1);
}

pub fn print(app: &App) {
    let view = app.active_view();
    if view.is_null() {
        return;
    }
    unsafe {
        let operation = webkit_print_operation_new(view);
        webkit_print_operation_run_dialog(operation, app.ui.get().window);
        g_object_unref(operation);
    }
}
