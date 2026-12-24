//! Linux'ta bağlanacak sistem kitaplıklarını pkg-config'den öğrenir; Windows'ta simgeyi programa gömer.
//!
//! `gtk` koşulu: Linux arayüzü derleniyor. Windows, macOS ve `--features masa` öteki arayüzü kullanır.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(gtk)");
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let desk = std::env::var("CARGO_FEATURE_MASA").is_ok();
    match target.as_str() {
        "linux" if !desk => link_gtk(),
        "windows" => embed_icon(),
        _ => {}
    }
}

fn link_gtk() {
    println!("cargo:rustc-cfg=gtk");
    let out = Command::new("pkg-config")
        .args(["--libs", "webkit2gtk-4.1"])
        .output()
        .expect("pkg-config çalıştırılamadı (kurulu mu?)");
    if !out.status.success() {
        panic!(
            "webkit2gtk-4.1 bulunamadı. Debian/Ubuntu: sudo apt install libwebkit2gtk-4.1-dev\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    for flag in String::from_utf8_lossy(&out.stdout).split_whitespace() {
        if let Some(lib) = flag.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={lib}");
        } else if let Some(dir) = flag.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={dir}");
        }
    }
    // WebKit'in zaten kullandığı kitaplık; geliştirme paketi gerekmesin diye tam adıyla
    println!("cargo:rustc-link-arg-bins=-l:libEGL.so.1");
}

#[cfg(windows)]
fn embed_icon() {
    println!("cargo:rerun-if-changed=assets/tuy.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/tuy.ico").set("ProductName", "Tüy").set("FileDescription", "Tüy");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=simge gömülemedi: {error}");
    }
}

#[cfg(not(windows))]
fn embed_icon() {}
