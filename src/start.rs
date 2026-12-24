//! Başlangıç ekranı. Yerel arayüzdür: açık durması web süreci istemez.

use crate::app::{App, app, defer};
use crate::ffi::*;
use crate::store::Page;
use crate::ui::{HORIZONTAL, VERTICAL, add_class, button_with, click, label, logo};
use crate::{address, commands, ram, store};

const KEYS: [(&str, &str); 8] = [
    ("Ctrl+T", "Yeni sekme"),
    ("Ctrl+L", "Adres çubuğu"),
    ("Ctrl+K", "Komutlar"),
    ("Ctrl+F", "Sayfada bul"),
    ("Ctrl+E", "API istemcisi"),
    ("Ctrl+J", "Not defteri"),
    ("Ctrl+B", "Yan sekmeler"),
    ("F12", "Geliştirici araçları"),
];

pub fn build(app: &App) -> P {
    unsafe {
        let column = gtk_box_new(VERTICAL, 8);
        add_class(column, "baslangic");
        gtk_widget_set_halign(column, 3);
        gtk_widget_set_size_request(column, 780, -1);

        let head = gtk_box_new(HORIZONTAL, 14);
        gtk_box_pack_start(head, logo(56), 0, 0, 0);
        let titles = gtk_box_new(VERTICAL, 0);
        gtk_box_pack_start(titles, label("Tüy", "baslik"), 0, 0, 0);
        gtk_box_pack_start(titles, label(&summary(app), "soluk"), 0, 0, 0);
        gtk_box_pack_start(head, titles, 1, 1, 0);
        gtk_box_pack_start(column, head, 0, 0, 0);

        let servers = ram::dev_servers();
        if !servers.is_empty() {
            section(column, "Çalışan yerel sunucular");
            let grid = grid();
            for (port, process) in servers.iter().take(12) {
                let dot = gtk_box_new(HORIZONTAL, 0);
                add_class(dot, "nokta");
                gtk_widget_set_valign(dot, 3);
                let detail = if process.is_empty() { "localhost" } else { process };
                card(app, grid, dot, &format!(":{port}"), detail, &format!("http://localhost:{port}/"));
            }
            gtk_box_pack_start(column, grid, 0, 0, 0);
        }

        let bookmarks = app.bookmarks.borrow().clone();
        if !bookmarks.is_empty() {
            section(column, "Yer imleri");
            pages(app, column, &bookmarks[..bookmarks.len().min(24)]);
        }

        let recent: Vec<Page> = app.history.borrow().iter().rev().take(6).cloned().collect();
        if !recent.is_empty() {
            section(column, "Son ziyaretler");
            pages(app, column, &recent);
        }

        section(column, "Kısayollar");
        let keys = grid();
        for (key, meaning) in KEYS {
            let row = gtk_box_new(HORIZONTAL, 8);
            gtk_box_pack_start(row, label(key, "tus"), 0, 0, 0);
            gtk_box_pack_start(row, label(meaning, "soluk"), 0, 0, 0);
            gtk_container_add(keys, row);
        }
        gtk_box_pack_start(column, keys, 0, 0, 0);

        let scroll = gtk_scrolled_window_new(NULL, NULL);
        gtk_scrolled_window_set_policy(scroll, 2, 1);
        gtk_container_add(scroll, column);
        scroll
    }
}

fn summary(app: &App) -> String {
    let tabs = app.tabs.borrow();
    let awake = tabs.iter().filter(|t| !t.view.is_null()).count();
    let asleep = tabs.iter().filter(|t| t.view.is_null() && !address::is_native(&t.url)).count();
    match (awake, asleep) {
        (0, 0) => "Bu ekran için web süreci açılmadı.".to_string(),
        _ => format!("Bellekte {awake} sayfa, uykuda {asleep} sekme."),
    }
}

fn section(column: P, title: &str) {
    unsafe { gtk_box_pack_start(column, label(title, "bolum"), 0, 0, 2) };
}

fn grid() -> P {
    unsafe {
        let grid = gtk_flow_box_new();
        gtk_flow_box_set_selection_mode(grid, 0);
        gtk_flow_box_set_homogeneous(grid, 1);
        gtk_flow_box_set_min_children_per_line(grid, 2);
        gtk_flow_box_set_max_children_per_line(grid, 4);
        gtk_flow_box_set_row_spacing(grid, 8);
        gtk_flow_box_set_column_spacing(grid, 8);
        grid
    }
}

fn pages(app: &App, column: P, pages: &[Page]) {
    let grid = grid();
    for page in pages {
        let host = address::host_of(&page.url);
        let host = host.strip_prefix("www.").unwrap_or(host);
        let name = if page.title.is_empty() { host } else { page.title.as_str() };
        let letter: String = host.chars().next().unwrap_or('•').to_uppercase().collect();
        let badge = label(&letter, "harf");
        unsafe {
            gtk_label_set_xalign(badge, 0.5);
            gtk_widget_set_valign(badge, 3);
        }
        card(app, grid, badge, name, host, &page.url);
    }
    unsafe { gtk_box_pack_start(column, grid, 0, 0, 0) };
}

fn card(app: &App, grid: P, icon: P, name: &str, detail: &str, url: &str) {
    unsafe {
        let texts = gtk_box_new(VERTICAL, 0);
        for (text, class) in [(name, "ad"), (detail, "ayrinti")] {
            let line = label(text, class);
            gtk_label_set_ellipsize(line, 3);
            gtk_label_set_max_width_chars(line, 18);
            gtk_box_pack_start(texts, line, 0, 0, 0);
        }
        let row = gtk_box_new(HORIZONTAL, 10);
        gtk_box_pack_start(row, icon, 0, 0, 0);
        gtk_box_pack_start(row, texts, 1, 1, 0);
        let button = button_with(row, "kart", url);
        gtk_widget_set_tooltip_text(button, c(url).as_ptr());
        click(button, "clicked", on_card, app);
        gtk_container_add(grid, button);
    }
}

extern "C" fn on_card(button: P, data: P) {
    // Yükleme bu düğmeyi yok edeceği için olay bitince yapılır
    let url = crate::ui::value_of(button);
    defer(app(data), &url, open_here);
}

fn open_here(app: &App, url: &str) {
    app.load(app.active.get(), url);
}

// --- Öneri listesi ---

/// Adres çubuğunun altındaki satırlar: (görünen, değer).
/// Değer bir adres, `>komut` ya da `sekme:NUMARA` olur.
pub fn suggestions(app: &App, typed: &str) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    let typed = typed.trim_start();
    if let Some(command) = typed.strip_prefix('>') {
        let command = command.trim_start().to_lowercase();
        for (name, meaning, key) in commands::LIST {
            if name.starts_with(command.as_str()) || (command.len() > 1 && meaning.to_lowercase().contains(&command)) {
                let key = if key.is_empty() { String::new() } else { format!("   ({key})") };
                rows.push((format!(">{name}  —  {meaning}{key}"), format!(">{name}")));
            }
        }
        return rows;
    }
    let mut open: Vec<Page> = Vec::new();
    let mut ids = Vec::new();
    for tab in app.tabs.borrow().iter() {
        if tab.id != app.active.get() && !tab.url.is_empty() {
            open.push(Page { url: tab.url.clone(), title: tab.title.clone() });
            ids.push(tab.id);
        }
    }
    for page in store::suggest(typed, &open, &[], 3) {
        if let Some(at) = open.iter().position(|p| *p == page) {
            let name = if page.title.is_empty() { &page.url } else { &page.title };
            rows.push((format!("↪ Sekmeye geç: {name}"), format!("sekme:{}", ids[at])));
        }
    }
    for page in store::suggest(typed, &app.bookmarks.borrow(), &app.history.borrow(), 8) {
        let shown = if page.title.is_empty() { page.url.clone() } else { format!("{}  —  {}", page.title, page.url) };
        rows.push((shown, page.url));
    }
    rows
}
