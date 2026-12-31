//! Ayrı kullanıcılar (bkz. `users`): bir sekmede bir kullanıcıyla, ötekinde başkasıyla girilmiş kalmak.

use super::app::App;
use super::{ui, web};
use crate::{address, store};

pub fn save(app: &App) {
    if !app.private {
        store::save(&app.paths.users(), &app.users.borrow().format());
    }
}

/// `>kullanici …`: sayfayı başka kullanıcıyla, yanındaki yeni sekmede açar. Boş sekmenin yalnızca kullanıcısı değişir.
pub fn open_as(app: &App, who: &str) {
    let Some(tab) = app.active_tab() else { return };
    let before = app.users.borrow().clone();
    let user = app.users.borrow_mut().choose(who, tab.user);
    let is_new = *app.users.borrow() != before;
    if is_new {
        save(app);
    }
    let name = app.users.borrow().name(user);
    if user == tab.user {
        return ui::status(app, &format!("Bu sekme zaten {name} ile açık"), 4);
    }
    if tab.url.is_empty() {
        app.change(tab.id, |t| t.user = user);
        ui::refresh_label(app, tab.id);
        ui::fit_tabs(app);
    } else if address::is_native(&tab.url) {
        app.open_for(user, "", true);
    } else {
        let open = app.tabs.borrow().iter().find(|t| t.user == user && t.url == tab.url).map(|t| t.id);
        match open {
            Some(id) => app.select(id),
            None => _ = app.open_for(user, &tab.url, true),
        }
    }
    if is_new {
        ui::status(app, &format!("{name}: buradaki girişin öteki sekmelerden ayrı durur. Adını değiştirmek için: >kullanici-adi"), 9);
    }
}

/// `>kullanici-adi …`: etkin sekmenin kullanıcısına ad verir.
pub fn rename(app: &App, name: &str) {
    let user = app.active_tab().map_or(0, |t| t.user);
    if user == 0 {
        return ui::status(app, "Bu sekme 1. kullanıcının. Ayrı kullanıcı açıp ad vermek için: >kullanici admin", 7);
    }
    if name.is_empty() {
        return ui::focus_entry(app, ">kullanici-adi ");
    }
    let changed = app.users.borrow_mut().rename(user, name);
    if !changed {
        return ui::status(app, "Bu ad başka kullanıcıda ya da yalnızca sayı, başka bir ad yaz", 6);
    }
    save(app);
    let tabs: Vec<u64> = app.tabs.borrow().iter().filter(|t| t.user == user).map(|t| t.id).collect();
    tabs.into_iter().for_each(|id| ui::refresh_label(app, id));
    ui::fit_tabs(app);
    let name = app.users.borrow().name(user);
    ui::status(app, &format!("Bu kullanıcının adı: {name}"), 4);
}

/// `>kullanici-sil`: komutu kullanıcının numarasıyla kutuya yazar, Enter'a basılınca siler.
pub fn remove(app: &App, who: &str) {
    let own = app.active_tab().map_or(0, |t| t.user);
    let named = app.users.borrow().find(who).filter(|_| !who.is_empty());
    let user = if who.is_empty() { own } else { named.unwrap_or(0) };
    if user == 0 {
        let users = app.users.borrow().clone();
        let names: Vec<String> = users.ids().iter().map(|user| users.name(*user)).collect();
        let text = if names.is_empty() { "Ayrı kullanıcı yok. Açmak için: >kullanici".to_string() } else { format!("Hangisi? >kullanici-sil {}", names.join(" · ")) };
        return ui::status(app, &text, 7);
    }
    let name = app.users.borrow().name(user);
    let own: Vec<u64> = app.tabs.borrow().iter().filter(|t| t.user == user).map(|t| t.id).collect();
    if named.is_none() {
        ui::focus_entry(app, &format!(">kullanici-sil {user}"));
        return ui::status(app, &format!("{name} silinsin mi? Bütün sitelerdeki girişleri silinir, {} sekmesi kapanır. Silmek için Enter, vazgeçmek için Esc", own.len()), 15);
    }
    // Son sekme de onunsa program kapanmasın
    if own.len() == app.tabs.borrow().len() {
        app.open("", true);
    }
    own.into_iter().for_each(|id| app.close(id));
    app.forget_closed(user);
    web::clear_user(app, user);
    app.users.borrow_mut().remove(user);
    save(app);
    app.save();
    ui::status(app, &format!("{name} silindi"), 4);
}

/// Silinmiş kullanıcıların diskte kalanlarını siler. Görünüm kurulmadan çalışır: dosyalar kullanımda olmasın.
pub fn erase_removed(app: &App) {
    let removed = app.users.borrow().removed().to_vec();
    if app.private || removed.is_empty() {
        return;
    }
    for user in removed {
        let (data, cache) = web::folders(app, user);
        let gone = [data, cache].iter().all(|folder| !folder.exists() || std::fs::remove_dir_all(folder).is_ok());
        if gone {
            app.users.borrow_mut().forget(user);
        }
    }
    save(app);
}
