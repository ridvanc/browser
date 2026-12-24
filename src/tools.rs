//! Yazılımcının sık açtığı küçük siteler yerine geçen, belleksiz araçlar (`>jwt`, `>b64` ...).

use crate::address;

/// Bilinen bir araçsa sonucu verir. `Err`, kullanıcıya gösterilecek hatadır.
pub fn run(name: &str, argument: &str, now: u64) -> Option<Result<String, String>> {
    Some(match name {
        "b64" => Ok(base64(argument.as_bytes())),
        "b64coz" => decode_text(argument),
        "url" => Ok(address::encode(argument)),
        "urlcoz" => Ok(address::decode(argument)),
        "epoch" => epoch(argument, now),
        "jwt" => jwt(argument),
        "hex" => number(argument),
        "renk" => color(argument),
        _ => return None,
    })
}

/// Bir rengi üç yazımıyla, iki rengi aralarındaki karşıtlıkla verir.
fn color(text: &str) -> Result<String, String> {
    let usage = || "örnek: >renk #ee6633 ya da >renk #333 #fff".to_string();
    let colors = if text.contains('(') { vec![text] } else { text.split_whitespace().collect() };
    let colors: Vec<[u8; 3]> = colors.into_iter().map(parse_color).collect::<Option<_>>().ok_or_else(usage)?;
    match colors[..] {
        [one] => Ok(describe_color(one)),
        [front, back] => {
            let (a, b) = (luminance(front), luminance(back));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            // WCAG 2 sınırları. Aşağı yuvarlanır: 4,496 "4,5" görünüp de kalmasın
            let verdict = match ratio {
                r if r >= 7.0 => "her boyda okunur (AAA)",
                r if r >= 4.5 => "yeterli (AA)",
                r if r >= 3.0 => "yalnızca büyük yazıda yeterli",
                _ => "yetersiz",
            };
            Ok(format!("Karşıtlık {:.2}:1 · {verdict}", (ratio * 100.0).floor() / 100.0).replacen('.', ",", 1))
        }
        _ => Err(usage()),
    }
}

/// "#e63", "#ee6633", "ee6633", "rgb(238, 102, 51)"
pub fn parse_color(text: &str) -> Option<[u8; 3]> {
    if let Some(inside) = text.trim().strip_prefix("rgb(").or(text.trim().strip_prefix("rgba(")) {
        let parts: Vec<u8> = inside.trim_end_matches(')').split([',', ' ']).filter(|p| !p.is_empty()).take(3).map(|p| p.parse().ok()).collect::<Option<_>>()?;
        return parts.try_into().ok();
    }
    let hex = text.trim().trim_start_matches('#');
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let wide = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 => hex.to_string(),
        _ => return None,
    };
    let value = u32::from_str_radix(&wide, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

pub fn describe_color([r, g, b]: [u8; 3]) -> String {
    let [x, y, z] = [r, g, b].map(|c| c as f64 / 255.0);
    let (top, low) = (x.max(y).max(z), x.min(y).min(z));
    let (light, spread) = ((top + low) / 2.0, top - low);
    let hue = match () {
        _ if spread == 0.0 => 0.0,
        _ if top == x => ((y - z) / spread).rem_euclid(6.0),
        _ if top == y => (z - x) / spread + 2.0,
        _ => (x - y) / spread + 4.0,
    };
    let saturation = if spread == 0.0 { 0.0 } else { spread / (1.0 - (2.0 * light - 1.0).abs()) };
    format!(
        "#{r:02x}{g:02x}{b:02x} · rgb({r}, {g}, {b}) · hsl({:.0}, {:.0}%, {:.0}%)",
        (hue * 60.0).round() % 360.0,
        saturation * 100.0,
        light * 100.0
    )
}

fn luminance(color: [u8; 3]) -> f64 {
    let [r, g, b] = color.map(|c| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut group = 0u32;
        for i in 0..3 {
            group = group * 256 + chunk.get(i).copied().unwrap_or(0) as u32;
        }
        for i in 0..4usize {
            if i <= chunk.len() {
                let index = (group >> (18 - 6 * i as u32)) & 63;
                out.push(ALPHABET[index as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Hem standart hem URL-güvenli alfabeyi kabul eder.
pub fn unbase64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut group, mut count) = (0u32, 0u32);
    for byte in text.bytes() {
        let byte = match byte {
            b'-' => b'+',
            b'_' => b'/',
            b'=' | b' ' | b'\n' | b'\r' => continue,
            other => other,
        };
        let value = ALPHABET.iter().position(|a| *a == byte)? as u32;
        group = group * 64 + value;
        count += 1;
        if count == 4 {
            out.extend_from_slice(&[(group >> 16) as u8, (group >> 8) as u8, group as u8]);
            (group, count) = (0, 0);
        }
    }
    match count {
        0 => {}
        2 => out.push((group >> 4) as u8),
        3 => out.extend_from_slice(&[(group >> 10) as u8, (group >> 2) as u8]),
        _ => return None,
    }
    Some(out)
}

fn decode_text(text: &str) -> Result<String, String> {
    let bytes = unbase64(text).ok_or("geçerli base64 değil".to_string())?;
    String::from_utf8(bytes).map_err(|_| "çözüldü ama metin değil (ikili veri)".to_string())
}

fn jwt(token: &str) -> Result<String, String> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() != 3 {
        return Err("JWT üç parçalı olmalı: başlık.içerik.imza".to_string());
    }
    // İmza doğrulanmaz; yalnızca okunur hale getirilir.
    Ok(format!("{}\n{}", decode_text(parts[0])?, decode_text(parts[1])?))
}

fn number(text: &str) -> Result<String, String> {
    let text = text.trim();
    let value = match text.strip_prefix("0x") {
        Some(digits) => u64::from_str_radix(digits, 16),
        None => text.parse::<u64>(),
    };
    match value {
        Ok(n) => Ok(format!("{n}  0x{n:x}  0b{n:b}")),
        Err(_) => Err("sayı yaz: 255 ya da 0xff".to_string()),
    }
}

fn epoch(text: &str, now: u64) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(format!("{now}  {}", utc(now)));
    }
    match text.parse::<u64>() {
        // 13 haneliler milisaniyedir
        Ok(n) if n >= 100_000_000_000 => Ok(utc(n / 1000)),
        Ok(n) => Ok(utc(n)),
        Err(_) => Err("saniye ya da milisaniye yaz: 1700000000".to_string()),
    }
}

/// Unix zamanını UTC takvime çevirir.
fn utc(secs: u64) -> String {
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Howard Hinnant'ın civil_from_days yöntemi, 1970 sonrası için
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        assert_eq!(color("#ee6633").unwrap(), "#ee6633 · rgb(238, 102, 51) · hsl(16, 85%, 57%)");
        assert_eq!(color("rgb(0, 128, 0)").unwrap(), "#008000 · rgb(0, 128, 0) · hsl(120, 100%, 25%)");
        assert_eq!(color("777").unwrap(), "#777777 · rgb(119, 119, 119) · hsl(0, 0%, 47%)");
        assert_eq!(color("#000 #fff").unwrap(), "Karşıtlık 21,00:1 · her boyda okunur (AAA)");
        // Beyaz üstünde #777 ünlü sınır örneğidir: 4,48
        assert_eq!(color("#777 #fff").unwrap(), "Karşıtlık 4,47:1 · yalnızca büyük yazıda yeterli");
        assert!(color("").is_err() && color("#12345").is_err() && color("mavi").is_err() && color("rgb(300, 1, 1)").is_err());
    }

    fn ok(name: &str, argument: &str) -> String {
        run(name, argument, 0).unwrap().unwrap()
    }

    #[test]
    fn base64_vectors() {
        for (plain, coded) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(plain.as_bytes()), coded);
            assert_eq!(unbase64(coded).unwrap(), plain.as_bytes());
        }
        assert_eq!(unbase64("-_8").unwrap(), vec![0xfb, 0xff]);
        assert!(unbase64("a").is_none());
        assert!(unbase64("a*bc").is_none());
        assert!(run("b64coz", "/w==", 0).unwrap().is_err());
    }

    #[test]
    fn dates() {
        assert_eq!(ok("epoch", "0"), "1970-01-01 00:00:00 UTC");
        assert_eq!(ok("epoch", "1700000000"), "2023-11-14 22:13:20 UTC");
        assert_eq!(ok("epoch", "1700000000000"), "2023-11-14 22:13:20 UTC");
        assert_eq!(ok("epoch", "1709164800"), "2024-02-29 00:00:00 UTC");
        assert!(run("epoch", "dün", 0).unwrap().is_err());
    }

    #[test]
    fn jwt_and_numbers() {
        assert_eq!(ok("jwt", "eyJhbGciOiJub25lIn0.eyJzdWIiOiIxIn0.x"), "{\"alg\":\"none\"}\n{\"sub\":\"1\"}");
        assert!(run("jwt", "a.b", 0).unwrap().is_err());
        assert_eq!(ok("hex", "255"), "255  0xff  0b11111111");
        assert_eq!(ok("hex", "0x10"), "16  0x10  0b10000");
        assert!(run("yok", "", 0).is_none());
    }
}
