//! Ayrı kullanıcılar (bkz. `users`): bir sekmede bir kullanıcıyla, ötekinde başkasıyla girilmiş kalmak.
//! Sekmenin kullanıcısı açılırken belli olur; ondan açılan her şey aynı kullanıcıyla açılır.

use super::popup::{Entry as Row, item};
use super::*;

/// Silme arkada yürür, onu başlatan görünüm bu kadar yaşar
const CLEARING: Duration = Duration::from_secs(8);

impl Desk {
    pub fn save_users(&self) {
        if !self.private {
            store::save(&self.paths.users(), &self.users.format());
        }
    }

    /// Kaydedilen sekmede kullanıcının numarası; asıl kullanıcınınki yazılmaz.
    pub fn user_mark(user: u32) -> String {
        if user == 0 { String::new() } else { user.to_string() }
    }

    /// `>kullanici …`: sayfayı başka kullanıcıyla, yanındaki yeni sekmede açar. Boş sekmenin yalnızca kullanıcısı değişir.
    pub fn open_as(&mut self, id: u64, who: &str) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == id) else { return };
        let (own, url, title, scroll) = (tab.user, tab.url.clone(), tab.title.clone(), tab.scroll);
        let before = self.users.clone();
        let user = self.users.choose(who, own);
        let is_new = self.users != before;
        if is_new {
            self.save_users();
        }
        let name = self.users.name(user);
        if user == own {
            return self.note(&format!("Bu sekme zaten {name} ile açık"), 4);
        }
        if url.is_empty() {
            if let Some(tab) = self.tab(id) {
                tab.user = user;
            }
            self.select(id);
        } else if is_native(&url) {
            let blank = self.add("", "", id, user);
            self.select(blank);
        } else if let Some(open) = self.tabs.iter().find(|t| t.user == user && t.url == url).map(|t| t.id) {
            self.select(open);
        } else {
            let copy = self.add(&url, &title, id, user);
            if let Some(tab) = self.tab(copy) {
                tab.scroll = scroll;
            }
            self.select(copy);
        }
        if is_new {
            let until = if self.private || self.host.keeps_users() { "" } else { ", Tüy kapanınca silinir (macOS 14'ten başlayarak kalıcıdır)" };
            let text = format!("{name}: buradaki girişin öteki sekmelerden ayrı durur{until}");
            match self.users.short(user) == user.to_string() {
                true => self.note_with(&text, 9, &[("Ad ver", "kullanici-adi".to_string())]),
                false => self.note(&text, 7),
            }
        }
    }

    /// `>kullanici-adi …`: etkin sekmenin kullanıcısına ad verir.
    pub fn rename_user(&mut self, name: &str) {
        let user = self.current().map_or(0, |t| t.user);
        if user == 0 {
            return self.note("Bu sekme 1. kullanıcının. Ayrı kullanıcı açıp ad vermek için: >kullanici admin", 7);
        }
        if name.is_empty() {
            return self.focus_ui(">kullanici-adi ");
        }
        if self.users.rename(user, name) {
            self.save_users();
            self.note(&format!("Bu kullanıcının adı: {}", self.users.name(user)), 4);
        } else {
            self.note("Bu ad başka kullanıcıda ya da yalnızca sayı, başka bir ad yaz", 6);
        }
    }

    /// `>kullanici-sil`: önce sorar. Adı ya da numarası yazılmışsa sormaz.
    pub fn remove_user(&mut self, id: u64, who: &str) {
        let own = self.tabs.iter().find(|t| t.id == id).map_or(0, |t| t.user);
        let named = self.users.find(who).filter(|_| !who.is_empty());
        let user = if who.is_empty() { own } else { named.unwrap_or(0) };
        if user == 0 {
            let names: Vec<String> = self.users.ids().iter().map(|user| self.users.name(*user)).collect();
            let text = if names.is_empty() { "Ayrı kullanıcı yok. Açmak için: >kullanici".to_string() } else { format!("Hangisi? >kullanici-sil {}", names.join(" · ")) };
            return self.note(&text, 7);
        }
        let name = self.users.name(user);
        let own: Vec<u64> = self.tabs.iter().filter(|t| t.user == user).map(|t| t.id).collect();
        if named.is_none() {
            let text = format!("{name} silinsin mi? Bütün sitelerdeki girişleri silinir, {} sekmesi kapanır", own.len());
            return self.note_with(&text, 15, &[("Sil", format!("kullanici-sil {user}"))]);
        }
        let cleared = self.clear_user(user);
        // Son sekme de onunsa program kapanmasın
        if own.len() == self.tabs.len() {
            self.open("");
        }
        own.into_iter().for_each(|id| self.close(id));
        let mark = Desk::user_mark(user);
        self.closed.retain(|entry| entry.extra != mark);
        self.users.remove(user);
        self.save_users();
        self.save();
        match cleared {
            Ok(()) => self.note(&format!("{name} silindi"), 4),
            Err(error) => self.note(&format!("{name} silindi, verileri Tüy yeniden açılınca silinecek: {error}"), 8),
        }
    }

    /// Çerezlerini ve site verilerini siler; arkada yürür.
    fn clear_user(&mut self, user: u32) -> wry::Result<()> {
        let view = self.host.blank(user, &self.window)?;
        view.clear_all_browsing_data()?;
        self.clearing.push((Instant::now(), view));
        Ok(())
    }

    /// Bütün kullanıcıların çerezlerini ve site verilerini siler.
    pub fn clear_everyone(&mut self) -> wry::Result<()> {
        self.ui.clear_all_browsing_data()?;
        self.users.ids().into_iter().try_for_each(|user| self.clear_user(user))
    }

    pub fn end_clearing(&mut self) {
        self.clearing.retain(|(since, _)| since.elapsed() < CLEARING);
    }

    /// Sekmenin sağ tık menüsündeki satır ya da alt menü.
    pub fn user_row(&self, id: u64) -> Row {
        let own = self.tabs.iter().find(|t| t.id == id).map_or(0, |t| t.user);
        let run = |who: &str| format!("sekme-is kullanici:{who} {id}");
        let ids = self.users.ids();
        if ids.is_empty() {
            return item("Başka kullanıcıyla aç", &run("yeni"));
        }
        let others = [0].into_iter().chain(ids).filter(|user| *user != own);
        let mut rows: Vec<Row> = others.map(|user| item(&self.users.name(user), &run(&user.max(1).to_string()))).collect();
        rows.extend([Row::Line, item("Yeni kullanıcı", &run("yeni"))]);
        if own > 0 {
            let name = self.users.name(own);
            rows.extend([Row::Line, item(&format!("Adını değiştir: {name}"), &format!("sekme-is kullanici-adi {id}")), item(&format!("Sil: {name}…"), &format!("sekme-is kullanici-sil {id}"))]);
        }
        Row::Folder("Başka kullanıcıyla aç".to_string(), rows)
    }

    /// Arayüze giden: [numara, sekmede yazan, adı]; asıl kullanıcıda boş
    pub fn user_state(&self, user: u32) -> Value {
        if user == 0 { Value::Null } else { json!([user, self.users.short(user), self.users.name(user)]) }
    }
}
