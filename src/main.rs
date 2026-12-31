//! Tüy: yazılımcılar için az RAM kullanan tarayıcı.
//!
//! Linux arayüzü `linux/` (GTK ve WebKitGTK), Windows ve macOS arayüzü `desk/` altındadır
//! (WebView2 ve WKWebView). Kökteki modüller ikisinin ortağıdır.

// Windows'ta yanında konsol penceresi açılmasın
#![cfg_attr(windows, windows_subsystem = "windows")]

mod address;
mod blocker;
mod catalog;
mod curl;
#[cfg(target_os = "linux")]
mod ram;
mod sleep;
mod store;
mod tools;
mod users;
mod watch;

#[cfg(not(gtk))]
mod desk;
#[cfg(gtk)]
mod linux;

#[cfg(not(gtk))]
use desk as platform;
#[cfg(gtk)]
use linux as platform;

const USAGE: &str = "Tüy: yazılımcılar için az RAM kullanan tarayıcı

Kullanım: tuy [SEÇENEK] [ADRES | DOSYA | :PORT]...

  --gizli     Geçmişsiz, çerezleri kapanınca silinen ayrı pencere
  --surum     Sürümü yaz
  --yardim    Bu metni yaz

Tüy zaten açıksa adresler açık pencerede yeni sekme olur.";

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    // Konsolsuz program, komut satırından çağrıldığında o pencereye yazabilsin
    #[cfg(windows)]
    let _ = unsafe { windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS) };
    let mut private = false;
    for argument in arguments.iter().skip(1) {
        match argument.as_str() {
            "--gizli" => private = true,
            "--surum" | "--version" => {
                println!("tuy {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--yardim" | "--help" | "-h" => {
                println!("{USAGE}");
                return;
            }
            #[cfg(not(gtk))]
            "--durum" => {}
            other if other.starts_with("--") => {
                eprintln!("tuy: bilinmeyen seçenek {other}\n\n{USAGE}");
                std::process::exit(2);
            }
            _ => {}
        }
    }
    platform::run(&arguments, private);
}
