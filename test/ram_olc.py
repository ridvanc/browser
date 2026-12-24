"""Aynı sayfalarla Tüy ile Chrome'un RAM'ini karşılaştırır (Windows ve macOS).

    python3 test/ram_olc.py TUY_PROGRAMI [SAYFA...]

Sayıları programın kendisinden değil işletim sisteminden alır. Chrome geçici profille açılır.
Windows: özel çalışma kümesi (Görev Yöneticisi'ndeki "Bellek") ve ayrılan bellek (commit).
macOS: phys_footprint (Etkinlik Monitörü'ndeki "Bellek").
"""
import json, os, platform, re, subprocess, sys, tempfile, time

MAC = platform.system() == "Darwin"
TUY = os.path.abspath(sys.argv[1])
SAYFALAR = sys.argv[2:] or ["https://nodejs.org/api/fs.html", "https://pypi.org/", "https://crates.io/", "https://pub.dev/", "https://hex.pm/", "https://packagist.org/"]
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" if MAC else r"C:\Program Files\Google\Chrome\Application\chrome.exe"


def olc(desen):
    """Adı desene uyan süreçlerin (adet, bellek MB, ayrılan MB) toplamı."""
    if MAC:
        cikti = subprocess.run(["top", "-l", "1", "-stats", "pid,mem,command"], capture_output=True, text=True).stdout
        kat = {"B": 1 / 1048576, "K": 1 / 1024, "M": 1, "G": 1024}
        bulunan = [float(m[1]) * kat[m[2]] for m in re.finditer(r"^\d+\*?\s+(\d+)([BKMG])[+-]?\s+(.+)$", cikti, re.M) if re.search(desen, m[3])]
        return len(bulunan), round(sum(bulunan)), None
    kod = "Get-CimInstance Win32_PerfRawData_PerfProc_Process | Select-Object Name,WorkingSetPrivate,PrivateBytes | ConvertTo-Json"
    hepsi = json.loads(subprocess.run(["powershell", "-NoProfile", "-Command", kod], capture_output=True, text=True).stdout)
    bulunan = [s for s in hepsi if re.search(desen, s["Name"])]
    return len(bulunan), round(sum(int(s["WorkingSetPrivate"]) for s in bulunan) / 1048576), round(sum(int(s["PrivateBytes"]) for s in bulunan) / 1048576)


def yaz(ad, deger):
    adet, bellek, ayrilan = deger
    print(f"{ad:<34} {bellek:>6} MB" + (f"   ayrılan {ayrilan:>6} MB" if ayrilan is not None else "") + f"   {adet} süreç", flush=True)


ev = tempfile.mkdtemp(prefix="tuy-ram-")
ortam = dict(os.environ, HOME=ev, APPDATA=os.path.join(ev, "r"), LOCALAPPDATA=os.path.join(ev, "l"))


def dene(ad, desen, komut, yeni_sekme, kapat, ortam=None):
    # Süreçler adına göre sayılıyor: az önce kapanan bir pencereden kalanlar sonuca karışmasın
    for _ in range(20):
        onceki = olc(desen)
        if not onceki[0]:
            break
        time.sleep(1)
    else:
        yaz(f"{ad}: önceden açık olan (hepsine karışır)", onceki)
    surec = subprocess.Popen(komut, env=ortam, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(8)
    yaz(f"{ad}: boş", olc(desen))
    for n, sayfa in enumerate(SAYFALAR):
        subprocess.run([*yeni_sekme, sayfa], env=ortam, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=30)
        time.sleep(7)
        if n == 0:
            yaz(f"{ad}: 1 sayfa", olc(desen))
    time.sleep(8)
    yaz(f"{ad}: {len(SAYFALAR)} sekme", olc(desen))
    if ad == "Tüy":
        d = json.loads(subprocess.run([TUY, "--durum"], env=ortam, capture_output=True).stdout)
        print("   kendi göstergesi:", d["ram_mb"], "MB; bellekteki sekme:", sum(s["bellekte"] for s in d["sekmeler"]), d["surecler"])
        print("   sayfalar:", [s["baslik"][:24] or s["adres"] for s in d["sekmeler"]])
        subprocess.run([TUY, ">uyut"], env=ortam)
        time.sleep(6)
        yaz(f"{ad}: uyut sonrası", olc(desen))
    kapat(surec)
    time.sleep(3)


tuy_deseni = r"^(tuy|com\.apple\.WebKi)" if MAC else r"^(tuy|msedgewebview2)"
dene("Tüy", tuy_deseni, [TUY], [TUY], lambda s: subprocess.run([TUY, ">cik"], env=ortam), ortam)
if os.path.exists(CHROME):
    profil = [CHROME, "--user-data-dir=" + os.path.join(ev, "chrome"), "--no-first-run", "--no-default-browser-check"]
    # Chrome'da yeni adres açmak, aynı profille ikinci kez çağırmaktır
    dene("Chrome", r"^Google Chrome" if MAC else r"^chrome", [*profil, "about:blank"], profil, lambda s: s.kill())
