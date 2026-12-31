# Tüy

Yazılımcılar için, az RAM kullanan tarayıcı. Linux, Windows ve macOS'te çalışır; Rust ile yazıldı. Yanında motor taşımaz, sayfaları sistemdeki motor çizer: Linux'ta WebKitGTK, Windows'ta WebView2, macOS'te WebKit.

![Ekran ikiye bölünmüş: solda yerel sunucudaki proje, sağda belgesi. Arayüz etkin sitenin rengini alır](docs/bolunmus.png)

Görüntüler Windows ve macOS arayüzünün Linux'taki geliştirme derlemesinden, GPU'suz ve 2x sanal ekranda alındı; sağ alttaki RAM sayısı bu yüzden yüksek. Gerçek ölçümler aşağıda.

## Ne kadar RAM?

**Linux.** Aynı makinede, aynı sayfalarla, tarayıcının bütün süreçlerinin toplamı (PSS):

| Durum | Tüy | Chromium 159 |
|---|---:|---:|
| Boş pencere | 48 MB | 452 MB |
| 1 sayfa (nodejs.org/api/fs.html) | 237 MB | 565 MB |
| 6 sekme | 378 MB | 738 MB |
| 6 sekme, `>uyut` sonrası | 288 MB | - |

Altı sekme: Node.js belgeleri, PyPI, crates.io, pub.dev, hex.pm, Packagist. Tek ölçümdür; GPU'su olmayan bir sanal makinede, 1x ekranda alındı. Senin makinende sayılar değişir; 2x ekranda daha yüksek çıkar. Tüy'de bu sekmelerin üçü bellekteydi, üçü uyuyordu. Chromium altısını da yüklü tuttu.

**Windows ve macOS.** Aynı altı sayfa, GitHub'ın sanal makinelerinde Windows'ta üç, macOS'te iki kez ölçüldü; en düşük ve en yüksek sonuç yazılı. Sayılar işletim sisteminden alındı. macOS sütunu 0.1.0 sürümünündür.

| Durum | Windows: Tüy | Windows: Chrome | macOS: Tüy | macOS: Chrome |
|---|---:|---:|---:|---:|
| Boş pencere | 97-101 MB | 109-346 MB | 60-83 MB | 261-262 MB |
| 1 sayfa | 210-235 MB | 480-523 MB | 132-157 MB | 376-406 MB |
| 6 sekme | 233-246 MB | 504-507 MB | 196-212 MB | 534-548 MB |
| 6 sekme, `>uyut` sonrası | 153-156 MB | - | 125-131 MB | - |

Windows sütunu ayrılan bellektir (commit), macOS sütunu Etkinlik Monitörü'ndeki "Bellek" değeridir. Ölçüm türleri farklı olduğu için sistemleri birbiriyle değil, her sistemde Tüy'ü Chrome ile karşılaştır. Windows'ta Tüy'ün kendi göstergesi daha küçük bir sayı gösterir: o, Görev Yöneticisi'ndeki "Bellek" gibi yalnızca o an RAM'de duran kısmı sayar. O makinelerde ekran kartı yok; kartı olan Windows'ta Tüy de Chrome da bundan fazla harcar. Kendi makinende ölçmek için: `python test/ram_olc.py <tuy programı>`

Fark şuradan geliyor:

- **Sekmeler uyur.** En fazla 3 sekme bellekte durur, 5 dakika bakılmayan da uyur. Tıklayınca sayfa yeniden yüklenir ve kaldığın satırdan açılır. Yarım kalmış form, ses çalan sekme ve geliştirici araçları açık sekme uyutulmaz.
- **Boş sekme sayfa açmaz.** Başlangıç ekranı ve API istemcisi Tüy'ün kendi arayüzüdür; Linux'ta hiç web süreci başlatmaz.
- **Arka planda açılan bağlantı**, sekmesine tıklayana kadar yüklenmez.
- **Linux'ta GPU yolu kapalıdır.** WebGL ve akıcı animasyon gerekiyorsa ayarlarda `gpu = evet` yap. Denediğim basit sayfada toplamı 165 MB'tan 349 MB'a çıkardı. Windows'ta ise açıktır, çünkü kapalıyken videolar kasar; RAM senin için daha önemliyse **Ayarlar > Ekran kartını kullan** ile kapatabilirsin.
- **Geliştirici panelleri kapalıyken yer kaplamaz.** Ağ izleyici ve konsol yalnızca açıkken kayıt tutar (en fazla 1000 istek, 500 satır); kapatınca kayıtlar silinir.

Penceredeki MB sayısı toplam RAM'i gösterir (Windows ve macOS'te sağ altta, Linux'ta sağ üstte). Tıklayınca dökümü açılır.

## Kurulum

### Windows ve macOS

Paketler deponun [Releases](https://github.com/ridvanc/browser/releases) sayfasındadır. Yeni yayın için `Cargo.toml` içindeki sürümü artır, sonra **Actions > Paket > Run workflow** de: iki sistemde derler, dener ve sayfaya koyar. *sistem* olarak `windows` seçilirse yalnızca Windows paketi yayınlanır.

| Sistem | Dosya | Gereken |
|---|---|---|
| Windows 10/11, x64 | `Tuy-Kurulum-…-x64.exe` (yönetici izni istemez) ya da taşınabilir `.zip` | WebView2; Windows 11'de hazır gelir |
| macOS 12 ve üstü, Apple Silicon ve Intel | `Tuy-…-macos.dmg` | - |

Paketler imzasızdır, ilk açılışta sistem uyarır:

- **Windows:** "Windows bilgisayarınızı korudu" penceresinde *Ek bilgi > Yine de çalıştır*.
- **macOS:** açmayı bir kez dene, sonra *Sistem Ayarları > Gizlilik ve Güvenlik > Yine de Aç*. Uçbirimden: `xattr -dr com.apple.quarantine /Applications/Tuy.app`

Uyarısız dağıtmak için Windows'ta kod imzalama sertifikası, macOS'te Apple Developer üyeliği gerekir. Kendin derlemek için Rust 1.92 yeter: Windows'ta `cargo build --release`, macOS'te `paket/macos.sh`.

### Linux

Rust 1.85 veya üstü ve WebKitGTK 4.1 gerekir. Linux sürümünün hiç crate bağımlılığı yoktur.

```sh
# Debian/Ubuntu
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev bubblewrap
./kur.sh            # ~/.local altına kurar; kaldırmak için: ./kur.sh --kaldir
```

Fedora ve Arch paket adlarını `kur.sh` söyler. Kurmadan denemek için: `cargo run --release -- :3000`

## Neler yapabiliyor

![Yeni sekme](docs/baslangic.png)

macOS'te `Ctrl` yerine `⌘` kullanılır; RAM dökümü `⌥⌘M`, geliştirici araçları `⌥⌘I`.

### Arayüz

Windows ve macOS sürümünde.

| Yetenek | Nasıl |
|---|---|
| **Bölünmüş ekran**: iki sekme yan yana, örneğin solda projen, sağda belgesi. Aradaki çizgi sürüklenir | alttaki bölme düğmesi, `Ctrl+Shift+S`, `>bol` ya da sekmeye sağ tıkla: *Yanımda aç* |
| **Sitenin rengi**: arayüz açık sitenin rengine bürünür, yerel projenle canlı sitesini bir bakışta ayırırsın. Sabit bir renk de seçebilirsin | kendiliğinden; **Ayarlar > Renk** |
| **Bellek haritası**: hangi site kaç MB tutuyor, tek şeritte. Yanındaki düğme o siteyi uyutur | alttaki şerit, `Ctrl+M` |
| **Yeni sekme bir çalışma masasıdır**: çalışan sunucular, not, API istekleri, bellek ve son ziyaretler | `Ctrl+T` |
| **Tek kutu**: adres, arama, `:3000`, `>komut` ve yapıştırılan `curl` aynı yere yazılır | `Ctrl+L`; yeni sekmede ortada durur |
| **Sekmede port**: yerel sunucunun sekmesi `:3000` rozeti taşır | kendiliğinden |

![Site açıkken adres kutusu görünmez; sekmeler bütün satırda durur](docs/sekmeler.png)

### API ve yerel geliştirme

| Yetenek | Nasıl |
|---|---|
| **Aynı sitede iki kullanıcı**: bir sekmede bir hesapla, ötekinde başka hesapla girişli kal ([ayrıntısı](#ayrı-kullanıcılar)) | `Ctrl+Shift+K`, `>kullanici` |
| **API istemcisi**: istek gönder, yanıtı biçimlenmiş gör, cURL olarak kopyala | `Ctrl+E` |
| **Kayıtlı istekler ve ortamlar** (Windows ve macOS): isteğe ad verip kaydet, `{{kok}}` gibi değişkenleri *yerel* ve *canlı* için ayrı tanımla | API istemcisinde, `>istek ad`, `>ortam canlı` |
| **Ağ izleyici** (Windows ve macOS): sitenin yolladığı bütün istekler; süzme, başlıklar, süre çizgisi, başka siteye gidenler, engellenenler | `Ctrl+Shift+E` ya da alttaki **Ağ** |
| **Ağdaki isteği API istemcisine atma, tekrar gönderme** (Windows ve macOS): başlıkları, gövdesi ve oturum çerezleriyle | isteğe sağ tıkla |
| **Konsol** (Windows ve macOS): sayfanın yazdıkları, hatalar, yüklenemeyen dosyalar; altındaki satırda sayfada JavaScript çalıştırma, `await` dahil | `Ctrl+Shift+J`, `>konsol document.title` |
| **Çerezler, localStorage, sessionStorage** (Windows ve macOS): gör, süz, değiştir, ekle, sil | `Ctrl+Shift+D`, `>cerez ad=değer`, `>yerel ad=değer` |
| **Sahte yanıt** (Windows ve macOS): seçtiğin `fetch` ya da `XMLHttpRequest` isteğine sunucuya gitmeden kendi yanıtını, durum kodunu ve gecikmeni döndür | Ağ izleyicide **Sahte yanıt ver**, `>sahte /api/urun* {"ad": "x"}` |
| **Kimlik değiştirme** (Windows ve macOS): sitelerin gördüğü cihaz, parmak izi, dil ve saat dilimi, tek tıkla | alttaki **Kimlik**, `Ctrl+Shift+U`, `>kimlik yeni` |
| **Genişlikler yan yana** (Windows ve macOS): aynı sayfa 390, 768 ve 1280 px'te. Ek iki görünüm yalnızca açıkken RAM kullanır | alttaki **Yan yana**, `>yan-yana` |
| **cURL'den istek**: adres çubuğuna yapıştırılan `curl …` burada açılır, arama motoruna gitmez | yapıştır, `Enter` |
| **Yerel sunucu açma**: çalışanlar başlangıç ekranında listelenir | `:3000` |
| **Sunucuyu bekleme**: kapalıysa bekler, açılınca sayfayı kendisi yükler | kendiliğinden |
| **Kendinden imzalı HTTPS**: yalnızca `localhost` için kabul edilir | kendiliğinden |
| **Dosya değişince yenileme** | `>izle ~/proje` |
| **JSON görüntüleyici**: açılır kapanır ağaç ve ham görünüm | JSON adresi aç |
| **Geliştirici araçları**, **sayfa kaynağı** | `F12`, `Ctrl+U` |
| **Telefon görünümü**, istediğin genişlik | `>mobil`, `>genislik 768` ya da `Ctrl+Shift+M` |
| **Yalnızca bu sitenin** çerez ve verisini silme | `>temizle` |
| JavaScript'i bu sekmede kapatma | `>js` |

![Ağ izleyici](docs/ag.png)

![API istemcisi](docs/api.png)

![Genişlikler yan yana](docs/yan-yana.png)

### Küçük araçlar

Sonuç panoya da kopyalanır.

| Araç | Nasıl |
|---|---|
| JWT içeriğini gösterme (imzayı doğrulamaz) | `>jwt eyJ…` |
| Base64 yapma ve çözme | `>b64 metin`, `>b64coz …` |
| URL kodlama ve çözme | `>url metin`, `>urlcoz …` |
| Unix zamanı çevirme | `>epoch 1700000000` |
| Onluk, onaltılık, ikilik | `>hex 255` |
| Ekrandan renk alma (Windows ve macOS) | `>renk` |
| Rengi hex, rgb, hsl yazma; iki rengin karşıtlığı (WCAG) | `>renk #ee6633`, `>renk #777 #fff` |
| Not defteri, kendiliğinden kaydedilir | `Ctrl+Shift+Y` |

### Günlük kullanım

| Yetenek | Nasıl |
|---|---|
| Bütün komutlar | `Ctrl+K`, açıklamaları `>yardim` |
| Reklam ve izleyici engelleme, kendi listeni ekleme | açık gelir; `>engelleyici`, `>engelle` |
| Gizli pencere | `Ctrl+Shift+N` |
| Okuma görünümü, sayfayı koyulaştırma | `>oku`, `>gece` |
| Sayfanın tamamını PNG olarak kaydetme | `>ekran` |
| Kısa aramalar | `gh webkit`, `mdn flexbox`, `npm vite`, `so rust lifetime` |
| Yer imi, sayfada bul, kapatılan sekmeyi geri açma | `Ctrl+D`, `Ctrl+F`, `Ctrl+Shift+T` |
| **Geçmiş, indirilenler, yer imleri ve ayarlar sayfaları** (Windows ve macOS) | `Ctrl+H`, `Ctrl+J`, `Ctrl+Shift+O`, `Ctrl+,` |
| **Yer imi çubuğu ve klasörler** (Windows ve macOS) | `Ctrl+Shift+B` |
| **Chrome, Edge ve Brave'den yer imi alma** (Windows ve macOS); başka tarayıcıların HTML dosyası da olur | `>yer-imi-al` |
| **Adres tamamlama ve arama önerileri** (Windows ve macOS) | adres kutusuna yaz |
| **Sekmeyi sürükleyerek taşıma, sekmenin sağ tık menüsü** (Windows ve macOS) | fareyle |
| Tarama verilerini silme (Windows ve macOS) | `Ctrl+Shift+Delete` |
| Tam ekran (Windows ve macOS) | `F11`, macOS'te `⌃⌘F` |
| **Adres kutusu yalnızca gerekince** (Windows ve macOS): yeni sekmede, etkin sekmeye tıklayınca ya da kısayolla sekmenin yerinde açılır. Site açıkken sekmede başlık ve alan adı görünür | `Ctrl+L` |
| **Şifre kaydetme ve önerme** (Windows ve macOS): giriş yapınca kaydetmeyi sorar, sonra giriş alanına tıklayınca altında hesaplarını önerir | `Ctrl+Shift+L`, `>sifre` |
| **Güçlü şifre önerme** (Windows ve macOS): kayıt ve şifre değiştirme formlarında; seçince yazar ve kaydeder | alana tıkla |
| **Chrome'dan şifre alma** (Windows ve macOS); Edge, Brave, Firefox ve Safari'nin CSV dosyaları da olur | `>sifre-al` |
| Sekmeleri sola alma | `Ctrl+B` |
| Oturum: kapatıp açınca sekmeler geri gelir, tıklayana kadar yüklenmez | kendiliğinden |

### RAM

| Yetenek | Nasıl |
|---|---|
| Toplam RAM, dökümü (Windows ve macOS'te sitelere göre) | penceredeki MB sayısı, `Ctrl+M` |
| Diğer bütün sekmeleri hemen uyutma | `>uyut` |
| Bu sekmenin uyutulmasını engelleme | `>uyanik` |
| Sınırları değiştirme | `>ayarlar` |

![Sekmeler solda](docs/yan-sekmeler.png)

## Ayrı kullanıcılar

Aynı projede iki kullanıcıyla çalışmak için çıkış yapıp yeniden girmen gerekmez:

1. Birinci kullanıcıyla her zamanki gibi gir.
2. `Ctrl+Shift+K`'ye bas. Aynı sayfa yanındaki sekmede girişsiz açılır; orada öteki kullanıcıyla gir.

![Aynı sayfa iki kullanıcıyla yan yana](docs/kullanicilar.png)

İkisi de girişli kalır, Tüy'ü kapatıp açsan da. Kısayol bundan sonra aynı sayfanın iki sekmesi arasında gidip gelir. İkinci kullanıcının sekmesi renkli çizgisinden ve adından tanınır.

| Yapılacak | Nasıl |
|---|---|
| Adıyla açma; sekmede "2" yerine "admin" yazar | `>kullanici admin`, sonradan `>kullanici-adi admin` |
| Üçüncü kullanıcıyı ekleme, listeden seçme | sekmeye sağ tıkla: *Başka kullanıcıyla aç* |
| Kullanıcıyı ve bütün sitelerdeki girişlerini silme | `>kullanici-sil` |

- Çerezler, localStorage ve öteki site verileri ayrıdır. Geçmiş, yer imleri ve kayıtlı şifreler ortaktır.
- O sekmeden açılan her sekme de aynı kullanıcıyla açılır.
- İkinci kullanıcının sekmesi, aynı sayfanın sıradan bir ikinci sekmesinden yaklaşık 30 MB fazla bellek tutar (Linux'ta ölçüldü).
- `>temizle` yalnızca o sekmedeki kullanıcının site verisini siler. Tarama verilerini silmek hepsini kapsar.
- macOS 12 ve 13'te ikinci kullanıcının girişi Tüy kapanınca silinir. macOS 14'ten başlayarak kalıcıdır.

## Kimlik

Windows ve macOS sürümünde. Alttaki **Kimlik** düğmesine bas, **Yeni kimlik** de: siteler başka bir bilgisayar görür. Aynı düğmeye yine basınca yine değişir, **Gerçek** her şeyi geri alır. Kapalıyken sayfaya hiçbir şey eklenmez.

![Kimlik paneli](docs/kimlik.png)

| Ne değişir | Nasıl |
|---|---|
| Cihaz ve tarayıcı adı, ekran boyu, çekirdek sayısı, bellek, ekran kartı | birbirine uyan değerler seçilir: Windows, Mac, Linux, iPhone, Android |
| Çizim, WebGL ve ses izi | sayfanın geri okuduğu değerler gözle ve kulakla fark edilmeyecek kadar oynatılır. Aynı kimlik aynı sitede hep aynı izi verir, başka sitede başkasını |
| Dil ve saat dilimi | ayrıca seçilir. Çok dilli siteleri ve tarihleri denemek için cihazı değiştirmeden de kullanılır |

Kimlik bütün sekmelerde geçerlidir. Açık sayfa hemen yenilenir, öteki sekmeler uyur ve seçilince yeni kimlikle gelir. İçinde yazı, ses ya da indirme olan sekmeye dokunulmaz. Panelden, Tüy her açıldığında kimliğin değişmesini ve **Yeni kimlik** deyince çerezlerin de silinmesini seçebilirsin.

Neyi değiştirmez:

- **IP adresin aynı kalır.** Çerezleri silmezsen giriş yaptığın site seni yine tanır.
- Seni görünmez yapmaz. Yazı tipleri ve motorun davranışı gerçektir; dikkatli bir site kimliğin değiştirildiğini anlayabilir, ek doğrulama isteyebilir. En inandırıcısı kendi sistemine benzeyendir (Windows'ta Windows, Mac'te Mac); **Yeni kimlik** ilk basışta onu seçer.
- Sayfanın arka plan işçileri (web worker) ve ayrı açılan küçük giriş pencereleri ekran kartı, çekirdek ve saat dilimi gibi bilgilerin gerçeğini görebilir.
- macOS'te sunucuya giden `Accept-Language` başlığı sistemin dilinde kalır. Windows'ta değişir, başka sitelerden gömülen çerçeveler dışında.

## Şifreler

Windows ve macOS sürümünde. Chrome'daki şifrelerini almak için:

1. Chrome'da `chrome://password-manager/settings` adresini aç, **Şifreleri dışa aktar** de. Bir `.csv` dosyası iner.
2. Tüy'de `>sifre-al` yaz, o dosyayı seç.
3. Şifreler o dosyada açık yazar. Aktarma bitince çıkan **Dosyayı kalıcı olarak sil** düğmesine bas.

Tüy'de zaten olan bir kayıt değişmez. Notlar, geçiş anahtarları (passkey) ve telefon uygulamalarının şifreleri alınmaz.

![Şifreler paneli](docs/sifreler.png)

Nasıl korunur:

- Hepsi veri klasöründeki `sifreler.bin` dosyasında şifreli durur (XChaCha20-Poly1305). Anahtarı işletim sistemi saklar: macOS'te Anahtar Zinciri'ndeki *Tüy Şifre Anahtarı*, Windows'ta kullanıcı oturumuna bağlı DPAPI. Yalnızca bu bilgisayarda açılır; anahtar kaybolursa şifreler geri gelmez.
- Sayfa kendiliğinden doldurulmaz, sen seçince doldurulur. Aynı kuruluşun öteki alan adları (`giris.ornek.com` ile `ornek.com`) listede site adıyla önerilir ama seçmeden yazılmaz. `https` şifresi `http` sayfasına hiç yazılmaz.
- Öneri listesini site değil Tüy çizer: site listeyi göremez, içindeki kullanıcı adlarını okuyamaz. Liste ayrı bir görünümdür ve yalnızca açıkken bellek tutar (Linux'ta yaklaşık 115 MB ölçüldü); seçim yapılınca hemen, kapanınca iki saniye sonra silinir.
- Kopyalanan şifre bir dakika sonra panodan silinir. Gizli pencere doldurur ama kaydetmeyi sormaz, güçlü şifre önermez.
- Şifreler panelinde *Göster* demek için bilgisayarın parolası sorulmaz. Bilgisayarını açık bırakırsan başında oturan herkes görebilir.
- macOS'te paketler imzasız olduğu için her yeni sürümden sonra sistem bir kez anahtar için izin ister: Mac parolanı yazıp *Her Zaman İzin Ver* de.

## Arama önerileri

Windows ve macOS sürümünde adres kutusuna yazdığın kelimeler, öneri için seçili arama motoruna yollanır. Yollanmayanlar: adresler, `>` ile başlayan komutlar, cURL komutları, anahtara ya da e-postaya benzeyen metinler ve gizli pencerede yazdıkların. Kapatmak için **Ayarlar > Yazarken arama önerileri** ya da ayar dosyasında `arama_onerileri = hayir`.

## Ayarlar ve veriler

`>ayarlar` Windows ve macOS'te ayarlar sayfasını, Linux'ta ayar dosyasını açar. Dosyanın kendisi için `>ayar-dosyasi`; her satırın açıklaması içindedir.

| | Ayarlar ve engelleme listesi | Yer imleri, geçmiş, oturum, notlar |
|---|---|---|
| Linux | `~/.config/tuy` | `~/.local/share/tuy` |
| Windows | `%APPDATA%\Tuy` | `%LOCALAPPDATA%\Tuy` |
| macOS | `~/Library/Application Support/Tuy` | aynı klasör |

API istemcisi son isteği, içindeki belirteçle birlikte veri klasöründe `son-istek.sh` dosyasına yazar. Kayıtlı istekler `istekler.json`, değişkenler `degiskenler.txt` dosyasındadır; belirteci değişkene koyarsan istek dosyalarında yalnızca adı durur. Bu dosyalar şifrelenmez. Gizli pencere geçmişi, oturumu ve isteği kaydetmez. Çerezler de aynı klasördedir; yalnızca macOS onları kendi WebKit klasöründe tutar.

## Bilinen sınırlar

- Tarayıcı eklentisi ve eşitleme yok. Linux (GTK) sürümünde şifre kaydetme yok.
- Şifre kaydetme ve doldurma sayfanın içine gömülü (iframe) giriş formlarında ve ayrı açılan küçük giriş pencerelerinde çalışmaz.
- Uyuyan sekme uyanınca sayfa yeniden yüklenir; kaydedilmemiş uygulama durumu kaybolabilir. O sekmede `>uyanik` komutunu kullan.
- Windows ve macOS'te uyanan sekmenin geri/ileri geçmişi silinmiş olur ve `>resim` komutu yoktur.
- Ağ izleyici açılmadan önce giden veri istekleri ve gövdesinin tamamı bilinmeyenler (dosya yükleme, 64 KB'tan büyük) tekrar gönderilemez. API istemcisinde açılan istekte oturum çerezleri de vardır: cURL olarak paylaşmadan önce `Cookie` satırını sil.
- Süren indirme yalnızca Windows'ta durdurulabilir.
- Sahte yanıt service worker'ın, `<script>` ve `<img>` etiketlerinin istediklerini kapsamaz.
- macOS'te konsol, açılmadan önce yazılanları göstermez; sayfayı yenile. Windows bunları da gösterir.
- Kendiliğinden güncelleme yok. `>guncelle` yeni sürüme bakar; depo gizliyken bakamaz, yayın sayfasını açar.
- Güvenlik güncellemeleri sistemin motorundan gelir (WebKitGTK paketi, WebView2, macOS). Sistemini güncel tut.

## Geliştirme

`cargo test` birim testlerini çalıştırır.

- `src/linux/`: GTK arayüzü. `app.rs` sekmeleri, `web.rs` WebKit'i, `ui.rs` pencereyi yönetir.
- `src/desk/` ve `assets/masa/`: Windows/macOS arayüzü. Linux'ta denemek için `cargo run --features masa`.
- `src/` kökü ortaktır: adres çubuğu, engelleyici, cURL, uyku kararı, kayıtlar.
- `test/uctan_uca.py` Windows/macOS arayüzünü gerçek pencereyle dener, `test/ram_olc.py` Chrome ile karşılaştırır.
