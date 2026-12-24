// Tüy'ün Windows/macOS arayüzü. Karar vermez: olanı Rust'a bildirir, gelen durumu çizer.
// Gelen metinler (başlıklar, adresler) sayfalardan geldiği için yalnızca textContent ile yazılır.
"use strict";
const $ = (id) => document.getElementById(id);
const sistem = document.documentElement.dataset.sistem;
const mac = sistem === "macos";
const yolla = (...parts) => window.ipc.postMessage(JSON.stringify(parts));

const SIMGELER = {
  geri: "M10 3 5 8l5 5", ileri: "m6 3 5 5-5 5", yenile: "M13 8a5 5 0 1 1-1.5-3.5M13 2v3h-3", kapat: "m4 4 8 8M12 4l-8 8",
  menu: "M3 4.5h10M3 8h10M3 11.5h10", arti: "M8 3v10M3 8h10", yukari: "m3 10 5-5 5 5", asagi: "m3 6 5 5 5-5",
  yildiz: "m8 2 1.8 3.7 4.1.6-3 2.9.7 4-3.6-1.9-3.6 1.9.7-4-3-2.9 4.1-.6Z", kilit: "M4 7.5h8V13H4ZM5.5 7.5V5.5a2.5 2.5 0 0 1 5 0v2",
  uyari: "M8 2.5 14 13H2ZM8 6.5v3M8 11.3v.1", yer: "M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2ZM2 8h12M8 2c2 2 2.5 4 2.5 6S10 12 8 14c-2-2-2.5-4-2.5-6S6 4 8 2", ok: "M2 5h9M8 2l3 3-3 3M14 11H5M8 8l-3 3 3 3",
};
function simge(ad) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("class", "simge");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", SIMGELER[ad]);
  svg.append(path);
  return svg;
}
function kur(etiket, sinif, ...icerik) {
  const el = document.createElement(etiket);
  if (sinif) el.className = sinif;
  el.append(...icerik);
  return el;
}
for (const el of document.querySelectorAll("[data-simge]")) el.append(simge(el.dataset.simge));

/** "Ctrl+Shift+N" → macOS'te "⇧⌘N" */
function tus(yazi) {
  if (!mac || !yazi) return yazi;
  if (yazi === "Ctrl+M") return "⌥⌘M";
  if (yazi.includes("Tab")) return yazi.replace("Ctrl+", "⌃").replace("Shift+", "⇧");
  return (yazi.includes("Shift+") ? "⇧" : "") + "⌘" + yazi.replace("Ctrl+", "").replace("Shift+", "");
}

let durum = null;
let secili = -1;
let panel = "";
let sonAlan = "";
let zamanlayici = 0;

// --- Yerleşim: sayfanın görünümü #alan'ın üstüne oturur ---
function olc() {
  const alan = $("alan").getBoundingClientRect();
  const liste = $("oneriler");
  const kayma = liste.hidden ? 0 : Math.max(0, liste.getBoundingClientRect().bottom - alan.top);
  const yeni = [alan.left, alan.top, innerWidth - alan.right, innerHeight - alan.bottom, kayma];
  if (String(yeni) !== sonAlan) {
    sonAlan = String(yeni);
    yolla("alan", ...yeni);
  }
}
addEventListener("resize", olc);

// --- Adres çubuğu ---
const adres = $("adres");
function onerileriKapat() {
  if ($("oneriler").hidden) return;
  $("oneriler").hidden = true;
  $("oneriler").replaceChildren();
  secili = -1;
  olc();
}
function git(metin) {
  onerileriKapat();
  // Değer bekleyen komut çubukta kalır: ">b64 "
  if (/^>\S+ $/.test(metin)) {
    adres.value = metin;
    adres.focus();
    return;
  }
  adres.blur();
  adres.value = durum ? durum.adres : "";
  yolla("git", metin);
}
adres.addEventListener("focus", () => setTimeout(() => adres.value !== ">" && adres.select()));
adres.addEventListener("blur", onerileriKapat);
adres.addEventListener("input", () => (adres.value.trim() ? yolla("yaz", adres.value) : onerileriKapat()));
adres.addEventListener("keydown", (event) => {
  const satirlar = [...$("oneriler").children];
  if (event.key === "Enter" && !event.isComposing) {
    git(satirlar[secili]?.dataset.deger ?? adres.value);
  } else if (event.key === "Escape") {
    if (!$("oneriler").hidden) return onerileriKapat();
    adres.value = durum.adres;
    yolla("sayfaya");
  } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    if (!satirlar.length) return;
    satirlar[secili]?.classList.remove("secili");
    const adim = event.key === "ArrowDown" ? 1 : -1;
    secili = secili + adim < -1 ? satirlar.length - 1 : secili + adim >= satirlar.length ? -1 : secili + adim;
    satirlar[secili]?.classList.add("secili");
    satirlar[secili]?.scrollIntoView({ block: "nearest" });
  }
});

// --- Düğmeler ---
const komut = (id, ad) => $(id).addEventListener("click", () => yolla("komut", ad));
for (const [id, ad] of [["geri", "geri"], ["ileri", "ileri"], ["yenile", "yenile"], ["yildiz", "yer-imi"], ["yeniden", "yenile"]]) komut(id, ad);
$("ram").addEventListener("click", () => (panel === "ram" ? panelAc("") : yolla("komut", "ram")));
$("menu").addEventListener("click", () => panelAc(panel === "menu" ? "" : "menu"));
$("panel-kapat").addEventListener("click", () => panelAc(""));
if (mac) {
  // Pencere, üst çubuğun boş yerinden taşınır
  const bosluk = (event) => event.target === $("ust") || event.target === $("sekmeler");
  $("ust").addEventListener("mousedown", (event) => bosluk(event) && event.button === 0 && event.detail === 1 && yolla("surukle"));
  $("ust").addEventListener("dblclick", (event) => bosluk(event) && yolla("buyut"));
}

// --- Sağ panel ---
const PANELLER = { menu: "Menü", ram: "RAM dökümü", not: "Not defteri" };
function panelAc(ad) {
  panel = ad;
  $("panel").hidden = !ad;
  $("panel-adi").textContent = PANELLER[ad] || "";
  for (const biri in PANELLER) $("panel-" + biri).hidden = biri !== ad;
  if (ad === "not") $("panel-not").focus();
  if (durum) panelCiz();
  olc();
}
function panelCiz() {
  if (panel === "ram") {
    const satirlar = [...durum.surecler].sort((a, b) => b[1] - a[1]).map(([ad, mb]) => kur("div", "surec", kur("span", "", ad), kur("span", "", mb + " MB")));
    const uyku = durum.sekmeler.filter((s) => s.uyuyor).length;
    const uyut = kur("button", "birincil", "Diğer sekmeleri uyut");
    uyut.addEventListener("click", () => yolla("komut", "uyut"));
    $("panel-ram").replaceChildren(kur("div", "toplam", durum.ram + " MB"), ...satirlar, kur("p", "", `${durum.sekmeler.length} sekme, ${uyku} tanesi uykuda. Uyuyan sekme bellek kullanmaz.`), uyut);
  } else if (panel === "menu" && !$("panel-menu").childElementCount) {
    $("panel-menu").replaceChildren(
      ...durum.komutlar.map(([ad, anlam, kisayol]) => {
        const dugme = kur("button", "", kur("span", "", anlam), kur("span", "", tus(kisayol) || ">" + ad.trim()));
        dugme.addEventListener("click", () => {
          panelAc("");
          git(">" + ad);
        });
        return dugme;
      }),
    );
  }
}
let notZamani = 0;
const notKaydet = () => (clearTimeout(notZamani), yolla("not-yaz", $("panel-not").value));
$("panel-not").addEventListener("input", () => {
  clearTimeout(notZamani);
  notZamani = setTimeout(notKaydet, 600);
});
$("panel-not").addEventListener("blur", notKaydet);

// --- Sayfada bul ---
const bul = $("bul-metin");
function bulKapat() {
  $("bul").hidden = true;
  olc();
  yolla("sayfaya");
}
bul.addEventListener("input", () => yolla("bul", bul.value, false));
bul.addEventListener("keydown", (event) => {
  if (event.key === "Enter") yolla("bul", bul.value, event.shiftKey);
  if (event.key === "Escape") bulKapat();
});
$("bul-sonraki").addEventListener("click", () => yolla("bul", bul.value, false));
$("bul-onceki").addEventListener("click", () => yolla("bul", bul.value, true));
$("bul-kapat").addEventListener("click", bulKapat);

// --- Başka uygulamada açma sorusu ---
const sorKapat = () => (($("sor").hidden = true), olc());
$("sor-ac").addEventListener("click", () => (sorKapat(), yolla("dis")));
$("sor-kapat").addEventListener("click", sorKapat);

// --- API istemcisi ---
const istek = () => [$("yontem").value, $("istek-adresi").value, $("basliklar").value, $("govde").value];
function gonder() {
  $("yanit-durumu").textContent = "Bekleniyor…";
  $("yanit-durumu").className = "soluk";
  $("gonder").disabled = true;
  yolla("istek", ...istek());
}
$("gonder").addEventListener("click", gonder);
$("curl").addEventListener("click", () => yolla("curl-kopyala", ...istek()));
$("api").addEventListener("keydown", (event) => {
  if (event.key === "Enter" && (event.ctrlKey || event.metaKey || event.target === $("istek-adresi")) && !$("gonder").disabled) {
    event.preventDefault();
    gonder();
  }
});
$("istek-adresi").addEventListener("paste", (event) => {
  const metin = event.clipboardData.getData("text");
  if (/^\s*curl\s/.test(metin)) {
    event.preventDefault();
    yolla("curl-coz", metin);
  }
});

// --- Klavye. Windows'ta tuşları WebView2 olayı, macOS'te menü yakalar ---
addEventListener("keydown", (event) => {
  if (event.key === "Escape" && panel) panelAc("");
  if (sistem === "windows") return;
  const islev = /^F\d+$/.test(event.key);
  if (!islev && (mac || !(event.ctrlKey || event.altKey))) return;
  if (event.target.matches("input, textarea") && event.altKey) return;
  const ad = event.key.toLowerCase().replace("arrow", "");
  if ("acvxz".includes(ad) || ad === "control" || ad === "enter") return;
  if (!islev || /^f(3|5|12)$/.test(ad)) event.preventDefault();
  yolla("tus", mac ? event.metaKey : event.ctrlKey, event.shiftKey, event.altKey, ad);
});
addEventListener("contextmenu", (event) => event.target.closest("input, textarea, pre, code") || event.preventDefault());
// Arayüzün üstüne bırakılan bağlantı ya da dosya yeni adres olur, arayüzü değiştirmez
addEventListener("dragover", (event) => event.preventDefault());
addEventListener("drop", (event) => {
  event.preventDefault();
  const url = event.dataTransfer.getData("text/uri-list").split("\n")[0] || event.dataTransfer.getData("text");
  if (url) git(url);
});

// --- Çizim ---
function sekmeleriCiz() {
  const satirlar = durum.sekmeler.map((s) => {
    const sekme = kur("div", "sekme" + (s.id === durum.etkin ? " etkin" : "") + (s.uyuyor ? " uyuyor" : ""));
    sekme.title = (s.adres ? `${s.ad}\n${s.adres}` : s.ad) + (s.uyuyor ? "\n(uykuda, bellek kullanmıyor)" : "") + (s.uyanik ? "\n(uyutulmaz)" : "");
    let resim = simge(s.yerel ? "ok" : "yer");
    if (s.simge) {
      const yedek = resim;
      resim = document.createElement("img");
      resim.addEventListener("error", () => resim.replaceWith(yedek), { once: true });
      resim.decoding = "async";
      resim.src = s.simge;
    }
    const kapat = kur("button", "", simge("kapat"));
    kapat.dataset.simge = "kapat";
    kapat.title = "Sekmeyi kapat";
    kapat.addEventListener("click", (event) => (event.stopPropagation(), yolla("kapat", s.id)));
    sekme.append(resim, kur("span", "ad", s.ad), kapat);
    sekme.addEventListener("mousedown", (event) => {
      if (event.button === 1) event.preventDefault();
      if (event.button === 0 && !event.target.closest("button")) yolla("sekme", s.id);
    });
    sekme.addEventListener("auxclick", (event) => event.button === 1 && yolla("kapat", s.id));
    return sekme;
  });
  const yeni = kur("button", "", simge("arti"));
  yeni.dataset.simge = "arti";
  yeni.title = `Yeni sekme (${tus("Ctrl+T")})`;
  yeni.addEventListener("click", () => yolla("komut", "yeni"));
  $("sekmeler").replaceChildren(...satirlar, yeni);
  $("sekmeler").querySelector(".etkin")?.scrollIntoView({ block: "nearest" });
}
function kartlar(id, bolum, liste, kart) {
  $(bolum).hidden = !liste.length;
  $(id).replaceChildren(...liste.map(kart));
}
function kart(bas, ad, ayrinti, url) {
  const el = kur("button", "kart", bas, kur("span", "", kur("b", "", ad), kur("small", "", ayrinti)));
  el.title = url;
  el.addEventListener("click", () => yolla("git", url));
  return el;
}
const sayfaKarti = ([ad, kisa, url]) => kart(kur("span", "harf", (kisa.replace(/^(www\.|\/+)/, "")[0] || "?").toUpperCase()), ad || kisa, kisa, url);
function bosCiz() {
  $("altyazi").textContent = durum.gizli ? "Gizli pencere: kapanınca çerez, geçmiş ve oturum silinir." : `Yazılımcı için hafif tarayıcı · şu an ${durum.ram} MB`;
  kartlar("sunucular", "sunucu-bolumu", durum.sunucular, ([port, ad]) => kart(kur("span", "nokta"), "localhost:" + port, ad || "yerel sunucu", `http://localhost:${port}/`));
  kartlar("imler", "imler-bolumu", durum.yer_imleri, sayfaKarti);
  kartlar("ziyaretler", "ziyaret-bolumu", durum.ziyaretler, sayfaKarti);
  if (!$("ipuclari").childElementCount) {
    const ipuclari = [["Ctrl+K", "komutlar"], ["Ctrl+E", "API istemcisi"], ["Ctrl+J", "not defteri"], ["Ctrl+M", "RAM dökümü"], ["Ctrl+Shift+M", "sayfa genişliği"], ["Ctrl+B", "sekmeleri yana al"]];
    $("ipuclari").append(...ipuclari.map(([t, ne]) => kur("span", "", kur("kbd", "", tus(t)), ne)));
  }
}
function kilitCiz() {
  const yerel = /^https?:\/\/(localhost|127\.|\[::1\]|[^/:]*\.localhost)/.test(durum.adres);
  const kilit = $("kilit");
  kilit.className = "";
  kilit.title = "";
  if (durum.tur !== "sayfa" || !/^https?:/.test(durum.adres)) return kilit.replaceChildren();
  const guvenli = durum.adres.startsWith("https:") || yerel;
  kilit.className = guvenli ? "" : "kotu";
  kilit.title = yerel ? "Bu makinedeki sunucu" : guvenli ? "Bağlantı şifreli" : "Bağlantı şifresiz";
  kilit.replaceChildren(simge(yerel ? "yer" : guvenli ? "kilit" : "uyari"));
}

window.tuy = {
  durum(yeni) {
    const once = durum;
    durum = yeni;
    const degisti = (...adlar) => !once || adlar.some((ad) => JSON.stringify(once[ad]) !== JSON.stringify(yeni[ad]));
    if (degisti("sekmeler", "etkin")) sekmeleriCiz();
    if (degisti("etkin", "adres") && (degisti("etkin") || document.activeElement !== adres)) adres.value = yeni.adres;
    if (degisti("etkin", "tur", "adres")) kilitCiz();
    if (degisti("etkin", "tur")) $("bul").hidden = true;
    for (const tur of ["bos", "api", "hata", "metin"]) $(tur).hidden = yeni.tur !== tur;
    if (yeni.tur === "bos" && degisti("tur", "sunucular", "yer_imleri", "ziyaretler", "ram", "gizli")) bosCiz();
    if (yeni.tur === "metin" && degisti("etkin", "metin")) $("metin").firstElementChild.textContent = yeni.metin;
    if (yeni.tur === "hata") {
      $("hata").querySelector("h1").textContent = yeni.hata[0];
      $("hata").querySelector("p").textContent = yeni.hata[1];
      $("hata").querySelector("code").textContent = yeni.adres;
    }
    $("geri").disabled = !yeni.geri;
    $("ileri").disabled = !yeni.ileri;
    $("yildiz").hidden = yeni.tur !== "sayfa" && yeni.tur !== "hata";
    $("yildiz").classList.toggle("dolu", yeni.yer_imi);
    $("ilerleme").hidden = !yeni.sekmeler.find((s) => s.id === yeni.etkin)?.yukleniyor;
    $("ram").textContent = yeni.ram + " MB";
    $("ram").className = yeni.ram_sinif;
    if (degisti("yan")) yeni.yan ? document.querySelector("main").prepend($("sekmeler")) : $("ust").insertBefore($("sekmeler"), $("ram"));
    if (panel) panelCiz();
    olc();
  },
  oneriler(satirlar) {
    if (document.activeElement !== adres) return;
    secili = -1;
    $("oneriler").hidden = !satirlar.length;
    $("oneriler").replaceChildren(
      ...satirlar.map(([yazi, deger]) => {
        const satir = kur("li", "", yazi);
        satir.dataset.deger = deger;
        satir.addEventListener("mousedown", (event) => (event.preventDefault(), git(deger)));
        return satir;
      }),
    );
    olc();
  },
  bildir([metin, saniye]) {
    clearTimeout(zamanlayici);
    $("bildirim").textContent = metin;
    $("bildirim").hidden = false;
    zamanlayici = setTimeout(() => (($("bildirim").hidden = true), olc()), saniye * 1000);
    olc();
  },
  sor(url) {
    $("sor").firstElementChild.textContent = `Bu sayfa başka bir uygulama açmak istiyor: ${url}`;
    $("sor").hidden = false;
    olc();
  },
  istek([yontem, url, basliklar, govde]) {
    if (![...$("yontem").options].some((o) => o.text === yontem)) $("yontem").append(new Option(yontem));
    $("yontem").value = yontem;
    $("istek-adresi").value = url;
    $("basliklar").value = basliklar;
    $("govde").value = govde;
  },
  yanit({ durum: yazi, sinif, basliklar, govde }) {
    $("gonder").disabled = false;
    $("yanit-durumu").textContent = yazi;
    $("yanit-durumu").className = sinif;
    $("yanit-basliklari").hidden = !basliklar;
    $("yanit-basliklari").lastElementChild.textContent = basliklar;
    $("yanit").textContent = govde;
  },
  notlar(metin) {
    $("panel-not").value = metin;
  },
  panel(ad) {
    // Aynı kısayol açar ve kapatır
    if (panel === ad) {
      panelAc("");
      yolla("sayfaya");
    } else {
      panelAc(ad);
    }
  },
  odak(alan) {
    if (alan === "adres" || alan === "komut") {
      if (alan === "komut") {
        adres.value = ">";
        yolla("yaz", ">");
      }
      adres.focus();
    } else if (alan === "istek") {
      $("istek-adresi").focus();
    } else if (alan === "bul" && durum.tur === "sayfa") {
      $("bul").hidden = false;
      olc();
      bul.focus();
      bul.select();
    }
  },
};

if (mac) $("yanit-durumu").textContent = "Yanıt burada görünecek. Göndermek için ⌘Enter.";
for (const [id, kisayol] of [["geri", mac ? "⌘[" : "Alt+Sol"], ["ileri", mac ? "⌘]" : "Alt+Sağ"], ["yenile", tus("Ctrl+R")], ["yildiz", tus("Ctrl+D")], ["ram", tus("Ctrl+M")]]) $(id).title += ` (${kisayol})`;
yolla("hazir");
olc();
