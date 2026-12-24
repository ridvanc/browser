"""Windows/macOS sürümünün uçtan uca denemesi.

    python3 test/uctan_uca.py PROGRAM [EKRAN_GÖRÜNTÜSÜ_KLASÖRÜ]

Programı gerçek pencereyle açar, yerel bir sunucudaki sayfaları gezdirir ve `--durum` çıktısına bakar.
Kendi ayarların etkilenmesin diye geçici bir ev klasöründe çalışır.
"""
import http.server, json, os, platform, subprocess, sys, tempfile, threading, time, ssl, shutil

PROGRAM = os.path.abspath(sys.argv[1])
RESIMLER = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else None
SISTEM = platform.system()

SAYFALAR = {
    "/": '<title>Ana</title><h1>Ana sayfa</h1><a href="/uzun">uzun</a>',
    "/uzun": "<title>Uzun</title>" + "".join(f"<p>satır {i}</p>" for i in range(400)),
    "/kaydir": "<title>Kaydir</title><div style='height:9000px'>uzun</div><script>setTimeout(()=>scrollTo(0,3000),300)</script>",
    "/form": "<title>Form</title><style>*{margin:0}textarea{width:100vw;height:100vh}</style><textarea autofocus></textarea>",
    "/spa": "<title>Spa</title><script>setTimeout(()=>history.pushState({},'','/spa/ikinci'),300)</script>",
    "/reklam": "<title>...</title><script src='http://reklam.localhost:{b}/x.js'></script><script>document.title=window.reklam?'gecti':'engellendi'</script>",
    "/dis": "<title>Dis</title><script>setTimeout(()=>location='calc:1',200)</script>",
    "/dosya": "",
}


class Yanit(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        yol = self.path.split("?")[0]
        tur, govde = "text/html; charset=utf-8", SAYFALAR.get(yol)
        if yol == "/x.js":
            tur, govde = "text/javascript", "window.reklam=1"
        elif yol == "/api":
            tur, govde = "application/json", json.dumps({"ad": "tüy", "liste": [1, {"a": None}]})
        elif yol == "/spa/ikinci":
            govde = "<title>Spa</title>"
        if govde is None:
            self.send_error(404)
            return
        veri = govde.replace("{b}", str(self.server.server_port)).encode()
        self.send_response(200)
        self.send_header("Content-Type", tur)
        self.send_header("Content-Length", str(len(veri)))
        self.end_headers()
        self.wfile.write(veri)

    def log_message(self, *_):
        pass


def sunucu(port=0, sertifika=None):
    s = http.server.ThreadingHTTPServer(("127.0.0.1", port), Yanit)
    if sertifika:
        baglam = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        baglam.load_cert_chain(*sertifika)
        s.socket = baglam.wrap_socket(s.socket, server_side=True)
    threading.Thread(target=s.serve_forever, daemon=True).start()
    return s


ev = tempfile.mkdtemp(prefix="tuy-test-")
ortam = dict(os.environ, HOME=ev, APPDATA=os.path.join(ev, "Roaming"), LOCALAPPDATA=os.path.join(ev, "Local"),
             XDG_CONFIG_HOME=os.path.join(ev, "config"), XDG_DATA_HOME=os.path.join(ev, "data"), XDG_CACHE_HOME=os.path.join(ev, "cache"))
if SISTEM == "Windows":
    ortam["USERPROFILE"] = ev
# Engelleme listesi programın veri/ayar klasöründedir
ayar = {"Windows": os.path.join(ev, "Roaming", "Tuy"), "Darwin": os.path.join(ev, "Library", "Application Support", "Tuy")}.get(SISTEM, os.path.join(ev, "config", "tuy"))
os.makedirs(ayar)
open(os.path.join(ayar, "engelle.txt"), "w").write("reklam.localhost\n")
gunluk = open(os.path.join(ev, "gunluk.txt"), "wb")
sonuclar = []


def tuy(*argumanlar):
    return subprocess.run([PROGRAM, *argumanlar], env=ortam, capture_output=True, timeout=30)


def durum():
    cikti = tuy("--durum").stdout.decode("utf-8", "replace").strip()
    return json.loads(cikti) if cikti else None


def etkin():
    d = durum()
    return next((s for s in d["sekmeler"] if s["etkin"]), {}) if d else {}


def bekle(ad, kosul, sure=15):
    """`kosul` doğru olana dek bekler; son hatayı ya da değeri rapora yazar."""
    son, bitis = None, time.time() + sure
    while time.time() < bitis:
        try:
            son = kosul()
            if son:
                break
        except Exception as hata:
            son = None
            sebep = hata
        time.sleep(0.4)
    sonuclar.append((ad, bool(son)))
    print(("TAMAM  " if son else "HATA   ") + ad, flush=True)
    if not son:
        try:
            print("       durum:", json.dumps(durum(), ensure_ascii=False)[:900], flush=True)
        except Exception as hata:
            print("       durum alınamadı:", hata, flush=True)
    return son


def resim(ad):
    if not RESIMLER:
        return
    os.makedirs(RESIMLER, exist_ok=True)
    yol = os.path.join(RESIMLER, ad + ".png")
    if SISTEM == "Darwin":
        subprocess.run(["screencapture", "-x", yol])
    elif SISTEM == "Windows":
        kod = ("Add-Type -AssemblyName System.Windows.Forms,System.Drawing;$b=[System.Windows.Forms.SystemInformation]::VirtualScreen;"
               "$r=New-Object System.Drawing.Bitmap $b.Width,$b.Height;[System.Drawing.Graphics]::FromImage($r).CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);"
               f"$r.Save('{yol}')")
        subprocess.run(["powershell", "-NoProfile", "-Command", kod])
    else:
        subprocess.run(["import", "-window", "root", yol])


def yaz(metin):
    """Etkin pencereye gerçek tuş gönderir. '^' Windows'ta Ctrl, macOS'te Cmd'dir: '^e'."""
    if SISTEM == "Windows":
        kod = f"Add-Type -AssemblyName System.Windows.Forms;[System.Windows.Forms.SendKeys]::SendWait('{metin}')"
        return subprocess.run(["powershell", "-NoProfile", "-Command", kod]).returncode == 0
    if SISTEM == "Darwin":
        satir = f'keystroke "{metin[1:]}" using command down' if metin.startswith("^") else f'keystroke "{metin}"'
        return subprocess.run(["osascript", "-e", f'tell application "System Events" to {satir}'], capture_output=True).returncode == 0
    komut = ["xdotool", "key", "ctrl+" + metin[1:]] if metin.startswith("^") else ["xdotool", "type", metin]
    return subprocess.run(komut).returncode == 0


ana = sunucu()
kok = f"http://localhost:{ana.server_port}"
baslangic = time.time()
surec = subprocess.Popen([PROGRAM, kok + "/"], env=ortam, stdout=gunluk, stderr=gunluk)
try:
    bekle("pencere açılıyor, sayfa yükleniyor", lambda: etkin().get("baslik") == "Ana", 60)
    print(f"       ilk sayfa {time.time() - baslangic:.1f} sn; motor {(durum() or {}).get('motor')}")
    time.sleep(3)
    resim("1-sayfa")

    tuy(kok + "/kaydir")
    bekle("ikinci çağrı açık pencerede sekme açıyor", lambda: len(durum()["sekmeler"]) == 2 and etkin()["baslik"] == "Kaydir")
    bekle("kaydırma yeri izleniyor", lambda: etkin()["kaydirma"] == 3000)

    tuy(">sekme 1")
    bekle("sekme değişiyor", lambda: etkin()["baslik"] == "Ana")
    once = durum()["ram_mb"]
    tuy(">uyut")
    bekle("arka sekme uyuyor", lambda: [s["bellekte"] for s in durum()["sekmeler"]] == [True, False])
    time.sleep(3)
    print(f"       RAM: 2 sekme {once} MB, biri uyuyunca {durum()['ram_mb']} MB; {durum()['surecler']}")
    tuy(">sekme 2")
    bekle("uyanan sekme kaldığı yere dönüyor", lambda: etkin()["bellekte"] and not etkin()["yukleniyor"] and etkin()["kaydirma"] == 3000)

    tuy(kok + "/spa")
    bekle("tek sayfalık uygulamanın adresi izleniyor", lambda: etkin()["adres"].endswith("/spa/ikinci"))

    if SISTEM != "Linux":  # platforma özel kod Linux denemesinde yok
        # localhost ile reklam.localhost aynı site sayılabilir; 127.0.0.1 kesin üçüncü taraftır
        tuy(kok.replace("localhost", "127.0.0.1") + "/reklam")
        bekle("engelleyici listedeki adresi durduruyor", lambda: etkin()["baslik"] == "engellendi")
        tuy(">engelleyici")
        bekle("engelleyici sekmede kapatılabiliyor", lambda: etkin()["baslik"] == "gecti")

    tuy(kok + "/dis")
    bekle("izin verilmeyen dış adres sayfayı bozmuyor", lambda: etkin()["baslik"] == "Dis")

    tuy(kok + "/form")
    bekle("form açılıyor", lambda: etkin()["baslik"] == "Form")
    time.sleep(1)
    if yaz("merhaba"):
        bekle("dolu form fark ediliyor", lambda: etkin()["dolu_form"], 6)
        tuy(">sekme 1")
        time.sleep(1)
        tuy(">uyut")
        time.sleep(1)
        bekle("dolu formlu sekme uyutulmuyor", lambda: next(s for s in durum()["sekmeler"] if s["baslik"] == "Form")["bellekte"], 3)
    else:
        print("ATLANDI klavye denemeleri (tuş gönderilemiyor)")

    bos = sunucu()
    kapali = bos.server_port
    bos.shutdown()
    bos.server_close()
    tuy(f"http://localhost:{kapali}/")
    bekle("kapalı sunucu bekleniyor", lambda: "Sunucu kapalı" in (etkin()["hata"] or ""))
    resim("2-sunucu-kapali")
    sunucu(kapali)
    bekle("sunucu açılınca sayfa kendiliğinden geliyor", lambda: etkin()["baslik"] == "Ana" and not etkin()["hata"])

    if SISTEM != "Linux" and shutil.which("openssl"):
        pem = [os.path.join(ev, "c.pem"), os.path.join(ev, "k.pem")]
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-subj", "/CN=localhost",
                        "-out", pem[0], "-keyout", pem[1]], capture_output=True)
        tls = sunucu(sertifika=pem)
        tuy(f"https://localhost:{tls.server_port}/")
        bekle("yerel sunucunun kendinden imzalı sertifikası kabul ediliyor", lambda: etkin()["baslik"] == "Ana")

    indirilenler = os.path.join(ev, "Downloads")
    os.makedirs(indirilenler, exist_ok=True)
    tuy(kok + "/uzun")
    bekle("uzun sayfa açılıyor", lambda: etkin()["baslik"] == "Uzun")
    if SISTEM != "Linux":
        tuy(">ekran")
        bekle("tam sayfa ekran görüntüsü kaydediliyor", lambda: any(a.endswith(".png") for a in os.listdir(indirilenler)))
        for a in os.listdir(indirilenler):
            en, boy = (int.from_bytes(open(os.path.join(indirilenler, a), "rb").read(24)[i:i + 4], "big") for i in (16, 20))
            print(f"       {a}: {en}x{boy}")
            sonuclar.append(("ekran görüntüsü sayfanın tamamı", boy > 5000))

    tuy(">mobil")
    bekle("telefon görünümü", lambda: etkin()["baslik"] == "Uzun" and not etkin()["yukleniyor"])
    time.sleep(1.5)
    resim("3-mobil")
    tuy(">mobil")

    tuy(kok + "/api")
    bekle("JSON açılıyor", lambda: etkin()["adres"].endswith("/api") and not etkin()["yukleniyor"])
    tuy(">menu")
    time.sleep(2)
    resim("4-json-menu")
    tuy(">menu")
    tuy(f">api curl -X POST {kok}/api -H 'Authorization: Bearer x' -d a=1")
    bekle("API istemcisi açılıyor", lambda: etkin()["adres"] == "tuy:api")
    time.sleep(1)
    resim("5-api")
    tuy(">yan")
    tuy(">yeni")
    time.sleep(2)
    resim("6-baslangic")
    tuy(">yan")

    tuy(">sekme 1")
    time.sleep(1)
    acik = len(durum()["sekmeler"])
    if SISTEM == "Linux":
        subprocess.run(["xdotool", "mousemove", "600", "79", "click", "1"])
    if yaz("^t"):
        bekle("Ctrl/Cmd+T sayfa odaktayken çalışıyor", lambda: len(durum()["sekmeler"]) == acik + 1, 6)
        yaz(kok.replace("http://", "") + "/uzun")
        time.sleep(1)
        resim("7-oneriler")

    time.sleep(1)
    dolu = [s["adres"] for s in durum()["sekmeler"] if s["adres"]]
    tuy(">cik")
    surec.wait(15)
    sonuclar.append(("kapanıyor", True))
    print("TAMAM  kapanıyor")
    surec = subprocess.Popen([PROGRAM], env=ortam, stdout=gunluk, stderr=gunluk)
    bekle("oturum geri geliyor", lambda: [s["adres"] for s in durum()["sekmeler"]] == dolu, 40)
    bekle("geri gelen sekmelerden yalnızca biri bellekte", lambda: sum(s["bellekte"] for s in durum()["sekmeler"]) <= 1, 3)
finally:
    try:
        tuy(">cik")
        surec.wait(10)
    except Exception:
        surec.kill()
    gunluk.close()
    metin = open(os.path.join(ev, "gunluk.txt"), errors="replace").read().strip()
    if metin:
        print("--- program çıktısı ---\n" + metin[-2000:])

hatali = [ad for ad, tamam in sonuclar if not tamam]
print(f"\n{len(sonuclar) - len(hatali)}/{len(sonuclar)} başarılı")
sys.exit(1 if hatali else 0)
