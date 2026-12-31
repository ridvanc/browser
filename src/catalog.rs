//! Komut listesi ve adres çubuğu önerileri. Linux ile Windows/macOS arayüzlerinin ortak kısmı.

use crate::store::{self, Page};

/// (ad, anlamı, kısayolu). Sonunda boşluk olan komut bir değer bekler.
pub const LIST: &[(&str, &str, &str)] = &[
    ("yeni", "Yeni sekme", "Ctrl+T"),
    ("gizli", "Gizli pencere", "Ctrl+Shift+N"),
    ("kullanici", "Sayfayı başka kullanıcıyla aç", "Ctrl+Shift+K"),
    ("kullanici-adi ", "Bu sekmenin kullanıcısına ad ver", ""),
    ("kullanici-sil", "Bu sekmenin kullanıcısını ve girişlerini sil", ""),
    ("bul", "Sayfada bul", "Ctrl+F"),
    ("gecmis", "Geçmiş", "Ctrl+H"),
    ("yer-imleri", "Yer imleri", "Ctrl+Shift+O"),
    ("yer-imi-al", "Chrome'dan yer imi al", ""),
    ("cubuk", "Yer imi çubuğunu göster/gizle", "Ctrl+Shift+B"),
    ("tam-ekran", "Tam ekran", "F11"),
    ("tarama-sil", "Tarama verilerini sil", "Ctrl+Shift+Delete"),
    ("api", "API istemcisi", "Ctrl+E"),
    ("sahte", "Sahte yanıtlar", ""),
    ("istek ", "Kayıtlı isteği gönder", ""),
    ("ortam ", "API ortamını seç", ""),
    ("not", "Not defteri", "Ctrl+Shift+Y"),
    ("ag", "Ağ izleyici", "Ctrl+Shift+E"),
    ("konsol", "Konsol", "Ctrl+Shift+J"),
    ("depo", "Çerezler ve sayfa depoları", "Ctrl+Shift+D"),
    ("oku", "Okuma görünümü", ""),
    ("gece", "Sayfayı koyulaştır", ""),
    ("ekran", "Tam sayfa ekran görüntüsü", ""),
    ("kimlik", "Kimlik: parmak izi, dil, saat dilimi", "Ctrl+Shift+U"),
    ("kimlik yeni", "Sitelere yeni bir cihaz gibi görün", ""),
    ("mobil", "Telefon görünümü", ""),
    ("bol", "Ekranı böl: iki sekme yan yana", "Ctrl+Shift+S"),
    ("yan-yana", "Genişlikler yan yana", ""),
    ("genislik ", "Sayfa genişliğini ayarla (px)", "Ctrl+Shift+M"),
    ("izle ", "Klasör değişince sayfayı yenile", ""),
    ("kaynak", "Sayfa kaynağı", "Ctrl+U"),
    ("cerez ", "Çerez koy: ad=değer", ""),
    ("yerel ", "localStorage'a yaz: ad=değer", ""),
    ("sifre", "Şifreler", ""),
    ("doldur", "Kayıtlı şifreyi doldur", "Ctrl+Shift+L"),
    ("sifre-al", "Chrome'dan şifre al", ""),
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
    ("indirilenler", "İndirilenler", "Ctrl+J"),
    ("ayarlar", "Ayarlar", "Ctrl+,"),
    ("ayar-dosyasi", "Ayar dosyasını aç", ""),
    ("b64 ", "Base64 yap", ""),
    ("b64coz ", "Base64 çöz", ""),
    ("url ", "URL kodla", ""),
    ("urlcoz ", "URL çöz", ""),
    ("jwt ", "JWT içeriğini göster", ""),
    ("epoch ", "Unix zamanını çevir", ""),
    ("hex ", "Onluk, onaltılık, ikilik", ""),
    ("renk", "Ekrandan renk al", ""),
    ("guncelle", "Yeni sürüm var mı bak", ""),
    ("yardim", "Yardım", ""),
];

/// Linux arayüzünde (GTK) henüz olmayan komutlar.
#[cfg(any(gtk, test))]
pub const NOT_ON_GTK: &[&str] = &[
    "ag", "konsol", "depo", "cerez", "yerel", "istek", "ortam", "sahte", "yan-yana", "guncelle", "sifre", "doldur", "sifre-al",
    "gecmis", "yer-imleri", "yer-imi-al", "cubuk", "tam-ekran", "tarama-sil", "ayar-dosyasi", "kimlik", "kimlik yeni", "bol"];

/// Yardım metninden verilen komutların satırlarını çıkarır.
pub fn without(help: &str, commands: &[&str]) -> String {
    let missing = |line: &str| commands.iter().any(|name| line.trim_start().starts_with(&format!(">{name} ")));
    help.lines().filter(|line| !missing(line)).collect::<Vec<_>>().join("\n")
}

/// Adres çubuğunun altındaki satırlar: (görünen, değer).
/// Değer bir adres, `>komut` ya da `sekme:NUMARA` olur. `open`: etkin olmayan açık sekmeler.
pub fn suggestions(typed: &str, open: &[(u64, Page)], bookmarks: &[Page], history: &[Page]) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    let typed = typed.trim_start();
    if let Some(command) = typed.strip_prefix('>') {
        let command = store::plain(command.trim_start());
        for (name, meaning, key) in LIST {
            if name.starts_with(command.as_str()) || (command.len() > 1 && store::plain(meaning).contains(&command)) {
                let key = if key.is_empty() { String::new() } else { format!("   ({key})") };
                rows.push((format!(">{name}  —  {meaning}{key}"), format!(">{name}")));
            }
        }
        return rows;
    }
    for (id, page) in store::suggest_tabs(typed, open, 3) {
        let name = if page.title.is_empty() { &page.url } else { &page.title };
        rows.push((format!("↪ Sekmeye geç: {name}"), format!("sekme:{id}")));
    }
    for page in store::suggest(typed, bookmarks, history, 8) {
        let shown = if page.title.is_empty() { page.url.clone() } else { format!("{}  —  {}", page.title, page.url) };
        rows.push((shown, page.url));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_commands_leave_the_help() {
        let help = without("A\n  >ag    Ağ\n  >agac  Ağaç", &["ag"]);
        assert_eq!(help, "A\n  >agac  Ağaç");
        assert!(NOT_ON_GTK.iter().all(|name| LIST.iter().any(|c| c.0.trim() == *name)));
    }

    #[test]
    fn rows_for_commands_tabs_and_pages() {
        let page = Page::new;
        let open = [(7, page("https://a.test/x", "Alfa"))];
        let rows = suggestions("alfa", &open, &[page("https://alfa.test/", "")], &[]);
        assert_eq!(rows[0].1, "sekme:7");
        assert_eq!(rows[1].1, "https://alfa.test/");
        let rows = suggestions(">b64", &open, &[], &[]);
        assert_eq!(rows.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(), [">b64 ", ">b64coz "]);
        assert_eq!(suggestions(">İndir", &open, &[], &[])[0].1, ">indirilenler");
        assert_eq!(suggestions(">ekrani bol", &open, &[], &[])[0].1, ">bol");
        assert_eq!(suggestions(">geçmiş", &open, &[], &[])[0].1, ">gecmis");
    }
}
