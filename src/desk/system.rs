//! İşletim sistemine sorulanlar: bellek, açık portlar, başka uygulamada açma, tek pencere.

use crate::store::{self, Paths};
use std::hash::{BuildHasher, Hasher};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::Duration;

/// Bir sürecin belleği kimin
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)] // her sistem hepsini ayırt edemez
pub enum Owner {
    /// Programın kendisi ve arayüzü
    Ours,
    /// Bu sekmenin sayfası
    Tab(u64),
    /// Sayfanın içine başka siteden gömülen çerçeve
    Frame(String),
    Engine,
    Drawing,
    Network,
    /// Hangisi olduğu öğrenilemeyen sayfalar
    Pages,
}

/// Bellek dökümünde bir satır
#[derive(Debug, PartialEq)]
pub struct Share {
    pub name: String,
    pub kb: u64,
    /// site, tuy, motor, diger
    pub kind: &'static str,
    /// Sitenin sekmesi, yoksa 0
    pub tab: u64,
}

/// Süreçleri sahibine göre toplar, çoktan aza sıralar. `site`: sekmenin alan adı
pub fn shares(found: Vec<(Owner, u64)>, site: impl Fn(u64) -> String) -> Vec<Share> {
    let mut all: Vec<Share> = Vec::new();
    for (owner, kb) in found {
        let (name, kind, tab) = match owner {
            Owner::Ours => ("Tüy".to_string(), "tuy", 0),
            Owner::Tab(id) => (site(id), "site", id),
            Owner::Frame(host) => (format!("{host} (çerçeve)"), "diger", 0),
            Owner::Engine => ("Motor".to_string(), "motor", 0),
            Owner::Drawing => ("Çizim".to_string(), "diger", 0),
            Owner::Network => ("Ağ ve depo".to_string(), "diger", 0),
            Owner::Pages => ("Sayfalar".to_string(), "diger", 0),
        };
        match all.iter_mut().find(|share| share.name == name && share.tab == tab) {
            Some(share) => share.kb += kb,
            None => all.push(Share { name, kb, kind, tab }),
        }
    }
    all.sort_by_key(|share| std::cmp::Reverse(share.kb));
    all
}

/// WebView2'nin bildirdiği süreç: türü ve içindeki çerçeveler (sayfanın kendisi mi, adresi)
#[cfg(any(windows, test))]
pub struct Known {
    pub pid: u32,
    /// Sayfa süreci değilse sahibi bellidir
    pub owner: Option<Owner>,
    pub frames: Vec<(bool, String)>,
}

/// `tabs`: uyanık sekmeler ve adresleri
#[cfg(any(windows, test))]
pub fn owner(known: &[Known], pid: u32, tabs: &[(u64, &str)]) -> Owner {
    use crate::address::host_of;
    if pid == std::process::id() {
        return Owner::Ours;
    }
    let Some(process) = known.iter().find(|process| process.pid == pid) else { return Owner::Engine };
    if let Some(owner) = &process.owner {
        return owner.clone();
    }
    let main = || process.frames.iter().filter(|(main, _)| *main).map(|(_, url)| url.as_str());
    if main().any(|url| url.starts_with("tuy:") || url.starts_with("http://tuy.")) {
        return Owner::Ours;
    }
    let whole = |url: &str| url.split('#').next().unwrap_or("").to_string();
    let same = main().find_map(|url| tabs.iter().find(|(_, open)| whole(open) == whole(url)));
    let near = || main().find_map(|url| tabs.iter().find(|(_, open)| host_of(open) == host_of(url)));
    match (same.or_else(near), process.frames.iter().find(|(_, url)| !host_of(url).is_empty())) {
        (Some((id, _)), _) => Owner::Tab(*id),
        (None, Some((_, url))) => Owner::Frame(host_of(url).to_string()),
        (None, None) => Owner::Engine,
    }
}

pub use platform::{measure, open_external, reveal};

/// macOS'in kendi ekran büyüteci.
#[cfg(target_os = "macos")]
pub fn pick_color(done: impl Fn(Result<[u8; 3], String>) + 'static) {
    use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
    let chosen = block2::RcBlock::new(move |color: *mut NSColor| {
        let color = unsafe { color.as_ref() }.and_then(|color| color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()));
        let byte = |part: f64| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
        done(match color {
            Some(color) => Ok([byte(color.redComponent()), byte(color.greenComponent()), byte(color.blueComponent())]),
            None => Err("Renk seçmekten vazgeçildi".to_string()),
        });
    });
    unsafe { NSColorSampler::new().showSamplerWithSelectionHandler(&chosen) };
}

/// Fare düğmesi şu anda basılı mı. Düğmeleri yer değiştirmiş farede sol tık sağdaki düğmedir.
#[cfg(windows)]
pub fn button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    [VK_LBUTTON, VK_RBUTTON].iter().any(|key| unsafe { GetAsyncKeyState(key.0 as i32) } < 0)
}

#[cfg(not(windows))]
pub fn button_down() -> bool {
    true
}

/// Bir sonraki tıklamanın altındaki renk. Tıklama hiçbir pencereye geçmez; Esc, sağ tık ve 30 saniye vazgeçirir.
/// Fare kancası kendi iş parçacığında durur ve seçim bitince kaldırılır.
#[cfg(windows)]
pub fn pick_color(done: impl Fn(Result<[u8; 3], String>) + Send + 'static) {
    use std::cell::Cell;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;
    use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, MSG, MSLLHOOKSTRUCT, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, SetWindowsHookExW,
        UnhookWindowsHookEx, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
    };

    #[derive(Clone, Copy, PartialEq)]
    enum Click {
        Waiting,
        Down(Option<POINT>),
        Up(Option<POINT>),
    }
    thread_local!(static CLICK: Cell<Click> = const { Cell::new(Click::Waiting) });
    static OPEN: AtomicBool = AtomicBool::new(false);

    unsafe extern "system" fn hook(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
        if code >= 0 {
            let next = match (message.0 as u32, CLICK.get()) {
                (WM_LBUTTONDOWN, Click::Waiting) => Some(Click::Down(Some(unsafe { (*(data.0 as *const MSLLHOOKSTRUCT)).pt }))),
                (WM_RBUTTONDOWN, Click::Waiting) => Some(Click::Down(None)),
                (WM_LBUTTONUP | WM_RBUTTONUP, Click::Down(point)) => Some(Click::Up(point)),
                _ => None,
            };
            if let Some(next) = next {
                CLICK.set(next);
                return LRESULT(1);
            }
        }
        unsafe { CallNextHookEx(None, code, message, data) }
    }

    fn wait_for_click() -> Result<[u8; 3], String> {
        let given_up = || Err("Renk seçmekten vazgeçildi".to_string());
        let hook = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(hook), None, 0) }.map_err(|error| format!("Renk alınamadı: {error}"))?;
        let started = Instant::now();
        let point = loop {
            let mut message = MSG::default();
            unsafe {
                MsgWaitForMultipleObjects(None, false, 50, QS_ALLINPUT);
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {}
            }
            match CLICK.get() {
                Click::Up(point) => break point,
                Click::Waiting if unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0 => break None,
                _ if started.elapsed() > Duration::from_secs(30) => break None,
                _ => {}
            }
        };
        let _ = unsafe { UnhookWindowsHookEx(hook) };
        let Some(point) = point else { return given_up() };
        let color = unsafe {
            let screen = GetDC(None);
            let color = GetPixel(screen, point.x, point.y).0;
            ReleaseDC(None, screen);
            color
        };
        // CLR_INVALID: nokta hiçbir ekranda değil
        if color == u32::MAX { Err("Renk alınamadı".to_string()) } else { Ok([color as u8, (color >> 8) as u8, (color >> 16) as u8]) }
    }

    if !OPEN.swap(true, Ordering::SeqCst) {
        std::thread::spawn(move || {
            let answer = wait_for_click();
            OPEN.store(false, Ordering::SeqCst);
            done(answer);
        });
    }
}

pub fn is_listening(port: u16) -> bool {
    platform::is_listening(port)
}

/// Kapı yalnızca IPv4 adreslerde mi dinleniyor?
#[cfg(windows)]
pub fn only_ipv4(port: u16) -> bool {
    platform::only_ipv4(port)
}

/// Yazılımcının başlattığı sunucular: (port, program). Sistem hizmetleri elenir.
pub fn dev_servers() -> Vec<(u16, String)> {
    // Veritabanları ve benzerleri: tarayıcıda açılacak bir şey göstermezler
    const NOT_HTTP: &[u16] = &[1433, 1521, 3306, 3389, 5040, 5357, 5432, 5671, 5672, 6379, 7680, 11211, 27017];
    const SYSTEM: &[&str] = &["svchost", "system", "lsass", "wininit", "services", "spoolsv", "rapportd", "controlce", "controlcenter", "tuy"];
    let mut found = platform::listeners();
    // 32768 ve üstü çoğunlukla geçici portlardır
    found.retain(|(port, name)| {
        *port >= 1024 && *port < 32768 && !NOT_HTTP.contains(port) && !SYSTEM.contains(&name.to_lowercase().as_str())
    });
    found.sort();
    found.dedup_by_key(|(port, _)| *port);
    found.truncate(12);
    found
}

// --- Tek pencere ---
//
// Açık olan Tüy yalnızca bu makineden erişilen bir kapı dinler. Kapının numarası ile parolası,
// yalnızca bu kullanıcının okuyabildiği veri klasöründedir.

const MESSAGE_LIMIT: u64 = 64 * 1024;

fn door(paths: &Paths) -> std::path::PathBuf {
    paths.data.join("kapi")
}

/// Çalışan pencereye satırları iletir. Çalışan yoksa `None`.
pub fn send(paths: &Paths, lines: &[String]) -> Option<String> {
    let text = store::load(&door(paths));
    let (port, token) = text.trim().split_once(' ')?;
    let port = port.parse::<u16>().ok()?;
    // Bilgisayar Tüy açıkken kapatıldıysa dosya kalır. Windows kapalı kapıya bağlanmayı uzun uzun dener
    #[cfg(windows)]
    if !platform::is_listening(port) {
        return None;
    }
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(500)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    stream.write_all(format!("{token}\n{}", lines.join("\n")).as_bytes()).ok()?;
    stream.shutdown(Shutdown::Write).ok()?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer).ok()?;
    answer.strip_prefix("tuy\n").map(|a| a.to_string())
}

/// `handle` gelen satırlarla çağrılır, döndürdüğü metin yanıt olur.
pub fn listen(paths: &Paths, handle: impl Fn(Vec<String>) -> String + Send + 'static) {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) else { return };
    let Ok(address) = listener.local_addr() else { return };
    let token = random();
    store::save_quick(&door(paths), &format!("{} {token}", address.port()));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut text = String::new();
            if (&stream).take(MESSAGE_LIMIT).read_to_string(&mut text).is_err() {
                continue;
            }
            let mut lines = text.lines().map(|l| l.to_string());
            if lines.next().as_deref() == Some(token.as_str()) {
                let answer = handle(lines.collect());
                let _ = stream.write_all(format!("tuy\n{answer}").as_bytes());
            }
        }
    });
}

pub fn close_door(paths: &Paths) {
    let _ = std::fs::remove_file(door(paths));
}

pub fn random_u32() -> u32 {
    std::collections::hash_map::RandomState::new().build_hasher().finish() as u32
}

/// Standart kitaplığın karma anahtarları işletim sisteminin rastgele kaynağından gelir.
fn random() -> String {
    let mut out = String::new();
    for _ in 0..2 {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u64(out.len() as u64);
        out.push_str(&format!("{:016x}", hasher.finish()));
    }
    out
}

// --- Windows ---

#[cfg(windows)]
mod platform {
    use super::Owner;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6TABLE_OWNER_PID, MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
    };
    use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR, w};

    /// (süreç, üst süreç, ad)
    fn processes() -> Vec<(u32, u32, String)> {
        let mut all = Vec::new();
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
            let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
            while more {
                let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                let name = name.strip_suffix(".exe").unwrap_or(&name).to_string();
                all.push((entry.th32ProcessID, entry.th32ParentProcessID, name));
                more = Process32NextW(snapshot, &mut entry).is_ok();
            }
            let _ = CloseHandle(snapshot);
        }
        all
    }

    /// Bu sürecin ve WebView2 süreçlerinin özel belleği (Görev Yöneticisi'nin gösterdiği sayı).
    pub fn measure(owner: impl Fn(u32) -> Owner) -> Vec<(Owner, u64)> {
        let all = processes();
        let mut found = Vec::new();
        let mut queue = vec![std::process::id()];
        while let Some(pid) = queue.pop() {
            for (id, parent, name) in &all {
                if *parent == pid && *id != pid && name.to_lowercase().contains("webview2") {
                    queue.push(*id);
                }
            }
            found.push((owner(pid), private_kb(pid)));
        }
        found
    }

    fn private_kb(pid: u32) -> u64 {
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return 0 };
            let bytes = private_bytes(process);
            let _ = CloseHandle(process);
            bytes / 1024
        }
    }

    unsafe fn private_bytes(process: HANDLE) -> u64 {
        // Windows 10 22H2 ve sonrası özel çalışma kümesini doğrudan verir
        let mut new = PROCESS_MEMORY_COUNTERS_EX2::default();
        let size = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
        if unsafe { GetProcessMemoryInfo(process, (&raw mut new).cast::<PROCESS_MEMORY_COUNTERS>(), size) }.is_ok() {
            return new.PrivateWorkingSetSize as u64;
        }
        let mut old = PROCESS_MEMORY_COUNTERS_EX::default();
        let size = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let _ = unsafe { GetProcessMemoryInfo(process, (&raw mut old).cast::<PROCESS_MEMORY_COUNTERS>(), size) };
        old.PrivateUsage as u64
    }

    /// Dinlenen kapılar: (port, süreç, IPv4 mü)
    fn ports() -> Vec<(u16, u32, bool)> {
        let mut found = Vec::new();
        for family in [AF_INET.0 as u32, AF_INET6.0 as u32] {
            let mut size = 0u32;
            unsafe {
                GetExtendedTcpTable(None, &mut size, false, family, TCP_TABLE_OWNER_PID_LISTENER, 0);
                // Tablo iki çağrı arasında büyüyebilir; u64 hizayı sağlar
                size += 4096;
                let mut buffer = vec![0u64; size as usize / 8 + 1];
                let table = buffer.as_mut_ptr();
                if GetExtendedTcpTable(Some(table.cast()), &mut size, false, family, TCP_TABLE_OWNER_PID_LISTENER, 0) != 0 {
                    continue;
                }
                // Port, ağ bayt sırasıyla alt 16 bittedir
                let port = |raw: u32| u16::from_be(raw as u16);
                if family == AF_INET.0 as u32 {
                    let table = table.cast::<MIB_TCPTABLE_OWNER_PID>();
                    let rows = std::slice::from_raw_parts((&raw const (*table).table).cast(), (*table).dwNumEntries as usize);
                    let rows: &[windows::Win32::NetworkManagement::IpHelper::MIB_TCPROW_OWNER_PID] = rows;
                    found.extend(rows.iter().map(|r| (port(r.dwLocalPort), r.dwOwningPid, true)));
                } else {
                    let table = table.cast::<MIB_TCP6TABLE_OWNER_PID>();
                    let rows = std::slice::from_raw_parts((&raw const (*table).table).cast(), (*table).dwNumEntries as usize);
                    let rows: &[windows::Win32::NetworkManagement::IpHelper::MIB_TCP6ROW_OWNER_PID] = rows;
                    found.extend(rows.iter().map(|r| (port(r.dwLocalPort), r.dwOwningPid, false)));
                }
            }
        }
        found
    }

    pub fn is_listening(port: u16) -> bool {
        ports().iter().any(|(p, ..)| *p == port)
    }

    pub fn only_ipv4(port: u16) -> bool {
        let own: Vec<bool> = ports().into_iter().filter(|(p, ..)| *p == port).map(|(.., v4)| v4).collect();
        !own.is_empty() && !own.contains(&false)
    }

    pub fn listeners() -> Vec<(u16, String)> {
        let all = processes();
        let name = |pid: u32| all.iter().find(|p| p.0 == pid).map(|p| p.2.clone()).unwrap_or_default();
        // Windows hizmetleri 0. oturumda, kullanıcının başlattıkları kendi oturumunda çalışır
        let service = |pid: u32| {
            let mut session = 0;
            unsafe { ProcessIdToSessionId(pid, &mut session) }.is_err() || session == 0
        };
        ports().into_iter().filter(|(_, pid, _)| !service(*pid)).map(|(port, pid, _)| (port, name(pid))).collect()
    }

    /// Dosyayı klasöründe seçili gösterir; dosya yoksa klasörü açar.
    pub fn reveal(path: &std::path::Path) {
        use std::os::windows::process::CommandExt;
        if !path.exists() {
            return path.parent().into_iter().for_each(|folder| open_external(&folder.to_string_lossy()));
        }
        // Windows'ta dosya adında çift tırnak olamaz: tırnak içine almak yeter
        let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
    }

    pub fn open_external(target: &str) {
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    }
}

// --- macOS ---

#[cfg(target_os = "macos")]
mod platform {
    use super::Owner;
    use objc2::msg_send;
    use objc2::runtime::NSObjectProtocol;
    use std::ffi::c_void;
    use wry::WebViewExtMacOS;

    unsafe extern "C" {
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut c_void) -> i32;
    }

    /// WebKit süreçleri çocuğumuz değildir (launchd açar); numaralarını görünümlerin kendisinden alırız.
    /// `views`: sekmesinin numarası (arayüzünki 0) ve görünümü
    pub fn measure(views: &[(u64, &wry::WebView)]) -> Vec<(Owner, u64)> {
        let mut pids: Vec<(i32, Owner)> = vec![(std::process::id() as i32, Owner::Ours)];
        for (tab, page) in views {
            let view = page.webview();
            unsafe {
                if view.respondsToSelector(objc2::sel!(_webProcessIdentifier)) {
                    pids.push((msg_send![&view, _webProcessIdentifier], if *tab == 0 { Owner::Ours } else { Owner::Tab(*tab) }));
                }
                if view.respondsToSelector(objc2::sel!(_gpuProcessIdentifier)) {
                    pids.push((msg_send![&view, _gpuProcessIdentifier], Owner::Drawing));
                }
                let store = view.configuration().websiteDataStore();
                if store.respondsToSelector(objc2::sel!(_networkProcessIdentifier)) {
                    pids.push((msg_send![&store, _networkProcessIdentifier], Owner::Network));
                }
            }
        }
        // Aynı süreci paylaşan görünümlerden ilki sayılır
        pids.sort_by_key(|(pid, _)| *pid);
        pids.dedup_by_key(|(pid, _)| *pid);
        pids.into_iter().filter(|(pid, _)| *pid > 0).map(|(pid, owner)| (owner, footprint(pid) / 1024)).collect()
    }

    /// Etkinlik Monitörü'nün gösterdiği "bellek" (phys_footprint).
    fn footprint(pid: i32) -> u64 {
        // rusage_info_v0: 16 bayt kimlik, sonra u64'ler; sekizincisi ri_phys_footprint
        let mut info = [0u64; 64];
        if unsafe { proc_pid_rusage(pid, 0, info.as_mut_ptr().cast()) } != 0 {
            return 0;
        }
        info[2 + 7]
    }

    pub fn is_listening(port: u16) -> bool {
        super::connects(port)
    }

    pub fn listeners() -> Vec<(u16, String)> {
        let out = std::process::Command::new("/usr/sbin/lsof").args(["-nP", "-iTCP", "-sTCP:LISTEN", "-Fcn"]).output();
        let Ok(out) = out else { return Vec::new() };
        let (mut found, mut name) = (Vec::new(), String::new());
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some(command) = line.strip_prefix('c') {
                name = command.to_string();
            } else if let Some(port) = line.strip_prefix('n').and_then(|n| n.rsplit(':').next()?.parse::<u16>().ok()) {
                found.push((port, name.clone()));
            }
        }
        found
    }

    /// Dosyayı Finder'da seçili gösterir; dosya yoksa klasörü açar.
    pub fn reveal(path: &std::path::Path) {
        if !path.exists() {
            return path.parent().into_iter().for_each(|folder| open_external(&folder.to_string_lossy()));
        }
        let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(path).spawn();
    }

    pub fn open_external(target: &str) {
        let _ = std::process::Command::new("/usr/bin/open").arg(target).spawn();
    }
}

#[cfg(not(windows))]
fn connects(port: u16) -> bool {
    let wait = Duration::from_millis(200);
    let v4 = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let v6 = std::net::SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], port));
    TcpStream::connect_timeout(&v4, wait).is_ok() || TcpStream::connect_timeout(&v6, wait).is_ok()
}

// --- Linux (yalnızca `--features masa` ile deneme) ---

#[cfg(target_os = "linux")]
mod platform {
    use super::Owner;

    /// WebKitGTK hangi sürecin hangi sayfanın olduğunu söylemez
    pub fn measure(_views: &[(u64, &wry::WebView)]) -> Vec<(Owner, u64)> {
        let owner = |name: &str| match name {
            _ if name.starts_with("WebKitWeb") => Owner::Pages,
            _ if name.starts_with("WebKitNet") => Owner::Network,
            _ => Owner::Ours,
        };
        crate::ram::measure(std::process::id()).into_iter().map(|p| (owner(&p.name), p.kb)).collect()
    }

    pub fn is_listening(port: u16) -> bool {
        super::connects(port)
    }

    pub fn listeners() -> Vec<(u16, String)> {
        crate::ram::dev_servers()
    }

    pub fn reveal(path: &std::path::Path) {
        path.parent().into_iter().for_each(|folder| open_external(&folder.to_string_lossy()));
    }

    pub fn open_external(target: &str) {
        let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_window_reaches_the_first() {
        let dir = std::env::temp_dir().join(format!("tuy-kapi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let paths = Paths { config: dir.clone(), data: dir.clone(), cache: dir.clone() };
        assert_eq!(send(&paths, &["x".to_string()]), None);
        listen(&paths, |lines| lines.join("|"));
        assert_eq!(send(&paths, &["a".to_string(), "b c".to_string()]).as_deref(), Some("a|b c"));
        // Yanlış parola yanıt almaz
        let text = store::load(&door(&paths));
        store::save(&door(&paths), &format!("{} yanlis", text.split(' ').next().unwrap()));
        assert_eq!(send(&paths, &["a".to_string()]), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn memory_is_named_after_its_site() {
        let frame = |main: bool, url: &str| (main, url.to_string());
        let known = [
            Known { pid: 1, owner: Some(Owner::Engine), frames: vec![] },
            Known { pid: 2, owner: None, frames: vec![frame(true, "http://tuy.arayuz/")] },
            Known { pid: 3, owner: None, frames: vec![frame(true, "https://a.com/x#ust")] },
            Known { pid: 4, owner: None, frames: vec![frame(true, "https://b.com/baska")] },
            Known { pid: 5, owner: None, frames: vec![frame(false, "https://reklam.com/kutu")] },
        ];
        let tabs = [(7, "https://a.com/y"), (8, "https://a.com/x"), (9, "https://b.com/")];
        let of = |pid| owner(&known, pid, &tabs);
        assert_eq!((of(1), of(2), of(3), of(4)), (Owner::Engine, Owner::Ours, Owner::Tab(8), Owner::Tab(9)));
        assert_eq!((of(5), of(6), of(std::process::id())), (Owner::Frame("reklam.com".to_string()), Owner::Engine, Owner::Ours));
    }

    #[test]
    fn shares_are_summed_and_sorted() {
        let found = vec![(Owner::Ours, 10), (Owner::Tab(3), 50), (Owner::Ours, 60), (Owner::Tab(4), 5)];
        let all = shares(found, |id| format!("site{id}"));
        let short: Vec<_> = all.iter().map(|share| (share.name.as_str(), share.kb, share.kind, share.tab)).collect();
        assert_eq!(short, [("Tüy", 70, "tuy", 0), ("site3", 50, "site", 3), ("site4", 5, "site", 4)]);
    }

    #[test]
    fn sees_a_listening_port() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_listening(port));
        drop(listener);
        assert!(!is_listening(port));
    }
}
