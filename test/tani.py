import base64, os, subprocess, sys, tempfile, time
program = os.path.abspath(sys.argv[1])
def cek(ad):
    yol = os.path.join(tempfile.gettempdir(), ad + ".jpg")
    kod = ("Add-Type -AssemblyName System.Windows.Forms,System.Drawing;$b=[System.Windows.Forms.SystemInformation]::VirtualScreen;$r=New-Object System.Drawing.Bitmap $b.Width,$b.Height;"
           f"[System.Drawing.Graphics]::FromImage($r).CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);$r.Save('{yol}',[System.Drawing.Imaging.ImageFormat]::Jpeg)")
    subprocess.run(["powershell", "-NoProfile", "-Command", kod])
    print("RESIM", ad, base64.b64encode(open(yol, "rb").read()).decode(), flush=True)
def dene(ad, kapat):
    ev = tempfile.mkdtemp(prefix="tani-")
    ortam = dict(os.environ, USERPROFILE=ev, APPDATA=ev + "\\R", LOCALAPPDATA=ev + "\\L", TUY_KAPAT=kapat)
    os.makedirs(ev + "\\R"); os.makedirs(ev + "\\L")
    g = open(ev + "\\g.txt", "wb")
    s = subprocess.Popen([program, "https://example.com/"], env=ortam, stdout=g, stderr=g)
    time.sleep(9)
    kod = s.poll()
    try:
        d = subprocess.run([program, "--durum"], env=ortam, capture_output=True, timeout=12)
        d = (d.returncode, d.stdout.decode("utf-8", "replace")[-700:], d.stderr.decode("utf-8", "replace")[-300:])
    except Exception as h:
        d = repr(h)[:200]
    print("TANI", ad, "çıkış:", kod if kod is None else hex(kod & 0xffffffff), "durum:", d, flush=True)
    cek(ad)
    if s.poll() is None: s.kill()
    g.close(); print("TANI cikti", open(ev + "\\g.txt", errors="replace").read()[-600:], flush=True)
dene("hepsi", "")
dene("kose-kapali", "kose")
dene("surec-kapali", "surec")
dene("cerceveli", "cerceve")
dene("ucu-kapali", "kose surec cerceve")
subprocess.run(["powershell", "-NoProfile", "-Command", "Set-DisplayResolution -Width 1600 -Height 1000 -Force"])
dene("cozunurluk", "")
dene("cozunurluk-ucu", "kose surec cerceve")
