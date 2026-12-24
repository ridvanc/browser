#!/bin/sh
# Tüy'ü derler ve yalnızca bu kullanıcı için ~/.local altına kurar.
# Kaldırmak için: ./kur.sh --kaldir
set -eu
cd "$(dirname "$0")"

bin="$HOME/.local/bin"
share="${XDG_DATA_HOME:-$HOME/.local/share}"
id=io.github.ridvanc.tuy

if [ "${1:-}" = "--kaldir" ]; then
    rm -f "$bin/tuy" "$share/applications/$id.desktop" "$share/icons/hicolor/scalable/apps/$id.svg"
    echo "Kaldırıldı. Ayarların ve verilerin duruyor: ~/.config/tuy, $share/tuy, ~/.cache/tuy"
    exit 0
fi

if ! command -v cargo >/dev/null; then
    echo "Rust gerekli: https://rustup.rs" >&2
    exit 1
fi
if ! pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
    echo "WebKitGTK geliştirme paketi gerekli:" >&2
    echo "  Debian/Ubuntu: sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev bubblewrap" >&2
    echo "  Fedora:        sudo dnf install gcc pkgconf webkit2gtk4.1-devel bubblewrap" >&2
    echo "  Arch:          sudo pacman -S --needed base-devel webkit2gtk-4.1 bubblewrap" >&2
    exit 1
fi

cargo build --release
install -Dm755 target/release/tuy "$bin/tuy"
install -Dm644 assets/tuy.svg "$share/icons/hicolor/scalable/apps/$id.svg"
mkdir -p "$share/applications"
sed "s|^Exec=tuy|Exec=\"$bin/tuy\"|" tuy.desktop > "$share/applications/$id.desktop"
update-desktop-database "$share/applications" 2>/dev/null || true

echo "Kuruldu: $bin/tuy (uygulama menüsünde de Tüy adıyla görünür)"
case ":$PATH:" in
    *":$bin:"*) ;;
    *) echo "Uçbirimden 'tuy' yazabilmek için $bin klasörünü PATH'e ekle." ;;
esac
