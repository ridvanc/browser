//! Tüy: yazılımcılar için az RAM kullanan tarayıcı.
//!
//! Dış crate yoktur: GTK 3 ve WebKitGTK'ye doğrudan C arayüzünden bağlanır (bkz. ffi.rs).

#![allow(clashing_extern_declarations)]

mod address;
mod api;
mod app;
mod blocker;
mod commands;
mod curl;
mod ffi;
mod ram;
mod sleep;
mod start;
mod store;
mod tools;
mod ui;
mod watch;
mod web;

use app::{App, app};
use ffi::*;
use std::ffi::CString;

const USAGE: &str = "Tüy: yazılımcılar için az RAM kullanan tarayıcı

Kullanım: tuy [SEÇENEK] [ADRES | DOSYA | :PORT]...

  --gizli     Geçmişsiz, çerezleri kapanınca silinen ayrı pencere
  --surum     Sürümü yaz
  --yardim    Bu metni yaz

Tüy zaten açıksa adresler açık pencerede yeni sekme olur.";

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let mut private = false;
    for argument in arguments.iter().skip(1) {
        match argument.as_str() {
            "--gizli" => private = true,
            "--surum" | "--version" => {
                println!("tuy 0.1.0");
                return;
            }
            "--yardim" | "--help" | "-h" => {
                println!("{USAGE}");
                return;
            }
            other if other.starts_with("--") => {
                eprintln!("tuy: bilinmeyen seçenek {other}\n\n{USAGE}");
                std::process::exit(2);
            }
            _ => {}
        }
    }

    let paths = store::Paths::find();
    paths.create();
    let settings = store::parse_settings(&store::load(&paths.settings()));

    if !settings.gpu {
        unsafe { g_setenv(c("WEBKIT_DISABLE_DMABUF_RENDERER").as_ptr(), c("1").as_ptr(), 0) };
        skip_gl_drivers();
    }
    // Boşalan belleğin sisteme geri verilmesi için: glibc'nin iş parçacığı başına havuzlarını sınırla
    unsafe {
        g_setenv(c("MALLOC_ARENA_MAX").as_ptr(), c("2").as_ptr(), 0);
        g_set_prgname(c("tuy").as_ptr());
    }

    // 8 = HANDLES_COMMAND_LINE, 32 = NON_UNIQUE (gizli pencere ayrı süreçtir)
    let flags = if private { 8 | 32 } else { 8 };
    let gtk = unsafe { gtk_application_new(c("io.github.ridvanc.tuy").as_ptr(), flags) };
    let state = Box::into_raw(Box::new(App::new(gtk, private, settings, paths)));
    let texts: Vec<CString> = arguments.iter().map(|a| c(a)).collect();
    let pointers: Vec<S> = texts.iter().map(|t| t.as_ptr()).collect();
    let code = unsafe {
        ask3(gtk, c("command-line").as_ptr(), on_command_line, state as P, NULL, 0);
        g_application_run(gtk, pointers.len() as i32, pointers.as_ptr())
    };
    std::process::exit(code);
}

/// WebKit, kullanmayacak olsa da arayüz sürecinde EGL'e soru sorar; libEGL de o anda Mesa ile
/// LLVM'i yükler (20 MB'tan fazla). libEGL sürücü listesini süreç başına bir kez okur: boş
/// listeyle okutup değişkeni geri alıyoruz. Web süreçleri ayrı olduğundan etkilenmez.
fn skip_gl_drivers() {
    const LIST: &str = "__EGL_VENDOR_LIBRARY_FILENAMES";
    const EXTENSIONS: i32 = 0x3055;
    let name = c(LIST);
    let before = std::env::var(LIST).ok();
    unsafe {
        g_setenv(name.as_ptr(), c("/dev/null").as_ptr(), 1);
        eglQueryString(NULL, EXTENSIONS);
        match before {
            Some(value) => {
                g_setenv(name.as_ptr(), c(&value).as_ptr(), 1);
            }
            None => g_unsetenv(name.as_ptr()),
        }
    }
}

/// İlk açılışta ve sonraki her `tuy ...` çağrısında, asıl süreçte çalışır.
extern "C" fn on_command_line(_gtk: P, line: P, data: P) -> i32 {
    let app = app(data);
    let first = app.ui.get().window.is_null();
    if first {
        web::load_filter(app);
        ui::build_window(app);
        if app.settings.restore_session && !app.private {
            app.restore_session();
        }
    }
    let directory = text(unsafe { g_application_command_line_get_cwd(line) });
    let mut opened = false;
    for argument in command_arguments(line) {
        if argument.starts_with("--") {
            continue;
        }
        if let Some(url) = target(app, &argument, &directory) {
            app.open(&url, true);
            opened = true;
        }
    }
    if !opened && (!first || app.tabs.borrow().is_empty()) {
        app.open("", true);
    }
    unsafe { gtk_window_present(app.ui.get().window) };
    0
}

fn command_arguments(line: P) -> Vec<String> {
    let mut all = Vec::new();
    unsafe {
        let mut count = 0;
        let list = g_application_command_line_get_arguments(line, &mut count);
        for i in 1..count as usize {
            all.push(text(*list.add(i) as S));
        }
        g_strfreev(list);
    }
    all
}

/// Komut satırında var olan dosya, aynı adlı siteden önce gelir.
fn target(app: &App, argument: &str, directory: &str) -> Option<String> {
    let path = std::path::Path::new(directory).join(argument);
    if path.exists() {
        let path = path.to_string_lossy().to_string();
        if let address::Input::Url(url) = address::interpret(&path, &[]) {
            return Some(url);
        }
    }
    match address::interpret(argument, &app.settings.searches) {
        address::Input::Url(url) => Some(url),
        _ => None,
    }
}
