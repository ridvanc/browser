"""1080p60 ve 4K60 video oynatır; düşen kareleri, işlemci yükünü ve RAM'i ekran kartı açık ve kapalıyken ölçer.

    pip install imageio-ffmpeg psutil
    python test/video_olc.py TUY_PROGRAMI [AD...]

Ekran kartı olmayan makinede "kart" ölçümü anlamsızdır; "warp" aynı çizim yolunu Windows'un yazılım kartıyla dener.
"""
import base64, http.server, json, os, platform, re, subprocess, sys, tempfile, threading, time
import imageio_ffmpeg, psutil

WINDOWS = platform.system() == "Windows"
TUY = os.path.abspath(sys.argv[1])
WARP = "--ignore-gpu-blocklist --use-angle=d3d11-warp"
HEPSI = {  # ad: (ekran_karti ayarı, motora ek değişkenler, videonun yüksekliği)
    "kapali": ("hayir", "", 1080),
    "kart": ("evet", "", 1080),
    "warp": ("evet", WARP, 1080),
    "kapali-4k": ("hayir", "", 2160),
    "kart-4k": ("evet", "", 2160),
}
SURE = 10
BOY = (2560, 1440)

SAYFA = """<!doctype html><meta charset=utf-8><title>Video</title><body style="margin:0;background:#336699"><video muted playsinline style="display:block;width:calc(100% - 80px);margin:40px"></video><script>
(async () => {
  const v = document.querySelector("video"), bekle = (ms) => new Promise((t) => setTimeout(t, ms));
  v.src = URL.createObjectURL(await (await fetch("/v" + location.pathname.slice(1) + ".mp4")).blob());
  await v.play(); await bekle(2500);
  let anlar = [], kareler = [], sayac = [], son = false;
  const kare = (an, bilgi) => { anlar.push(an); sayac.push(bilgi.presentedFrames); son || v.requestVideoFrameCallback(kare); }, ciz = (an) => { kareler.push(an); son || requestAnimationFrame(ciz); };
  await fetch("/basla", { method: "POST" });
  const ilk = v.getVideoPlaybackQuality(), t0 = performance.now(), v0 = v.currentTime;
  v.requestVideoFrameCallback(kare); requestAnimationFrame(ciz);
  await bekle(SURE * 1000); son = true;
  const q = v.getVideoPlaybackQuality(), aralar = (a) => a.slice(1).map((x, i) => x - a[i]).sort((x, y) => x - y), sn = (performance.now() - t0) / 1000;
  const gl = document.createElement("canvas").getContext("webgl"), ek = gl?.getExtension("WEBGL_debug_renderer_info");
  await fetch("/bitti", { method: "POST", body: JSON.stringify({ kart: ek ? gl.getParameter(ek.UNMASKED_RENDERER_WEBGL) : "webgl yok", cizilen_kare: +((sayac.at(-1) - sayac[0]) / sn).toFixed(1), dusen: q.droppedVideoFrames - ilk.droppedVideoFrames, toplam: q.totalVideoFrames - ilk.totalVideoFrames,
    en_uzun_ara_ms: Math.round(aralar(anlar).at(-1)), sayfa_kare: +(kareler.length / sn).toFixed(1), video_hizi: +((v.currentTime - v0) / sn).toFixed(2), boyut: [v.clientWidth, v.clientHeight, devicePixelRatio] }) });
})().catch((h) => fetch("/bitti", { method: "POST", body: JSON.stringify({ hata: String(h) }) }));
</script>""".replace("SURE", str(SURE))

klasor = tempfile.mkdtemp(prefix="tuy-video-")
DENENECEK = sys.argv[2:] or list(HEPSI)
print("işlemci:", os.cpu_count(), "çekirdek", flush=True)


def video(boy):
    return os.path.join(klasor, f"v{boy}.mp4")


for boy in sorted({HEPSI[ad][2] for ad in DENENECEK}):
    subprocess.run([imageio_ffmpeg.get_ffmpeg_exe(), "-loglevel", "error", "-f", "lavfi", "-i", f"testsrc2=size={boy * 16 // 9}x{boy}:rate=60:duration={SURE + 12}", "-vf", "noise=alls=8:allf=t",
                    "-c:v", "libx264", "-preset", "ultrafast", "-crf", "30", "-pix_fmt", "yuv420p", "-movflags", "+faststart", video(boy)], check=True)
    print("video:", boy, os.path.getsize(video(boy)) // 1048576, "MB", flush=True)

olay = {"acildi": threading.Event(), "basla": threading.Event(), "bitti": threading.Event(), "sonuc": None}


class Sunucu(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        film = re.fullmatch(r"/v(\d+)\.mp4", self.path)
        govde = open(video(film[1]), "rb").read() if film else SAYFA.encode() if self.path[1:].isdigit() else b""
        self.send_response(200 if govde else 404)
        self.send_header("Content-Type", "video/mp4" if film else "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(govde)))
        self.end_headers()
        self.wfile.write(govde)
        if film:
            olay["acildi"].set()

    def do_POST(self):
        govde = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        self.send_response(204)
        self.end_headers()
        if self.path == "/bitti":
            olay["sonuc"] = json.loads(govde)
        olay[self.path[1:]].set()

    def log_message(self, *_):
        pass


sunucu = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Sunucu)
threading.Thread(target=sunucu.serve_forever, daemon=True).start()


def surecler(kok):
    try:
        return [kok, *kok.children(recursive=True)]
    except psutil.Error:
        return []


def sure(surec):
    """Sürecin harcadığı işlemci süresi. Windows'un kendi sayacı saat vuruşunda bakar, ekranı vuruşla çizen süreci hep boşta görür; döngüler ise eksiksizdir."""
    if not WINDOWS:
        return sum(surec.cpu_times()[:2])
    from ctypes import byref, c_ulonglong, c_void_p, windll
    windll.kernel32.OpenProcess.restype = c_void_p
    tutamak, dongu = c_void_p(windll.kernel32.OpenProcess(0x1000, False, surec.pid)), c_ulonglong()
    windll.kernel32.QueryProcessCycleTime(tutamak, byref(dongu))
    windll.kernel32.CloseHandle(tutamak)
    return dongu.value / HIZ


HIZ = 1
if WINDOWS:  # tek çekirdeğin saniyedeki döngüsü
    ilk, an = sure(psutil.Process()), time.perf_counter()
    while time.perf_counter() - an < 1:
        pass
    HIZ = (sure(psutil.Process()) - ilk) / (time.perf_counter() - an)


def buyut(kok):
    """Pencereyi ekrana sığmasa da bu boya getirir: çizim yükü pencerenin boyuna bağlı, deneme makinesinin ekranı ise küçük."""
    from ctypes import WINFUNCTYPE, byref, c_bool, c_ulong, c_void_p, windll
    user = windll.user32

    @WINFUNCTYPE(c_bool, c_void_p, c_void_p)
    def bak(pencere, _):
        kimin = c_ulong()
        user.GetWindowThreadProcessId(c_void_p(pencere), byref(kimin))
        if kimin.value == kok.pid and user.IsWindowVisible(c_void_p(pencere)):
            user.SetWindowPos(c_void_p(pencere), None, 0, 0, *BOY, 0x404)  # sığmayan boyu düzelten iletiyi yollama
        return True

    user.EnumWindows(bak, None)


def islemci(kok):
    """Sürecin türü ve harcadığı işlemci süresi."""
    hepsi = {}
    for s in surecler(kok):
        try:
            tur = re.findall(r"--(?:type|utility-sub-type)=(\S+)", " ".join(s.cmdline()))
            hepsi[s.pid] = (tur[-1].split(".")[0] if tur else s.name(), sure(s))
        except psutil.Error:
            pass
    return hepsi


def bellek(kok):
    ozel = ayrilan = 0
    for s in surecler(kok):
        try:
            m = s.memory_full_info()
            ozel, ayrilan = ozel + m.uss, ayrilan + getattr(m, "private", m.uss)
        except psutil.Error:
            pass
    return ozel // 1048576, ayrilan // 1048576


def koseler(ortam):
    """Yuvarlak köşe ekran kartı yolunda da kırpılıyor mu: köşe, kenar, iç."""
    import ctypes
    sol, ust, olcek, *_ = json.loads(subprocess.run([TUY, "--durum"], env=ortam, capture_output=True, timeout=15).stdout)["pencere"]
    ekran, renkler = ctypes.windll.user32.GetDC(0), []
    for x, y in ((9, 47), (9, 70), (30, 47)):
        renk = ctypes.windll.gdi32.GetPixel(ekran, int(sol + x * olcek), int(ust + y * olcek))
        renkler.append("%02x%02x%02x" % (renk & 255, renk >> 8 & 255, renk >> 16 & 255))
    ctypes.windll.user32.ReleaseDC(0, ekran)
    return renkler


def resim(ad):
    yol = os.path.join(klasor, ad + ".jpg")
    kod = ("Add-Type -AssemblyName System.Windows.Forms,System.Drawing;$b=[System.Windows.Forms.SystemInformation]::VirtualScreen;$r=New-Object System.Drawing.Bitmap $b.Width,$b.Height;"
           f"[System.Drawing.Graphics]::FromImage($r).CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);$r.Save('{yol}',[System.Drawing.Imaging.ImageFormat]::Jpeg)")
    subprocess.run(["powershell", "-NoProfile", "-Command", kod])
    print("RESIM", "video-" + ad, base64.b64encode(open(yol, "rb").read()).decode(), flush=True)


for ad in DENENECEK:
    kart, ek, boy = HEPSI[ad]
    ev = os.path.join(klasor, ad)
    ortam = dict(os.environ, HOME=ev, APPDATA=os.path.join(ev, "r"), LOCALAPPDATA=os.path.join(ev, "l"), XDG_CONFIG_HOME=os.path.join(ev, "c"), XDG_DATA_HOME=os.path.join(ev, "d"), TUY_WEBVIEW2=ek)
    ayar = os.path.join(ev, "r" if WINDOWS else "c", "Tuy" if WINDOWS else "tuy")
    os.makedirs(ayar)
    open(os.path.join(ayar, "ayarlar.conf"), "w", encoding="utf-8").write(f"ekran_karti = {kart}\n")
    for ne in ("acildi", "basla", "bitti"):
        olay[ne].clear()
    surec = psutil.Popen([TUY, f"http://127.0.0.1:{sunucu.server_port}/{boy}"], env=ortam, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    if WINDOWS and olay["acildi"].wait(40):
        buyut(surec)
    if olay["basla"].wait(40):
        once, an = islemci(surec), time.time()
        olay["bitti"].wait(SURE + 20)
        gecen, simdi = time.time() - an, islemci(surec)
        yuk = sorted(((round(100 * (harcanan - once.get(pid, (0, 0))[1]) / gecen), tur) for pid, (tur, harcanan) in simdi.items()), reverse=True)
        print(f"VIDEO {ad:<9} işlemci %{sum(y for y, _ in yuk)} (tek çekirdeğe göre; {', '.join(f'{t} {y}' for y, t in yuk if y)}; kapanan süreç {len(once.keys() - simdi.keys())}), RAM özel/ayrılan {bellek(surec)} MB, {json.dumps(olay['sonuc'], ensure_ascii=False)}", flush=True)
        if WINDOWS:
            print("      köşe, kenar, iç:", koseler(ortam), flush=True)
            if os.environ.get("RESIM_GUNLUK") == "true":
                resim(ad)
    else:
        print(f"VIDEO {ad}: sayfa başlamadı, çıkış kodu {surec.poll()}", flush=True)
    subprocess.run([TUY, ">cik"], env=ortam, timeout=15)
    try:
        surec.wait(8)
    except psutil.TimeoutExpired:
        surec.kill()
    time.sleep(2)
