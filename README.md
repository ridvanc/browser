# Tüy

Yazılımcılar için, az RAM kullanan Linux tarayıcısı. Sayfaları WebKitGTK çizer, arayüz yerel GTK'dır. Rust ile yazıldı, hiçbir crate bağımlılığı yok.

![Başlangıç ekranı](docs/baslangic.png)

## Ne kadar RAM?

Aynı makinede, aynı sayfalarla, tarayıcının bütün süreçlerinin toplamı (PSS):

| Durum | Tüy | Chromium 159 |
|---|---:|---:|
| Boş pencere | 48 MB | 452 MB |
| 1 sayfa (nodejs.org/api/fs.html) | 237 MB | 565 MB |
| 6 sekme | 378 MB | 738 MB |
| 6 sekme, `>uyut` sonrası | 288 MB | - |

Altı sekme: Node.js belgeleri, PyPI, crates.io, pub.dev, hex.pm, Packagist. Tek ölçümdür; GPU'su olmayan bir sanal makinede, 1x ekranda alındı. Senin makinende sayılar değişir; 2x ekranda daha yüksek çıkar. Tüy'de bu sekmelerin üçü bellekteydi, üçü uyuyordu. Chromium altısını da yüklü tuttu.

Fark şuradan geliyor:

- **Sekmeler uyur.** En fazla 3 sekme bellekte durur, 5 dakika bakılmayan da uyur. Tıklayınca sayfa yeniden yüklenir ve kaldığın satırdan açılır. Yarım kalmış form, ses çalan sekme ve geliştirici araçları açık sekme uyutulmaz.
- **Boş sekme web süreci açmaz.** Başlangıç ekranı ve API istemcisi yerel arayüzdür.
- **Arka planda açılan bağlantı**, sekmesine tıklayana kadar yüklenmez.
- **GPU yolu kapalıdır.** WebGL ve akıcı animasyon gerekiyorsa ayarlarda `gpu = evet` yap. Denediğim basit sayfada toplamı 165 MB'tan 349 MB'a çıkardı.

Sağ üstteki sayı toplam RAM'i gösterir. Tıklayınca dökümü açılır.

## Kurulum

Rust 1.85 veya üstü ve WebKitGTK 4.1 gerekir. Windows'ta WSL2 içinde çalışması beklenir ama denenmedi.

```sh
# Debian/Ubuntu
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev bubblewrap
./kur.sh            # ~/.local altına kurar; kaldırmak için: ./kur.sh --kaldir
```

Fedora ve Arch paket adlarını `kur.sh` söyler. Kurmadan denemek için: `cargo run --release -- :3000`

## Neler var

![API istemcisi](docs/api.png)

- **API istemcisi** (`Ctrl+E`): istek gönder, yanıtı biçimlenmiş gör, cURL olarak kopyala. Adres çubuğuna yapıştırılan `curl ...` komutu da burada açılır, arama motoruna gitmez.
- **Yerel sunucular**: `:3000` yazman yeter. Çalışanlar başlangıç ekranında listelenir. Sunucu kapalıysa sayfa, sunucu açılınca kendiliğinden yüklenir. Kendinden imzalı sertifika yalnızca `localhost` için kabul edilir.
- **`>izle ~/proje`**: klasörde dosya değişince sayfayı yeniler.
- **JSON görüntüleyici**: açılır kapanır ağaç ve ham görünüm.
- **Komutlar** (`Ctrl+K`): `>jwt`, `>b64`, `>epoch`, `>hex`, `>url`, `>mobil`, `>genislik 768`, `>ekran` (tam sayfa PNG), `>oku`, `>gece`, `>temizle` (yalnızca bu sitenin verisini siler). Hepsi için `>yardim`.
- **Not defteri** (`Ctrl+J`), **yan sekmeler** (`Ctrl+B`), **geliştirici araçları** (`F12`), **gizli pencere** (`Ctrl+Shift+N`).
- **Kısa aramalar**: `gh webkit`, `mdn flexbox`, `npm vite`, `so rust lifetime`.
- **Reklam ve izleyici engelleme**, kendi listeni ekleyebilirsin (`>engelle`).

![Yan sekmeler](docs/yan-sekmeler.png)

## Ayarlar ve veriler

`>ayarlar` komutu `~/.config/tuy/ayarlar.conf` dosyasını açar; her satırın açıklaması içindedir. Geçmiş, yer imleri, oturum ve notlar `~/.local/share/tuy` altında durur; klasörü yalnızca sen okuyabilirsin. API istemcisi son isteği, içindeki belirteçle birlikte orada `son-istek.sh` dosyasına yazar. Gizli pencere geçmişi, oturumu ve isteği kaydetmez.

## Bilinen sınırlar

- Tarayıcı eklentisi, eşitleme ve parola yöneticisi yok.
- Uyuyan sekme uyanınca sayfa yeniden yüklenir; kaydedilmemiş uygulama durumu kaybolabilir. O sekmede `>uyanik` komutunu kullan.
- Güvenlik güncellemeleri dağıtımının WebKitGTK paketinden gelir, sistemini güncel tut.

## Geliştirme

`cargo test` birim testlerini çalıştırır. `src/app.rs` sekmeleri, `src/web.rs` WebKit'i, `src/ui.rs` pencereyi, `src/sleep.rs` hangi sekmenin uyuyacağını yönetir.
