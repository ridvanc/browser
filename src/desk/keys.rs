//! Kısayollar. Windows'ta WebView2'nin tuş olayı, macOS'te menü, arayüzde JavaScript buraya sorar.

/// (ana tuş, Shift, tuş, komut). Ana tuş Windows'ta Ctrl, macOS'te Cmd'dir.
/// Tuşlar küçük harf ya da ad: "tab", "f5", "+".
pub const KEYS: &[(bool, bool, &str, &str)] = &[
    (true, false, "t", "yeni"),
    (true, true, "t", "geri-al"),
    (true, true, "n", "gizli"),
    (true, false, "w", "kapat"),
    (true, false, "l", "adres"),
    (true, false, "k", "komut"),
    (true, true, "k", "kullanici"),
    (true, false, "r", "yenile"),
    (true, true, "r", "yenile-tam"),
    (true, false, "f", "bul"),
    (true, false, "d", "yer-imi"),
    (true, false, "u", "kaynak"),
    (true, true, "m", "genislik-dongu"),
    (true, false, "e", "api"),
    (true, true, "y", "not"),
    (true, false, "j", "indirilenler"),
    (true, false, "h", "gecmis"),
    (true, true, "o", "yer-imleri"),
    (true, true, "b", "cubuk"),
    (true, true, "delete", "tarama-sil"),
    (true, false, ",", "ayarlar"),
    (true, false, "n", "yeni"),
    (true, true, "w", "cik"),
    (true, false, "f4", "kapat"),
    (true, false, "g", "bul-sonraki"),
    (true, true, "g", "bul-onceki"),
    (false, false, "f6", "adres"),
    (false, false, "f11", "tam-ekran"),
    (true, true, "e", "ag"),
    (true, true, "j", "konsol"),
    (true, true, "d", "depo"),
    (true, true, "l", "doldur"),
    (true, true, "u", "kimlik"),
    (true, true, "s", "bol"),
    (true, false, "b", "yan"),
    (true, false, "m", "ram"),
    (true, true, "i", "gelistirici"),
    (true, false, "p", "yazdir"),
    (true, false, "q", "cik"),
    (true, false, "0", "yakinlik 0"),
    (true, false, "+", "yakinlik +"),
    (true, false, "=", "yakinlik +"),
    (true, true, "=", "yakinlik +"),
    (true, true, "+", "yakinlik +"),
    (true, false, "-", "yakinlik -"),
    (true, false, "1", "sekme 1"),
    (true, false, "2", "sekme 2"),
    (true, false, "3", "sekme 3"),
    (true, false, "4", "sekme 4"),
    (true, false, "5", "sekme 5"),
    (true, false, "6", "sekme 6"),
    (true, false, "7", "sekme 7"),
    (true, false, "8", "sekme 8"),
    (true, false, "9", "sekme 9"),
    (true, false, "tab", "sonraki"),
    (true, true, "tab", "onceki"),
    (true, false, "pagedown", "sonraki"),
    (true, false, "pageup", "onceki"),
    (false, false, "f3", "bul-sonraki"),
    (false, true, "f3", "bul-onceki"),
    (false, false, "f5", "yenile"),
    (true, false, "f5", "yenile-tam"),
    (false, false, "f12", "gelistirici"),
];

pub fn action(primary: bool, shift: bool, alt: bool, key: &str) -> Option<&'static str> {
    if alt {
        // AltGr, Ctrl+Alt olarak gelir: Türkçe klavyede harf yazar, kısayol değildir
        return match key {
            "left" if !primary => Some("geri"),
            "right" if !primary => Some("ileri"),
            "d" if !primary => Some("adres"),
            _ => None,
        };
    }
    KEYS.iter().find(|k| k.0 == primary && k.1 == shift && k.2 == key).map(|k| k.3)
}

/// Windows sanal tuş kodunun buradaki adı.
#[cfg(any(windows, test))]
pub fn name(code: u32) -> String {
    match code {
        0x30..=0x39 | 0x41..=0x5a => ((code as u8) as char).to_ascii_lowercase().to_string(),
        0x60..=0x69 => (code - 0x60).to_string(), // sayısal tuş takımı
        0x70..=0x7b => format!("f{}", code - 0x6f),
        0x09 => "tab".to_string(),
        0x21 => "pageup".to_string(),
        0x22 => "pagedown".to_string(),
        0x25 => "left".to_string(),
        0x27 => "right".to_string(),
        0x2e => "delete".to_string(),
        0xbc => ",".to_string(),
        0x6b | 0xbb => "+".to_string(),
        0x6d | 0xbd => "-".to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_key_does_two_things() {
        for (i, key) in KEYS.iter().enumerate() {
            assert!(!KEYS[..i].iter().any(|k| (k.0, k.1, k.2) == (key.0, key.1, key.2)), "{key:?}");
        }
    }

    #[test]
    fn finds_actions() {
        assert_eq!(action(true, false, false, "t"), Some("yeni"));
        assert_eq!(action(true, true, false, "t"), Some("geri-al"));
        assert_eq!(action(false, false, true, "left"), Some("geri"));
        assert_eq!(action(true, false, true, "e"), None);
        assert_eq!(action(false, false, true, "d"), Some("adres"));
        assert_eq!(action(true, false, true, "d"), None);
        assert_eq!(action(true, true, false, &name(0x2e)), Some("tarama-sil"));
        assert_eq!(action(false, false, false, "t"), None);
        assert_eq!(action(true, false, false, &name(0x31)), Some("sekme 1"));
        assert_eq!(action(false, false, false, &name(0x74)), Some("yenile"));
        assert_eq!(name(0x5b), "");
    }
}
