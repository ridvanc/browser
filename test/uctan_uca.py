"""Windows/macOS sürümünün uçtan uca denemesi.

    python3 test/uctan_uca.py PROGRAM [EKRAN_GÖRÜNTÜSÜ_KLASÖRÜ]

Programı gerçek pencereyle açar, yerel bir sunucudaki sayfaları gezdirir ve `--durum` çıktısına bakar.
Kendi ayarların etkilenmesin diye geçici bir ev klasöründe çalışır.
"""
import base64, http.server, json, os, platform, re, subprocess, sys, tempfile, threading, time, ssl, shutil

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
    "/js": "<title>js yok</title><script>document.title='js var'</script>",
    "/cerez": "<title>.</title><script>document.title=(document.cookie+(localStorage.x||''))||'temiz';document.cookie='a=1;max-age=999';localStorage.x='2'</script>",
    "/dugme": "<title>Dugme</title><button autofocus onclick=\"window.open('/pencere','p','width=300,height=200')\">aç</button>",
    "/pencere": "<title>P</title><script>opener.document.title='acan bulundu';window.close()</script>",
    "/ag": "<title>Ag</title><script>(async()=>{for(const [y,a] of [['/api'],['/gonder',{method:'POST',body:'ad=1',headers:{'X-Deneme':'1'}}],['/olmayan'],['/yonlen']])"
           "await fetch(y,a);await new Promise(t=>{const s=document.createElement('script');s.src='http://127.0.0.1:{b}/x.js';s.onload=t;document.head.append(s)});document.title='Ag bitti'})()</script>",
    "/konsol": "<title>Konsol</title><script>console.log('%s kez', 3, {a: 1});console.warn('dikkat');setTimeout(()=>{document.title='Konsol bitti';throw new Error('patladi')},200)</script><img src=/yok.png>",
    "/sahte": "<title>.</title><script>fetch('/api').then(y=>y.json()).then(v=>{const x=new XMLHttpRequest();x.open('POST','/gonder');x.onload=()=>document.title=v.ad+' '+x.status+' '+x.responseText;x.send('a')})</script>",
    "/genis": "<title>Genis</title><meta name=viewport content='width=device-width'><script>onload=()=>fetch('/olcu/'+innerWidth)</script><style>html{height:100%;background:#336699}</style><script>onclick=()=>fetch('/tik')</script><p>genişlik",
    "/giris": "<title>Giris</title><form action=/girildi><input name=ad value=ali><input type=password name=sifre autofocus oninput=\"document.title='doldu '+value\"><button>Gir</button></form>",
    "/kaydol": "<title>Kaydol</title><form action=/girildi><input name=ad value=yeni1><input type=password autocomplete=new-password name=sifre autofocus oninput=\"document.title='uzun '+value.length\"><button>Kaydol</button></form>",
    "/girildi": "<title>Girildi</title>",
    "/kimlik-ic": "<script>parent.postMessage(navigator.platform+new Date(0).getTimezoneOffset(),'*')</script>",
    "/kimlik": """<title>Kimlik</title><textarea></textarea><iframe src="http://localhost:{b}/kimlik-ic"></iframe><script>
        const t=document.createElement('canvas'),k=t.getContext('2d');t.width=200;t.height=40;k.font='15px serif';k.fillText('Cwm fjord',2,20);k.arc(150,20,12,0,7);k.fill();
        const f=document.createElement('iframe');document.body.append(f);const g=document.createElement('canvas').getContext('webgl');
        const y=new Date(2026,6,1,12);
        onmessage=(e)=>fetch('/kimlik-yaz',{method:'POST',body:JSON.stringify({ajan:navigator.userAgent,platform:navigator.platform,cekirdek:navigator.hardwareConcurrency,dil:navigator.language,
          saat:Intl.DateTimeFormat().resolvedOptions().timeZone,fark:y.getTimezoneOffset(),an:+y,metin:String(y),ekran:[screen.width,screen.height],en:innerWidth,tuval:t.toDataURL(),ayni:t.toDataURL()===t.toDataURL(),
          kart:g&&g.getExtension('WEBGL_debug_renderer_info')&&g.getParameter(37446),bos:f.contentWindow.navigator.platform,ic:e.data,cerez:document.cookie})}).then(()=>{document.cookie='kalici=1;max-age=9999';document.title='bitti'});</script>""",
    "/ac": "<title>Ac</title><script>function bos(){const p=window.open('');p.document.write('merhaba');document.title='yazildi '+p.document.body.textContent;p.close()}"
           "function blob(){window.open(URL.createObjectURL(new Blob(['<script>opener.document.title=\"blob acildi\";close()<\\/script>'],{type:'text/html'})))}</script>",
    "/bag": "<title>Bag</title><a id=a href='/uzun' target=_blank>aç</a><script>a.focus()</script>",
}
istekler = []
kimlikler = []


class Yanit(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        yol = self.path.split("?")[0]
        istekler.append(yol)
        tur, govde = "text/html; charset=utf-8", SAYFALAR.get(yol)
        if yol == "/x.js":
            tur, govde = "text/javascript", "window.reklam=1"
        elif yol == "/api":
            tur, govde = "application/json", json.dumps({"ad": "tüy", "liste": [1, {"a": None}]})
        elif yol == "/sayilar":  # charset yok, sayfanın stili yasak
            tur, govde = "application/json", '{"no": 12345678901234567890, "fiyat": 10.50, "ad": "tüy"}'
        elif yol == "/oneri":
            tur, govde = "application/json", json.dumps(["", ["tüy kalem", "tüy nedir"]])
        elif yol in ("/dosya.bin", "/agir.bin", "/alan"):
            govde = ""
        elif yol == "/spa/ikinci":
            govde = "<title>Spa</title>"
        elif yol == "/kim":  # giriş yapılan site: çerezi sunucu verir, sayfa kendi deposuna da yazar
            giren = self.path.partition("?gir=")[2]
            kim = giren or dict(p.split("=", 1) for p in (self.headers.get("Cookie") or "").split("; ") if "=" in p).get("kim", "yok")
            govde = f"<title>.</title><a id=a href='/kim' target=_blank>aç</a><script>if('{giren}')localStorage.kim='{giren}';document.title='{kim}/'+(localStorage.kim||'yok');a.focus()</script>"
        elif yol == "/gonder":
            self.rfile.read(int(self.headers.get("Content-Length") or 0))
            govde = "alindi"
        elif yol == "/kimlik-yaz":
            gelen = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            kimlikler.append(dict(gelen, basliklar={ad: self.headers.get(ad) or "" for ad in ("User-Agent", "Accept-Language", "Sec-CH-UA")}))
            govde = ""
        elif yol == "/yonlen":
            self.send_response(302)
            self.send_header("Location", "/api")
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        if govde is None:
            self.send_error(404)
            return
        if yol in ("/dosya.bin", "/agir.bin"):
            parca = 1 if yol == "/dosya.bin" else 10
            self.send_response(200)
            self.send_header("Content-Disposition", f"attachment; filename={'deneme' if parca == 1 else 'agir'}.bin")
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Length", str(5000 * parca))
            self.end_headers()
            for _ in range(parca):
                self.wfile.write(b"x" * 5000)
                time.sleep(0.6 if parca > 1 else 0)
            return
        if yol == "/alan":
            govde = "<title>" + (self.headers.get("Cookie") or "temiz") + "</title>"
        veri = govde.replace("{b}", str(self.server.server_port)).encode()
        self.send_response(200)
        self.send_header("Content-Type", tur)
        self.send_header("Content-Length", str(len(veri)))
        if yol == "/sayilar":
            self.send_header("Content-Security-Policy", "default-src 'none'")
        if yol == "/alan":
            self.send_header("Set-Cookie", "oturum=1; Domain=site.localhost; Path=/; HttpOnly; Max-Age=999")
        if yol == "/kim" and giren:
            self.send_header("Set-Cookie", f"kim={giren}; Path=/; HttpOnly; Max-Age=999")
        self.end_headers()
        self.wfile.write(veri)

    do_POST = do_GET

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
# API istemcisinin kayıtlı istekleri ve değişkenleri veri klasöründe
veri = {"Windows": os.path.join(ev, "Local", "Tuy"), "Darwin": ayar}.get(SISTEM, os.path.join(ev, "data", "tuy"))
os.makedirs(veri, exist_ok=True)
gunluk = open(os.path.join(ev, "gunluk.txt"), "wb")
# Mac'te şifre anahtarı Anahtar Zinciri'nde durur: gerçek bir kullanıcının zincirine dokunmamak için yalnızca GitHub'ın makinesinde denenir
SIFRE_DENE = SISTEM != "Darwin" or os.environ.get("GITHUB_ACTIONS") == "true"
if SISTEM == "Darwin" and SIFRE_DENE:
    os.makedirs(os.path.join(ev, "Library", "Keychains"), exist_ok=True)
    os.makedirs(os.path.join(ev, "Library", "Preferences"), exist_ok=True)
    zincir = os.path.join(ev, "Library", "Keychains", "login.keychain-db")
    for is_ in (["create-keychain", "-p", "deneme", zincir], ["default-keychain", "-d", "user", "-s", zincir], ["list-keychains", "-d", "user", "-s", zincir], ["unlock-keychain", "-p", "deneme", zincir]):
        subprocess.run(["security", *is_], env=ortam, timeout=20)
sonuclar = []


def tuy(*argumanlar):
    return subprocess.run([PROGRAM, *argumanlar], env=ortam, capture_output=True, timeout=30)


def durum():
    cikti = tuy("--durum").stdout.decode("utf-8", "replace").strip()
    return json.loads(cikti) if cikti else None


def etkin():
    d = durum()
    return next((s for s in d["sekmeler"] if s["etkin"]), {}) if d else {}


def yonetim(ad):
    """Tüy'ün kendi ekranlarının durumu: geçmiş, yer imleri, indirilenler, açılan son sağ tık menüsü, öneriler..."""
    return durum()["yonetim"][ad]


def ag(son):
    """Ağ izleyicide adresi `son` ile biten istekler, geliş sırasıyla."""
    return [s for s in (durum() or {}).get("ag") or [] if s["adres"].endswith(son)]


def konsol(tur):
    return [s["metin"] for s in (durum() or {}).get("konsol") or [] if s["tur"] == tur]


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
            print("       etkin:", json.dumps(etkin(), ensure_ascii=False), flush=True)
            print("       durum:", json.dumps(durum(), ensure_ascii=False)[:900], flush=True)
            if surec.poll() is not None:
                print(f"       program kapanmış, çıkış kodu: {surec.poll() & 0xffffffff:#x}", flush=True)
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
    if os.environ.get("RESIM_GUNLUK") == "true" and os.path.exists(yol):
        kucuk = yol[:-3] + "jpg"
        if SISTEM == "Darwin":
            subprocess.run(["sips", "-s", "format", "jpeg", "-s", "formatOptions", "55", "-Z", "1500", yol, "--out", kucuk], capture_output=True)
        else:
            subprocess.run(["powershell", "-NoProfile", "-Command", f"Add-Type -AssemblyName System.Drawing;[System.Drawing.Image]::FromFile('{yol}').Save('{kucuk}',[System.Drawing.Imaging.ImageFormat]::Jpeg)"])
        print("RESIM", ad, base64.b64encode(open(kucuk, "rb").read()).decode(), flush=True)
        os.remove(kucuk)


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


def tikla(x, y):
    """Ekranın bu noktasına gerçek fare tıklaması."""
    import ctypes
    if SISTEM == "Linux":
        subprocess.run(["xdotool", "mousemove", str(x), str(y), "sleep", "0.3", "click", "1"])
    if SISTEM == "Windows":
        fare = ctypes.windll.user32
        fare.SetCursorPos(x, y)
        time.sleep(0.5)
        for olay in (1, 2, 4):  # oynat, bas, bırak
            fare.mouse_event(olay, 1 if olay == 1 else 0, 0, 0, 0)
            time.sleep(0.2)
    elif SISTEM == "Darwin":
        class Nokta(ctypes.Structure):
            _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]
        cg = ctypes.CDLL("/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices")
        cg.CGEventCreateMouseEvent.restype = ctypes.c_void_p
        cg.CGEventCreateMouseEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint32, Nokta, ctypes.c_uint32]
        cg.CGEventPost.argtypes = [ctypes.c_uint32, ctypes.c_void_p]
        for olay in (5, 1, 2):  # oynat, bas, bırak
            cg.CGEventPost(0, cg.CGEventCreateMouseEvent(None, olay, Nokta(x, y), 0))
            time.sleep(0.4)


def sifreler():
    """Şifre kaydetme, doldurma ve Chrome dosyası. İlk hatada durur: sistem anahtarı vermiyorsa gerisi de çalışmaz."""
    global surec

    def sart(ad, kosul, sure=8):
        if not bekle("şifre: " + ad, kosul, sure):
            raise RuntimeError(f"şifre denemesi durdu: {ad}")

    def giris_ac(kayit):
        tuy(kok + "/giris")
        sart(f"giriş formunda {kayit} kayıt", lambda: durum()["sifre"]["sayfada"] == kayit)

    def odakla():
        if SISTEM != "Linux":
            return  # alan kendiliğinden odaklanır
        # Odağı almak için konsol açılır, sayfaya tıklanır, sonra alan seçilir
        for _ in range(2):
            tuy(">konsol document.querySelector('[name=sifre]').focus()")
            subprocess.run(["xdotool", "mousemove", "600", "400", "click", "1"])
            time.sleep(0.7)
        tuy(">konsol document.querySelector('[name=sifre]').focus()")
        time.sleep(0.5)

    giris_ac(0)
    odakla()
    yaz("gizli1")
    enter()
    sart("giriş yapınca soruyor", lambda: durum()["sifre"]["soru"] and etkin()["baslik"] == "Girildi")
    resim("14-sifre-sorusu")
    tuy(">sifre-kaydet")
    kasa = os.path.join(veri, "sifreler.bin")
    sart("dosyaya şifreli yazılıyor", lambda: b"gizli1" not in open(kasa, "rb").read() and not durum()["sifre"]["soru"])

    # Yeni açılan program anahtarı sistemden almalı
    tuy(">cik")
    surec.wait(15)
    surec = subprocess.Popen([PROGRAM, kok + "/giris"], env=ortam, stdout=gunluk, stderr=gunluk)
    sart("yeniden açılınca bulunuyor", lambda: durum()["sifre"]["sayfada"] == 1, 40)
    tuy(">doldur")
    sart("dolduruluyor", lambda: etkin()["baslik"] == "doldu gizli1")
    dosya = os.path.join(ev, "Chrome Şifreler.csv")
    open(dosya, "w", encoding="utf-8").write(f'name,url,username,password,note\nyerel,{kok}/giris,veli,"a,b""c",\nuyg,android://x@com.uyg/,ali,1,\n')
    tuy(">sifre-al " + dosya)
    sart("Chrome dosyası alınıyor", lambda: durum()["sifre"]["dosya"])
    giris_ac(2)
    resim("15-sifreler")
    tuy(">sifre")

    # Alanın altında açılan liste: ilk satıra gerçek fareyle basılır
    def oneriden_sec(yol, resim_adi):
        tuy(kok + yol)
        sart(f"{yol} açılıyor", lambda: etkin()["adres"].endswith(yol) and not etkin()["yukleniyor"])
        odakla()
        sart("öneri listesi açılıyor", lambda: durum()["sifre"]["oneri"])
        time.sleep(1)
        resim(resim_adi)
        (sol, ust, en, _), (px, py, olcek) = durum()["sifre"]["oneri"], durum()["pencere"][:3]
        x, y = sol + en / 2, ust + 26
        if SISTEM == "Darwin":
            tikla(px / olcek + x, py / olcek + y)
        else:
            tikla(int(px + x * olcek), int(py + y * olcek))

    oneriden_sec("/giris", "16-oneri")
    sart("öneriden seçilen hesap yazılıyor", lambda: etkin()["baslik"] == "doldu gizli1")
    sart("öneri seçilince kapanıyor", lambda: not durum()["sifre"]["oneri"])
    oneriden_sec("/kaydol", "17-guclu-sifre")
    sart("güçlü şifre yazılıyor ve kaydediliyor", lambda: etkin()["baslik"] == "uzun 20" and durum()["sifre"]["sayfada"] == 3)


def enter():
    if SISTEM == "Windows":
        return yaz("~")
    komut = ["osascript", "-e", 'tell application "System Events" to key code 36'] if SISTEM == "Darwin" else ["xdotool", "key", "Return"]
    return subprocess.run(komut, capture_output=True).returncode == 0


def fare(komut):
    subprocess.run(["xdotool", *komut.split()])


def cek(x, y, x2, y2):
    """Windows'ta basılı tutup sürükler."""
    import ctypes
    fare = ctypes.windll.user32
    fare.SetCursorPos(int(x), int(y))
    time.sleep(0.4)
    fare.mouse_event(2, 0, 0, 0, 0)
    for i in range(1, 11):
        time.sleep(0.06)
        fare.SetCursorPos(int(x + (x2 - x) * i / 10), int(y + (y2 - y) * i / 10))
    time.sleep(0.3)
    fare.mouse_event(4, 0, 0, 0, 0)
    time.sleep(0.5)


def yer(x, y):
    """Pencerenin içindeki noktanın ekrandaki yeri; eksi değer sağdan ya da alttan sayılır."""
    sol, ust, olcek, en, boy = durum()["pencere"]
    return int(sol + (x if x >= 0 else en + x) * olcek), int(ust + (y if y >= 0 else boy + y) * olcek)


def bolunmus_ekran():
    """İki sekme yan yana: ölçüler, etkin yarı, uyutma, kapatma."""
    adresler = lambda: [s["adres"][len(kok):] for s in durum()["sekmeler"]]
    tuy(kok + "/uzun")
    bekle("bölünecek sayfa açılıyor", lambda: etkin()["baslik"] == "Uzun")
    adet, en = len(durum()["sekmeler"]), durum()["pencere"][3]
    tuy(">bol")
    bekle("ekran bölünüyor, yanında yeni sekme", lambda: len(durum()["sekmeler"]) == adet + 1 and etkin()["adres"] == "" and durum()["sekmeler"][durum()["bolme"]]["baslik"] == "Uzun", 6)
    time.sleep(0.7)
    resim("19-bol-bos")
    istekler.clear()
    tuy(">git " + kok + "/genis")
    olcu = lambda: [int(y[6:]) for y in istekler if y.startswith("/olcu/")]
    bekle("sayfa yalnızca kendi yarısını kaplıyor", lambda: olcu() and abs(olcu()[-1] - (en - 24) / 2) <= 3)
    bekle("iki yarı da bellekte", lambda: etkin()["bellekte"] and durum()["sekmeler"][durum()["bolme"]]["bellekte"], 5)
    bekle("sayfanın rengi arayüze geliyor", lambda: etkin()["renk"] == "336699", 5)
    time.sleep(1)
    resim("20-bol")
    tikla(*yer(en / 4, 300))
    bekle("tıklanan yarı etkin oluyor", lambda: etkin()["baslik"] == "Uzun" and durum()["bolme"] is not None, 6)
    tikla(*yer(en * 3 / 4, 300))
    bekle("öteki yarıya dönülüyor", lambda: etkin()["baslik"] == "Genis" and durum()["bolme"] is not None, 6)
    tuy(">uyut")
    time.sleep(0.7)
    bekle("görünen yarı uyutulmuyor", lambda: durum()["sekmeler"][durum()["bolme"]]["bellekte"], 1)
    if SISTEM != "Linux":  # WebKitGTK hangi sürecin kimin olduğunu söylemez
        bekle("bellek dökümü siteyi adıyla gösteriyor", lambda: any(ad == kok[7:] and tur == "site" and mb > 0 for ad, mb, tur in durum()["surecler"]))
    print("       bellek:", durum()["surecler"])
    tuy(">bol")
    bekle("bölme kalkıyor, sekmeler duruyor", lambda: durum()["bolme"] is None and len(durum()["sekmeler"]) == adet + 1, 5)
    tuy(">bol")
    bekle("yeniden bölünüyor", lambda: durum()["bolme"] is not None and etkin()["adres"] == "", 5)
    tuy(">kapat")
    bekle("kapanan yarının yerini öteki alıyor", lambda: durum()["bolme"] is None and etkin()["baslik"] == "Genis" and adresler().count("") == 0, 5)
    if SISTEM == "Windows":
        cercevesiz_pencere()
    tuy(">kapat")
    tuy(">kapat")


def iki_kullanici():
    """Aynı sitede bir sekmede bir kullanıcı, ötekinde başkası girmiş kalır. Sonda ikisinin de sekmesi açık bırakılır."""
    sekmeler = lambda: [(s["baslik"], s["kullanici"]) for s in durum()["sekmeler"] if "/kim" in s["adres"]]
    kim = lambda: (etkin()["baslik"], etkin()["kullanici"])
    sec = lambda ad: tuy(f">sekme {next(i for i, s in enumerate(durum()['sekmeler'], 1) if '/kim' in s['adres'] and s['kullanici'] == ad)}")
    tuy(kok + "/kim?gir=ali")
    bekle("kullanıcı: birincisi giriş yapıyor", lambda: kim() == ("ali/ali", None))
    tuy(">git " + kok + "/kim")
    bekle("kullanıcı: girişi kalıcı", lambda: etkin()["adres"].endswith("/kim") and kim() == ("ali/ali", None))
    tuy(">kullanici")
    bekle("kullanıcı: aynı sayfa ikincisiyle girişsiz açılıyor", lambda: kim() == ("yok/yok", "2. kullanıcı"))
    time.sleep(1)
    resim("23-iki-kullanici")
    tuy(">git " + kok + "/kim?gir=veli")
    bekle("kullanıcı: ikincisi de giriş yapıyor", lambda: kim() == ("veli/veli", "2. kullanıcı"))
    tuy(">git " + kok + "/kim")
    bekle("kullanıcı: ikisi yan yana girişli", lambda: etkin()["adres"].endswith("/kim") and sekmeler() == [("ali/ali", None), ("veli/veli", "2. kullanıcı")])
    sec(None)
    tuy(">yenile")
    time.sleep(1)
    bekle("kullanıcı: birincisi yenileyince de kendisi", lambda: kim() == ("ali/ali", None) and not etkin()["yukleniyor"])
    tuy(">uyut")
    bekle("kullanıcı: ikincisi uyuyor", lambda: [s["bellekte"] for s in durum()["sekmeler"] if s["kullanici"]] == [False], 5)
    tuy(">kullanici")
    bekle("kullanıcı: kısayol açık olan sekmesine götürüyor, uyanınca girişi duruyor", lambda: etkin()["bellekte"] and not etkin()["yukleniyor"] and kim() == ("veli/veli", "2. kullanıcı") and len(sekmeler()) == 2)
    tuy(">sekme-is cogalt %d" % etkin()["id"])
    bekle("kullanıcı: çoğaltılan sekme de onun", lambda: sekmeler()[1:] == [("veli/veli", "2. kullanıcı")] * 2)
    tuy(">kapat")
    bekle("kullanıcı: çoğaltılan kapanıyor", lambda: len(sekmeler()) == 2, 5)
    tuy(">geri-al")
    bekle("kullanıcı: geri açılan sekme de onun", lambda: len(sekmeler()) == 3 and kim() == ("veli/veli", "2. kullanıcı"))
    time.sleep(1)
    if enter():
        bekle("kullanıcı: sayfanın açtığı sekme de onun", lambda: len(sekmeler()) == 4 and kim() == ("veli/veli", "2. kullanıcı"))
        tuy(">kapat")
    tuy(">kapat")
    tuy(">kullanici-adi Yönetici")
    bekle("kullanıcı: adı değişiyor", lambda: etkin()["kullanici"] == "Yönetici" and len(sekmeler()) == 2, 5)
    time.sleep(1)
    resim("24-kullanici-adi")
    tuy(">temizle")
    bekle("kullanıcı: site verisi yalnızca kendisinden siliniyor", lambda: kim() == ("yok/yok", "Yönetici"))
    sec(None)
    tuy(">yenile")
    time.sleep(1)
    bekle("kullanıcı: ötekinin girişi duruyor", lambda: kim() == ("ali/ali", None) and not etkin()["yukleniyor"])
    sec("Yönetici")
    tuy(">git " + kok + "/kim?gir=veli")
    bekle("kullanıcı: yeniden giriyor", lambda: kim() == ("veli/veli", "Yönetici"))
    tuy(">git " + kok + "/kim")
    tuy(">kullanici deneme")
    bekle("kullanıcı: üçüncüsü adıyla açılıyor", lambda: kim() == ("yok/yok", "deneme"))
    tuy(">git " + kok + "/kim?gir=can")
    bekle("kullanıcı: üçüncüsü giriyor", lambda: kim() == ("can/can", "deneme"))
    tuy(">kullanici-sil deneme")
    bekle("kullanıcı: silinince sekmesi kapanıyor", lambda: [ad for _, ad in sekmeler()] == [None, "Yönetici"], 5)
    tuy(">kullanici deneme")
    bekle("kullanıcı: aynı adla açılan yenisi girişsiz", lambda: kim() == ("yok/yok", "deneme"))
    tuy(">kullanici-sil deneme")
    bekle("kullanıcı: geriye ikisi kalıyor", lambda: sekmeler() == [("ali/ali", None), ("veli/veli", "Yönetici")], 5)


def yeniden_acilinca():
    """Program kapanıp açılınca kullanıcılar ve girişleri duruyor, silinenin verisi kalmıyor. Çerez silmek hepsini kapsıyor."""
    sekmeler = lambda: [s["kullanici"] if "/kim" in s["adres"] else "-" for s in durum()["sekmeler"]]
    kim = lambda: (etkin()["baslik"], etkin()["kullanici"])
    girisler = [(None, "ali/ali"), ("Yönetici", "veli/veli")]
    for ad, giris in girisler:
        tuy(f">sekme {sekmeler().index(ad) + 1}")
        bekle(f"kullanıcı: yeniden açılınca girişi duruyor, {giris}", lambda: kim() == (giris, ad) and not etkin()["yukleniyor"])
    if SISTEM != "Darwin":
        ust, on = (os.path.join(veri, "web", "EBWebView"), "WV2Profile_kullanici-") if SISTEM == "Windows" else (veri, "web-")
        klasorler = lambda: [k for k in os.listdir(ust) if k.startswith("web-") or "kullanici-" in k]
        kayit = lambda: open(os.path.join(veri, "kullanicilar.tsv"), encoding="utf-8").read()
        if not bekle("kullanıcı: silinenin klasörü de gidiyor", lambda: klasorler() == [on + "2"] and kayit() == "2\tYönetici\n", 20):
            print("       klasörler:", sorted(os.listdir(ust)), "kayıt:", repr(kayit()))
    tuy(">kimlik cerez-sil")
    tuy(">kimlik yeni")
    for ad, _ in girisler:
        tuy(f">sekme {sekmeler().index(ad) + 1}")
        bekle(f"kullanıcı: çerezler silinince {ad or 'asıl kullanıcı'} da çıkmış oluyor", lambda: kim() == ("yok/yok", ad))
    tuy(">kimlik cerez-sil")
    tuy(">kimlik gercek")
    tuy(">kimlik")
    time.sleep(1)


def motor_surecleri(kosul):
    """Windows: bu denemenin WebView2 süreçlerinden komut satırı `kosul`a uyanlar."""
    kod = (f"Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object {{ $_.CommandLine {kosul} -and "
           f"$_.CommandLine -like '*{os.path.basename(ev)}*' }} | ForEach-Object {{ $_.ProcessId }}")
    return [int(n) for n in subprocess.run(["powershell", "-NoProfile", "-Command", kod], capture_output=True, text=True).stdout.split()]


def sayfa_surecleri():
    """Bu programın sayfa çizen süreçleri (arayüzünki dahil)."""
    if SISTEM == "Windows":
        return motor_surecleri("-like '*--type=renderer*'")
    ust, ad = {}, {}
    for n in filter(str.isdigit, os.listdir("/proc")):
        try:
            satir = open(f"/proc/{n}/stat").read()
        except OSError:
            continue
        ad[n], ust[n] = satir[satir.index("(") + 1:satir.rindex(")")], satir[satir.rindex(")") + 2:].split()[1]

    def bizim(n):
        while n in ust and n != str(surec.pid):
            n = ust[n]
        return n == str(surec.pid)

    return [int(n) for n in ust if ad[n].startswith("WebKitWebProc") and bizim(n)]


def surecler_olunce():
    """Sayfaların ve arayüzün süreçleri ölünce (çökme, bellek yetmemesi) hepsi geri geliyor."""
    tuy(kok + "/uzun?cokme")
    bekle("çökecek sayfa açılıyor", lambda: etkin()["baslik"] == "Uzun" and not etkin()["yukleniyor"])
    arka = [s["id"] for s in durum()["sekmeler"] if s["bellekte"] and not s["etkin"]]
    olenler = sayfa_surecleri()
    print("       öldürülen süreçler:", olenler, "arkada açık sekmeler:", arka)
    for n in olenler:
        try:
            os.kill(n, 9)  # Windows'ta da süreci hemen bitirir
        except OSError:
            pass
    time.sleep(3)
    tuy(">konsol 6*7")
    bekle("çöken sayfa geri geliyor", lambda: olenler and "42" in konsol("sonuc"))
    bekle("arkada çöken sekme uyumuş sayılıyor", lambda: arka and not any(s["bellekte"] for s in durum()["sekmeler"] if s["id"] in arka), 5)
    tuy(">konsol")
    tuy(">yeni")
    time.sleep(1.5)
    if yaz("uzun"):
        bekle("çöken arayüz geri geliyor", lambda: "Uzun" in [s[1] for s in yonetim("oneriler") if s[0] == "sekme"], 8)
        resim("26-cokme-sonrasi")
    tuy(">kapat")
    tuy(">kapat")


def motor_olunce():
    """Windows: WebView2'nin ana süreci ölünce Tüy bunu söyleyip kapanıyor, sekmeler sonraki açılışta duruyor."""
    global surec
    import ctypes
    ileti = lambda: ctypes.windll.user32.FindWindowW("#32770", "Tüy")
    dolu = [s["adres"] for s in durum()["sekmeler"] if s["adres"]]
    olenler = motor_surecleri("-notlike '*--type=*'")
    print("       öldürülen motor:", olenler)
    for n in olenler:
        os.kill(n, 9)
    if bekle("motor ölünce program bunu söylüyor", lambda: olenler and ileti(), 10):
        resim("27-motor-oldu")
        ctypes.windll.user32.PostMessageW(ileti(), 0x10, 0, 0)  # WM_CLOSE
    bekle("söyledikten sonra kapanıyor", lambda: surec.poll() == 1, 10)
    surec = subprocess.Popen([PROGRAM], env=ortam, stdout=gunluk, stderr=gunluk)
    bekle("motor öldükten sonra sekmeler duruyor", lambda: [s["adres"] for s in durum()["sekmeler"]] == dolu, 40)


def acilan_sayfalar():
    """Sayfanın açtığı pencereler, diskteki sayfalar ve JSON görünümü."""
    tuy(kok + "/ac")
    bekle("pencere açacak sayfa", lambda: etkin()["baslik"] == "Ac")
    tuy(">konsol bos()")
    bekle("boş açılan pencerenin içini açanı yazıyor", lambda: etkin()["baslik"] == "yazildi merhaba", 8)
    tuy(">konsol blob()")
    bekle("blob adresi açanına bağlı pencerede açılıyor", lambda: etkin()["baslik"] == "blob acildi", 8)
    tuy(">konsol")
    tuy(">kapat")
    diskte = os.path.join(ev, "site")
    os.makedirs(diskte)
    open(os.path.join(diskte, "a.html"), "w").write("<title>A</title><a id=a href=b.html target=_blank>b</a>")
    open(os.path.join(diskte, "b.html"), "w").write("<title>B</title>")
    tuy(os.path.join(diskte, "a.html"))
    bekle("diskteki sayfa açılıyor", lambda: etkin()["baslik"] == "A")
    tuy(">konsol a.click()")
    bekle("diskteki sayfadan ötekine yeni sekme", lambda: etkin()["baslik"] == "B" and etkin()["adres"].startswith("file://"), 8)
    tuy(">kapat")
    tuy(">konsol")
    tuy(">kapat")
    tuy(kok + "/sayilar")
    bekle("güvenlik kurallı JSON açılıyor", lambda: etkin()["adres"].endswith("/sayilar") and not etkin()["yukleniyor"])
    tuy(">konsol getComputedStyle(document.body).fontFamily + document.querySelector('main').innerText")
    # Yuvarlanmayan sayı Safari 18.4 ister
    bekle("JSON: stil, Türkçe harf ve uzun sayı", lambda: "monospace" in konsol("sonuc")[-1] and "tüy" in konsol("sonuc")[-1] and (SISTEM == "Darwin" or all(s in konsol("sonuc")[-1] for s in ("12345678901234567890", "10.50"))), 8)
    resim("25-json")
    tuy(">konsol")
    tuy(">kapat")


def cercevesiz_pencere():
    """Windows'ta başlık çubuğu yok: düğmeler, taşıma, boyutlandırma ve yuvarlak köşeler arayüzün işi. Etkin sayfa /genis (#336699)."""
    import ctypes
    def piksel(x, y):
        x, y = yer(x, y)
        ekran = ctypes.windll.user32.GetDC(0)
        renk = ctypes.windll.gdi32.GetPixel(ekran, x, y)
        ctypes.windll.user32.ReleaseDC(0, ekran)
        return "%02x%02x%02x" % (renk & 255, renk >> 8 & 255, renk >> 16 & 255)
    print("       pencere:", durum()["pencere"], "ekran:", ctypes.windll.user32.GetSystemMetrics(0), ctypes.windll.user32.GetSystemMetrics(1))
    bekle("sayfanın köşesi yuvarlak", lambda: piksel(9, 47) != "336699" and piksel(9, 70) == "336699" and piksel(30, 47) == "336699", 5)
    tikla(*yer(-69, 16))
    bekle("ekranı kapla düğmesi", lambda: durum()["buyuk"], 6)
    time.sleep(1)
    resim("21-buyuk")
    tikla(*yer(-69, 16))
    bekle("pencere eski boyuna dönüyor", lambda: not durum()["buyuk"], 6)
    time.sleep(0.5)
    once = durum()["pencere"]
    bos = yer(-150, 23)  # pencere düğmelerinin solundaki boşluk
    cek(*bos, bos[0] - 60, bos[1] + 40)
    bekle("pencere boş yerinden tutulup taşınıyor", lambda: abs(durum()["pencere"][0] - once[0] + 60) <= 6 and abs(durum()["pencere"][1] - once[1] - 40) <= 6, 5)
    once = durum()["pencere"]
    bos = yer(-150, 23)
    tikla(*bos)
    for i in range(1, 6):
        ctypes.windll.user32.SetCursorPos(bos[0] - 20 * i, bos[1] + 20 * i)
        time.sleep(0.1)
    bekle("tek tık pencereyi fareye yapıştırmıyor", lambda: durum()["pencere"] == once, 1)
    ust = yer(300, 1)
    cek(*ust, ust[0], ust[1] + 50)
    bekle("üst kenardan boyutlandırılıyor", lambda: abs(durum()["pencere"][4] * once[2] - once[4] * once[2] + 50) <= 8, 5)
    resim("22-pencere")


def kimlik_dene():
    """Parmak izi: sayfanın gördüğü ve sunucuya giden değerler birlikte değişmeli."""
    def sonra(komut):
        """Komutu çalıştırır, yeniden kurulan sayfanın gördüklerini döndürür."""
        onceki = len(kimlikler)
        tuy(komut)
        bitis = time.time() + 20
        while len(kimlikler) == onceki and time.time() < bitis:
            time.sleep(0.2)
        time.sleep(0.3)
        return kimlikler[-1] if len(kimlikler) > onceki else {}

    gercek = sonra(kok + "/kimlik")
    bekle("kimlik kapalıyken durum boş", lambda: not durum()["kimlik"]["acik"] and gercek["ic"].startswith(gercek["platform"]), 1)
    ilk = sonra(">kimlik windows")
    print("       ", {ad: deger for ad, deger in ilk.items() if ad != "tuval"}, flush=True)
    bekle("sayfa Windows'ta Chrome görüyor", lambda: ilk["platform"] == "Win32" and "Windows NT 10.0" in ilk["ajan"] and "Chrome/" in ilk["ajan"], 1)
    bekle("sunucuya giden kimlik de aynı", lambda: ilk["basliklar"]["User-Agent"] == ilk["ajan"], 1)
    if SISTEM == "Windows":
        bekle("Sec-CH-UA başlığı Chrome diyor", lambda: "Google Chrome" in ilk["basliklar"]["Sec-CH-UA"], 1)
    bekle("çerçeveler de aynı kimlikte", lambda: ilk["bos"] == "Win32" and ilk["ic"].startswith("Win32"), 1)
    bekle("ekran pencereden küçük değil, ekran kartı uyuyor", lambda: ilk["ekran"][0] >= ilk["en"] and (ilk["kart"] is None or "Direct3D11" in ilk["kart"]), 1)
    bekle("çizim izi gerçeğinden farklı ve kararlı", lambda: ilk["tuval"] != gercek["tuval"] and ilk["ayni"], 1)
    bekle("aynı kimlik yenileyince de aynı", lambda: (lambda k: k["tuval"] == ilk["tuval"] and k["ekran"] == ilk["ekran"])(sonra(">yenile")), 1)
    tuy(">kimlik")
    time.sleep(1.5)
    resim("16-kimlik")
    yeni = sonra(">kimlik yeni")
    bekle("yeni kimlik başka iz bırakıyor", lambda: yeni["platform"] == "Win32" and yeni["tuval"] not in (ilk["tuval"], gercek["tuval"]), 1)
    tokyo = sonra(">kimlik saat asia/tokyo")
    bekle("saat dilimi değişiyor", lambda: tokyo["saat"] == "Asia/Tokyo" and tokyo["fark"] == -540 and tokyo["an"] == 1782874800000 and "GMT+0900" in tokyo["metin"] and tokyo["ic"] == "Win32-540", 1)
    japonca = sonra(">kimlik dil ja-JP")
    bekle("dil değişiyor", lambda: japonca["dil"] == "ja-JP" and (SISTEM != "Windows" or japonca["basliklar"]["Accept-Language"].startswith("ja-JP,ja")), 1)
    tuy(">kimlik saat Mars/Olimpos")
    time.sleep(1)
    bekle("olmayan saat dilimi alınmıyor", lambda: durum()["kimlik"]["saat"] == "Asia/Tokyo", 1)
    telefon = sonra(">kimlik iphone")
    bekle("iPhone kimliği sayfayı da daraltıyor", lambda: "iPhone" in telefon["ajan"] and telefon["en"] < 460, 1)
    bekle("çerezler kimlikle birlikte silinmiyor", lambda: "kalici" in telefon["cerez"], 1)
    tuy(">kimlik cerez-sil")
    bekle("çerez silme ayarı açılıyor", lambda: durum()["kimlik"]["cerez_sil"], 5)
    silinen = sonra(">kimlik yeni")
    bekle("istenirse yeni kimlik çerezleri de siliyor", lambda: silinen["cerez"] == "" and silinen["tuval"] != telefon["tuval"], 1)
    tuy(">kimlik cerez-sil")
    tuy(">kimlik")  # aynı komut paneli kapatır
    time.sleep(1)
    donus = sonra(">kimlik gercek")
    farkli = [ad for ad in gercek if ad != "cerez" and donus.get(ad) != gercek[ad]]
    bekle(f"gerçek kimliğe dönülüyor {farkli or ''}", lambda: not farkli, 1)
    tuy(">kapat")


def kendi_sayfalari():
    """Geçmiş, yer imleri, ayarlar, tam ekran."""
    for komut in ("gecmis", "indirilenler", "ayarlar"):
        tuy(">" + komut)
        bekle(f"kendi sayfası: {komut}", lambda: etkin()["adres"] == "tuy:" + komut, 6)
        time.sleep(0.7)
        resim("16-" + komut)
    adet = len(durum()["sekmeler"])
    tuy(">gecmis")
    bekle("kendi sayfası ikinci kez açılmıyor", lambda: etkin()["adres"] == "tuy:gecmis" and len(durum()["sekmeler"]) <= adet, 6)
    tuy(">git " + kok + "/uzun")
    bekle("kendi sayfasından siteye gidiliyor", lambda: etkin()["baslik"] == "Uzun")
    tuy(">yer-imi")
    bekle("yer imi ekleniyor", lambda: yonetim("yer_imleri") == [[kok + "/uzun", "Uzun", ""]], 6)
    dosya = os.path.join(ev, "Bookmarks")
    json.dump({"roots": {"bookmark_bar": {"type": "folder", "name": "Bar", "children": [
        {"type": "url", "name": "Örnek", "url": "https://ornek.com/"},
        {"type": "folder", "name": "İş", "children": [{"type": "url", "name": "Rapor", "url": "https://rapor.com/"}, {"type": "url", "name": "kötü", "url": "javascript:alert(1)"}]}]}}}, open(dosya, "w", encoding="utf-8"))
    tuy(">yer-imi-al " + dosya)
    bekle("Chrome yer imleri klasörleriyle alınıyor", lambda: yonetim("yer_imleri")[1:] == [["https://ornek.com/", "Örnek", ""], ["https://rapor.com/", "Rapor", "İş"]], 6)
    bekle("yer imi çubuğu açılıyor", lambda: [ad for ad, _ in yonetim("cubuk")] == ["Uzun", "Örnek", "İş"], 6)
    resim("17-cubuk")
    tuy(">yer-imleri")
    bekle("kendi sayfası: yer-imleri", lambda: etkin()["adres"] == "tuy:yer-imleri", 6)
    time.sleep(0.7)
    resim("18-yer-imleri")
    tuy(">yer-imi-sil https://rapor.com/")
    tuy(">cubuk")
    bekle("yer imi siliniyor, çubuk kapanıyor", lambda: len(yonetim("yer_imleri")) == 2 and yonetim("cubuk") is None, 6)
    kayit = open(os.path.join(ayar, "ayarlar.conf"), encoding="utf-8").read()
    sonuclar.append(("ayar dosyası korunuyor", "oneri_adresi" in kayit and "yer_imi_cubugu = hayir" in kayit))
    print(("TAMAM  " if sonuclar[-1][1] else "HATA   ") + sonuclar[-1][0])
    boy = durum()["pencere"][3:]
    tuy(">tam-ekran")
    bekle("tam ekran açılıyor", lambda: yonetim("tam"), 8)
    time.sleep(1.5)
    tuy(">tam-ekran")
    bekle("tam ekran kapanıyor", lambda: not yonetim("tam"), 8)
    if SISTEM != "Linux":
        # GitHub'ın Mac ekranı penceremizden küçük: sistem dönüşte ekrana sığdırıyor
        bekle(f"pencere tam ekrandan eski boyuna dönüyor {boy}", lambda: durum()["pencere"][3:] == boy or (SISTEM == "Darwin" and durum()["buyuk"]), 5)
        print("       tam ekrandan önce ve sonra:", boy, durum()["pencere"])
    time.sleep(1.5)
    for son in ("yer-imleri", "gecmis"):  # açtıklarını kapat
        while any(s["adres"] == "tuy:" + son for s in durum()["sekmeler"]):
            tuy(f">sekme {[s['adres'] for s in durum()['sekmeler']].index('tuy:' + son) + 1}")
            tuy(">kapat")
            time.sleep(0.3)


ana = sunucu()
kok = f"http://localhost:{ana.server_port}"
# Öneriler gerçek arama motoruna gitmesin
open(os.path.join(ayar, "ayarlar.conf"), "w", encoding="utf-8").write(f"oneri_adresi = {kok}/oneri?q=%s\n")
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

    tuy(kok + "/ag")
    bekle("istek yollayan sayfa bitti", lambda: etkin()["baslik"] == "Ag bitti")
    tuy(">ag")
    bekle("ağ izleyici açılmadan önce giden istekleri buluyor", lambda: ag("/gonder")[0]["onceki"] and ag("/x.js")[0]["ucuncu"])
    tuy(">yenile")
    bekle("ağ izleyici: sayfa ve durumu", lambda: [(s["durum"], s["tur"], s["yontem"]) for s in ag("/ag")] == [(200, "belge", "GET")])
    bekle("ağ izleyici: gönderilen istek", lambda: [(s["durum"], s["tur"], s["yontem"]) for s in ag("/gonder")] == [(200, "veri", "POST")])
    bekle("ağ izleyici: istek ve yanıt başlıkları", lambda: min(ag("/gonder")[0]["basliklar"]) > 0)
    bekle("ağ izleyici: bulunamayan adres", lambda: [s["durum"] for s in ag("/olmayan")] == [404])
    bekle("ağ izleyici: yönlendirme iki satır", lambda: [s["durum"] for s in ag("/yonlen")] == [302] and [s["durum"] for s in ag("/api")] == [200, 200])
    bekle("ağ izleyici: başka siteye giden istek", lambda: ag("/x.js")[0]["ucuncu"] and not ag("/api")[0]["ucuncu"])
    bekle("ağ izleyici: süre ve boyut", lambda: all(s["sure"] is not None for s in durum()["ag"]) and ag("/api")[0]["bayt"] >= 30)
    print("       ağ:", json.dumps([[s["durum"], s["yontem"], s["adres"][-12:], s["tur"], s["bayt"], s["sure"], s["basliklar"], s["govde"]] for s in durum()["ag"]], ensure_ascii=False))
    time.sleep(1)
    resim("8-ag")
    if SISTEM == "Linux":  # sağ tık menüsü gerçek fareyle; öteki sistemlerde komutları denenir
        x, y = durum()["pencere"][:2]
        fare(f"mousemove {x + 300} {y + 578} click 3 sleep 1 key Escape")  # menü açıkken program yanıt vermez
        bekle("ağ izleyici: sağ tık menüsü", lambda: [m[0] for m in yonetim("menu")][:2] == ["API istemcisinde aç", "Tekrar gönder"], 5)
    adet = len(ag("/api"))
    tuy(f">ag-is tekrar {ag('/api')[0]['n']}")
    bekle("ağ izleyici: istek tekrar gönderiliyor", lambda: len(ag("/api")) == adet + 1 and ag("/api")[-1]["durum"] == 200)
    istekler.clear()
    tuy(f">ag-is tekrar {ag('/gonder')[0]['n']}")
    # WebKitGTK gövdeyi bildirmez: eksik istek yollanmaz
    bekle("ağ izleyici: gövdeli istek tekrar gönderiliyor", lambda: "/gonder" not in istekler if SISTEM == "Linux" else "/gonder" in istekler and len(ag("/gonder")) == 2)
    tuy(f">ag-is api {ag('/gonder')[0]['n']}")
    bekle("ağ izleyici: istek API istemcisinde açılıyor", lambda: etkin()["adres"] == "tuy:api")
    time.sleep(1)
    istekler.clear()
    if enter():
        bekle("ağ izleyici: aktarılan istek gönderiliyor", lambda: durum()["yanit"].startswith("200 OK") and "/gonder" in istekler, 8)
    resim("14-api-aktarim")
    tuy(">kapat")
    if SISTEM != "Linux":
        tuy(kok.replace("localhost", "127.0.0.1") + "/reklam")
        bekle("ağ izleyici: engellenen istek", lambda: [s["engel"] for s in ag("/x.js")] == [True])
        tuy(">kapat")
    tuy(">ag")
    bekle("ağ izleyici kapanınca kayıt tutmuyor", lambda: durum()["cekmece"] == "" and durum()["ag"] is None)

    tuy(kok + "/sahte")
    bekle("sahte yanıt yokken sunucudan geliyor", lambda: etkin()["baslik"] == "tüy 200 alindi")
    tuy('>sahte /api {"ad": "sahte"}')
    tuy(">sahte POST /gond* 503 bakimda")
    bekle("sahte yanıt kuralları", lambda: [(k["yontem"], k["adres"], k["durum"]) for k in durum()["sahte"]] == [("GET", kok + "/api", 200), ("POST", kok + "/gond*", 503)])
    tuy(">yenile")
    bekle("sahte yanıt: açık sekmede", lambda: etkin()["baslik"] == "sahte 503 bakimda")
    istekler.clear()
    tuy(kok + "/sahte?yeni")
    bekle("sahte yanıt: yeni sekmenin ilk isteğinde", lambda: etkin()["baslik"] == "sahte 503 bakimda" and "/api" not in istekler and "/gonder" not in istekler)
    tuy(">sahte sil")
    tuy(">yenile")
    bekle("sahte yanıt kaldırılınca sunucuya gidiyor", lambda: etkin()["baslik"] == "tüy 200 alindi" and durum()["sahte"] == [])
    tuy(">kapat")

    tuy(kok + "/konsol")
    bekle("konsola yazan sayfa bitti", lambda: etkin()["baslik"] == "Konsol bitti")
    tuy(">konsol")
    bekle("konsol açılıyor", lambda: durum()["konsol"] is not None)
    time.sleep(1)
    print("       açılmadan önce yazılanlar:", json.dumps(durum()["konsol"], ensure_ascii=False)[:600])
    tuy(">yenile")
    bekle("konsol: yazılan değerler", lambda: konsol("log") == ["3 kez {a: 1}"] and konsol("warn") == ["dikkat"])
    bekle("konsol: yakalanmamış hata", lambda: any("patladi" in m for m in konsol("error")))
    bekle("konsol: yüklenemeyen dosya", lambda: any("yok.png" in s["metin"] + s["kaynak"] for s in durum()["konsol"] if s["tur"] == "error"))
    bekle("konsol: satırın yeri", lambda: next(s for s in durum()["konsol"] if s["tur"] == "warn")["kaynak"].endswith("/konsol:1"))
    for yazilan, tur, beklenen in [("6*7", "sonuc", "42"), ("await Promise.resolve('x')", "sonuc", '"x"'), ("let y = [5]", "sonuc", "undefined"), ("y", "sonuc", "[5]"),
                                   ("yokki.a", "error", "ReferenceError"), ("a b", "error", "SyntaxError")]:
        tuy(">konsol " + yazilan)
        bekle("konsolda çalışıyor: " + yazilan, lambda: beklenen in konsol(tur)[-1] and konsol("giris")[-1] == yazilan, 6)
    print("       konsol:", json.dumps(durum()["konsol"], ensure_ascii=False)[:1500])
    resim("9-konsol")
    tuy(">konsol")
    bekle("konsol kapanınca kayıt tutmuyor", lambda: durum()["konsol"] is None)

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

    tuy(kok + "/js")
    bekle("sayfa betiği çalışıyor", lambda: etkin()["baslik"] == "js var")
    tuy(">js")
    bekle("JavaScript sekmede kapatılabiliyor", lambda: etkin()["baslik"] == "js yok")
    tuy(">kapat")

    tuy(kok + "/cerez")
    bekle("çerez denemesi temiz başlıyor", lambda: etkin()["baslik"] == "temiz")
    tuy(">yenile")
    bekle("çerez ve depo kalıcı", lambda: etkin()["baslik"] == "a=12")
    tuy(">depo")
    bekle("depo: çerez ve localStorage listeleniyor", lambda: sorted(durum()["depo"]) == [["cerez", "a", "1"], ["yerel", "x", "2"]])
    tuy(">cerez a=5")
    tuy(">yerel y=yeni")
    bekle("depo: çerez değişiyor, kayıt ekleniyor", lambda: sorted(durum()["depo"]) == [["cerez", "a", "5"], ["yerel", "x", "2"], ["yerel", "y", "yeni"]])
    tuy(">yerel y=")
    bekle("depo: kayıt siliniyor", lambda: ["yerel", "y", "yeni"] not in durum()["depo"])
    resim("10-depo")
    tuy(">yenile")
    bekle("depo: değişen çerez siteye gidiyor", lambda: etkin()["baslik"] == "a=52")
    tuy(">depo")
    bekle("depo kapanıyor", lambda: durum()["cekmece"] == "" and durum()["depo"] == [])
    tuy(">temizle")
    bekle("site verisi siliniyor", lambda: etkin()["baslik"] == "temiz")
    if SISTEM != "Linux":  # Linux'taki deneme arayüzü çerezleri wry ile siler, o da Domain= olanları bulamaz
        tuy(kok.replace("localhost", "site.localhost") + "/alan")
        bekle("alan adı çerezi yokken", lambda: etkin()["baslik"] == "temiz")
        tuy(">yenile")
        bekle("alan adı çerezi gönderiliyor", lambda: etkin()["baslik"] == "oturum=1")
        tuy(">cerez oturum=7")
        time.sleep(1.5)
        tuy(">konsol document.cookie")
        bekle("değeri değişen çerez HttpOnly kalıyor", lambda: konsol("sonuc") == ['""'])
        tuy(">konsol")
        tuy(">yenile")
        bekle("alan adı çerezinin değeri değişiyor", lambda: etkin()["baslik"] == "oturum=7")
        tuy(">temizle")
        bekle("alan adı çerezi de siliniyor", lambda: etkin()["baslik"] == "temiz")
        tuy(">kapat")

    tuy(">kaynak")
    bekle("sayfa kaynağı ayrı sekmede", lambda: etkin()["adres"] == "tuy:metin" and etkin()["baslik"].endswith("/cerez"))
    tuy(">kapat")

    izlenen = os.path.join(ev, "proje")
    os.makedirs(izlenen)
    tuy(kok + "/")
    bekle("izlenecek sayfa açık", lambda: etkin()["baslik"] == "Ana")
    tuy(">izle " + izlenen)
    time.sleep(1.5)
    once = istekler.count("/")
    open(os.path.join(izlenen, "a.css"), "w").write("a{}")
    bekle("izlenen klasör değişince sayfa yenileniyor", lambda: istekler.count("/") > once)
    tuy(">izle")
    tuy(">kapat")

    tuy(kok + "/dugme")
    bekle("düğmeli sayfa açılıyor", lambda: etkin()["baslik"] == "Dugme")
    time.sleep(1)
    if enter():
        if SISTEM != "Linux":  # wry Linux'ta pencerenin boyutunu bildirmez, sekme olur
            bekle("açılır pencere kendisini açan sayfaya ulaşıyor", lambda: etkin()["baslik"] == "acan bulundu", 8)
        tuy(">kapat")
        tuy(kok + "/bag")
        bekle("bağlantılı sayfa açılıyor", lambda: etkin()["baslik"] == "Bag")
        time.sleep(1)
        adet = len(durum()["sekmeler"])
        enter()
        bekle("target=_blank yeni sekme açıyor", lambda: etkin()["baslik"] == "Uzun" and len(durum()["sekmeler"]) == adet + 1, 8)
        tuy(">kapat")
    tuy(">kapat")
    acilan_sayfalar()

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
    tuy(kok + "/dosya.bin")
    bekle("dosya iniyor", lambda: os.path.getsize(os.path.join(indirilenler, "deneme.bin")) == 5000)
    bekle("indirilenler listesinde", lambda: yonetim("indirilenler") == [["deneme.bin", "bitti", 5000]])
    tuy(kok + "/uzun?agir")
    bekle("indirecek sayfa açılıyor", lambda: etkin()["baslik"] == "Uzun")
    adet = len(durum()["sekmeler"])
    tuy(">git " + kok + "/agir.bin")
    bekle("uzun süren indirme başlıyor", lambda: yonetim("indirilenler")[0][:2] == ["agir.bin", "iniyor"], 6)
    bekle("indirme başlatan sayfa açık kalıyor", lambda: len(durum()["sekmeler"]) == adet and etkin()["adres"].endswith("/uzun?agir"), 6)
    tuy(">kapat")
    bekle("sekmesi kapanan indirme tamamlanıyor", lambda: len(durum()["sekmeler"]) == adet - 1 and yonetim("indirilenler")[0] == ["agir.bin", "bitti", 50000])
    kimlik_dene()
    bolunmus_ekran()
    iki_kullanici()
    kendi_sayfalari()
    tuy(kok + "/uzun")
    bekle("uzun sayfa açılıyor", lambda: etkin()["baslik"] == "Uzun")
    if SISTEM != "Linux":
        tuy(">ekran")
        bekle("tam sayfa ekran görüntüsü kaydediliyor", lambda: any(a.endswith(".png") for a in os.listdir(indirilenler)))
        for a in [a for a in os.listdir(indirilenler) if a.endswith(".png")]:
            en, boy = (int.from_bytes(open(os.path.join(indirilenler, a), "rb").read(24)[i:i + 4], "big") for i in (16, 20))
            print(f"       {a}: {en}x{boy}")
            sonuclar.append(("ekran görüntüsü sayfanın tamamı", boy > 5000))

    istekler.clear()
    tuy(kok + "/genis")
    olculer = lambda: sorted({int(y[6:]) for y in istekler if y.startswith("/olcu/")})
    bekle("yan yana: önce tek görünüm", lambda: len(olculer()) == 1)
    tuy(">yan-yana")
    time.sleep(1)
    istekler.clear()
    tuy(">yenile")
    bekle("yan yana: telefon, tablet, masaüstü genişliği", lambda: all(any(abs(o - w) <= 4 for o in olculer()) for w in (390, 768, 1280)))
    print("       ölçülen genişlikler:", olculer())
    resim("12-yan-yana")
    tuy(">yan-yana")
    bekle("yan yana kapanıyor", lambda: durum()["kiyas"] is None)
    istekler.clear()
    tuy(">yenile")
    time.sleep(1.5)
    bekle("yan yana kapanınca ek görünüm kalmıyor", lambda: len(olculer()) == 1 and olculer()[0] not in (390, 768))
    if SISTEM != "Linux":
        def tiklar():
            return sum(1 for istek in list(istekler) if "/tik" in str(istek))

        # Sayfanın zemini #336699; Mac ekran profili değeri biraz kaydırabilir
        def yakin():
            renk = durum()["renk"]
            return len(renk) == 7 and all(abs(int(renk[i:i + 2], 16) - beklenen) <= (0 if SISTEM == "Windows" else 24) for i, beklenen in ((1, 0x33), (3, 0x66), (5, 0x99)))

        tuy(">renk")
        time.sleep(1)
        tikla(500, 400)
        bekle("renk seçici ekrandan renk alıyor", yakin, 6)
        print("       alınan renk:", repr(durum()["renk"]))
        resim("13-renk")
        bekle("renk alan tıklama sayfaya geçmiyor", lambda: tiklar() == 0)
        tikla(500, 400)
        bekle("renk seçildikten sonra fare yine sayfanın", lambda: tiklar() > 0, 6)
    tuy(">kapat")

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
    open(os.path.join(veri, "degiskenler.txt"), "w", encoding="utf-8").write(f"[yerel]\nkok = {kok}\n[canlı]\n")
    open(os.path.join(veri, "istekler.json"), "w", encoding="utf-8").write(json.dumps({"ortam": "canlı", "istekler": [
        {"ad": "Giriş yap", "yontem": "POST", "adres": "{{kok}}/gonder", "basliklar": "X-Kaynak: {{kok}}", "govde": "{\"a\": 1}"}]}))
    tuy(">istek giriş")
    bekle("kayıtlı istek: tanımsız değişken isteği durduruyor", lambda: durum()["yanit"] == "Değişken tanımlı değil: kok" and "/gonder" not in istekler[-1:])
    tuy(">ortam yerel")
    tuy(">istek giriş")
    bekle("kayıtlı istek: ortamın değişkeniyle gidiyor", lambda: durum()["yanit"].startswith("200 OK") and istekler[-1] == "/gonder")
    # Sunucu yalnızca 127.0.0.1'de; Windows'ta "localhost" önce ::1 sayılır
    bekle("API istemcisi yerel sunucuda beklemiyor", lambda: int(re.search(r"(\d+) ms", durum()["yanit"])[1]) < 1000, 1)
    resim("11-kayitli-istek")
    tuy(">yan")
    tuy(">yeni")
    time.sleep(2)
    resim("6-baslangic")
    tuy(">yan")

    tuy(">sekme 1")
    time.sleep(1)
    acik = len(durum()["sekmeler"])
    if SISTEM == "Linux":
        tuy(">adres")
        time.sleep(0.5)
    if yaz("^t"):
        bekle("Ctrl/Cmd+T sayfa odaktayken çalışıyor", lambda: len(durum()["sekmeler"]) == acik + 1, 6)
        yaz(kok.replace("http://", "") + "/uzun")
        time.sleep(1)
        resim("7-oneriler")
        enter()
        bekle("adres çubuğundan sayfa açılıyor", lambda: etkin()["baslik"] == "Uzun", 8)
        if SISTEM == "Linux":  # sayfadaki tuşları yalnızca Windows ve macOS iletir
            tuy(">adres")
        yaz("^l")
        time.sleep(0.5)
        yaz(kok.replace("http://", "") + "/spa")
        time.sleep(0.5)
        enter()
        bekle("aynı sekmede ikinci sayfa", lambda: etkin()["adres"].endswith("/spa/ikinci"), 8)
        tuy(">geri")
        tuy(">geri")
        bekle("geri tuşu önceki sayfaya dönüyor", lambda: etkin()["baslik"] == "Uzun", 8)

        tuy(">yeni")
        time.sleep(1)
        yaz("tuy ne")
        bekle("arama önerileri geliyor", lambda: ["oneri", "tüy nedir"] in [s[:2] for s in yonetim("oneriler")], 8)
        bekle("ilk harf yutulmuyor", lambda: yonetim("oneriler")[0][:2] == ["ara", "tuy ne"], 3)
        resim("15-arama-onerisi")
        tuy(">kapat")
        bekle("öneri listesi sekmesiyle birlikte kapanıyor", lambda: yonetim("oneriler") == [], 3)
        tuy(">yeni")
        time.sleep(1)
        yaz("kim")
        bekle("kullanıcı: önerilerde ikisinin sekmesi de var", lambda: {"ali/ali", "veli/veli · Yönetici"} <= {s[1] for s in yonetim("oneriler") if s[0] == "sekme"}, 8)
        tuy(">kapat")

    if SISTEM == "Linux":
        x, y = durum()["pencere"][:2]
        once = [s["adres"] for s in durum()["sekmeler"]]
        fare(f"mousemove {x + 150} {y + 24} mousedown 1 mousemove {x + 220} {y + 25} sleep 0.2 mousemove {x + 700} {y + 25} sleep 0.2 mouseup 1")
        bekle("sekme sürüklenince yeri değişiyor", lambda: [s["adres"] for s in durum()["sekmeler"]] != once and sorted(s["adres"] for s in durum()["sekmeler"]) == sorted(once), 5)

    if SISTEM != "Darwin":
        surecler_olunce()
    time.sleep(1)
    dolu = [s["adres"] for s in durum()["sekmeler"] if s["adres"]]
    tuy(">cik")
    surec.wait(15)
    sonuclar.append(("kapanıyor", True))
    print("TAMAM  kapanıyor")
    surec = subprocess.Popen([PROGRAM], env=ortam, stdout=gunluk, stderr=gunluk)
    bekle("oturum geri geliyor", lambda: [s["adres"] for s in durum()["sekmeler"]] == dolu, 40)
    bekle("geri gelen sekmelerden yalnızca biri bellekte", lambda: sum(s["bellekte"] for s in durum()["sekmeler"]) <= 1, 3)
    yeniden_acilinca()
    gizli = subprocess.Popen([PROGRAM, "--gizli", kok + "/gizli-sayfa"], env=ortam, stdout=gunluk, stderr=gunluk)
    bekle("gizli pencere ayrı açılıyor", lambda: "/gizli-sayfa" in istekler and gizli.poll() is None, 30)
    time.sleep(12)  # kayıt on saniyede bir yapılır
    gizli.kill()
    kayitlar = "".join(open(os.path.join(k, a), errors="replace").read() for k, _, ad in os.walk(ev) for a in ad if a.endswith(".tsv"))
    bekle("gizli pencere geçmişe yazmıyor", lambda: "/uzun" in kayitlar and "gizli-sayfa" not in kayitlar, 1)
    onceki = len(sonuclar)
    try:
        sifreler() if SIFRE_DENE else print("ATLANDI şifre denemeleri (gerçek Anahtar Zinciri kullanılmasın)")
    except Exception as hata:
        print("HATA  ", hata)
        sonuclar.append((str(hata), False))
    if SISTEM == "Darwin":
        # Anahtar Zinciri bu sahte ev klasöründe henüz hiç denenmedi: hatası yayını durdurmasın, yalnızca görünsün
        print("".join(f"UYARI  {ad}\n" for ad, tamam in sonuclar[onceki:] if not tamam), end="")
        sonuclar[onceki:] = [s for s in sonuclar[onceki:] if s[1]]
    if SISTEM == "Windows":
        motor_olunce()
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
