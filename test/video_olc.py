"""1080p60 video oynatır; düşen kareleri, işlemci yükünü ve RAM'i ekran kartı açık ve kapalıyken ölçer.

    pip install imageio-ffmpeg psutil
    python test/video_olc.py TUY_PROGRAMI [AD...]

Ekran kartı olmayan makinede "kart" ölçümü anlamsızdır; "warp" aynı çizim yolunu Windows'un yazılım kartıyla dener.
"""
import base64, http.server, json, os, platform, subprocess, sys, tempfile, threading, time
import imageio_ffmpeg, psutil

WINDOWS = platform.system() == "Windows"
TUY = os.path.abspath(sys.argv[1])
WARP = "--ignore-gpu-blocklist --use-angle=d3d11-warp"
HEPSI = {  # ad: (ekran_karti ayarı, motora ek değişkenler)
    "kapali": ("hayir", ""),
    "kart": ("evet", ""),
    "warp": ("evet", WARP),
    "warp-ciz": ("evet", WARP + " --disable-gpu-rasterization"),
}
SURE = 10

SAYFA = """<!doctype html><meta charset=utf-8><title>Video</title><body style="margin:0;background:#336699"><video muted playsinline style="display:block;width:calc(100% - 80px);margin:40px"></video><script>
(async () => {
  const v = document.querySelector("video"), bekle = (ms) => new Promise((t) => setTimeout(t, ms));
  v.src = URL.createObjectURL(await (await fetch("/v.mp4")).blob());
  await v.play(); await bekle(2500);
  let anlar = [], kareler = [], son = false;
  const kare = (an) => { anlar.push(an); son || v.requestVideoFrameCallback(kare); }, ciz = (an) => { kareler.push(an); son || requestAnimationFrame(ciz); };
  await fetch("/basla", { method: "POST" });
  const ilk = v.getVideoPlaybackQuality(), t0 = performance.now(), v0 = v.currentTime;
  v.requestVideoFrameCallback(kare); requestAnimationFrame(ciz);
  await bekle(SURE * 1000); son = true;
  const q = v.getVideoPlaybackQuality(), aralar = (a) => a.slice(1).map((x, i) => x - a[i]).sort((x, y) => x - y), sn = (performance.now() - t0) / 1000;
  const gl = document.createElement("canvas").getContext("webgl"), ek = gl?.getExtension("WEBGL_debug_renderer_info");
  await fetch("/bitti", { method: "POST", body: JSON.stringify({ kart: ek ? gl.getParameter(ek.UNMASKED_RENDERER_WEBGL) : "webgl yok", saniyede_kare: +(anlar.length / sn).toFixed(1), dusen: q.droppedVideoFrames - ilk.droppedVideoFrames, toplam: q.totalVideoFrames - ilk.totalVideoFrames,
    en_uzun_ara_ms: Math.round(aralar(anlar).at(-1)), sayfa_kare: +(kareler.length / sn).toFixed(1), video_hizi: +((v.currentTime - v0) / sn).toFixed(2), boyut: [v.clientWidth, v.clientHeight, devicePixelRatio] }) });
})().catch((h) => fetch("/bitti", { method: "POST", body: JSON.stringify({ hata: String(h) }) }));
</script>""".replace("SURE", str(SURE))

klasor = tempfile.mkdtemp(prefix="tuy-video-")
VIDEO = os.path.join(klasor, "v.mp4")
subprocess.run([imageio_ffmpeg.get_ffmpeg_exe(), "-loglevel", "error", "-f", "lavfi", "-i", f"testsrc2=size=1920x1080:rate=60:duration={SURE + 12}", "-vf", "noise=alls=12:allf=t",
                "-c:v", "libx264", "-preset", "ultrafast", "-crf", "26", "-pix_fmt", "yuv420p", "-movflags", "+faststart", VIDEO], check=True)
print("video:", os.path.getsize(VIDEO) // 1048576, "MB; işlemci:", os.cpu_count(), "çekirdek", flush=True)

olay = {"basla": threading.Event(), "bitti": threading.Event(), "sonuc": None}


class Sunucu(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        video = self.path == "/v.mp4"
        govde = open(VIDEO, "rb").read() if video else SAYFA.encode() if self.path == "/" else b""
        self.send_response(200 if govde else 404)
        self.send_header("Content-Type", "video/mp4" if video else "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(govde)))
        self.end_headers()
        self.wfile.write(govde)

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


def islemci(kok):
    toplam = 0
    for s in surecler(kok):
        try:
            toplam += sum(s.cpu_times()[:2])
        except psutil.Error:
            pass
    return toplam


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


for ad in sys.argv[2:] or HEPSI:
    kart, ek = HEPSI[ad]
    ev = os.path.join(klasor, ad)
    ortam = dict(os.environ, HOME=ev, APPDATA=os.path.join(ev, "r"), LOCALAPPDATA=os.path.join(ev, "l"), XDG_CONFIG_HOME=os.path.join(ev, "c"), XDG_DATA_HOME=os.path.join(ev, "d"), TUY_WEBVIEW2=ek)
    ayar = os.path.join(ev, "r" if WINDOWS else "c", "Tuy" if WINDOWS else "tuy")
    os.makedirs(ayar)
    open(os.path.join(ayar, "ayarlar.conf"), "w", encoding="utf-8").write(f"ekran_karti = {kart}\n")
    olay["basla"].clear(), olay["bitti"].clear()
    surec = psutil.Popen([TUY, f"http://127.0.0.1:{sunucu.server_port}/"], env=ortam, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    if olay["basla"].wait(40):
        once, an = islemci(surec), time.time()
        olay["bitti"].wait(SURE + 20)
        yuk = round(100 * (islemci(surec) - once) / (time.time() - an))
        print(f"VIDEO {ad:<9} işlemci %{yuk} (tek çekirdeğe göre), RAM özel/ayrılan {bellek(surec)} MB, {json.dumps(olay['sonuc'], ensure_ascii=False)}", flush=True)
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
