//! İşletim sisteminin kendi sağ tık menüsü. Sayfanın üstünde açılabilir ve ek bellek istemez;
//! arayüzün çizeceği bir menü sayfa görünümünün altında kalırdı.

use muda::{ContextMenu, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tao::window::Window;

#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    /// (yazı, çalışacak komut, seçilebilir mi)
    Item(String, String, bool),
    Folder(String, Vec<Entry>),
    Line,
}

pub fn item(title: &str, command: &str) -> Entry {
    Entry::Item(title.to_string(), command.to_string(), true)
}

pub fn item_if(on: bool, title: &str, command: &str) -> Entry {
    Entry::Item(title.to_string(), command.to_string(), on)
}

/// Seçilen satır komut olarak gelir. macOS'te aynı işi menü çubuğu kurar.
#[cfg(not(target_os = "macos"))]
pub fn listen(proxy: &tao::event_loop::EventLoopProxy<super::Event>) {
    let proxy = proxy.clone();
    muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: muda::MenuEvent| {
        let _ = proxy.send_event(super::Event::Run(event.id().0.clone()));
    })));
}

/// İmlecin yanında açar. Dönen menü, ekranda durduğu sürece saklanmalıdır.
pub fn show(window: &Window, entries: &[Entry]) -> Option<Menu> {
    let menu = Menu::new();
    for entry in entries {
        let _ = match entry {
            Entry::Item(title, command, on) => menu.append(&MenuItem::with_id(command.as_str(), escaped(title), *on, None)),
            Entry::Folder(title, inside) => menu.append(&folder(title, inside)),
            Entry::Line => menu.append(&PredefinedMenuItem::separator()),
        };
    }
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowExtWindows;
        unsafe { menu.show_context_menu_for_hwnd(window.hwnd(), None) };
    }
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::WindowExtMacOS;
        unsafe { menu.show_context_menu_for_nsview(window.ns_view().cast(), None) };
    }
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::*;
        use tao::platform::unix::WindowExtUnix;
        menu.show_context_menu_for_gtk_window(window.gtk_window().upcast_ref::<gtk::Window>(), None);
    }
    Some(menu)
}

fn folder(title: &str, inside: &[Entry]) -> Submenu {
    let menu = Submenu::new(escaped(title), true);
    for entry in inside {
        let _ = match entry {
            Entry::Item(title, command, on) => menu.append(&MenuItem::with_id(command.as_str(), escaped(title), *on, None)),
            Entry::Folder(title, inside) => menu.append(&folder(title, inside)),
            Entry::Line => menu.append(&PredefinedMenuItem::separator()),
        };
    }
    menu
}

/// Tek `&` işareti Windows'ta altı çizili harf olur. Uzun başlık menüyü ekrana sığmaz yapar.
fn escaped(title: &str) -> String {
    let mut short: String = title.chars().map(|c| if c.is_control() { ' ' } else { c }).take(60).collect();
    if title.chars().count() > 60 {
        short.push('…');
    }
    short.replace('&', "&&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_plain_and_short() {
        assert_eq!(escaped("A & B\tC"), "A && B C");
        assert_eq!(escaped(&"x".repeat(80)).chars().count(), 61);
    }
}
