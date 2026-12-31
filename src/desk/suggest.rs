//! Giriş alanının altında açılan öneri listesi: kayıtlı hesaplar ve kayıt formlarında güçlü şifre.
//!
//! Sayfanın üstünde duran ayrı bir görünümdür: sayfa listeyi göremez, kullanıcı adlarını okuyamaz, seçim yapamaz.
//! Yalnızca gerekince kurulur; seçim yapılınca, sayfa değişince ya da kapandıktan kısa süre sonra bellekten silinir.

use super::vault::{self, Login};
use super::*;

pub struct Suggestion {
    view: WebView,
    ready: bool,
    rows: Value,
    tab: u64,
    site: String,
    /// Önerilen güçlü şifre; önerilmediyse boş
    made: String,
    place: [f64; 4],
    /// Açıldığında sayfanın penceredeki yeri
    frame: [f64; 4],
    /// Görünüyorsa ne zaman açıldığı
    shown: Option<Instant>,
    hidden: Instant,
}

/// Listede en çok bu kadar hesap görünür, gerisi panelde
const MOST: usize = 4;
const ROW: f64 = 44.0;
/// Alttaki "Şifreleri yönet" satırı ile kenar boşlukları
const REST: f64 = 30.0 + 10.0;
/// Liste, sayfanın tıklattığı yere denk getirilmiş olabilir: ilk anda gelen tıklama sayılmaz.
const TOO_SOON: Duration = Duration::from_millis(250);
/// Kapanan liste bu kadar sonra bellekten silinir: ayrı bir motor süreci tuttuğu için bekletilmez.
const KEPT: Duration = Duration::from_secs(2);

/// Alanın altına, sığmıyorsa üstüne; hep sayfanın içinde. `page`, `field`: sol, üst, en, boy.
fn placed(page: [f64; 4], field: [f64; 4], height: f64) -> Option<[f64; 4]> {
    let [left, top, across, down] = page;
    let width = field[2].clamp(240.0, 340.0).min(across - 8.0);
    if width < 160.0 || height + 8.0 > down {
        return None;
    }
    let x = field[0].clamp(left + 4.0, left + across - width - 4.0);
    let (below, above) = (field[1] + field[3] + 3.0, field[1] - height - 3.0);
    let y = if below + height <= top + down || above < top { below } else { above };
    Some([x, y.clamp(top + 4.0, top + down - height - 4.0), width, height])
}

impl Desk {
    /// Sayfa, odaklanılan alanın yerini ve türünü yazdı. Güvenilmezdir: listeyi en fazla kendi içinde yanlış yere açtırabilir.
    pub fn field_said(&mut self, id: u64, site: &str, text: &str) {
        if id != self.active {
            return;
        }
        if text.is_empty() || !self.suggest_at(id, site, text) {
            self.hide_suggestion();
        }
    }

    /// Önerilecek bir şey yoksa ya da yer yoksa `false`.
    fn suggest_at(&mut self, id: u64, site: &str, text: &str) -> bool {
        let said: Value = serde_json::from_str(text).unwrap_or_default();
        let number = |i: usize| said[i].as_f64().filter(|n| n.is_finite()).unwrap_or(0.0).clamp(-10_000.0, 100_000.0);
        let Some(book) = self.quiet_book() else { return false };
        let known = book.offers(site);
        let longest = if number(5) < 1.0 { 64 } else { number(5) as usize };
        let made = if said[4] == "yeni" && !self.private && longest >= 8 { vault::strong(longest) } else { String::new() };
        if known.is_empty() && made.is_empty() {
            return false;
        }
        let rows: Vec<Value> = known.iter().take(MOST).map(|login| json!([login.site, login.user, logins::shown(&login.site)])).collect();
        let count = rows.len() + usize::from(!made.is_empty());
        let rows = json!({ "kayitlar": rows, "yeni": made, "fazla": known.len().saturating_sub(MOST) });

        let (frame, zoom) = self.page_frame();
        let field = [frame[0] + number(0) * zoom, frame[1] + number(1) * zoom, number(2) * zoom, number(3) * zoom];
        let Some(place) = placed(frame, field, count as f64 * ROW + REST) else { return false };
        if self.suggest.is_none() {
            match self.build_suggestion(place) {
                Ok(view) => {
                    self.suggest = Some(Suggestion { view, ready: false, rows: Value::Null, tab: 0, site: String::new(), made: String::new(), place, frame, shown: None, hidden: Instant::now() })
                }
                Err(error) => {
                    self.note(&format!("Şifre önerisi açılamadı: {error}"), 6);
                    return false;
                }
            }
        }
        let Some(suggest) = &mut self.suggest else { return false };
        let _ = suggest.view.set_bounds(rect(place));
        let _ = suggest.view.set_visible(true);
        (suggest.rows, suggest.tab, suggest.site) = (rows, id, site.to_string());
        (suggest.made, suggest.place, suggest.frame, suggest.shown) = (made, place, frame, Some(Instant::now()));
        self.draw_suggestion();
        true
    }

    /// Yerleşim değişti. Sayfanın yalnızca boyu değiştiyse yeni yeri sayfa kendisi bildirir.
    pub fn follow_suggestion(&mut self) {
        let (frame, _) = self.page_frame();
        if self.suggest.as_ref().is_some_and(|s| s.frame[..3] != frame[..3]) {
            self.hide_suggestion();
        }
    }

    fn build_suggestion(&mut self, place: [f64; 4]) -> wry::Result<WebView> {
        let proxy = self.proxy.clone();
        let html = include_str!("../../assets/masa/oneri.html").replace("{tema}", if self.host.dark { "koyu" } else { "acik" });
        let color = if self.host.dark { (0x2a, 0x2e, 0x37, 255) } else { (255, 255, 255, 255) };
        #[cfg(target_os = "linux")]
        let fixed = self.host.fixed.clone();
        let builder = self
            .host
            .builder(0)
            .with_bounds(rect(place))
            // Yazmayı sürdürebilmek için odak sayfada kalır
            .with_focused(false)
            .with_accept_first_mouse(true)
            .with_background_color(color)
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |request| {
                let _ = proxy.send_event(Event::Suggest(request.body().clone()));
            })
            .with_html(html);
        #[cfg(target_os = "linux")]
        return Host::build(&fixed, builder, &self.window);
        #[cfg(not(target_os = "linux"))]
        builder.build_as_child(&self.window)
    }

    fn draw_suggestion(&self) {
        if let Some(suggest) = self.suggest.as_ref().filter(|s| s.ready) {
            let _ = suggest.view.evaluate_script(&format!("ciz({})", suggest.rows));
        }
    }

    pub fn hide_suggestion(&mut self) {
        if let Some(suggest) = self.suggest.as_mut().filter(|s| s.shown.is_some()) {
            let _ = suggest.view.set_visible(false);
            suggest.shown = None;
            suggest.hidden = Instant::now();
            self.soon(KEPT.as_millis() as u64 + 100);
        }
    }

    pub fn drop_old_suggestion(&mut self) {
        if self.suggest.as_ref().is_some_and(|s| s.shown.is_none() && s.hidden.elapsed() >= KEPT) {
            self.suggest = None;
        }
    }

    /// Listenin kendisinden gelir (bkz. oneri.html).
    pub fn suggestion_said(&mut self, text: &str) {
        let said: Value = serde_json::from_str(text).unwrap_or_default();
        let part = |i: usize| said[i].as_str().unwrap_or("");
        let Some(suggest) = &mut self.suggest else { return };
        if part(0) == "hazir" {
            suggest.ready = true;
            return self.draw_suggestion();
        }
        // Tıklama odağı sayfadan aldığı için liste seçim ulaşmadan kapanmış olabilir
        let timely = match suggest.shown {
            Some(since) => since.elapsed() >= TOO_SOON,
            None => suggest.hidden.elapsed() < Duration::from_secs(1),
        };
        if !timely || suggest.tab != self.active {
            return;
        }
        let (site, made) = (suggest.site.clone(), suggest.made.clone());
        // İşi bitti: belleğini hemen geri ver
        self.suggest = None;
        match part(0) {
            "sec" => self.fill_login(Some((part(1), part(2)))),
            "uret" if !made.is_empty() => self.fill_made(&site, made),
            "yonet" => self.run("sifre"),
            _ => {}
        }
    }

    /// Güçlü şifreyi alanlara yazar. Kaydı, yazıldığı belli olunca `made_said` yapar.
    fn fill_made(&mut self, site: &str, made: String) {
        let (id, proxy, owner) = (self.active, self.proxy.clone(), site.to_string());
        if let Some(page) = self.current_page() {
            page.ask(&vault::fill_new(site, &made), move |answer| {
                let answer = serde_json::from_str(&answer).unwrap_or_else(|_| answer.trim_matches('"').to_string());
                let _ = proxy.send_event(Event::Made(id, Box::new(Login { site: owner.clone(), user: answer, password: made.clone() })));
            });
        }
        self.focus();
    }

    /// `login.user`: "y" ve formda o an yazan kullanıcı adı; hiçbir alana yazılamadıysa boş.
    pub fn made_said(&mut self, mut login: Login) {
        let Some(user) = login.user.strip_prefix('y') else {
            return self.note("Yeni şifre yazılacak alan bulunamadı", 5);
        };
        login.user = user.trim().to_string();
        // Var olan hesabın şifresi, site değişikliği kabul etmeden ezilmesin: sorulur
        let changes = self.quiet_book().is_some_and(|book| {
            let known = book.of(&login.site);
            known.iter().any(|old| old.user == login.user) || (login.user.is_empty() && !known.is_empty())
        });
        if changes {
            return self.ask_to_save(login);
        }
        if self.change_book(|book| book.put(login)).is_some() {
            self.note("Güçlü şifre yazıldı ve kaydedildi", 6);
        }
    }

    /// `--durum` için: görünen listenin yeri
    pub fn suggestion_state(&self) -> Value {
        self.suggest.as_ref().filter(|s| s.shown.is_some() && s.ready).map_or(Value::Null, |s| json!(s.place))
    }

    #[cfg(not(windows))]
    pub fn suggestion_view(&self) -> Option<&WebView> {
        self.suggest.as_ref().map(|s| &s.view)
    }
}

fn rect([x, y, width, height]: [f64; 4]) -> Rect {
    Rect { position: LogicalPosition::new(x, y).into(), size: LogicalSize::new(width, height).into() }
}

#[cfg(test)]
mod tests {
    use super::placed;

    #[test]
    fn list_stays_inside_the_page() {
        let page = [0.0, 44.0, 1000.0, 700.0];
        assert_eq!(placed(page, [300.0, 200.0, 280.0, 36.0], 130.0), Some([300.0, 239.0, 280.0, 130.0]));
        // Altta yer yoksa üste, sağda taşarsa sola
        assert_eq!(placed(page, [900.0, 690.0, 400.0, 36.0], 130.0), Some([656.0, 557.0, 340.0, 130.0]));
        // Sayfanın uydurduğu yer dışarı çıkaramaz
        for field in [[-5000.0, -5000.0, 100.0, 10.0], [90_000.0, 90_000.0, 90_000.0, 90_000.0]] {
            let [x, y, width, height] = placed(page, field, 130.0).unwrap();
            assert!(x >= 0.0 && x + width <= 1000.0 && y >= 44.0 && y + height <= 744.0, "{field:?}");
        }
        assert_eq!(placed([0.0, 44.0, 100.0, 700.0], [0.0, 0.0, 50.0, 20.0], 130.0), None);
        assert_eq!(placed([0.0, 44.0, 900.0, 90.0], [0.0, 50.0, 50.0, 20.0], 130.0), None);
    }
}
