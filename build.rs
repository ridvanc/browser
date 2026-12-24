//! Bağlanacak sistem kütüphanelerini pkg-config'den öğrenir.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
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
