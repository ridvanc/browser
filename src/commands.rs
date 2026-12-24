//! Adres çubuğundan `>` ile çalışan komutlar.

use crate::app::App;
use crate::ffi::*;
use crate::{address, api, tools, ui, web};

const HELP: &str = include_str!("../assets/yardim.txt");

/// (ad, anlamı, kısayolu). Sonunda boşluk olan komut bir değer bekler.
pub const LIST: &[(&str, &str, &str)] = &[
    ("yeni", "Yeni sekme", "Ctrl+T"),
    ("gizli", "Gizli pencere", "Ctrl+Shift+N"),
    ("bul", "Sayfada bul", "Ctrl+F"),
    ("api", "API istemcisi", "Ctrl+E"),
    ("not", "Not defteri", "Ctrl+J"),
    ("oku", "Okuma görünümü", ""),
    ("gece", "Sayfayı koyulaştır", ""),
    ("ekran", "Tam sayfa ekran görüntüsü", ""),
    ("mobil", "Telefon görünümü", ""),
    ("genislik ", "Sayfa genişliğini ayarla (px)", "Ctrl+Shift+M"),
    ("izle ", "Klasör değişince sayfayı yenile", ""),
    ("kaynak", "Sayfa kaynağı", "Ctrl+U"),
    ("temizle", "Bu sitenin çerez ve verisini sil", ""),
    ("ram", "RAM dökümü", "Ctrl+M"),
    ("uyut", "Diğer sekmeleri uyut", ""),
    ("uyanik", "Bu sekmeyi uyanık tut", ""),
    ("js", "JavaScript aç/kapat", ""),
    ("resim", "Resimleri aç/kapat", ""),
    ("engelleyici", "Reklam engelleyici aç/kapat", ""),
    ("engelle", "Engelleme listemi düzenle", ""),
    ("yan", "Sekmeleri yana al", "Ctrl+B"),
    ("yazdir", "Yazdır", "Ctrl+P"),
    ("indirilenler", "İndirilenler klasörü", ""),
    ("ayarlar", "Ayar dosyası", ""),
    ("b64 ", "Base64 yap", ""),
    ("b64coz ", "Base64 çöz", ""),
    ("url ", "URL kodla", ""),
    ("urlcoz ", "URL çöz", ""),
    ("jwt ", "JWT içeriğini göster", ""),
    ("epoch ", "Unix zamanını çevir", ""),
    ("hex ", "Onluk, onaltılık, ikilik", ""),
    ("yardim", "Yardım", ""),
];

/// Ctrl+Shift+M ile sırayla denenen sayfa genişlikleri; 0 = pencere kadar
const WIDTHS: [i32; 4] = [0, 390, 768, 1024];

pub fn run(app: &App, command: &str) {
    let (name, argument) = command.split_once(' ').unwrap_or((command, ""));
    let argument = argument.trim();
    let id = app.active.get();
    let Some(tab) = app.active_tab() else { return };
    match name {
        "yeni" => ui::new_tab(app),
        "gizli" => private_window(app),
        "bul" => ui::show_find(app),
        "yazdir" => ui::print(app),
        "not" => ui::toggle_notes(app),
        "yan" => ui::toggle_side_tabs(app),
        "api" => open_api(app, argument),
        "izle" => watch(app, argument),
        "ekran" => web::screenshot(app),
        "oku" => {
            if !tab.view.is_null() {
                web::read_mode(tab.view);
                ui::status(app, "Okuma görünümü. F5 ile geri dön.", 4);
            }
        }
        "gece" => {
            app.change(id, |t| t.night = !t.night);
            web::set_night(tab.view, !tab.night);
            tell(app, "Sayfa koyulaştırıldı", "Sayfanın kendi renkleri", !tab.night);
        }
        "ram" => ui::ram_popover(app),
        "uyut" => sleep_others(app),
        "uyanik" => {
            let on = !tab.keep_awake;
            app.change(id, |t| t.keep_awake = on);
            ui::refresh_label(app, id);
            tell(app, "Bu sekme uyutulmayacak", "Bu sekme yine uyutulabilir", on);
        }
        "js" => {
            app.change(id, |t| t.js = !t.js);
            web::reapply(app, id);
            tell(app, "JavaScript açık", "JavaScript kapalı (bu sekmede)", !tab.js);
        }
        "resim" => {
            app.change(id, |t| t.images = !t.images);
            web::reapply(app, id);
            tell(app, "Resimler açık", "Resimler kapalı (bu sekmede)", !tab.images);
        }
        "engelleyici" => {
            app.change(id, |t| t.blocker = !t.blocker);
            web::reapply(app, id);
            tell(app, "Engelleyici açık", "Engelleyici kapalı (bu sekmede)", !tab.blocker);
        }
        "mobil" => {
            let on = !tab.mobile;
            app.change(id, |t| {
                t.mobile = on;
                t.width = if on { 390 } else { 0 };
            });
            web::reapply(app, id);
            tell(app, "Telefon gibi: 390 px, iPhone kimliği", "Masaüstü görünümü", on);
        }
        "genislik" => match argument.parse::<i32>() {
            Ok(width) if width == 0 || (width >= 200 && width <= 4000) => set_width(app, width),
            _ => ui::status(app, "Örnek: >genislik 375 (0 = tam genişlik)", 6),
        },
        "temizle" => web::clear_site(app),
        "kaynak" => web::show_source(app),
        "ayarlar" => open_path(app, &app.paths.settings()),
        "engelle" => {
            let path = app.paths.blocklist();
            if !path.exists() {
                crate::store::save(&path, "# Satır başına bir alan adı. Yeniden başlatınca geçerli olur.\n");
            }
            open_path(app, &path);
        }
        "indirilenler" => open_path(app, &web::download_dir()),
        "yardim" | "" => help(app),
        _ => tool(app, name, argument),
    }
}

fn private_window(app: &App) {
    let program = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or("tuy".to_string());
    let command = format!("'{}' --gizli", program.replace('\'', "'\\''"));
    if unsafe { g_spawn_command_line_async(c(&command).as_ptr(), NULL) } == 0 {
        ui::status(app, "Gizli pencere açılamadı", 5);
    }
}

/// Açık bir API sekmesi varsa ona geçer. `command`: forma dökülecek cURL komutu ya da boş.
fn open_api(app: &App, command: &str) {
    let open = app.tabs.borrow().iter().find(|t| t.url == address::API_PAGE).map(|t| t.id);
    match (open, app.active_tab()) {
        (Some(id), _) => app.select(id),
        (None, Some(tab)) if tab.url.is_empty() => {
            app.load(tab.id, address::API_PAGE);
        }
        _ => {
            app.open(address::API_PAGE, true);
        }
    }
    let Some(tab) = app.active_tab() else { return };
    if !tab.native.is_null() {
        if !command.is_empty() {
            api::paste(tab.native, command);
        }
        api::focus(tab.native);
    }
}

/// `>izle klasör`; klasör yazılmazsa açık yerel dosyanın klasörü.
fn watch(app: &App, argument: &str) {
    let Some(tab) = app.active_tab() else { return };
    let mut directory = argument.to_string();
    if let Some(rest) = argument.strip_prefix('~') {
        directory = format!("{}{rest}", std::env::var("HOME").unwrap_or_default());
    }
    if directory.is_empty() {
        if let Some(path) = tab.url.strip_prefix("file://") {
            let path = address::decode(path);
            directory = path.rsplit_once('/').map(|(folder, _)| folder.to_string()).unwrap_or_default();
        }
    }
    let directory = std::path::PathBuf::from(directory);
    if app.watching.borrow().is_none() && !directory.is_dir() {
        ui::status(app, "Örnek: >izle ~/proje/src", 6);
        return;
    }
    let shown = format!("İzleniyor: {}. Dosya değişince bu sekme yenilenecek. Durdurmak için yine >izle", directory.display());
    let on = app.toggle_watch(tab.id, directory);
    tell(app, &shown, "Klasör izleme durdu", on);
}

fn tell(app: &App, on_text: &str, off_text: &str, on: bool) {
    ui::status(app, if on { on_text } else { off_text }, 4);
}

fn tool(app: &App, name: &str, argument: &str) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let secs = secs.map(|d| d.as_secs()).unwrap_or(0);
    match tools::run(name, argument, secs) {
        Some(Ok(result)) => {
            ui::copy(&result);
            ui::status(app, &format!("{result}\n(panoya kopyalandı)"), 12);
        }
        Some(Err(error)) => ui::status(app, &error, 6),
        None => ui::status(app, &format!("\"{name}\" diye bir komut yok. >yardim"), 5),
    }
}

pub fn sleep_others(app: &App) {
    let count = app.sleep_others();
    ui::status(app, &format!("{count} sekme uyutuldu"), 4);
}

pub fn cycle_width(app: &App) {
    let Some(tab) = app.active_tab() else { return };
    let at = WIDTHS.iter().position(|w| *w == tab.width).unwrap_or(0);
    set_width(app, WIDTHS[(at + 1) % WIDTHS.len()]);
}

fn set_width(app: &App, width: i32) {
    let Some(tab) = app.active_tab() else { return };
    app.change(tab.id, |t| t.width = width);
    if !tab.view.is_null() {
        web::set_width(tab.view, width);
    }
    let shown = if width == 0 { "Tam genişlik".to_string() } else { format!("{width} px") };
    ui::status(app, &shown, 3);
}

fn open_path(app: &App, path: &std::path::Path) {
    let uri = format!("file://{}", path.to_string_lossy());
    unsafe { gtk_show_uri_on_window(app.ui.get().window, c(&uri).as_ptr(), 0, NULL) };
}

fn help(app: &App) {
    let id = app.open("about:blank", true);
    if let Some(tab) = app.tab(id) {
        unsafe { webkit_web_view_load_plain_text(tab.view, c(HELP).as_ptr()) };
    }
}
