//! Uygulamanın durumu ve sekmelerin yaşam döngüsü (aç, uyut, uyandır, kapat).
//!
//! GTK geri çağrıları iç içe gelebilir (bir sekmeyi kapatmak başka birini seçtirir).
//! Bu yüzden tek kural var: bir `RefCell` ödünç alınmışken GTK/WebKit çağrılmaz.

use super::ffi::*;
use crate::store::{self, Page, Paths, Settings};
use crate::users::Users;
use crate::watch::{self, Watch};
use super::{api, start, ui, web};
use crate::{address, ram, sleep};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Pencerenin parçaları. Pencere kurulana kadar hepsi null.
#[derive(Clone, Copy)]
pub struct Ui {
    pub window: P,
    pub toolbar: P,
    pub back: P,
    pub forward: P,
    pub entry: P,
    pub suggestions: P,
    pub ram: P,
    pub menu: P,
    /// Sekme başlıkları: üstte adres çubuğunun yanında ya da solda. Sayfaları boştur
    pub notebook: P,
    /// Sekmelerin içeriği; `notebook` ne gösteriyorsa onu gösterir
    pub content: P,
    /// `notebook`u taşıyan kaydırılabilir alan
    pub strip: P,
    /// Başlık çubuğunda adres ve sekmelerin satırı
    pub title_row: P,
    /// Pencerenin gövdesi: soldaki sekmeler, içerik, notlar
    pub row: P,
    pub side: P,
    pub notes: P,
    pub find_bar: P,
    pub find_entry: P,
    pub status: P,
}

#[derive(Clone)]
pub struct Tab {
    pub id: u64,
    /// Kimin çerezleri ve site verileriyle açık (bkz. `users`)
    pub user: u32,
    /// Sekmenin defterdeki kutusu; sekme yaşadıkça değişmez
    pub page: P,
    /// Başlık şeridindeki boş yeri
    pub slot: P,
    pub label: P,
    pub icon: P,
    /// Sitenin kendi simgesi geldi mi
    pub has_icon: bool,
    pub label_box: P,
    /// Başlığın içindekiler: simge, yazı, kullanıcı, kapatma düğmesi
    pub label_row: P,
    /// Kullanıcının adı; asıl kullanıcıda gizli
    pub badge: P,
    pub close: P,
    /// Sayfa. Uyuyan ve boş sekmede null
    pub view: P,
    /// Yerel ekran (başlangıç ya da API istemcisi), yoksa null
    pub native: P,
    pub url: String,
    pub title: String,
    /// Yardım ya da sayfa kaynağı: sayfa yerine gösterilen düz yazı
    pub text: Rc<str>,
    pub zoom: f64,
    /// Uyurken geçmişi ve kaydırma konumunu tutan GBytes, yoksa null
    pub state: P,
    pub last_used: u64,
    pub created: u64,
    /// Bu sekmeyi açan sekme (window.open), yoksa 0
    pub opener: u64,
    pub dirty: bool,
    pub keep_awake: bool,
    /// Tam ekrana geçer geçmez arkada kaldı (bkz. `App::end_waiting`)
    pub frame_due: bool,
    pub js: bool,
    pub images: bool,
    pub blocker: bool,
    pub mobile: bool,
    /// Koyu renge çevrilmiş sayfa
    pub night: bool,
    /// Sayfa genişliği; 0 = pencere kadar
    pub width: i32,
}

pub struct Closed {
    pub user: u32,
    pub url: String,
    pub title: String,
    pub state: P,
}

/// Ayağa kalkması beklenen yerel sunucu
#[derive(Clone)]
pub struct Waiting {
    pub tab: u64,
    pub url: String,
    pub port: u16,
}

pub struct App {
    pub gtk: P,
    pub private: bool,
    pub settings: Settings,
    pub paths: Paths,
    pub ui: Cell<Ui>,
    pub users: RefCell<Users>,
    /// Kullanıcı başına bir WebKit bağlamı; ilk sayfasıyla kurulur
    pub contexts: RefCell<Vec<(u32, P)>>,
    pub filter: Cell<P>,
    pub tabs: RefCell<Vec<Tab>>,
    pub active: Cell<u64>,
    pub next_id: Cell<u64>,
    pub closed: RefCell<Vec<Closed>>,
    pub waiting: RefCell<Vec<Waiting>>,
    pub watching: RefCell<Option<Watch>>,
    http: Cell<P>,
    pub bookmarks: RefCell<Vec<Page>>,
    pub history: RefCell<Vec<Page>>,
    pub history_changed: Cell<bool>,
    pub saved_session: RefCell<String>,
    /// Not defterinin dosyadan okunan ya da dosyaya yazılan son hâli
    pub saved_notes: RefCell<String>,
    pub status_until: Cell<u64>,
    pub quitting: Cell<bool>,
    /// Tam ekrandaki sayfa, yoksa null
    pub full: Cell<P>,
    /// Tam ekrana en son geçen sayfa ve geçtiği saniye
    pub entered_full: Cell<(P, u64)>,
    /// En son çöken etkin sayfa: (sekme, saniye)
    pub crash: Cell<(u64, u64)>,
    /// Adres ve sekmelere ayrılan genişlik
    pub title_width: Cell<i32>,
    /// Oturum yüklenirken GTK'nın kendi seçtiği sekmeler uyandırılmaz
    pub restoring: Cell<bool>,
}

/// Geri çağrılara verilen işaretçiden uygulamaya döner.
pub fn app<'a>(data: P) -> &'a App {
    // main() bu kutuyu süreç bitene kadar serbest bırakmaz.
    unsafe { &*(data as *const App) }
}

pub fn now() -> u64 {
    unsafe { g_get_monotonic_time() as u64 / 1_000_000 }
}

impl App {
    pub fn new(gtk: P, private: bool, settings: Settings, paths: Paths) -> App {
        let (bookmarks, history) = if private {
            (store::parse_pages(&store::load(&paths.bookmarks())), Vec::new())
        } else {
            (
                store::parse_pages(&store::load(&paths.bookmarks())),
                store::parse_pages(&store::load(&paths.history())),
            )
        };
        App {
            gtk,
            private,
            settings,
            users: RefCell::new(Users::parse(&store::load(&paths.users()))),
            paths,
            ui: Cell::new(Ui {
                window: NULL,
                toolbar: NULL,
                back: NULL,
                forward: NULL,
                entry: NULL,
                suggestions: NULL,
                ram: NULL,
                menu: NULL,
                notebook: NULL,
                content: NULL,
                strip: NULL,
                title_row: NULL,
                row: NULL,
                side: NULL,
                notes: NULL,
                find_bar: NULL,
                find_entry: NULL,
                status: NULL,
            }),
            contexts: RefCell::new(Vec::new()),
            filter: Cell::new(NULL),
            tabs: RefCell::new(Vec::new()),
            active: Cell::new(0),
            next_id: Cell::new(1),
            closed: RefCell::new(Vec::new()),
            waiting: RefCell::new(Vec::new()),
            watching: RefCell::new(None),
            http: Cell::new(NULL),
            bookmarks: RefCell::new(bookmarks),
            history: RefCell::new(history),
            history_changed: Cell::new(false),
            saved_session: RefCell::new(String::new()),
            saved_notes: RefCell::new(String::new()),
            status_until: Cell::new(0),
            quitting: Cell::new(false),
            full: Cell::new(NULL),
            entered_full: Cell::new((NULL, 0)),
            crash: Cell::new((0, 0)),
            title_width: Cell::new(900),
            restoring: Cell::new(false),
        }
    }

    pub fn data(&self) -> P {
        self as *const App as P
    }

    // --- Sekme arama. Hepsi kopya verir, ödünç alma dışarı sızmaz. ---

    pub fn tab(&self, id: u64) -> Option<Tab> {
        self.tabs.borrow().iter().find(|t| t.id == id).cloned()
    }

    pub fn active_tab(&self) -> Option<Tab> {
        self.tab(self.active.get())
    }

    pub fn active_view(&self) -> P {
        match self.active_tab() {
            Some(tab) => tab.view,
            None => NULL,
        }
    }

    pub fn tab_of_view(&self, view: P) -> Option<Tab> {
        if view.is_null() {
            return None;
        }
        self.tabs.borrow().iter().find(|t| t.view == view).cloned()
    }

    pub fn tab_of_page(&self, page: P) -> Option<Tab> {
        self.tabs.borrow().iter().find(|t| t.slot == page).cloned()
    }

    /// Sekmenin saklanan alanlarını değiştirir. `change` içinde GTK çağrılmamalı.
    pub fn change<F: FnOnce(&mut Tab)>(&self, id: u64, change: F) {
        if let Some(tab) = self.tabs.borrow_mut().iter_mut().find(|t| t.id == id) {
            change(tab);
        }
    }

    // --- Yaşam döngüsü ---

    /// Sekmeyi listeye ve deftere ekler; içeriğini oluşturmaz.
    fn add_tab(&self, user: u32, url: &str, title: &str, state: P, opener: u64, at_end: bool) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let notebook = self.ui.get().notebook;
        let label = ui::tab_label(self);
        let position = if at_end {
            -1
        } else {
            unsafe { gtk_notebook_get_current_page(notebook) + 1 }
        };
        let page = unsafe { gtk_box_new(1, 0) };
        let slot = unsafe { gtk_box_new(1, 0) };
        self.tabs.borrow_mut().push(Tab {
            id,
            user,
            page,
            slot,
            label: label.text,
            icon: label.icon,
            has_icon: false,
            label_box: label.outer,
            label_row: label.row,
            badge: label.badge,
            close: label.close,
            view: NULL,
            native: NULL,
            url: url.to_string(),
            title: title.to_string(),
            text: Rc::from(""),
            zoom: 1.0,
            state,
            last_used: now(),
            created: now(),
            opener,
            dirty: false,
            keep_awake: false,
            frame_due: false,
            js: true,
            images: true,
            blocker: self.settings.blocker,
            mobile: false,
            night: false,
            width: 0,
        });
        ui::refresh_label(self, id);
        unsafe {
            gtk_widget_show_all(page);
            gtk_widget_show_all(slot);
            gtk_notebook_insert_page(self.ui.get().content, page, NULL, -1);
            gtk_notebook_insert_page(notebook, slot, label.outer, position);
            gtk_notebook_set_tab_reorderable(notebook, slot, 1);
        }
        ui::fit_tabs(self);
        id
    }

    /// Asıl kullanıcının yeni sekmesi.
    pub fn open(&self, url: &str, foreground: bool) -> u64 {
        self.open_for(0, url, foreground)
    }

    /// Düz yazıyı yeni sekmede gösterir.
    pub fn show_text(&self, title: &str, text: &str) {
        let id = self.add_tab(0, "about:blank", title, NULL, 0, false);
        self.change(id, |t| t.text = Rc::from(text));
        self.select(id);
    }

    pub fn open_for(&self, user: u32, url: &str, foreground: bool) -> u64 {
        let id = self.add_tab(user, url, "", NULL, 0, false);
        if foreground {
            self.select(id);
        } else if self.settings.load_in_background {
            self.wake(id);
        }
        id
    }

    /// Kayıtlı oturumdaki sekmeyi uykuda açar.
    pub fn open_asleep(&self, user: u32, url: &str, title: &str) -> u64 {
        self.add_tab(user, url, title, NULL, 0, true)
    }

    /// Bir sayfanın `window.open` ile istediği sekme. Görünümü hemen gerekir.
    pub fn open_related(&self, opener: &Tab) -> P {
        let id = self.add_tab(opener.user, "", "", NULL, opener.id, false);
        let view = web::create_view(self, id, opener.view);
        self.select(id);
        view
    }

    pub fn select(&self, id: u64) {
        if let Some(tab) = self.tab(id) {
            let notebook = self.ui.get().notebook;
            unsafe { gtk_notebook_set_current_page(notebook, gtk_notebook_page_num(notebook, tab.slot)) };
            // Zaten seçiliyse GTK haber vermez
            if self.active.get() != id {
                self.activated(id);
            }
        }
    }

    /// Ekrandaki sekme değişti.
    pub fn activated(&self, id: u64) {
        let previous = self.active.get();
        if self.tab(previous).is_some_and(|t| self.just_entered_full(t.view)) {
            self.change(previous, |t| t.frame_due = true);
        }
        // Tam ekrandaki sayfa arkada kalırsa araç çubuğu da onunla gizli kalırdı
        web::leave_fullscreen(self.full.get());
        self.change(previous, |t| t.last_used = now());
        self.active.set(id);
        self.change(id, |t| t.last_used = now());
        if let Some(tab) = self.tab(id) {
            let content = self.ui.get().content;
            unsafe { gtk_notebook_set_current_page(content, gtk_notebook_page_num(content, tab.page)) };
        }
        ui::fit_tabs(self);
        self.wake(id);
        ui::hide_find(self);
        ui::refresh_toolbar(self, true);
        if let Some(tab) = self.tab(id) {
            if tab.url == address::API_PAGE && !tab.native.is_null() {
                api::focus(tab.native);
            } else {
                unsafe { gtk_widget_grab_focus(if tab.view.is_null() { self.ui.get().entry } else { tab.view }) };
            }
        }
    }

    /// Uyuyan sekmeyi kaldığı yerden açar; adresi yoksa başlangıç ekranını gösterir.
    pub fn wake(&self, id: u64) {
        let Some(tab) = self.tab(id) else { return };
        if !tab.view.is_null() {
            return;
        }
        if address::is_native(&tab.url) {
            if tab.native.is_null() {
                let screen = if tab.url.is_empty() { start::build(self) } else { api::build(self) };
                self.change(id, |t| t.native = screen);
                unsafe {
                    gtk_box_pack_start(tab.page, screen, 1, 1, 0);
                    gtk_widget_show_all(screen);
                }
            }
            return;
        }
        let view = web::create_view(self, id, NULL);
        if !tab.text.is_empty() {
            unsafe { webkit_web_view_load_plain_text(view, c(&tab.text).as_ptr()) };
            return ui::refresh_label(self, id);
        }
        let mut restored = false;
        if !tab.state.is_null() {
            self.change(id, |t| t.state = NULL);
            restored = web::restore_state(view, tab.state);
            unsafe { g_bytes_unref(tab.state) };
        }
        if !restored {
            unsafe { webkit_web_view_load_uri(view, c(&tab.url).as_ptr()) };
        }
        ui::refresh_label(self, id);
    }

    /// Arkadaki sayfayı bellekten tamamen atar.
    pub fn sleep(&self, id: u64) {
        if id != self.active.get() {
            self.drop_view(id);
        }
    }

    fn just_entered_full(&self, view: P) -> bool {
        let (last, when) = self.entered_full.get();
        !view.is_null() && view == last && now() - when < 5
    }

    /// Yok edilecek görünümü hazırlar. Tam ekrana geçerken motor sayfadan bir kare bekler; görünüm o kare gelmeden
    /// yok edilirse WebKitGTK programla birlikte çöker. Süreci bitirmek beklediğini iptal eder.
    fn end_waiting(&self, tab: &Tab) {
        if !tab.view.is_null() && (tab.frame_due || self.just_entered_full(tab.view)) {
            unsafe { webkit_web_view_terminate_web_process(tab.view) };
        }
    }

    /// Görünümü yok eder. Sayfanın geçmişi, konumu ve adresi kalır; `wake` geri getirir.
    pub fn drop_view(&self, id: u64) {
        let Some(tab) = self.tab(id) else { return };
        if tab.view.is_null() || tab.url.is_empty() {
            return;
        }
        let state = if tab.text.is_empty() { web::save_state(tab.view) } else { NULL };
        self.change(id, |t| {
            t.view = NULL;
            t.state = state;
            t.dirty = false;
            t.frame_due = false;
        });
        self.end_waiting(&tab);
        unsafe {
            if !tab.state.is_null() {
                g_bytes_unref(tab.state);
            }
            gtk_widget_destroy(tab.view);
        }
        ui::refresh_label(self, id);
    }

    /// Adresi bu sekmede açar.
    pub fn load(&self, id: u64, url: &str) {
        let Some(tab) = self.tab(id) else { return };
        if address::is_native(url) && !tab.view.is_null() {
            self.open(url, true);
            return;
        }
        self.waiting.borrow_mut().retain(|w| w.tab != id);
        self.change(id, |t| {
            t.url = url.to_string();
            t.native = NULL;
            t.text = Rc::from("");
        });
        if !tab.native.is_null() {
            unsafe { gtk_widget_destroy(tab.native) };
        }
        if tab.view.is_null() {
            self.wake(id);
        } else {
            unsafe { webkit_web_view_load_uri(tab.view, c(url).as_ptr()) };
        }
        ui::refresh_label(self, id);
        if id == self.active.get() && !self.active_view().is_null() {
            unsafe { gtk_widget_grab_focus(self.active_view()) };
        }
    }

    pub fn close(&self, id: u64) {
        let Some(tab) = self.tab(id) else { return };
        let state = if tab.view.is_null() { tab.state } else { web::save_state(tab.view) };
        if !address::is_native(&tab.url) && tab.text.is_empty() && !self.private {
            let mut closed = self.closed.borrow_mut();
            closed.push(Closed { user: tab.user, url: tab.url.clone(), title: tab.title.clone(), state });
            if closed.len() > 20 {
                let oldest = closed.remove(0);
                if !oldest.state.is_null() {
                    unsafe { g_bytes_unref(oldest.state) };
                }
            }
        } else if !state.is_null() {
            unsafe { g_bytes_unref(state) };
        }
        self.tabs.borrow_mut().retain(|t| t.id != id);
        self.waiting.borrow_mut().retain(|w| w.tab != id);
        if self.tabs.borrow().is_empty() {
            self.quit();
            return;
        }
        web::lost_fullscreen(self, tab.view);
        self.end_waiting(&tab);
        let notebook = self.ui.get().notebook;
        let content = self.ui.get().content;
        unsafe {
            // Önce başlık: komşu sekme seçilip içeriği gösterilsin
            gtk_notebook_remove_page(notebook, gtk_notebook_page_num(notebook, tab.slot));
            gtk_notebook_remove_page(content, gtk_notebook_page_num(content, tab.page));
        }
        ui::fit_tabs(self);
    }

    pub fn reopen_closed(&self) {
        let last = self.closed.borrow_mut().pop();
        if let Some(closed) = last {
            let id = self.add_tab(closed.user, &closed.url, &closed.title, closed.state, 0, false);
            self.select(id);
        }
    }

    /// Silinen kullanıcının kapattığı sekmeler geri açılamaz.
    pub fn forget_closed(&self, user: u32) {
        let (gone, kept) = self.closed.take().into_iter().partition(|c| c.user == user);
        self.closed.replace(kept);
        let gone: Vec<Closed> = gone;
        for state in gone.iter().map(|c| c.state).filter(|state| !state.is_null()) {
            unsafe { g_bytes_unref(state) };
        }
    }

    pub fn quit(&self) {
        if self.quitting.get() {
            return;
        }
        self.save();
        self.quitting.set(true);
        unsafe {
            gtk_widget_hide(self.ui.get().window);
            g_application_quit(self.gtk);
        }
    }

    // --- RAM ---

    fn is_busy(&self, tab: &Tab, all: &[Tab]) -> bool {
        if tab.view.is_null() {
            return false;
        }
        // Açtığı pencere (ör. "Google ile giriş") hâlâ yeniyse sonucunu bekliyor olabilir
        let has_child = all
            .iter()
            .any(|t| t.opener == tab.id && !t.view.is_null() && now() - t.created < 600);
        tab.dirty
            || tab.keep_awake
            || has_child
            || unsafe {
                webkit_web_view_is_playing_audio(tab.view) != 0
                    || !webkit_web_inspector_get_web_view(webkit_web_view_get_inspector(tab.view)).is_null()
            }
    }

    /// Bütün arka plan sekmelerini uyutur; meşgul olanlara dokunmaz.
    pub fn sleep_others(&self) -> usize {
        let limits = sleep::Limits { max_awake: 0, idle_secs: 0, ram_mb: 0 };
        ui::measure_soon(self);
        self.sleep_by(limits, 0)
    }

    fn sleep_by(&self, limits: sleep::Limits, used_mb: u64) -> usize {
        let tabs = self.tabs.borrow().clone();
        let mut states = Vec::new();
        for tab in &tabs {
            states.push(sleep::TabState {
                id: tab.id,
                awake: !tab.view.is_null() && !tab.url.is_empty(),
                active: tab.id == self.active.get(),
                busy: self.is_busy(tab, &tabs),
                last_used: tab.last_used,
            });
        }
        let chosen = sleep::choose(&states, limits, now(), used_mb);
        for id in &chosen {
            self.sleep(*id);
        }
        chosen.len()
    }

    /// 10 saniyede bir: belleği ölç, gerekiyorsa sekme uyut, değişenleri kaydet.
    pub fn tick(&self) {
        let used = ram::total_mb(&ram::measure(std::process::id()));
        ui::show_ram(self, used);
        self.sleep_by(self.settings.limits, used);
        self.save();
    }

    /// API istemcisinin HTTP oturumu; ilk istekte kurulur.
    pub fn http(&self) -> P {
        if self.http.get().is_null() {
            self.http.set(unsafe { soup_session_new() });
        }
        self.http.get()
    }

    // --- Kayıt ---

    pub fn save(&self) {
        if self.quitting.get() {
            return;
        }
        ui::save_notes(self);
        if self.private {
            return;
        }
        if self.history_changed.replace(false) {
            let text = store::format_pages(&self.history.borrow());
            store::save_quick(&self.paths.history(), &text);
        }
        let session = self.session_text();
        if *self.saved_session.borrow() != session {
            store::save_quick(&self.paths.session(), &session);
            *self.saved_session.borrow_mut() = session;
        }
    }

    /// Sekmeler defterdeki sırayla; açık olanın adresi `*` ile başlar.
    fn session_text(&self) -> String {
        let notebook = self.ui.get().notebook;
        let mut pages = Vec::new();
        let count = unsafe { gtk_notebook_get_n_pages(notebook) };
        for i in 0..count {
            let page = unsafe { gtk_notebook_get_nth_page(notebook, i) };
            let Some(tab) = self.tab_of_page(page) else { continue };
            if tab.url.is_empty() || !tab.text.is_empty() {
                continue;
            }
            let mark = if tab.id == self.active.get() { "*" } else { "" };
            let user = if tab.user == 0 { String::new() } else { tab.user.to_string() };
            pages.push(Page { extra: user, ..Page::new(&format!("{mark}{}", tab.url), &tab.title) });
        }
        store::format_pages(&pages)
    }

    pub fn restore_session(&self) {
        let mut active = 0;
        self.restoring.set(true);
        for page in store::parse_pages(&store::load(&self.paths.session())) {
            let (url, was_active) = match page.url.strip_prefix('*') {
                Some(url) => (url.to_string(), true),
                None => (page.url.clone(), false),
            };
            let user = self.users.borrow_mut().settle(page.extra.parse::<u32>().unwrap_or(0));
            let id = self.open_asleep(user, &url, &page.title);
            if was_active || active == 0 {
                active = id;
            }
        }
        self.restoring.set(false);
        if let Some(tab) = self.tab(active) {
            let notebook = self.ui.get().notebook;
            unsafe { gtk_notebook_set_current_page(notebook, gtk_notebook_page_num(notebook, tab.slot)) };
            if self.active.get() != active {
                self.activated(active);
            }
        }
    }

    pub fn toggle_bookmark(&self) {
        let Some(tab) = self.active_tab() else { return };
        if address::is_native(&tab.url) {
            return;
        }
        let page = Page::new(&tab.url, &tab.title);
        let added = store::change_bookmarks(&self.paths.bookmarks(), &mut self.bookmarks.borrow_mut(), |all| store::toggle(all, page));
        ui::status(self, if added { "Yer imlerine eklendi" } else { "Yer iminden çıkarıldı" }, 3);
    }

    // --- Yerel sunucu bekleme ---

    /// Kapalı bir yerel sunucuya gidildi: ayağa kalkınca kendiliğinden yükle.
    pub fn wait_for_server(&self, id: u64, url: &str) -> bool {
        let Some(port) = address::port_of(url) else { return false };
        let first = self.waiting.borrow().is_empty();
        self.waiting.borrow_mut().retain(|w| w.tab != id);
        self.waiting.borrow_mut().push(Waiting { tab: id, url: url.to_string(), port });
        if first {
            unsafe { g_timeout_add_seconds(1, on_wait, self.data()) };
        }
        ui::status(self, &format!("localhost:{port} kapalı. Sunucu açılınca sayfa kendiliğinden yüklenecek."), 15);
        true
    }
}

extern "C" fn on_wait(data: P) -> i32 {
    let app = app(data);
    let waiting = app.waiting.borrow().clone();
    for item in waiting {
        if ram::is_listening(item.port) {
            app.load(item.tab, &item.url);
        }
    }
    if app.waiting.borrow().is_empty() { 0 } else { 1 }
}

impl App {
    /// Klasörü izlemeye başlar; zaten izleniyorsa bırakır. Sonuç: izleniyor mu?
    pub fn toggle_watch(&self, tab: u64, directory: std::path::PathBuf) -> bool {
        let running = self.watching.borrow().is_some();
        if running {
            *self.watching.borrow_mut() = None;
            return false;
        }
        let mark = Some(watch::mark(&directory));
        *self.watching.borrow_mut() = Some(Watch { tab, directory, mark });
        unsafe { g_timeout_add_seconds(1, on_watch, self.data()) };
        true
    }
}

extern "C" fn on_watch(data: P) -> i32 {
    let app = app(data);
    let watching = app.watching.borrow().clone();
    let Some(watching) = watching else { return 0 };
    let Some(tab) = app.tab(watching.tab) else {
        *app.watching.borrow_mut() = None;
        return 0;
    };
    let mark = Some(watch::mark(&watching.directory));
    if mark != watching.mark {
        *app.watching.borrow_mut() = Some(Watch { mark, ..watching });
        if !tab.view.is_null() {
            unsafe { webkit_web_view_reload_bypass_cache(tab.view) };
        }
    }
    1
}

/// `action`'ı, içinde bulunduğumuz olay bittikten sonra çalıştırır.
pub fn defer(app: &App, text: &str, action: fn(&App, &str)) {
    let job: Box<(P, String, fn(&App, &str))> = Box::new((app.data(), text.to_string(), action));
    unsafe { g_idle_add(on_defer, Box::into_raw(job) as P) };
}

extern "C" fn on_defer(data: P) -> i32 {
    let job = unsafe { Box::from_raw(data as *mut (P, String, fn(&App, &str))) };
    (job.2)(app(job.0), &job.1);
    0
}

/// İçinde bulunduğumuz olay bittikten sonra sekmeyi kapatır.
pub fn close_later(app: &App, id: u64) {
    defer(app, &id.to_string(), |app, id| app.close(id.parse::<u64>().unwrap_or(0)));
}
