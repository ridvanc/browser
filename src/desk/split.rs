//! Bölünmüş ekran: iki sekme yan yana durur. İkisinden biri etkindir; adres kutusu, araçlar ve kısayollar onundur.

use super::{Desk, TEXT_PAGE, Tab, inner_size};
use crate::address;
use serde_json::{Value, json};

/// İki yarının arasındaki boşluk; arayüzdeki --ara ile aynı
const GAP: f64 = 8.0;

pub struct Split {
    pub left: u64,
    pub right: u64,
    /// Sol yarının payı
    pub ratio: f64,
}

impl Split {
    fn has(&self, id: u64) -> bool {
        self.left == id || self.right == id
    }

    fn other(&self, id: u64) -> u64 {
        if self.left == id { self.right } else { self.left }
    }
}

/// Yarının soldan uzaklığı ve eni. `across`: ikisine ayrılan yer
fn half(across: f64, ratio: f64, left: bool) -> (f64, f64) {
    let first = (across - GAP).max(0.0) * ratio;
    if left { (0.0, first) } else { (first + GAP, (across - GAP - first).max(0.0)) }
}

/// Sekmenin ekranda ne olarak durduğu: sayfa görünümü ya da arayüzün kendi ekranlarından biri
pub fn kind(tab: &Tab) -> &'static str {
    match (tab.url.as_str(), &tab.failed) {
        ("", _) => "bos",
        (address::API_PAGE, _) => "api",
        (TEXT_PAGE, _) => "metin",
        (url, _) if Desk::own_kind(url) => "yonetim",
        (_, Some(_)) => "hata",
        _ => "sayfa",
    }
}

/// Kendi ekranlarımızdan birer tane vardır, aynısı iki yarıda birden duramaz
fn fit(one: &str, other: &str) -> bool {
    let known = |kind: &str| ["sayfa", "api", "bos", "hata"].contains(&kind);
    known(one) && known(other) && (one != other || one == "sayfa")
}

impl Desk {
    /// Etkin sekmenin yanında görünen sekme. Çift bozulmadan görünmeyebilir: başka sekmeye geçilmiştir ya da video tam ekrandır
    pub fn partner(&self) -> Option<u64> {
        let split = self.split.as_ref().filter(|split| split.has(self.active) && self.full_page == 0 && self.compare.is_none())?;
        let other = self.tabs.iter().find(|t| t.id == split.other(self.active))?;
        fit(kind(self.current()?), kind(other)).then_some(other.id)
    }

    pub fn is_visible(&self, id: u64) -> bool {
        id == self.active || self.partner() == Some(id)
    }

    /// Sekmenin sayfa alanındaki yeri: soldan uzaklığı ve eni
    pub fn half_of(&self, id: u64, across: f64) -> (f64, f64) {
        match &self.split {
            Some(split) if self.partner().is_some() && split.has(id) => half(across, split.ratio, split.left == id),
            _ => (0.0, across),
        }
    }

    pub fn split_state(&self) -> Value {
        let (Some(split), Some(other)) = (&self.split, self.partner().and_then(|id| self.tabs.iter().find(|t| t.id == id))) else { return Value::Null };
        json!({
            "sol": split.left,
            "es": other.id,
            "oran": split.ratio,
            "tur": kind(other),
            "genislik": other.width,
            "hata": other.failed.as_ref().map(|f| json!([f.0, f.1, other.url])),
        })
    }

    /// `>bol`: böler ya da birleştirir. Yeni yarı boş sekmedir, ne açılacağı orada seçilir.
    pub fn toggle_split(&mut self) {
        if self.partner().is_some() {
            self.split = None;
            self.place();
            return;
        }
        let Some(tab) = self.current() else { return };
        let (id, own) = (tab.id, kind(tab));
        if inner_size(&self.window).0 < 700 {
            return self.note("Pencere bölmek için dar, biraz büyüt", 5);
        }
        match own {
            "bos" => {
                let last = self.tabs.iter().filter(|t| t.id != id && fit(kind(t), own)).max_by_key(|t| t.last_used).map(|t| t.id);
                match last {
                    Some(last) => self.put_beside(last, id),
                    None => self.note("Önce bir site aç, sonra böl", 5),
                }
            }
            "sayfa" | "api" | "hata" => {
                let blank = self.add("", "", id, 0);
                self.put_beside(id, blank);
            }
            _ => self.note("Bu sayfa bölünmüş ekranda açılmaz", 5),
        }
    }

    /// İki sekmeyi yan yana koyar ve sağdakini etkin yapar.
    fn put_beside(&mut self, left: u64, right: u64) {
        self.end_compare();
        let ratio = self.split.as_ref().map_or(0.5, |split| split.ratio);
        self.split = Some(Split { left, right, ratio });
        self.keep_together(right);
        self.select(right);
    }

    /// Sekmeyi etkin olanın yanında açar. Yeni sekmedeyken seçilirse onun yerine geçer.
    pub fn open_beside(&mut self, id: u64) {
        let active = self.active;
        let (Some(tab), Some(chosen)) = (self.current(), self.tabs.iter().find(|t| t.id == id)) else { return };
        let (own, other) = (kind(tab), kind(chosen));
        if id == active {
            return self.toggle_split();
        }
        let waiting = self.split.as_ref().filter(|split| own == "bos" && split.has(active)).map(|split| (split.other(active), split.left == active));
        if let Some((stays, blank_was_left)) = waiting {
            let stays_kind = self.tabs.iter().find(|t| t.id == stays).map_or("", kind);
            if stays == id || !fit(stays_kind, other) {
                return self.note("Bu ikisi yan yana durmaz", 5);
            }
            let (left, right) = if blank_was_left { (id, stays) } else { (stays, id) };
            if let Some(split) = &mut self.split {
                (split.left, split.right) = (left, right);
            }
            self.keep_together(id);
            self.select(id);
            self.close(active);
            return;
        }
        if !fit(own, other) {
            return self.note("Bu ikisi yan yana durmaz", 5);
        }
        self.put_beside(active, id);
    }

    /// Çift, sekme sırasında da yan yana durur. `moved`: yeri değişen sekme, öteki onun yanına gider
    pub fn keep_together(&mut self, moved: u64) {
        let Some(Split { left, right, .. }) = self.split else { return };
        let place = |tabs: &[Tab], id: u64| tabs.iter().position(|t| t.id == id);
        let (stays, goes) = if moved == right { (right, left) } else { (left, right) };
        let Some(from) = place(&self.tabs, goes) else { return };
        let tab = self.tabs.remove(from);
        match place(&self.tabs, stays) {
            Some(at) => self.tabs.insert(if goes == right { at + 1 } else { at }, tab),
            None => self.tabs.insert(from, tab),
        }
    }

    pub fn set_ratio(&mut self, ratio: f64) {
        if let Some(split) = &mut self.split {
            split.ratio = ratio.clamp(0.2, 0.8);
            self.place();
        }
    }

    /// Kapanan sekme çiftteyse ötekinin numarası; çift bozulur.
    pub fn leave_split(&mut self, closed: u64) -> Option<u64> {
        let other = self.split.as_ref().filter(|split| split.has(closed)).map(|split| split.other(closed))?;
        self.split = None;
        Some(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_fill_the_area() {
        assert_eq!(half(1008.0, 0.5, true), (0.0, 500.0));
        assert_eq!(half(1008.0, 0.5, false), (508.0, 500.0));
        let (at, width) = half(1184.0, 0.3, false);
        assert_eq!(at + width, 1184.0);
        assert_eq!(half(4.0, 0.5, false), (8.0, 0.0));
    }

    #[test]
    fn own_screens_cannot_stand_twice() {
        assert!(fit("sayfa", "sayfa") && fit("sayfa", "api") && fit("bos", "hata"));
        assert!(!fit("api", "api") && !fit("sayfa", "yonetim") && !fit("metin", "sayfa"));
    }
}
