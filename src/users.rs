//! Ayrı kullanıcılar. Her birinin çerezleri ve sayfa depoları ayrı yerde durur: aynı sitede bir sekmede
//! bir kullanıcıyla, ötekinde başkasıyla girilmiş kalınır. Asıl kullanıcının numarası 0'dır ve listede yazmaz.

use crate::store::{self, Page};

/// Dosyada satır başına `numara<TAB>ad`; silinmişse üçüncü sütunda bu yazar.
const REMOVED: &str = "silindi";
const LONGEST: usize = 24;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Users {
    /// (numara, ad), numara sırasıyla. İlk numara 2'dir; ad verilmediyse boştur
    known: Vec<(u32, String)>,
    /// Silinenler. Verileri diskten gidene kadar numaraları yenisine verilmez
    removed: Vec<u32>,
}

impl Users {
    pub fn parse(text: &str) -> Users {
        let mut users = Users::default();
        for row in store::parse_pages(text) {
            let Some(id) = row.url.parse::<u32>().ok().filter(|id| *id >= 2 && users.is_free(*id)) else { continue };
            match row.extra.as_str() {
                REMOVED => users.removed.push(id),
                _ => users.known.push((id, clean(&row.title))),
            }
        }
        users.known.sort();
        users
    }

    pub fn format(&self) -> String {
        let known = self.known.iter().map(|(id, name)| Page::new(&id.to_string(), name));
        let removed = self.removed.iter().map(|id| Page { extra: REMOVED.to_string(), ..Page::new(&id.to_string(), "") });
        store::format_pages(&known.chain(removed).collect::<Vec<_>>())
    }

    fn is_free(&self, id: u32) -> bool {
        !self.removed.contains(&id) && !self.known.iter().any(|(known, _)| *known == id)
    }

    /// Asıl kullanıcıdan başkaları.
    pub fn ids(&self) -> Vec<u32> {
        self.known.iter().map(|(id, _)| *id).collect()
    }

    pub fn removed(&self) -> &[u32] {
        &self.removed
    }

    /// "admin" ya da "2. kullanıcı"
    pub fn name(&self, id: u32) -> String {
        match self.known.iter().find(|(known, _)| *known == id) {
            Some((_, name)) if !name.is_empty() => name.clone(),
            _ => format!("{}. kullanıcı", id.max(1)),
        }
    }

    /// Sekmede yazan: "admin" ya da "2"
    pub fn short(&self, id: u32) -> String {
        self.name(id).trim_end_matches(". kullanıcı").to_string()
    }

    /// Listede aynı sayfanın sekmeleri ayrılsın: "Panel · admin"
    pub fn mark(&self, id: u32, title: &str) -> String {
        if id == 0 { title.to_string() } else { format!("{title} · {}", self.name(id)) }
    }

    /// Adı ya da numarası yazılan kullanıcı.
    pub fn find(&self, text: &str) -> Option<u32> {
        let wanted = store::plain(text);
        [0].into_iter().chain(self.ids()).find(|id| store::plain(&self.name(*id)) == wanted || id.max(&1).to_string() == wanted)
    }

    /// `>kullanici …` ile istenen; gerekirse yenisi eklenir. Ad yazılmazsa `own`dan sonraki: 1 → 2 → 3 → 1
    pub fn choose(&mut self, text: &str, own: u32) -> u32 {
        let text = clean(text);
        if store::plain(&text) == "yeni" || (text.is_empty() && self.known.is_empty()) {
            return self.add("");
        }
        if text.is_empty() {
            return self.known.iter().map(|(id, _)| *id).find(|id| *id > own).unwrap_or(0);
        }
        match self.find(&text) {
            Some(id) => id,
            None => self.add(if is_number(&text) { "" } else { &text }),
        }
    }

    fn add(&mut self, name: &str) -> u32 {
        let id = (2..).find(|id| self.is_free(*id)).expect("boş numara hep vardır");
        self.known.push((id, name.to_string()));
        self.known.sort();
        id
    }

    /// Oturum dosyasından gelen numara. Liste kaybolmuşsa kullanıcı geri eklenir: sayfa başkasının girişiyle açılmasın.
    pub fn settle(&mut self, id: u32) -> u32 {
        if id >= 2 && self.is_free(id) {
            self.known.push((id, String::new()));
            self.known.sort();
        }
        if self.known.iter().any(|(known, _)| *known == id) { id } else { 0 }
    }

    /// Ad boşsa, sayıysa ya da başkasındaysa değişmez.
    pub fn rename(&mut self, id: u32, name: &str) -> bool {
        let name = clean(name);
        if name.is_empty() || is_number(&name) || self.find(&name).is_some_and(|other| other != id) {
            return false;
        }
        match self.known.iter_mut().find(|(known, _)| *known == id) {
            Some(user) => user.1 = name,
            None => return false,
        }
        true
    }

    pub fn remove(&mut self, id: u32) {
        let before = self.known.len();
        self.known.retain(|(known, _)| *known != id);
        if self.known.len() < before {
            self.removed.push(id);
        }
    }

    /// Silinen kullanıcının verileri de gitti.
    pub fn forget(&mut self, id: u32) {
        self.removed.retain(|gone| *gone != id);
    }
}

fn is_number(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

fn clean(name: &str) -> String {
    let words: Vec<String> = name.split(|ch: char| ch.is_whitespace() || ch.is_control()).filter(|word| !word.is_empty()).map(str::to_string).collect();
    words.join(" ").chars().take(LONGEST).collect::<String>().trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_step_opens_the_second_user() {
        let mut users = Users::default();
        assert_eq!((users.choose("", 0), users.name(2).as_str(), users.short(2).as_str()), (2, "2. kullanıcı", "2"));
        // İkisi arasında gidip gelir
        assert_eq!((users.choose("", 2), users.choose("", 0)), (0, 2));
        assert_eq!((users.choose("Müşteri", 0), users.choose("musteri", 0), users.choose(" MÜŞTERİ ", 2)), (3, 3, 3));
        assert_eq!((users.choose("", 0), users.choose("", 2), users.choose("", 3)), (2, 3, 0));
        assert_eq!((users.choose("1", 3), users.choose("3", 0), users.choose("2. kullanıcı", 0)), (0, 3, 2));
        assert_eq!((users.choose("yeni", 0), users.name(0).as_str()), (4, "1. kullanıcı"));
        assert_eq!((users.choose("9", 0), users.name(5).as_str()), (5, "5. kullanıcı"));
    }

    #[test]
    fn names_stay_different_and_short() {
        let mut users = Users::default();
        let (second, third) = (users.choose("", 0), users.choose("admin", 0));
        assert!(!users.rename(second, "Admin") && !users.rename(second, " \t ") && !users.rename(second, "3") && !users.rename(second, "77") && !users.rename(0, "ben") && !users.rename(9, "yok"));
        assert!(users.rename(third, "Admin") && users.rename(second, "deneme  hesabı\tuzun uzun bir ad"));
        assert_eq!((users.name(second).as_str(), users.short(third).as_str()), ("deneme hesabı uzun uzun", "Admin"));
    }

    #[test]
    fn a_removed_number_waits_for_its_data() {
        let mut users = Users::default();
        assert_eq!((users.choose("a", 0), users.choose("b", 0)), (2, 3));
        users.remove(2);
        users.remove(2);
        users.remove(0);
        assert_eq!((users.ids(), users.removed()), (vec![3], &[2][..]));
        let mut again = Users::parse(&users.format());
        assert_eq!(again, users);
        // Verileri duruyorken yeni kullanıcı onun numarasını, dolayısıyla girişini almaz
        assert_eq!((again.choose("c", 0), again.settle(2)), (4, 0));
        again.forget(2);
        assert_eq!((again.choose("d", 0), again.ids()), (2, vec![2, 3, 4]));
    }

    #[test]
    fn lost_or_broken_list_does_not_mix_users() {
        let mut users = Users::parse("2\tadmin\nbozuk\n0\tasıl\n1\tbir\n2\tikinci kez\n5\n");
        assert_eq!((users.ids(), users.name(2), users.name(5)), (vec![2, 5], "admin".to_string(), "5. kullanıcı".to_string()));
        assert_eq!((users.settle(0), users.settle(1), users.settle(2), users.settle(3)), (0, 0, 2, 3));
        assert_eq!(users.ids(), [2, 3, 5]);
    }
}
