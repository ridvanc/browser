//! macOS menü çubuğu. Kısayollar buradan gelir; Düzen menüsü olmadan kopyala/yapıştır da çalışmaz.

use super::Event;
use muda::accelerator::Accelerator;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use std::sync::Arc;
use tao::event_loop::EventLoopProxy;

const FILE: &[(&str, &str, &str)] = &[
    ("Yeni Sekme", "yeni", "Cmd+T"),
    ("Yeni Gizli Pencere", "gizli", "Cmd+Shift+N"),
    ("Başka Kullanıcıyla Aç", "kullanici", "Cmd+Shift+K"),
    ("Kapatılan Sekmeyi Aç", "geri-al", "Cmd+Shift+T"),
    ("Adrese Git", "adres", "Cmd+L"),
    ("Komutlar", "komut", "Cmd+K"),
    ("Sekmeyi Kapat", "kapat", "Cmd+W"),
    ("Yazdır…", "yazdir", "Cmd+P"),
];
const VIEW: &[(&str, &str, &str)] = &[
    ("Yenile", "yenile", "Cmd+R"),
    ("Önbelleksiz Yenile", "yenile-tam", "Cmd+Shift+R"),
    ("Yakınlaştır", "yakinlik +", "Cmd+="),
    ("Uzaklaştır", "yakinlik -", "Cmd+-"),
    ("Gerçek Boyut", "yakinlik 0", "Cmd+0"),
    ("Sayfada Bul", "bul", "Cmd+F"),
    ("Sonrakini Bul", "bul-sonraki", "Cmd+G"),
    ("Öncekini Bul", "bul-onceki", "Cmd+Shift+G"),
    ("Tam Ekran", "tam-ekran", "Cmd+Ctrl+F"),
    ("Yer İmi Çubuğu", "cubuk", "Cmd+Shift+B"),
    ("Sekmeleri Yana Al", "yan", "Cmd+B"),
    ("Ekranı Böl", "bol", "Cmd+Shift+S"),
    ("Genişlikler Yan Yana", "yan-yana", ""),
    ("Sayfa Genişliği", "genislik-dongu", "Cmd+Shift+M"),
];
const TOOLS: &[(&str, &str, &str)] = &[
    ("API İstemcisi", "api", "Cmd+E"),
    ("Not Defteri", "not", "Cmd+Shift+Y"),
    ("Ağ İzleyici", "ag", "Cmd+Shift+E"),
    ("Konsol", "konsol", "Cmd+Shift+J"),
    ("Çerezler ve Depolar", "depo", "Cmd+Shift+D"),
    ("Kimlik…", "kimlik", "Cmd+Shift+U"),
    ("Yeni Kimlik", "kimlik yeni", ""),
    ("Renk Seçici", "renk", ""),
    ("RAM Dökümü", "ram", "Cmd+Alt+M"),
    ("Geliştirici Araçları", "gelistirici", "Cmd+Alt+I"),
    ("Sayfa Kaynağı", "kaynak", "Cmd+U"),
];
const HISTORY: &[(&str, &str, &str)] = &[
    ("Geçmiş", "gecmis", "Cmd+Y"),
    ("İndirilenler", "indirilenler", "Cmd+J"),
    ("Yer İmleri", "yer-imleri", "Cmd+Shift+O"),
    ("Yer İmi Ekle/Çıkar", "yer-imi", "Cmd+D"),
    ("Chrome'dan Yer İmi Al…", "yer-imi-al", ""),
    ("Tarama Verilerini Sil…", "tarama-sil", "Cmd+Shift+Backspace"),
];
const TABS: &[(&str, &str, &str)] = &[
    ("Geri", "geri", "Cmd+["),
    ("İleri", "ileri", "Cmd+]"),
    ("Sonraki Sekme", "sonraki", "Ctrl+Tab"),
    ("Önceki Sekme", "onceki", "Ctrl+Shift+Tab"),
    ("1. Sekme", "sekme 1", "Cmd+1"),
    ("2. Sekme", "sekme 2", "Cmd+2"),
    ("3. Sekme", "sekme 3", "Cmd+3"),
    ("4. Sekme", "sekme 4", "Cmd+4"),
    ("5. Sekme", "sekme 5", "Cmd+5"),
    ("6. Sekme", "sekme 6", "Cmd+6"),
    ("7. Sekme", "sekme 7", "Cmd+7"),
    ("8. Sekme", "sekme 8", "Cmd+8"),
    ("Son Sekme", "sekme 9", "Cmd+9"),
];

pub fn install(proxy: &EventLoopProxy<Event>) -> Menu {
    let menu = Menu::new();
    let app = Submenu::new("Tüy", true);
    let _ = app.append_items(&[
        &item("Ayarlar…", "ayarlar", "Cmd+,"),
        &item("Şifreler…", "sifre", ""),
        &item("Chrome'dan Şifre Al…", "sifre-al", ""),
        &item("Güncellemeleri Denetle…", "guncelle", ""),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(Some("Tüy'ü Gizle")),
        &PredefinedMenuItem::hide_others(Some("Diğerlerini Gizle")),
        &PredefinedMenuItem::separator(),
        &item("Tüy'den Çık", "cik", "Cmd+Q"),
    ]);
    let edit = Submenu::new("Düzen", true);
    let _ = edit.append_items(&[
        &PredefinedMenuItem::undo(Some("Geri Al")),
        &PredefinedMenuItem::redo(Some("Yinele")),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::cut(Some("Kes")),
        &PredefinedMenuItem::copy(Some("Kopyala")),
        &PredefinedMenuItem::paste(Some("Yapıştır")),
        &PredefinedMenuItem::select_all(Some("Tümünü Seç")),
        &PredefinedMenuItem::separator(),
        &item("Şifreyi Doldur", "doldur", "Cmd+Shift+L"),
    ]);
    let _ = menu.append_items(&[&app, &group("Dosya", FILE), &edit, &group("Görünüm", VIEW), &group("Geçmiş", HISTORY), &group("Araçlar", TOOLS), &group("Sekme", TABS)]);
    menu.init_for_nsapp();

    let proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let _ = proxy.send_event(Event::Run(event.id().0.clone()));
    })));
    menu
}

fn group(title: &str, items: &[(&str, &str, &str)]) -> Submenu {
    let group = Submenu::new(title, true);
    for (title, command, keys) in items {
        let _ = group.append(&item(title, command, keys));
    }
    group
}

/// Kimliği komutun kendisidir.
fn item(title: &str, command: &str, keys: &str) -> MenuItem {
    let parsed = keys.parse::<Accelerator>().ok();
    debug_assert!(keys.is_empty() || parsed.is_some(), "bozuk kısayol: {command}");
    MenuItem::with_id(command, title, true, parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shortcut_is_valid() {
        for (_, command, keys) in [FILE, VIEW, HISTORY, TOOLS, TABS].concat() {
            assert!(keys.is_empty() || keys.parse::<Accelerator>().is_ok(), "{command}: {keys}");
        }
    }
}
