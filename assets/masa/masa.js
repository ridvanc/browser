// Tüy'ün Windows/macOS arayüzü. Karar vermez: olanı Rust'a bildirir, gelen durumu çizer.
// Gelen metinler (başlıklar, adresler) sayfalardan geldiği için yalnızca textContent ile yazılır.
"use strict";
const $ = (id) => document.getElementById(id);
const sistem = document.documentElement.dataset.sistem;
const mac = sistem === "macos";
const yolla = (...parts) => window.ipc.postMessage(JSON.stringify(parts));

const SIMGELER = {
  kimlik: "M3.200 9.500V7.500a4.800 4.800 0 0 1 9.600 0c0 1.700.1 2.900-.3 4.300M5.600 13c-.3-1.300-.3-2.600-.3-5.300a2.700 2.700 0 0 1 5.400 0c0 2.400 0 4-.5 5.900M8 7.700c0 2.700 0 4.300-.3 6.100",
  geri: "M10 3 5 8l5 5", ileri: "m6 3 5 5-5 5", yenile: "M13 8a5 5 0 1 1-1.5-3.5M13 2v3h-3", kapat: "m4 4 8 8M12 4l-8 8",
  menu: "M3 4.5h10M3 8h10M3 11.5h10", arti: "M8 3v10M3 8h10", yukari: "m3 10 5-5 5 5", asagi: "m3 6 5 5 5-5",
  yildiz: "m8 2 1.8 3.7 4.1.6-3 2.9.7 4-3.6-1.9-3.6 1.9.7-4-3-2.9 4.1-.6Z", kilit: "M4 7.5h8V13H4ZM5.5 7.5V5.5a2.5 2.5 0 0 1 5 0v2",
  uyari: "M8 2.5 14 13H2ZM8 6.5v3M8 11.3v.1", yer: "M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2ZM2 8h12M8 2c2 2 2.5 4 2.5 6S10 12 8 14c-2-2-2.5-4-2.5-6S6 4 8 2", ok: "M2 5h9M8 2l3 3-3 3M14 11H5M8 8l-3 3 3 3",
  ag: "M2 8.5h2.5L6.5 3.5l3 9L11.5 8.5H14", api: "M6 3C4.5 3 4.5 4 4.5 5.5S4 8 2.5 8C4 8 4.5 9 4.5 10.5S4.5 13 6 13M10 3c1.5 0 1.5 1 1.5 2.5S12 8 13.5 8C12 8 11.5 9 11.5 10.5S11.5 13 10 13",
  not: "M4 2.5h5.5L12.5 5.5v8H4ZM6 8h4.5M6 10.5h3", bellek: "M4.5 4.5h7v7h-7ZM6.5 2v2.5M9.5 2v2.5M6.5 11.5V14M9.5 11.5V14M2 6.5h2.5M2 9.5h2.5M11.5 6.5H14M11.5 9.5H14",
  komut: "m3 4 4 4-4 4M8.5 12.5H13", kalkan: "M8 2l5 1.800v3.700c0 3-2 5.200-5 6.5-3-1.300-5-3.5-5-6.5V3.800Z", telefon: "M5 2h6v12H5ZM7.300 12h1.400", betik: "m5.5 4.5-3.5 3.5 3.5 3.5M10.5 4.5l3.5 3.5-3.5 3.5",
  cop: "M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5", isaret: "m6 3.5 4.5 4.5L6 12.5", konsol: "M2.5 3.5h11v9h-11ZM5 6.5 6.5 8 5 9.5M8 10h3", depo: "M3 4.5C3 3.4 5.2 2.5 8 2.5s5 .9 5 2-2.2 2-5 2-5-.9-5-2ZM3 4.5v7c0 1.1 2.2 2 5 2s5-.9 5-2v-7M3 8c0 1.1 2.2 2 5 2s5-.9 5-2",
  anahtar: "M10.500 2a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7ZM8 8l-5.500 5.500M4.500 11.500l1.700 1.700M11.300 4.700v.1",
  indir: "M8 2.5v7.500M4.500 7 8 10.500 11.500 7M3 13.500h10", klasor: "M2 4.500h4.500l1.500 1.500H14v7H2Z", ayar: "M2.500 5h6M11.500 5h2M2.500 11h2M7.500 11h6M10 3.500v3M6 9.500v3", kalem: "m3 13 .6-2.700L11 3l2 2-7.300 7.400Z",
  ara: "M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9ZM10.5 10.5 13.5 13.5", saat: "M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11ZM8 5v3l2 1.5", sekme: "M2.5 4h4l1 2h6v7h-11Z",
  bol: "M3.5 3h9a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1ZM8 3v10",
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

/** Aramada karşılaştırılan yazı: büyük küçük harf ve Türkçe harf ayrılmaz, "istek" İstek'i bulur */
const duz = (yazi) => yazi.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replaceAll("ı", "i");
/** Arama kutusuna yazılan her kelime bu metinde geçiyor mu? */
function gecer(kutu, metin) {
  const icinde = duz(metin);
  return duz($(kutu).value).split(/\s+/).every((kelime) => icinde.includes(kelime));
}

/** "Ctrl+Shift+N" → macOS'te "⇧⌘N" */
function tus(yazi) {
  if (!mac || !yazi) return yazi;
  const ozel = { "Ctrl+M": "⌥⌘M", "Ctrl+H": "⌘Y", "Ctrl+Shift+Delete": "⇧⌘⌫", F11: "⌃⌘F" }[yazi];
  if (ozel) return ozel;
  if (yazi.includes("Tab")) return yazi.replace("Ctrl+", "⌃").replace("Shift+", "⇧");
  return (yazi.includes("Shift+") ? "⇧" : "") + "⌘" + yazi.replace("Ctrl+", "").replace("Shift+", "");
}

let durum = null;
let secili = -1;
let panel = "";
let sonAlan = "";
let zamanlayici = 0;
let odakBekleyen = "";

// --- Renk: arayüz, açık sitenin ya da ayarlarda seçilen rengin tonunu alır ---
// Siteden yalnızca ton ve doygunluk alınır. Açıklıkları biz veririz: yazılar her renkte okunur, site de arayüzü kendi rengine boyayamaz
const RENKLER = { site: ["Siteden"], mavi: ["Mavi", 222, 55], mor: ["Mor", 262, 60], pembe: ["Pembe", 328, 60], kirmizi: ["Kırmızı", 2, 60], turuncu: ["Turuncu", 24, 70], sari: ["Sarı", 46, 65], yesil: ["Yeşil", 148, 50], turkuaz: ["Turkuaz", 186, 60], gri: ["Gri", 222, 0] };
/** "rrggbb" → [ton, doygunluk] */
function tonu(renk) {
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(renk.slice(i, i + 2), 16) / 255);
  const [en, az] = [Math.max(r, g, b), Math.min(r, g, b)];
  const fark = en - az;
  if (!fark) return [222, 0];
  const ton = en === r ? ((g - b) / fark + 6) % 6 : en === g ? (b - r) / fark + 2 : (r - g) / fark + 4;
  return [Math.round(ton * 60), Math.round((100 * fark) / (1 - Math.abs(en + az - 1)))];
}
function parlaklik(ton, doy, acik) {
  const kanal = (n) => {
    const k = (n + ton / 30) % 12;
    const v = acik / 100 - (doy / 100) * Math.min(acik / 100, 1 - acik / 100) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * kanal(0) + 0.7152 * kanal(8) + 0.0722 * kanal(4);
}
const karsitlik = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
/** Ton ve doygunluktan bütün arayüz renkleri; vurgu, üstünde durduğu her yerde okunana kadar koyulaşır ya da açılır */
function palet([ton, doy], koyu) {
  const pay = (oran, acik) => [ton, Math.round(doy * oran), acik];
  const p = koyu
    ? { zemin: pay(0.34, 11), yuzey: pay(0.27, 15.5), kabarik: pay(0.26, 21), cizgi: pay(0.24, 27), yazi: pay(0.12, 91), soluk: pay(0.16, 66) }
    : { zemin: pay(0.5, 91.5), yuzey: pay(0.4, 99), kabarik: pay(0.36, 86), cizgi: pay(0.3, 81), yazi: pay(0.25, 13), soluk: pay(0.18, 37) };
  const vurgu = doy ? [ton, Math.max(45, Math.min(90, doy + 25)), koyu ? 76 : 44] : [ton, 0, koyu ? 80 : 30];
  // Vurgulu yazının arkası çoğu yerde kartın kendisi değil, vurgudan biraz pay almış halidir: sınır bu yüzden 4,5'in üstünde
  const zemini = parlaklik(...p[koyu ? "kabarik" : "zemin"]);
  while (karsitlik(parlaklik(...vurgu), zemini) < 5 && vurgu[2] > 5 && vurgu[2] < 95) vurgu[2] += koyu ? 1 : -1;
  return { ...p, vurgu, "vurgu-yazi": koyu ? pay(0.3, 10) : [0, 0, 100] };
}
let boyali = "";
function boya() {
  const site = durum.sekmeler.find((s) => s.id === durum.etkin)?.renk;
  const [, ton, doy] = durum.gizli ? RENKLER.mor : RENKLER[durum.renk] || [];
  const secim = ton !== undefined ? [ton, doy] : site ? tonu(site) : RENKLER.mavi.slice(1);
  if (boyali === String([secim, durum.koyu])) return;
  boyali = String([secim, durum.koyu]);
  for (const [ad, [t, d, a]] of Object.entries(palet(secim, durum.koyu))) document.documentElement.style.setProperty("--" + ad, `hsl(${t} ${d}% ${a}%)`);
}
const alanTonu = (alan) => [...alan].reduce((t, h) => (t * 31 + h.codePointAt(0)) % 360, 7);
/** Bellek şeridindeki parça: sitenin kendi rengi, bilinmiyorsa alan adından gelen */
function parcaRengi([ad, , tur, id]) {
  if (tur === "tuy") return durum.koyu ? "hsl(224 80% 78%)" : "hsl(224 60% 52%)";
  if (tur !== "site") return `color-mix(in srgb, var(--soluk) ${tur === "motor" ? 75 : 42}%, transparent)`;
  const renk = durum.sekmeler.find((s) => s.id === id)?.renk;
  const [ton, doy] = renk ? tonu(renk) : [alanTonu(ad), 55];
  return `hsl(${ton} ${Math.min(70, doy)}% ${durum.koyu ? 66 : 48}%)`;
}
const renkli = (el, renk) => (el.style.setProperty("--parca", renk), el);
// Ayrı kullanıcının rengi numarasından gelir: ardışık numaralar birbirine benzemez, adı değişince rengi değişmez
const KISI_TONLARI = [24, 172, 285, 335, 205, 50, 110, 0];
const kisiBoya = (el, [no]) => (el.style.setProperty("--ton", KISI_TONLARI[(no - 2) % KISI_TONLARI.length]), el);
const kisiNotu = ([, , ad]) => `${ad}: girişi öteki sekmelerden ayrı durur`;
const serit = (surecler) => surecler.map((s) => {
  const el = renkli(kur("i"), parcaRengi(s));
  el.style.flexGrow = s[1];
  el.title = `${s[0]}: ${s[1]} MB`;
  return el;
});

// --- Yerleşim: sayfanın görünümü #alan'ın üstüne oturur ---
function olc() {
  const alan = $("alan").getBoundingClientRect();
  const liste = $("oneriler");
  // Yeni sekmede liste sayfanın değil, kendi ekranımızın üstüne açılır
  const kayma = liste.hidden || liste.parentNode === $("ana-yer") ? 0 : Math.max(0, liste.getBoundingClientRect().bottom + 6 - alan.top);
  const yeni = [alan.left, alan.top, innerWidth - alan.right, innerHeight - alan.bottom, kayma, document.body.dataset.tam > 0 ? 0 : 12];
  if (String(yeni) !== sonAlan) {
    sonAlan = String(yeni);
    yolla("alan", ...yeni);
  }
}
addEventListener("resize", () => (cubukSigdir(), olc()));
/** Tam ekranda sayfadan başka bir şey görünmez; F11'de adres kutusu ve bildirimler çağrılınca gelir */
function tamCiz() {
  document.body.dataset.tam = durum.tam === 2 ? 2 : durum.tam === 1 && durum.tur === "sayfa" && !adresAcik ? 1 : 0;
}
addEventListener("focus", () => yolla("oneri-kapat"));

// --- Adres kutusu ---
// Yeni sekmede ekranın ortasında büyük durur. Site açıkken görünmez: etkin sekmeye tıklanınca ya da Ctrl+L ile sekmenin yerinde açılır.
// Sekmeler soldayken üst satır boş kalacağı için hep oradadır.
const adres = $("adres");
const kutu = $("kutu");
let adresAcik = false;
const kutuGorunur = () => adresAcik || !durum || durum.tur === "bos" || durum.yan;
function adresAc(acik) {
  if (adresAcik === acik) return;
  adresAcik = acik;
  if (acik) adresYaz(durum.adres);
  tamCiz();
  sekmeleriCiz();
  olc();
}
/** Odakta değilken görünen hali: alan adı koyu, gerisi soluk */
function adresCiz() {
  const parca = /^(https?:\/\/)(www\.)?([^/?#]+)(.*)$/.exec(adres.value);
  adres.classList.toggle("gizli", !!parca);
  $("adres-gosterim").replaceChildren(...(parca ? [kur("b", "", parca[3]), parca[4] === "/" ? "" : parca[4]] : []));
}
function adresYaz(metin) {
  adres.value = metin;
  adresCiz();
}
// Listenin ilk satırı Enter'ın yapacağı iştir; oklarla başka satıra geçilince o çalışır
let yazilan = ""; // elle yazılan, tamamlanmamış metin
let gezildi = false;
let siliyor = false; // silerken kutu kendiliğinden tamamlanmaz
let tamam = null; // [kutuda görünen, gidilecek adres]
function onerileriKapat() {
  gezildi = false;
  tamam = null;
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
  adresAcik = false;
  adres.blur();
  adresYaz(durum ? durum.adres : "");
  sekmeleriCiz();
  yolla("git", metin);
}
let kutuTasiniyor = false;
/** Kutu yeni sekmede ortada, sitede sekmenin yerinde durur. Taşınan öğe odağını yitirir, geri verilir */
function kutuyuKoru(tasi) {
  const odakta = document.activeElement === adres;
  const secim = [adres.selectionStart, adres.selectionEnd];
  kutuTasiniyor = true;
  tasi();
  if (odakta && !kutu.hidden && document.activeElement !== adres) {
    adres.focus();
    adres.setSelectionRange(...secim);
  }
  kutuTasiniyor = false;
}
adres.addEventListener("focus", () => {
  if (kutuTasiniyor) return;
  // Hızlı yazılan ilk harf seçilip silinmesin
  const once = adres.value;
  setTimeout(() => adres.value === once && once[0] !== ">" && adres.select());
});
adres.addEventListener("blur", () => {
  if (kutuTasiniyor) return;
  onerileriKapat();
  adresCiz();
  // Yarım kalan adres durur: başka pencereden bir şey kopyalamaya gidilmiş olabilir
  if (adresAcik && adres.value.trim() === durum.adres) setTimeout(() => document.activeElement === adres && document.hasFocus() || adresAc(false));
});
adres.addEventListener("input", (event) => {
  siliyor = (event.inputType || "").startsWith("delete") || event.isComposing;
  yazilan = adres.value;
  gezildi = false;
  tamam = null;
  yazilan.trim() ? yolla("yaz", yazilan) : onerileriKapat();
});
function satirSec(yeni) {
  const satirlar = [...$("oneriler").children];
  satirlar[secili]?.classList.remove("secili");
  secili = yeni;
  satirlar[yeni]?.classList.add("secili");
  satirlar[yeni]?.scrollIntoView({ block: "nearest" });
}
function adresGit() {
  const satir = $("oneriler").children[secili];
  if (gezildi && satir) return git(satir.dataset.deger);
  if (tamam && adres.value === tamam[0]) return git(tamam[1]);
  // Yarım yazılmış komut: listedeki ilk komut. Liste eskiyse yazılan geçerlidir
  const yarim = /^>\S+$/.test(adres.value) && adres.value === yazilan && !durum.komutlar.some(([ad]) => ">" + ad.trim() === adres.value);
  git(yarim && satir?.dataset.yazilan === yazilan ? satir.dataset.deger : adres.value);
}
adres.addEventListener("keydown", (event) => {
  const satirlar = [...$("oneriler").children];
  if (event.key === "Enter" && !event.isComposing) {
    adresGit();
  } else if (event.key === "Escape") {
    if (!$("oneriler").hidden) {
      if (tamam || gezildi) adres.value = yazilan;
      return onerileriKapat();
    }
    adresYaz(durum.adres);
    adresAc(false);
    yolla("sayfaya");
  } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    if (!satirlar.length) return;
    satirSec((secili + (event.key === "ArrowDown" ? 1 : -1) + satirlar.length) % satirlar.length);
    gezildi = true;
    adres.value = satirlar[secili].dataset.yazi || yazilan;
  }
});

// --- Düğmeler ---
const komut = (id, ad) => $(id).addEventListener("click", () => yolla("komut", ad));
for (const [id, ad] of [["geri", "geri"], ["ileri", "ileri"], ["yildiz", "yer-imi"], ["indirme", "indirilenler"], ["yeniden", "yenile"], ["ag-yenile", "yenile"]]) komut(id, ad);
const yukleniyor = () => !!durum?.sekmeler.find((s) => s.id === durum.etkin)?.yukleniyor;
$("yenile").addEventListener("click", () => yolla("komut", yukleniyor() ? "dur" : "yenile"));
for (const el of document.querySelectorAll("[data-komut]")) el.addEventListener("click", () => yolla("komut", el.dataset.komut));
// Bölünmüş ekranda yeni sekme etkin olmayan yarıda da durabilir
$("ara-kutusu").addEventListener("click", () => (durum.tur === "bos" ? adres.focus() : yolla("sekme", durum.bolme.es)));
for (const el of document.querySelectorAll("[data-yaz]"))
  el.addEventListener("click", () => {
    adres.focus();
    adres.value = el.dataset.yaz;
    // Odak alınca seçilen yazı, ilk tuşta silinmesin
    setTimeout(() => adres.setSelectionRange(adres.value.length, adres.value.length));
    adres.dispatchEvent(new InputEvent("input", { inputType: "insertText" }));
  });
$("ram").addEventListener("click", () => (panel === "ram" ? panelAc("") : yolla("komut", "ram")));
// Kutunun odağı değişmesin: yazılan adres yerinde kalır
$("kisi").addEventListener("mousedown", (event) => event.preventDefault());
$("kisi").addEventListener("click", () => yolla("sekme-menu", durum.etkin));
$("menu").addEventListener("click", () => panelAc(panel === "menu" ? "" : "menu"));
$("panel-kapat").addEventListener("click", () => panelAc(""));
// Windows ve macOS'te pencerenin başlığı üst satırdır: boş yerinden taşınır, çift tıklayınca büyür
const bosluk = (event) => ["ust", "sekmeler", "ust-bosluk"].includes(event.target.id);
if (sistem === "linux") $("ust").addEventListener("dblclick", (event) => bosluk(event) && yolla("komut", "yeni"));
else {
  $("ust").addEventListener("mousedown", (event) => bosluk(event) && event.button === 0 && event.detail === 1 && yolla("surukle"));
  $("ust").addEventListener("dblclick", (event) => bosluk(event) && yolla("buyut"));
}
for (const el of document.querySelectorAll("[data-pencere]")) el.addEventListener("click", () => yolla(el.dataset.pencere === "kapat" ? "pencere-kapat" : el.dataset.pencere));
$("ust-kenar").addEventListener("mousemove", (event) => ($("ust-kenar").style.cursor = event.clientX < 12 ? "nwse-resize" : event.clientX > innerWidth - 12 ? "nesw-resize" : "ns-resize"));
$("ust-kenar").addEventListener("mousedown", (event) => event.button === 0 && yolla("kenar", event.clientX < 12 ? -1 : event.clientX > innerWidth - 12 ? 1 : 0));

// --- Bölünmüş ekran ---
let oran = 0;
const oranYaz = (yeni) => {
  oran = Math.max(0.2, Math.min(0.8, yeni));
  $("alan").style.setProperty("--oran", oran);
  yolla("oran", oran);
};
$("ayrac").addEventListener("pointerdown", (event) => (event.preventDefault(), $("ayrac").setPointerCapture(event.pointerId), $("ayrac").classList.add("tutuldu")));
$("ayrac").addEventListener("pointermove", (event) => {
  if (!$("ayrac").hasPointerCapture(event.pointerId)) return;
  const alan = $("alan").getBoundingClientRect();
  oranYaz((event.clientX - alan.left - 4) / (alan.width - 8));
});
$("ayrac").addEventListener("lostpointercapture", () => $("ayrac").classList.remove("tutuldu"));
$("ayrac").addEventListener("dblclick", () => oranYaz(0.5));
/** Sayfa kartlarının kenarları ve bölünmüş ekranda kimin hangi yarıda olduğu */
function cerceveCiz() {
  const b = durum.bolme;
  const yarilar = b ? [["solda", b.sol], ["sagda", b.sol === durum.etkin ? b.es : durum.etkin]] : [["", durum.etkin]];
  const turu = (id) => (id === durum.etkin ? durum.tur : b.tur);
  if (b && !$("ayrac").classList.contains("tutuldu")) $("alan").style.setProperty("--oran", b.oran);
  $("ayrac").hidden = !b;
  [...document.querySelectorAll(".cerceve")].forEach((el, i) => {
    const [yer, id] = yarilar[i] || [];
    el.hidden = !id || turu(id) !== "sayfa" || !!durum.kiyas;
    el.className = `cerceve ${yer || ""}${b && id === durum.etkin ? " secilen" : ""}`;
    const en = id && (id === durum.etkin ? durum.genislik : b.genislik);
    en ? el.style.setProperty("--en", en + "px") : el.style.removeProperty("--en");
  });
  for (const tur of ["bos", "api", "hata", "metin", "yonetim"]) {
    const yari = yarilar.find(([, id]) => turu(id) === tur);
    $(tur).hidden = !yari;
    $(tur).className = `ekran ${yari?.[0] || ""}${b && yari?.[1] === durum.etkin ? " secilen" : ""}`;
  }
}
// Öteki yarıdaki kendi ekranımıza basınca o yarı etkin olur
$("alan").addEventListener("pointerdown", (event) => {
  const ekran = event.target.closest(".ekran");
  if (durum?.bolme && ekran && ekran.id === durum.bolme.tur && ekran.id !== durum.tur) yolla("sekme", durum.bolme.es);
}, true);

// --- Sağ panel ---
const PANELLER = { menu: "Menü", ram: "RAM dökümü", not: "Not defteri", sifre: "Şifreler", kimlik: "Kimlik" };
function panelAc(ad) {
  panel = ad;
  $("panel").hidden = !ad;
  $("panel-adi").textContent = PANELLER[ad] || "";
  for (const biri in PANELLER) $("panel-" + biri).hidden = biri !== ad;
  if (ad === "not") $("panel-not").focus();
  if (ad === "kimlik" && durum) {
    kimlikCiz();
    $("kimlik-yeni").focus();
  }
  if (ad === "menu") {
    if (durum) menuCiz();
    $("menu-suz").value = "";
    menuSuz();
    $("menu-suz").focus();
  }
  sifrePaneli(ad === "sifre");
  if (durum) panelCiz();
  cubukSec();
  olc();
}
// Sıra öteki tarayıcılarınki gibidir. Adı boşlukla başlayan başlık yazılmaz; burada geçmeyen komut "Diğer"e düşer
const GRUPLAR = {
  " 1": ["yeni", "kullanici", "gizli"],
  " 2": ["gecmis", "indirilenler", "yer-imleri", "sifre"],
  " 3": ["bul", "yazdir", "ekran", "tam-ekran"],
  "Geliştirme": ["ag", "konsol", "depo", "api", "istek ", "ortam ", "sahte", "not", "kimlik", "kimlik yeni", "mobil", "genislik ", "yan-yana", "bol", "izle ", "renk", "kaynak", "js", "resim"],
  "Bu sayfa": ["oku", "gece", "doldur", "temizle", "cerez ", "yerel ", "engelleyici"],
  "Bellek ve sekmeler": ["ram", "uyut", "uyanik", "yan", "kullanici-adi ", "kullanici-sil"],
  "İçeri al ve temizle": ["yer-imi-al", "sifre-al", "tarama-sil", "cubuk", "engelle"],
  "Dönüştürücüler": ["b64 ", "b64coz ", "url ", "urlcoz ", "jwt ", "epoch ", "hex "],
  "Diğer": [],
  " 4": ["ayarlar", "ayar-dosyasi", "guncelle", "yardim"],
};
const ACIK_GRUPLAR = ["Geliştirme"]; // ötekiler başlığına basınca açılır
function menuCiz() {
  if ($("menu-listesi").childElementCount) return;
  const kalan = new Map(durum.komutlar.map((k) => [k[0], k]));
  const dugme = ([ad, anlam, kisayol]) => {
    const el = kur("button", "", kur("span", "", anlam), kur("kbd", "", tus(kisayol) || ">" + ad.trim()));
    el.addEventListener("click", () => (panelAc(""), git(">" + ad)));
    return el;
  };
  const cikar = (ad) => {
    const bulunan = kalan.get(ad);
    kalan.delete(ad);
    return bulunan ? [dugme(bulunan)] : [];
  };
  const grup = (baslik, dugmeler) => {
    if (baslik[0] === " ") return kur("div", "grup", ...dugmeler);
    const el = kur("details", "grup", kur("summary", "", baslik), ...dugmeler);
    el.open = ACIK_GRUPLAR.includes(baslik);
    return el;
  };
  const bolumler = Object.entries(GRUPLAR).map(([baslik, adlar]) => [baslik, adlar.flatMap(cikar)]);
  const diger = [...kalan.values()].map(dugme);
  $("menu-listesi").replaceChildren(...bolumler.map(([baslik, dugmeler]) => grup(baslik, baslik === "Diğer" ? diger : dugmeler)).filter((el) => el.querySelector("button")));
  $("menu-listesi").children[1].after($("yakinlik"));
}
function menuSuz() {
  const araniyor = !!$("menu-suz").value.trim();
  for (const grup of $("menu-listesi").querySelectorAll(".grup")) {
    const dugmeler = [...grup.querySelectorAll("button")];
    for (const el of dugmeler) el.hidden = !gecer("menu-suz", el.textContent);
    grup.hidden = dugmeler.every((el) => el.hidden);
    grup.open = araniyor || ACIK_GRUPLAR.includes(grup.firstElementChild.textContent);
  }
  $("yakinlik").classList.toggle("aramada", araniyor);
}
$("menu-suz").addEventListener("input", menuSuz);
$("menu-suz").addEventListener("keydown", (event) => {
  if (event.key === "Enter" && $("menu-suz").value.trim()) $("menu-listesi").querySelector(".grup:not([hidden]) button:not([hidden])")?.click();
});
for (const el of $("yakinlik").querySelectorAll("button")) el.addEventListener("click", () => yolla("komut", "yakinlik " + el.dataset.kat));
function panelCiz() {
  if (panel === "ram") {
    const satirlar = durum.surecler.map((s) => {
      const el = kur("div", "surec", kur("span", "surec-ad", renkli(kur("i"), parcaRengi(s)), kur("span", "", s[0])));
      if (s[3] && s[3] !== durum.etkin && s[3] !== durum.bolme?.es) el.append(dugme("Uyut", () => yolla("komut", "sekme-is uyut " + s[3]), ""));
      el.append(kur("span", "soluk", s[1] + " MB"));
      return el;
    });
    const uyku = durum.sekmeler.filter((s) => s.uyuyor).length;
    const uyut = kur("button", "birincil", "Diğer sekmeleri uyut");
    uyut.addEventListener("click", () => yolla("komut", "uyut"));
    $("panel-ram").replaceChildren(kur("div", "toplam", durum.ram + " MB"), kur("div", "serit", ...serit(durum.surecler)), ...satirlar, kur("p", "", `${durum.sekmeler.length} sekme, ${uyku} tanesi uykuda. Uyuyan sekme bellek kullanmaz.`), uyut);
  } else if (panel === "kimlik") {
    kimlikCiz();
  } else if (panel === "menu") {
    $("yakinlik").hidden = durum.tur !== "sayfa";
    $("yakinlik").children[2].textContent = "%" + durum.yakinlik;
  }
}

// --- Kimlik: sitelerin gördüğü cihaz, dil ve saat dilimi ---
const CIHAZLAR = [["", "Gerçek", "Değiştirme"], ["windows", "Windows", "Chrome"], ["mac", "Mac", "Safari"], ["linux", "Linux", "Firefox"], ["iphone", "iPhone", "Safari"], ["android", "Android", "Chrome"]];
const DILLER = [["", "Gerçek"], ["tr-TR", "Türkçe"], ["en-US", "English (US)"], ["en-GB", "English (UK)"], ["de-DE", "Deutsch"], ["fr-FR", "Français"], ["es-ES", "Español"], ["it-IT", "Italiano"], ["pt-BR", "Português (Brasil)"], ["nl-NL", "Nederlands"], ["ru-RU", "Русский"], ["ar-SA", "العربية"], ["ja-JP", "日本語"], ["ko-KR", "한국어"], ["zh-CN", "简体中文"]];
const DILIMLER = [["", "Gerçek"], ["Europe/Istanbul", "İstanbul"], ["Europe/London", "Londra"], ["Europe/Berlin", "Berlin"], ["America/New_York", "New York"], ["America/Los_Angeles", "Los Angeles"], ["America/Sao_Paulo", "São Paulo"], ["Asia/Dubai", "Dubai"], ["Asia/Tokyo", "Tokyo"], ["Australia/Sydney", "Sidney"], ["UTC", "UTC"]];
let kimlikCizilen = "";
function kimlikCiz() {
  const k = durum.kimlik;
  if (kimlikCizilen === JSON.stringify(k)) return;
  kimlikCizilen = JSON.stringify(k);
  const odaktaki = document.activeElement?.closest("#panel-kimlik") && document.activeElement.dataset.odak;
  const isle = (el, ad) => ((el.dataset.odak = ad), el);
  const cihazlar = CIHAZLAR.map(([ad, yazi, tarayici]) => {
    const el = kur("button", ad === k.cihaz ? "secili" : "", kur("b", "", yazi), kur("small", "", tarayici));
    // "Gerçek" yalnızca cihazı değil, her şeyi geri alır
    el.addEventListener("click", () => yolla("komut", "kimlik " + (ad || "gercek")));
    return isle(el, "cihaz" + ad);
  });
  const secim = (ne, yazi, secenekler, hepsi) => {
    const el = kur("select");
    const kalan = [...hepsi, k[ne]].filter((d) => !secenekler.some(([deger]) => deger === d));
    el.append(...secenekler.map(([deger, ad]) => new Option(ad, deger)));
    if (kalan.length) {
      const grup = kur("optgroup");
      grup.label = "Hepsi";
      grup.append(...[...new Set(kalan)].map((d) => new Option(d.replaceAll("_", " "), d)));
      el.append(grup);
    }
    el.value = k[ne];
    el.addEventListener("change", () => yolla("kimlik-yaz", ne, el.value));
    return kur("label", "kimlik-satir", kur("span", "", yazi), isle(el, ne));
  };
  const kutu = (ne, komut, yazi, aciklama) => {
    const el = kur("input", "acma");
    el.type = "checkbox";
    el.checked = k[ne];
    el.addEventListener("change", () => yolla("komut", "kimlik " + komut));
    return kur("label", "kimlik-satir", kur("span", "", yazi, kur("small", "", aciklama)), isle(el, ne));
  };
  const yeni = isle(dugme("Yeni kimlik", () => yolla("komut", "kimlik yeni"), "birincil"), "yeni");
  yeni.id = "kimlik-yeni";
  $("panel-kimlik").replaceChildren(
    kur("div", "kimlik-kart" + (k.acik ? " acik" : ""), simge("kimlik"), kur("div", "", kur("b", "", k.baslik, ...(k.iz ? [kur("code", "", k.iz)] : [])), kur("small", "", k.ozet || "Siteler bu bilgisayarı olduğu gibi görür"))),
    yeni,
    kur("div", "cihazlar", ...cihazlar),
    secim("dil", "Dil", DILLER, []),
    secim("saat", "Saat dilimi", DILIMLER, Intl.supportedValuesOf?.("timeZone") ?? []),
    kutu("her_acilista", "her-acilista", "Her açılışta yeni kimlik", "Tüy her açıldığında kendiliğinden değişir"),
    kutu("cerez_sil", "cerez-sil", "“Yeni kimlik” çerezleri de silsin", "Bütün sitelerdeki oturumların kapanır"),
    kur("p", "", "Bütün sekmelerde geçerlidir. IP adresin değişmez. Çerezleri silmezsen, girişli olduğun site seni yine tanır."),
    isle(dugme("Parmak izimi ölç", () => yolla("komut", "yeni https://coveryourtracks.eff.org/")), "olc"),
  );
  if (odaktaki) $("panel-kimlik").querySelector(`[data-odak="${odaktaki}"]`)?.focus();
}
// Not hem panelde hem yeni sekmede durur, ikisi aynı metindir
let notZamani = 0;
const notKaydet = () => notZamani && (clearTimeout(notZamani), (notZamani = 0), yolla("not-yaz", $("panel-not").value));
for (const [bu, oteki] of [["panel-not", "masa-not"], ["masa-not", "panel-not"]]) {
  $(bu).addEventListener("input", () => {
    $(oteki).value = $(bu).value;
    clearTimeout(notZamani);
    notZamani = setTimeout(notKaydet, 600);
  });
  $(bu).addEventListener("blur", notKaydet);
  // Gizli pencere de aynı dosyaya yazar: yazmaya son hâlinden başlansın
  $(bu).addEventListener("focus", () => notZamani || yolla("not-oku"));
}

// --- Şifreler: liste şifresiz gelir, şifrenin kendisi yalnızca istenince ---
const SIFRE_EN_COK = 200; // binlerce satır çizilmesin
let sifreler = null;
let sifreAcik = ""; // düğmeleri görünen kayıt
function sifrePaneli(acik) {
  sifreAcik = "";
  if (acik) {
    yolla("sifre-listele");
    $("sifre-suz").focus();
  } else if (sifreler) {
    sifreler = null;
    $("sifre-suz").value = "";
    $("sifre-listesi").replaceChildren();
    $("sifre-alt").replaceChildren();
    $("sifre-ust").replaceChildren();
  }
}
const siteAdi = (site) => site.replace(/^http:\/\/(?=(localhost|127\.|\[::1\]|[^/:]*\.localhost))/, "").replace(/^https:\/\/(www\.)?/, "");
function dugme(yazi, is, sinif = "ikincil") {
  const el = kur("button", sinif, yazi);
  el.type = "button";
  el.addEventListener("click", is);
  return el;
}
function sifreSatiri([site, ad, burada]) {
  const kimlik = JSON.stringify([site, ad]);
  const bas = kur("button", "sifre-bas", kur("b", "", siteAdi(site)), kur("small", "", ad || "kullanıcı adı yok"));
  const el = kur("div", "sifre", bas);
  el.dataset.kimlik = kimlik;
  bas.addEventListener("click", () => {
    sifreAcik = sifreAcik === kimlik ? "" : kimlik;
    sifreCiz();
  });
  if (sifreAcik !== kimlik) return el;
  el.classList.add("acik");
  const yap = (is) => () => yolla("sifre-yap", is, site, ad);
  const sil = dugme("Sil", () => (sil.dataset.emin ? yolla("sifre-yap", "sil", site, ad) : ((sil.dataset.emin = 1), (sil.textContent = "Silinsin mi?"))));
  el.append(
    kur("code", "sifre-deger", "••••••••"),
    kur("div", "satir", ...(burada ? [dugme("Doldur", () => yolla("sifre-doldur", site, ad), "birincil")] : []), dugme("Şifreyi kopyala", yap("kopyala")), dugme("Göster", yap("goster")), ...(ad ? [dugme("Adı kopyala", yap("ad-kopyala"))] : []), sil),
  );
  return el;
}
function sifreCiz() {
  if (!sifreler) return;
  const uyan = sifreler.kayitlar.filter(([site, ad]) => gecer("sifre-suz", `${site} ${ad}`));
  const sirali = uyan.sort((a, b) => siteAdi(a[0]).localeCompare(siteAdi(b[0]), "tr") || a[1].localeCompare(b[1], "tr"));
  const burada = sirali.filter((k) => k[2]);
  const oteki = sirali.filter((k) => !k[2]);
  const bolum = (baslik, liste) => (liste.length ? [kur("h2", "", baslik), ...liste.map(sifreSatiri)] : []);
  const bos = !sifreler.kayitlar.length;
  $("sifre-suz").hidden = bos;
  $("sifre-listesi").replaceChildren(
    ...(sifreler.hata ? [kur("p", "kotu", sifreler.hata)] : []),
    ...bolum("Bu site", burada),
    ...bolum(burada.length ? "Öteki siteler" : `${oteki.length} kayıt`, oteki.slice(0, SIFRE_EN_COK)),
    ...(oteki.length > SIFRE_EN_COK ? [kur("p", "", `${oteki.length - SIFRE_EN_COK} kayıt daha var, bulmak için ara.`)] : []),
    ...(!bos && !uyan.length ? [kur("p", "", "Aramaya uyan kayıt yok.")] : []),
    ...(bos && !sifreler.hata ? [kur("p", "", "Kayıtlı şifre yok. Bir siteye giriş yapınca kaydetmek isteyip istemediğin sorulur.")] : []),
  );
  $("sifre-ust").replaceChildren(
    ...(sifreler.sonuc ? [kur("p", "sonuc", sifreler.sonuc)] : []),
    ...(sifreler.dosya ? [kur("p", "kotu", `“${sifreler.dosya}” dosyasında bütün şifrelerin açık yazıyor.`), dugme("Dosyayı kalıcı olarak sil", () => yolla("sifre-dosya-sil"), "birincil")] : []),
  );
  const adimlar = kur("ol", "", kur("li", "", "Chrome'da ", kur("code", "", "chrome://password-manager/settings"), " adresini aç."), kur("li", "", "“Şifreleri dışa aktar” ile dosyayı indir."), kur("li", "", "Aşağıdaki düğmeyle o dosyayı seç."));
  $("sifre-alt").replaceChildren(
    kur("h2", "", "Chrome'dan al"),
    adimlar,
    dugme("Şifre dosyası seç…", () => yolla("sifre-al"), bos ? "birincil" : "ikincil"),
    ...(sifreler.sorma.length ? [kur("h2", "", "Sorulmayan siteler"), ...sifreler.sorma.map((site) => kur("div", "sorulmaz", kur("span", "", siteAdi(site)), dugme("Yine sor", () => yolla("sifre-sor-yine", site))))] : []),
  );
}
$("sifre-suz").addEventListener("input", sifreCiz);
$("anahtar").addEventListener("click", () => yolla("sifre-doldur"));
$("sifre-sor").addEventListener("submit", (event) => (event.preventDefault(), yolla("sifre-yanit", "kaydet", $("sifre-ad").value)));
for (const el of $("sifre-sor").querySelectorAll("[data-yanit]")) el.addEventListener("click", () => yolla("sifre-yanit", el.dataset.yanit, ""));
function anahtarCiz() {
  const adlar = durum.sifre || [];
  $("anahtar").hidden = !adlar.length;
  $("anahtar").replaceChildren(simge("anahtar"), kur("span", "", adlar.length > 1 ? `${adlar.length} hesap` : adlar[0] || "Doldur"));
  $("anahtar").title = `Kayıtlı şifreyi doldur (${tus("Ctrl+Shift+L")})`;
}

// --- Alt çubuk: sık kullanılanlar ve bu sekmenin ayarları ---
const SOL = [["ag", "ag", "Ağ", "Ağ izleyici", "Ctrl+Shift+E"], ["konsol", "konsol", "Konsol", "Konsol", "Ctrl+Shift+J"], ["depo", "depo", "Depo", "Çerezler ve sayfa depoları", "Ctrl+Shift+D"], ["api", "api", "API", "API istemcisi", "Ctrl+E"], ["not", "not", "Not", "Not defteri", "Ctrl+Shift+Y"], ["kimlik", "kimlik", "Kimlik", "Kimlik: sitelerin gördüğü cihaz ve parmak izi", "Ctrl+Shift+U"], ["komut", "komut", "Komut", "Komutlar", "Ctrl+K"]];
const GENISLIKLER = [[0, "Tam"], [390, "390"], [768, "768"], [1024, "1024"]];
const GECISLER = [["mobil", "telefon", "Telefon"], ["js", "betik", "JavaScript"], ["engelleyici", "kalkan", "Engelleyici"]];
for (const [ad, sekil, yazi, baslik, kisayol] of SOL) {
  const el = kur("button", "", simge(sekil), kur("span", "", yazi));
  el.dataset.ad = ad;
  el.title = `${baslik} (${tus(kisayol)})`;
  el.addEventListener("click", () => yolla("komut", ad));
  $("cubuk-sol").append(el);
}
for (const [px, yazi] of GENISLIKLER) {
  const el = kur("button", "", yazi);
  el.dataset.px = px;
  el.addEventListener("click", () => yolla("komut", "genislik " + px));
  $("genislikler").append(el);
}
const yanYana = kur("button", "", "Yan yana");
yanYana.title = "Telefon, tablet ve masaüstü genişliği yan yana. Kapatınca ek görünümler bellekten silinir";
yanYana.addEventListener("click", () => yolla("komut", "yan-yana"));
$("genislikler").append(yanYana);
for (const [ad, sekil, yazi] of GECISLER) {
  const el = kur("button", "", simge(sekil), kur("span", "", yazi));
  el.dataset.ad = ad;
  el.addEventListener("click", () => yolla("komut", ad));
  $("gecisler").append(el);
}
$("bol").append(simge("bol"));
$("bol").addEventListener("click", () => yolla("komut", "bol"));
function cubukSec() {
  for (const el of $("cubuk-sol").children) {
    const ad = el.dataset.ad;
    el.classList.toggle("secili", ad === "api" ? durum?.tur === "api" : ad === cekmece || ad === panel);
    // Unutulmasın: kimlik değişikken düğmesi renkli kalır
    if (ad === "kimlik") el.classList.toggle("degisik", !!durum?.kimlik.acik);
  }
}
function cubukCiz() {
  const sayfa = durum.tur === "sayfa";
  $("genislikler").hidden = $("gecisler").hidden = !sayfa;
  $("bol").hidden = !["sayfa", "api", "bos", "hata"].includes(durum.tur);
  $("bol").classList.toggle("secili", !!durum.bolme);
  $("bol").title = (durum.bolme ? "Bölmeyi kaldır" : "Ekranı böl: yanında başka bir sekme aç") + ` (${tus("Ctrl+Shift+S")})`;
  cubukSec();
  $("cubuk-sol").querySelector("[data-ad=kimlik]").title = `Kimlik: ${durum.kimlik.acik ? durum.kimlik.baslik : "gerçek"} (${tus("Ctrl+Shift+U")})`;
  const kiyas = sayfa && durum.kiyas;
  for (const el of $("genislikler").children) el.classList.toggle("secili", el === yanYana ? !!kiyas : !kiyas && Number(el.dataset.px) === durum.genislik);
  $("kiyas").hidden = !kiyas;
  $("kiyas").replaceChildren(
    ...(kiyas || []).map(([px, sol, en], i) => {
      const el = kur("span", "", kur("b", "", ["Telefon", "Tablet", "Masaüstü"][i]), ` ${px} px`);
      el.style.cssText = `left:${sol}px;width:${en}px`;
      return el;
    }),
  );
  for (const el of $("gecisler").children) {
    const acik = durum.ayar[el.dataset.ad];
    const telefon = el.dataset.ad === "mobil";
    // Olağan durum soluktur: yalnızca değiştirilmiş ayar göze çarpar
    el.classList.toggle("secili", telefon && acik);
    el.classList.toggle("kapali", !telefon && !acik);
    el.title = telefon ? "Telefon görünümü: 390 px, iPhone kimliği" : `${el.textContent}: bu sekmede ${acik ? "açık" : "kapalı"}`;
  }
}

// --- Alttaki çekmece ---
let cekmece = "";
/** Sayfa olmayan ekranda (API istemcisi, başlangıç) gösterecek bir şeyi yoktur, yer kaplamaz */
function cekmeceCiz() {
  $("cekmece").hidden = !cekmece || durum?.tur !== "sayfa";
}
function cekmeceAc(ad) {
  cekmece = ad;
  for (const bolum of ["ag", "konsol", "depo"]) $("bolum-" + bolum).hidden = ad !== bolum;
  cekmeceCiz();
  yolla("cekmece", ad);
  if (!ad) {
    agSil();
    konsolListe.clear();
    $("konsol-satirlar").replaceChildren();
    depoSil();
  }
  cubukSec();
  olc();
  if (ad === "konsol") $("konsol-yaz").focus();
}
for (const el of document.querySelectorAll("[data-tut]"))
  el.addEventListener("click", () => {
    const acik = el.classList.toggle("secili");
    for (const oteki of document.querySelectorAll("[data-tut]")) oteki.classList.toggle("secili", acik);
    yolla("kayit-tut", acik);
  });
for (const el of document.querySelectorAll("[data-kapat]")) el.addEventListener("click", () => cekmeceAc(""));
$("tutamak").addEventListener("pointerdown", (event) => {
  $("tutamak").setPointerCapture(event.pointerId);
  $("tutamak").classList.add("tutuldu");
});
$("tutamak").addEventListener("pointermove", (event) => {
  if (!$("tutamak").hasPointerCapture(event.pointerId)) return;
  const boy = $("cekmece").getBoundingClientRect().bottom - event.clientY;
  $("cekmece").style.setProperty("--boy", Math.max(130, Math.min(innerHeight - 200, boy)) + "px");
  olc();
});
$("tutamak").addEventListener("lostpointercapture", () => $("tutamak").classList.remove("tutuldu"));

// --- Ağ izleyici ---
const TURLER = [["", "Hepsi"], ["veri", "Veri"], ["belge", "Belge"], ["betik", "Betik"], ["stil", "Stil"], ["resim", "Resim"], ["diger", "Diğer"]];
const agListe = new Map(); // sıra no → { veri, el }
let agTur = "";
let agSecili = 0;
const boyut = (bayt) => (bayt == null ? "" : bayt < 1000 ? bayt + " B" : bayt < 1e6 ? (bayt / 1000).toFixed(bayt < 1e4 ? 1 : 0).replace(".", ",") + " KB" : (bayt / 1e6).toFixed(1).replace(".", ",") + " MB");
const sure = (ms) => (ms == null ? "" : ms < 1000 ? ms + " ms" : (ms / 1000).toFixed(1).replace(".", ",") + " sn");
const hatali = (v) => !v.engel && (!!v.hata || v.durum >= 400);
function agSil() {
  agListe.clear();
  agSecili = 0;
  $("ag-satirlar").replaceChildren();
  $("ag-ayrinti").hidden = true;
}
function agUyar(v) {
  const bilinen = TURLER.some(([tur]) => tur && tur === v.tur);
  if (agTur && (agTur === "diger" ? bilinen : agTur !== v.tur)) return false;
  if ($("ag-ucuncu").classList.contains("secili") && !v.ucuncu) return false;
  return gecer("ag-suz", `${v.adres} ${v.yontem} ${v.durum || ""} ${v.engel ? "engellendi" : ""} ${v.hata ? "hata " + v.hata : ""}`);
}
function agSatiri(v) {
  const yol = v.adres.replace(/^[a-z]+:\/\/[^/?#]*/, "");
  const son = yol.split(/[?#]/)[0].split("/").filter(Boolean).pop();
  const sorgu = yol.includes("?") ? yol.slice(yol.indexOf("?")) : "";
  const bitti = v.sure != null;
  const yazi = v.engel ? "engel" : v.hata ? "hata" : v.durum || (bitti ? "–" : "…");
  const sinif = v.engel ? "orta" : hatali(v) ? "kotu" : v.durum >= 300 || !v.durum ? "soluk" : "iyi";
  const el = kur("div", "ag-satir" + (v.onceki ? " onceki" : "") + (v.n === agSecili ? " secili" : ""),
    kur("span", sinif, String(yazi)), kur("span", "", v.yontem), kur("span", "", (son || "/") + sorgu), kur("span", v.ucuncu ? "baska" : "", v.alan),
    kur("span", "", v.tur), kur("span", v.sahte ? "orta" : "", v.sahte ? "sahte" : v.onbellek ? "önbellek" : boyut(v.bayt)), kur("span", "zaman", kur("b", "", sure(v.sure)), kur("i")));
  el.style.setProperty("--b", v.bas);
  el.style.setProperty("--s", v.sure ?? 0);
  el.dataset.n = v.n;
  el.title = v.adres + (v.hata ? "\n" + v.hata : "") + (v.engel ? "\nEngelleyici durdurdu" : "") + (v.ucuncu ? "\nBaşka bir siteye gitti" : "");
  el.hidden = !agUyar(v);
  return el;
}
function agOzet() {
  const hepsi = [...agListe.values()].map((k) => k.veri);
  const aralik = (liste) => {
    const bas = Math.min(...liste.map((v) => v.bas));
    return [bas, Math.max(1, Math.max(...liste.map((v) => v.bas + (v.sure ?? 0))) - bas)];
  };
  const bosluk = (ad, liste) => {
    if (!liste.length) return;
    const [bas, uzunluk] = aralik(liste);
    $("ag-satirlar").style.setProperty("--bas" + ad, bas);
    $("ag-satirlar").style.setProperty("--aralik" + ad, uzunluk);
  };
  const onceki = hepsi.filter((v) => v.onceki);
  bosluk("0", onceki);
  bosluk("", hepsi.filter((v) => !v.onceki));

  const gorunen = hepsi.filter(agUyar);
  const say = (kosul) => gorunen.filter(kosul).length;
  const parcalar = [kur("span", "", gorunen.length === hepsi.length ? `${hepsi.length} istek` : `${gorunen.length} / ${hepsi.length} istek`)];
  const toplam = gorunen.reduce((t, v) => t + (v.bayt || 0), 0);
  if (toplam) parcalar.push(kur("span", "", boyut(toplam)));
  const [kotu, engel, baska] = [say(hatali), say((v) => v.engel), say((v) => v.ucuncu && !v.engel)];
  if (kotu) parcalar.push(kur("span", "kotu", `${kotu} hata`));
  if (engel) parcalar.push(kur("span", "orta", `${engel} engellendi`));
  if (baska) parcalar.push(kur("span", "", `${baska} tanesi başka siteye`));
  if (onceki.length) {
    const yenile = kur("button", "", "Yenile");
    yenile.addEventListener("click", () => yolla("komut", "yenile"));
    parcalar.push(kur("span", "", "Soluk satırlar izleyici açılmadan önce gitti; ayrıntıları için"), yenile);
  }
  $("ag-ozet").replaceChildren(...parcalar);
  const bos = $("ag-satirlar").querySelector(".ag-bosluk");
  if (hepsi.length) bos?.remove();
  else if (!bos) $("ag-satirlar").append(kur("div", "ag-bosluk", "Henüz istek yok. Sayfa bir şey istedikçe burada görünür."));
}
function agSuz() {
  for (const { veri, el } of agListe.values()) el.hidden = !agUyar(veri);
  agOzet();
}
function agSec(n) {
  agListe.get(agSecili)?.el.classList.remove("secili");
  agSecili = n;
  agListe.get(n)?.el.classList.add("secili");
  agListe.get(n)?.el.scrollIntoView({ block: "nearest" });
  $("ag-ayrinti").hidden = !n;
  if (!n) return;
  sahteBolmesi(false);
  yolla("ag-ayrinti", n);
}
function ciftler(metin) {
  const el = kur("div", "ciftler");
  for (const satir of metin.split("\n").filter(Boolean)) {
    const ayrac = satir.indexOf(": ", 1);
    el.append(kur("span", "", ayrac < 0 ? satir : satir.slice(0, ayrac)), kur("span", "", ayrac < 0 ? "" : satir.slice(ayrac + 2)));
  }
  return el;
}
for (const [tur, yazi] of TURLER) {
  const el = kur("button", tur ? "" : "secili", yazi);
  el.addEventListener("click", () => {
    agTur = tur;
    for (const biri of $("ag-turler").children) biri.classList.toggle("secili", biri === el);
    agSuz();
  });
  $("ag-turler").append(el);
}
$("ag-suz").addEventListener("input", agSuz);
$("ag-ucuncu").addEventListener("click", () => ($("ag-ucuncu").classList.toggle("secili"), agSuz()));
$("ag-temizle").addEventListener("click", () => yolla("ag-yap", "temizle", 0));
$("ag-satirlar").addEventListener("mousedown", (event) => {
  const satir = event.target.closest("[data-n]");
  if (satir && event.button === 0) agSec(Number(satir.dataset.n) === agSecili ? 0 : Number(satir.dataset.n));
});
$("ag-satirlar").addEventListener("contextmenu", (event) => {
  const satir = event.target.closest("[data-n]");
  if (!satir) return;
  for (const el of $("ag-satirlar").querySelectorAll(".menude")) el.classList.remove("menude");
  satir.classList.add("menude");
  yolla("ag-menu", Number(satir.dataset.n));
});
// Tekrar gönderilen isteğin yeni satırı gelince seçilir: [yöntem, adres, son satır]
let agBeklenen = null;
$("ag-satirlar").addEventListener("keydown", (event) => {
  const adim = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  if (!adim) return;
  event.preventDefault();
  const gorunen = [...agListe.values()].filter((k) => !k.el.hidden).map((k) => k.veri.n);
  const yer = gorunen.indexOf(agSecili);
  agSec(gorunen[Math.max(0, Math.min(gorunen.length - 1, yer + adim))] || 0);
});

// --- Sahte yanıtlar ---
let sahteler = [];
let sahteDuzenlenen = null;
function sahteBolmesi(acik) {
  $("sahte-form").hidden = !acik;
  $("sahte-ac").classList.toggle("secili", acik);
  if (acik && agSecili) agSec(0);
}
function sahteDuzenle(k) {
  sahteDuzenlenen = k?.govde === undefined ? null : k;
  if (k && ![...$("sahte-yontem").options].some((o) => o.text === k.yontem)) $("sahte-yontem").append(new Option(k.yontem));
  $("sahte-yontem").value = k?.yontem || "GET";
  $("sahte-adres").value = k?.adres || "";
  $("sahte-durum").value = k?.durum || 200;
  $("sahte-gecikme").value = k?.gecikme || 0;
  $("sahte-govde").value = k?.govde || "";
  sahteCiz();
}
function sahteCiz() {
  const acik = sahteler.filter((k) => k.acik).length;
  $("sahte-gosterge").hidden = !acik;
  $("sahte-gosterge").textContent = `Sahte ${acik}`;
  $("sahte-ac").textContent = sahteler.length ? `Sahte yanıt ${sahteler.length}` : "Sahte yanıt";
  // Yalnızca tek adresli GET yeniden istenebilir: ötekiler sunucuda bir şeyi değiştirebilir
  $("sahte-getir").disabled = $("sahte-yontem").value !== "GET" || !$("sahte-adres").value.trim() || $("sahte-adres").value.includes("*");
  $("sahte-listesi").replaceChildren(
    ...sahteler.map((k) => {
      const kutu = kur("input");
      kutu.type = "checkbox";
      kutu.checked = k.acik;
      kutu.title = "Aç ya da kapat";
      kutu.addEventListener("change", () => yolla("sahte-ac", k.yontem, k.adres, kutu.checked));
      const ad = kur("button", "", `${k.yontem} ${k.adres.replace(/^https?:\/\//, "")}`);
      ad.type = "button";
      ad.title = k.adres;
      ad.addEventListener("click", () => sahteDuzenle(k));
      const sil = kur("button", "sil", "Sil");
      sil.type = "button";
      sil.addEventListener("click", () => yolla("sahte-sil", k.yontem, k.adres));
      const secili = sahteDuzenlenen?.yontem === k.yontem && sahteDuzenlenen.adres === k.adres;
      return kur("div", "sahte" + (k.acik ? "" : " kapali") + (secili ? " secili" : ""), kutu, ad, kur("b", k.durum < 400 ? "iyi" : "kotu", String(k.durum)), sil);
    }),
  );
}
$("sahte-ac").addEventListener("click", () => sahteBolmesi($("sahte-form").hidden));
$("sahte-gosterge").addEventListener("click", () => (cekmece !== "ag" && cekmeceAc("ag"), sahteBolmesi(true)));
$("sahte-yeni").addEventListener("click", () => (sahteDuzenle(null), $("sahte-adres").focus()));
$("sahte-getir").addEventListener("click", () => yolla("sahte-getir", $("sahte-adres").value));
for (const id of ["sahte-yontem", "sahte-adres"]) $(id).addEventListener("input", sahteCiz);
$("sahte-form").addEventListener("keydown", (event) => event.key === "Enter" && (event.ctrlKey || event.metaKey) && $("sahte-form").requestSubmit());
$("sahte-form").addEventListener("submit", (event) => {
  event.preventDefault();
  const [yontem, adres] = [$("sahte-yontem").value, $("sahte-adres").value.trim()];
  if (!adres) return $("sahte-adres").focus();
  if (sahteDuzenlenen && (sahteDuzenlenen.yontem !== yontem || sahteDuzenlenen.adres !== adres)) yolla("sahte-sil", sahteDuzenlenen.yontem, sahteDuzenlenen.adres);
  yolla("sahte-yaz", yontem, adres, Number($("sahte-durum").value) || 200, Number($("sahte-gecikme").value) || 0, $("sahte-govde").value);
  tuy.bildir(["Sahte yanıt açık", 3]);
});

// --- Konsol ---
const DUZEYLER = [["", "Hepsi"], ["error", "Hata"], ["warn", "Uyarı"], ["log", "Bilgi"], ["debug", "Ayrıntı"]];
const konsolListe = new Map(); // sıra no → { veri, el }
const yazilanlar = [];
let konsolTur = "";
let yazilanYeri = 0;
function konsolUyar(v) {
  const kendi = v.tur === "giris" || v.tur === "sonuc";
  if (konsolTur && !kendi && konsolTur !== (v.tur === "info" ? "log" : v.tur)) return false;
  return gecer("konsol-suz", `${v.metin} ${v.kaynak}`);
}
function konsolSatiri(v) {
  // "http://site/js/app.js?v=3:12" → "app.js:12"; dosya adı yoksa "/:12"
  const [, yer, no] = v.kaynak.match(/^([^?#]*).*?(:\d+)$/) || [, v.kaynak, ""];
  const kaynak = kur("small", "", (yer.split("/").pop() || "/") + no);
  kaynak.title = v.kaynak;
  const el = kur("div", "yazi " + v.tur, kur("pre", "", v.metin), ...(v.adet > 1 ? [kur("b", "", String(v.adet))] : []), ...(v.kaynak ? [kaynak] : []));
  el.hidden = !konsolUyar(v);
  return el;
}
function konsolSuz() {
  for (const { veri, el } of konsolListe.values()) el.hidden = !konsolUyar(veri);
}
for (const [tur, yazi] of DUZEYLER) {
  const el = kur("button", tur ? "" : "secili", yazi);
  el.addEventListener("click", () => {
    konsolTur = tur;
    for (const biri of $("konsol-turler").children) biri.classList.toggle("secili", biri === el);
    konsolSuz();
  });
  $("konsol-turler").append(el);
}
$("konsol-suz").addEventListener("input", konsolSuz);
$("konsol-temizle").addEventListener("click", () => yolla("konsol-temizle"));
const ifade = $("konsol-yaz");
const ifadeBoyu = () => {
  ifade.style.height = "auto";
  ifade.style.height = Math.min(120, ifade.scrollHeight) + "px";
};
ifade.addEventListener("input", ifadeBoyu);
ifade.addEventListener("keydown", (event) => {
  const gez = (yer) => {
    event.preventDefault();
    yazilanYeri = Math.max(0, Math.min(yazilanlar.length, yer));
    ifade.value = yazilanlar[yazilanYeri] || "";
    ifadeBoyu();
  };
  if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
    event.preventDefault();
    if (!ifade.value.trim()) return;
    if (yazilanlar.at(-1) !== ifade.value) yazilanlar.push(ifade.value);
    yazilanYeri = yazilanlar.length;
    yolla("konsol-calistir", ifade.value);
    ifade.value = "";
    ifadeBoyu();
  } else if (event.key === "ArrowUp" && !ifade.value.slice(0, ifade.selectionStart).includes("\n")) gez(yazilanYeri - 1);
  else if (event.key === "ArrowDown" && !ifade.value.slice(ifade.selectionEnd).includes("\n")) gez(yazilanYeri + 1);
});

// --- Çerezler ve sayfa depoları ---
const DEPOLAR = [["cerez", "Çerezler"], ["yerel", "localStorage"], ["oturum", "sessionStorage"]];
let depoTur = "cerez";
let depo = null;
let depoSecili = null; // düzenlenen satır; yeni eklenirken {}
const depoSatirlari = () => (!depo ? [] : depoTur === "cerez" ? depo.cerez : (depo[depoTur] || []).map(([ad, deger, kesik]) => ({ ad, deger, kesik })));
const ayniKayit = (a, b) => a && b && a.ad === b.ad && a.alan === b.alan && a.yol === b.yol;
function depoSil() {
  depo = depoSecili = null;
  $("depo-form").hidden = true;
  $("depo-satirlar").replaceChildren();
}
function cerezBitisi(v) {
  if (v.biter == null) return "Oturum";
  const gun = (v.biter * 1000 - Date.now()) / 864e5;
  return gun < 0 ? "Süresi doldu" : gun < 1 ? "Bugün" : gun < 60 ? `${Math.round(gun)} gün` : gun < 730 ? `${Math.round(gun / 30)} ay` : `${Math.round(gun / 365)} yıl`;
}
function depoCiz() {
  const cerez = depoTur === "cerez";
  $("bolum-depo").querySelector(".ag-liste").classList.toggle("cerez", cerez);
  for (const el of $("depo-turler").children) {
    const liste = depo?.[el.dataset.tur];
    el.classList.toggle("secili", el.dataset.tur === depoTur);
    el.textContent = DEPOLAR.find(([tur]) => tur === el.dataset.tur)[1] + (liste?.length ? ` ${liste.length}` : "");
  }
  $("depo-bas").replaceChildren(...(cerez ? ["Ad", "Değer", "Alan adı", "Biter", "Özellik"] : ["Ad", "Değer", "Boyut"]).map((ad) => kur("span", "", ad)));
  const satirlar = depoSatirlari().filter((v) => gecer("depo-suz", `${v.ad}=${v.deger}`));
  const kutu = $("depo-satirlar");
  const yer = kutu.scrollTop;
  kutu.replaceChildren(
    ...satirlar.map((v) => {
      const ek = cerez ? [v.alan, cerezBitisi(v), [v.http && "HttpOnly", v.guvenli && "Secure", v.site].filter(Boolean).join(" ")] : [boyut(v.deger.length)];
      const el = kur("div", "ag-satir" + (ayniKayit(v, depoSecili) ? " secili" : ""), kur("span", "", v.ad), kur("span", "", v.deger.slice(0, 300)), ...ek.map((yazi) => kur("span", "", yazi)));
      el.dataset.n = v.ad;
      el.addEventListener("mousedown", (event) => event.button === 0 && depoAc(ayniKayit(v, depoSecili) ? null : v));
      return el;
    }),
  );
  kutu.scrollTop = yer;
  if (!satirlar.length) {
    const neden = !depo ? "Okunuyor…" : depo[depoTur] === null ? "Bu sayfanın deposu okunamıyor." : aranan ? "Eşleşen kayıt yok." : "Bu sitenin burada kaydı yok.";
    kutu.append(kur("div", "ag-bosluk", neden));
  }
}
function depoAc(v) {
  depoSecili = v;
  $("depo-form").hidden = !v;
  if (v) {
    const yeni = v.ad === undefined;
    $("depo-ad").value = v.ad ?? "";
    $("depo-ad").readOnly = !yeni;
    $("depo-deger").value = v.deger ?? "";
    $("depo-deger").readOnly = $("depo-kaydet").disabled = !!v.kesik;
    $("depo-sil").hidden = yeni;
    let duzenli = "";
    try {
      const deger = JSON.parse(v.deger);
      if (typeof deger === "object" && deger) duzenli = JSON.stringify(deger, null, 2);
    } catch {}
    $("depo-json").hidden = !duzenli || duzenli === v.deger;
    $("depo-json").onclick = () => ($("depo-deger").value = duzenli);
    const bilgi = v.kesik ? "Değer çok uzun: yalnızca başı gösteriliyor, buradan değiştirilemez" : "";
    const cerez = depoTur === "cerez" && !yeni ? `Alan adı: ${v.alan}\nYol: ${v.yol}\nBiter: ${v.biter == null ? "Oturum kapanınca" : new Date(v.biter * 1000).toLocaleString("tr")}` : "";
    $("depo-bilgi").replaceChildren(...ciftler([bilgi, cerez].filter(Boolean).join("\n")).childNodes);
    (yeni ? $("depo-ad") : $("depo-deger")).focus();
  }
  depoCiz();
}
for (const [tur] of DEPOLAR) {
  const el = kur("button");
  el.dataset.tur = tur;
  el.addEventListener("click", () => ((depoTur = tur), depoAc(null)));
  $("depo-turler").append(el);
}
depoCiz();
$("depo-suz").addEventListener("input", depoCiz);
$("depo-ekle").addEventListener("click", () => depoAc({}));
$("depo-bosalt").addEventListener("click", () => (depoAc(null), yolla("komut", "temizle")));
$("depo-oku").addEventListener("click", () => yolla("depo-oku"));
$("depo-form").addEventListener("submit", (event) => {
  event.preventDefault();
  const ad = $("depo-ad").value.trim();
  if (!ad) return $("depo-ad").focus();
  yolla("depo-yaz", depoTur, ad, $("depo-deger").value, depoSecili?.alan || "", depoSecili?.yol || "");
  if (depoSecili?.ad === undefined) depoSecili = { ad };
});
$("depo-form").addEventListener("keydown", (event) => event.key === "Enter" && (event.ctrlKey || event.metaKey) && $("depo-form").requestSubmit());
$("depo-sil").addEventListener("click", () => {
  yolla("depo-sil", depoTur, depoSecili.ad, depoSecili.alan || "", depoSecili.yol || "");
  depoAc(null);
});

// --- Sayfada bul ---
const bul = $("bul-metin");
function bulKapat() {
  $("bul-sayi").textContent = "";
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
let kayitlar = { istekler: [], ortamlar: [], degerler: {} };
function degiskenlerAc(acik) {
  $("degisken-bolumu").hidden = !acik;
  $("istek-govdesi").hidden = acik;
  $("degisken-ac").classList.toggle("secili", acik);
  if (acik) $("degiskenler").focus();
}
// Adreste değişken varsa dolmuş halini, tanımsızsa adını gösterir
function tamAdres() {
  const url = $("istek-adresi").value;
  const eksik = [];
  const tam = url.replace(/\{\{\s*([\p{L}\p{N}_.-]+)\s*\}\}/gu, (yer, ad) => (Object.hasOwn(kayitlar.degerler, ad) ? kayitlar.degerler[ad] : (eksik.push(ad), yer)));
  $("istek-tam").hidden = tam === url && !eksik.length;
  $("istek-tam").className = eksik.length ? "kotu" : "";
  $("istek-tam").textContent = eksik.length ? `Tanımsız değişken: ${eksik.join(", ")}` : tam;
}
function kayitCiz() {
  const secili = $("istek-adi").value.trim();
  const satirlar = kayitlar.istekler.map(({ ad, yontem, adres }) => {
    const ac = kur("button", "", kur("small", yontem, yontem.slice(0, 6)), kur("span", "", ad));
    ac.title = adres;
    ac.addEventListener("click", () => yolla("istek-ac", ad));
    // İlk tıklama sorar, ikincisi siler
    const sil = kur("button", "sil", "Sil");
    sil.addEventListener("click", () => {
      if (sil.classList.contains("emin")) return yolla("istek-sil", ad);
      sil.classList.add("emin");
      sil.textContent = "Emin misin?";
    });
    sil.addEventListener("blur", () => (sil.classList.remove("emin"), (sil.textContent = "Sil")));
    return kur("div", "kayit" + (ad === secili ? " secili" : ""), ac, sil);
  });
  if (!satirlar.length) satirlar.push(kur("p", "kayit-yok", kayitlar.hata || "Bir isteğe ad verip Kaydet'e bas, burada dursun."));
  $("kayit-listesi").replaceChildren(...satirlar);
}
function istekKaydet() {
  if (!$("istek-adi").value.trim()) return $("istek-adi").focus();
  yolla("istek-kaydet", ...istek(), $("istek-adi").value);
}
$("istek-kaydet").addEventListener("click", istekKaydet);
$("istek-adi").addEventListener("input", kayitCiz);
$("istek-adi").addEventListener("keydown", (event) => event.key === "Enter" && !event.ctrlKey && !event.metaKey && (event.stopPropagation(), istekKaydet()));
$("istek-yeni").addEventListener("click", () => {
  tuy.istek(["GET", "", "", "", ""]);
  tuy.yanit({ durum: "Yanıt burada görünecek. Göndermek için Ctrl+Enter.", sinif: "soluk", basliklar: "", govde: "" });
  degiskenlerAc(false);
  $("istek-adresi").focus();
});
$("istek-adresi").addEventListener("input", tamAdres);
$("ortam").addEventListener("change", () => yolla("ortam", $("ortam").value));
$("degisken-ac").addEventListener("click", () => degiskenlerAc($("degisken-bolumu").hidden));
let degiskenBekleyen;
const degiskenKaydet = () => (clearTimeout(degiskenBekleyen), (degiskenBekleyen = 0), yolla("degiskenler", $("degiskenler").value));
$("degiskenler").addEventListener("input", () => (clearTimeout(degiskenBekleyen), (degiskenBekleyen = setTimeout(degiskenKaydet, 500))));
$("degiskenler").addEventListener("blur", () => degiskenBekleyen && degiskenKaydet());
function gonder() {
  degiskenlerAc(false);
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
  if (event.key === "Escape" && event.target !== adres && event.target !== bul) {
    if (cekmece === "ag" && agSecili) agSec(0);
    else if (cekmece === "ag" && !$("sahte-form").hidden) sahteBolmesi(false);
    else if (cekmece === "depo" && depoSecili) depoAc(null);
    else if (panel) panelAc("");
    else if (cekmece) cekmeceAc("");
  }
  if (sistem === "windows") return;
  const islev = /^F\d+$/.test(event.key);
  if (!islev && (mac || !(event.ctrlKey || event.altKey))) return;
  if (event.target.matches("input, textarea") && event.altKey) return;
  const ad = event.key.toLowerCase().replace("arrow", "");
  if ("acvxz".includes(ad) || ad === "control" || ad === "enter") return;
  if (!islev || /^f(3|5|6|11|12)$/.test(ad)) event.preventDefault();
  yolla("tus", mac ? event.metaKey : event.ctrlKey, event.shiftKey, event.altKey, ad);
});
addEventListener("contextmenu", (event) => event.target.closest("input, textarea, pre, code") || event.preventDefault());
// Arayüzün üstüne bırakılan bağlantı ya da dosya yeni adres olur, arayüzü değiştirmez. Yazı kutularına yazı taşınabilir
const kutuya = (event) => event.target !== adres && event.target.closest?.("input, textarea") && !event.dataTransfer.types.includes("Files");
addEventListener("dragover", (event) => kutuya(event) || event.preventDefault());
addEventListener("drop", (event) => {
  if (kutuya(event)) return;
  event.preventDefault();
  const url = event.dataTransfer.getData("text/uri-list").split("\n")[0] || event.dataTransfer.getData("text");
  if (url) git(url);
});

// --- Çizim ---
const YEREL = /^https?:\/\/(localhost|127\.|\[::1\]|[^/:]*\.localhost)/;
const YEREL_SIMGELER = { "Yeni sekme": "sekme", "API istemcisi": "api", "Geçmiş": "saat", "Yer imleri": "yildiz", "İndirilenler": "indir", "Ayarlar": "ayar" };
function sekmeleriCiz() {
  if (!durum) return;
  if (tasima?.suruklendi) sekmeYeri(durum.sekmeler);
  const acik = kutuGorunur();
  const bos = durum.tur === "bos";
  const satirlar = durum.sekmeler.map((s) => {
    const etkin = s.id === durum.etkin;
    // Etkin sekme adres kutusuna dönüşür; yeni sekmede kutu ekranın ortasındadır
    if (etkin && acik && !durum.yan && !bos) return kutu;
    const yari = !durum.bolme ? "" : s.id === durum.bolme.sol ? " sol" : etkin || s.id === durum.bolme.es ? " sag" : "";
    const sekme = kur("div", "sekme" + (etkin ? " etkin" : yari ? " gorunen" : "") + yari + (s.uyuyor ? " uyuyor" : "") + (tasima?.suruklendi && tasima.id === s.id ? " tasiniyor" : ""));
    sekme.dataset.id = s.id;
    sekme.title = (s.adres ? `${s.ad}\n${s.adres}` : s.ad) + (s.kullanici ? `\n${kisiNotu(s.kullanici)}` : "") + (s.uyuyor ? "\n(uykuda, bellek kullanmıyor)" : "") + (s.uyanik ? "\n(uyutulmaz)" : "") + (etkin && !durum.yan && !bos ? `\nAdresi görmek ve değiştirmek için tıkla (${tus("Ctrl+L")})` : "");
    let resim = simge(!s.yerel ? "yer" : YEREL_SIMGELER[s.ad] || "not");
    if (s.yukleniyor) {
      resim = kur("span", "donen");
    } else if (s.simge) {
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
    sekme.append(resim, kur("span", "ad", s.ad));
    if (s.kullanici) {
      kisiBoya(sekme, s.kullanici).classList.add("kisili");
      sekme.append(kur("span", "kisi", s.kullanici[1]));
    }
    const kapi = !etkin && YEREL.test(s.adres || "") && /^https?:\/\/[^/?#]*(:\d+)/.exec(s.adres);
    if (kapi) sekme.append(kur("span", "kapi", kapi[1]));
    // Hangi sitede olduğun hep görünsün: başlığı site yazar, alan adını motor
    const alan = etkin && !durum.yan && /^(https?):\/\/(www\.)?([^/?#]+)/.exec(s.adres || "");
    if (alan) {
      const sifresiz = alan[1] === "http" && !YEREL.test(s.adres);
      const yazi = kur("span", "alan" + (sifresiz ? " kotu" : ""), kur("bdi", "", alan[3]));
      if (sifresiz) yazi.title = "Bağlantı şifresiz";
      if (alan[3] === s.ad.replace(/^www\./, "")) sekme.classList.add("adsiz");
      sekme.append(yazi);
    }
    sekme.append(kapat);
    sekme.addEventListener("mousedown", (event) => {
      if (event.button === 1) event.preventDefault();
      if (event.button !== 0 || event.target.closest("button")) return;
      if (etkin) event.preventDefault();
      tasima = { id: s.id, x: event.clientX, y: event.clientY, etkin, suruklendi: false };
      if (!etkin) yolla("sekme", s.id);
    });
    sekme.addEventListener("auxclick", (event) => event.button === 1 && yolla("kapat", s.id));
    sekme.addEventListener("contextmenu", () => yolla("sekme-menu", s.id));
    return sekme;
  });
  const yeni = kur("button", "", simge("arti"));
  yeni.dataset.simge = "arti";
  yeni.title = `Yeni sekme (${tus("Ctrl+T")})`;
  yeni.addEventListener("click", () => yolla("komut", "yeni"));
  kutuyuKoru(() => {
    dizilim($("sekmeler"), [...satirlar, yeni]);
    kutu.hidden = !acik;
    if (bos) {
      if (kutu.parentNode !== $("ana-yer")) $("ana-yer").append(kutu, $("oneriler"));
    } else {
      if ($("oneriler").parentNode !== document.body) document.querySelector("main").before($("oneriler"));
      if (!satirlar.includes(kutu) && kutu.parentNode !== $("ust")) $("sekmeler").parentNode === $("ust") ? $("sekmeler").before(kutu) : $("ust-bosluk").before(kutu);
    }
  });
  etkiniGoster();
}
// Sığmayan sekmeler: etkin olan hep görünür, ötekilere tekerlekle gidilir. Yanına düğme gelince de şerit daralır
let kaydirilan = 0; // şerit tekerlekle kaydırılırken etkin olan sekme: o değişene dek yerinde kalır
function etkiniGoster() {
  if (kaydirilan === durum?.etkin) return;
  kaydirilan = 0;
  $("sekmeler").querySelector(".etkin")?.scrollIntoView({ block: "nearest" });
}
new ResizeObserver(etkiniGoster).observe($("sekmeler"));
$("sekmeler").addEventListener("wheel", (event) => {
  const kap = $("sekmeler");
  if (kap.scrollWidth <= kap.clientWidth && kap.scrollHeight <= kap.clientHeight) return;
  kaydirilan = durum.etkin;
  if (!durum.yan) kap.scrollLeft += Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY;
}, { passive: true });
// Sekme sürükleme: basılı sekme imleci izler, bırakınca yeni yeri bildirilir
let tasima = null; // { id, x, y, etkin, suruklendi, yer }
function sekmeYeri(sekmeler) {
  const eski = sekmeler.findIndex((s) => s.id === tasima.id);
  if (eski >= 0 && tasima.yer !== undefined) sekmeler.splice(tasima.yer, 0, ...sekmeler.splice(eski, 1));
}
addEventListener("mousemove", (event) => {
  if (!tasima || !(event.buttons & 1)) return;
  if (!tasima.suruklendi) {
    if (Math.hypot(event.clientX - tasima.x, event.clientY - tasima.y) < 7) return;
    tasima.suruklendi = true;
    adresAcik = false;
  }
  const yan = durum.yan;
  const imlec = yan ? event.clientY : event.clientX;
  // Kendisinin dışındaki sekmelerden kaçının ortası imlecin gerisinde
  const oteki = [...$("sekmeler").querySelectorAll(".sekme")].filter((el) => el.dataset.id !== String(tasima.id));
  const yer = oteki.filter((el) => {
    const kutu = el.getBoundingClientRect();
    return (yan ? kutu.top + kutu.height / 2 : kutu.left + kutu.width / 2) < imlec;
  }).length;
  if (yer === tasima.yer) return;
  tasima.yer = yer;
  sekmeleriCiz();
});
addEventListener("mouseup", (event) => {
  const biten = tasima;
  tasima = null;
  if (!biten || event.button !== 0) return;
  if (biten.suruklendi) {
    if (biten.yer !== undefined) yolla("tasi", biten.id, biten.yer);
    return sekmeleriCiz();
  }
  // Etkin sekmeye tıklamak adresini açar
  if (!biten.etkin || biten.id !== durum.etkin) return;
  if (!durum.yan) adresAc(true);
  adres.focus();
});
/** replaceChildren gibi, ama adres kutusu zaten oradaysa yerinden oynatmaz: yazarken odak kaybolmasın */
function dizilim(kap, sira) {
  const yer = sira.indexOf(kutu);
  if (yer < 0) return kap.replaceChildren(...sira.concat(kap.contains(kutu) ? kutu : []));
  if (kutu.parentNode !== kap) kap.append(kutu);
  for (const el of [...kap.children]) if (el !== kutu) el.remove();
  kutu.before(...sira.slice(0, yer));
  kutu.after(...sira.slice(yer + 1));
}
function kart(bas, ad, ayrinti, url, is = () => yolla("git", url)) {
  const el = kur("button", "kart", bas, kur("span", "", kur("b", "", ad), kur("small", "", ayrinti)));
  el.title = url;
  el.addEventListener("click", is);
  return el;
}
const kisaAdres = (url) => url.replace(/^[a-z]+:\/\//, "").replace(/\/$/, "");
function harfi(kisa) {
  const alan = kisa.replace(/^(www\.|\/+)/, "").split(/[/?#]/)[0];
  const harf = kur("span", "harf", (alan[0] || "?").toUpperCase());
  harf.style.setProperty("--ton", alanTonu(alan));
  return harf;
}
function sayfaKarti([ad, kisa, url]) {
  return kart(harfi(kisa), ad || kisa, ad && ad !== kisa ? kisa : "", url);
}
// --- Yeni sekme: çalışma masası ---
const bellekGecmisi = []; // son ölçümler, yalnızca eğri için
function bellekCiz() {
  const son = durum.surecler;
  $("bellek-sayi").textContent = durum.ram;
  $("bellek-serit").replaceChildren(...serit(son));
  // Az yer var: önce siteler (uyutulabilenler onlar), kalan yere ötekiler. Hepsi panelde
  const siteler = son.filter((s) => s[2] === "site").slice(0, 3);
  const adlar = [...siteler, ...son.filter((s) => s[2] !== "site")].slice(0, 4);
  $("bellek-adlar").replaceChildren(
    ...adlar.map((s) => {
      const el = kur("button", "", renkli(kur("i"), parcaRengi(s)), kur("span", "", s[0]), kur("b", "", String(s[1])));
      el.disabled = !s[3];
      el.title = s[3] ? "Sekmeye geç" : s[0];
      el.addEventListener("click", () => yolla("sekme", s[3]));
      return el;
    }),
  );
  const n = bellekGecmisi.length;
  const [az, en] = [Math.min(...bellekGecmisi), Math.max(...bellekGecmisi)];
  const noktalar = bellekGecmisi.map((mb, i) => `${((120 * i) / Math.max(1, n - 1)).toFixed(1)} ${(30 - (26 * (mb - az)) / Math.max(40, en - az)).toFixed(1)}`).join("L");
  const [dolgu, cizgi] = $("bellek-egri").children;
  cizgi.setAttribute("d", n > 1 ? "M" + noktalar : "");
  dolgu.setAttribute("d", n > 1 ? `M0 34L${noktalar}L120 34Z` : "");
}
function sunucuSatiri([port, ad]) {
  const ac = kur("button", "", kur("span", "nokta"), kur("code", "", ":" + port), kur("small", "", ad || "yerel sunucu"));
  ac.title = `http://localhost:${port}/`;
  ac.addEventListener("click", () => yolla("git", `http://localhost:${port}/`));
  const api = dugme("İstek", () => (tuy.istek(["GET", `http://localhost:${port}/`, "", "", ""]), yolla("komut", "api")), "");
  api.title = "API istemcisinde bu sunucuya istek hazırla";
  return kur("div", "sunucu", ac, api);
}
const bosKaro = (yazi, ...dugmeler) => kur("div", "bos-yazi", yazi, ...dugmeler);
function masaIstekleri() {
  const son = kayitlar.istekler.slice(-4).reverse();
  $("masa-istekler").replaceChildren(
    ...son.map(({ ad, yontem, adres }) => {
      const el = kur("button", "masa-istek", kur("small", yontem, yontem.slice(0, 6)), kur("span", "", ad));
      el.title = adres;
      el.addEventListener("click", () => (yolla("komut", "api"), yolla("istek-ac", ad)));
      return el;
    }),
    ...(son.length ? [] : [bosKaro("Kaydettiğin istekler burada durur.", dugme("İstek hazırla", () => yolla("komut", "api")))]),
  );
}
function bosCiz() {
  const kisi = durum.tur === "bos" ? durum.kisi : durum.sekmeler.find((s) => s.id === durum.bolme.es)?.kullanici;
  $("altyazi").textContent = kisi ? kisiNotu(kisi) : durum.gizli ? "Gizli pencere: kapanınca çerez, geçmiş ve oturum silinir" : "";
  bellekCiz();
  masaIstekleri();
  $("ipucu-bol").hidden = !!durum.bolme;
  // Ekran yeni bölündüyse asıl soru yanında ne duracağıdır
  const acik = durum.bolme ? durum.sekmeler.filter((s) => s.id !== durum.etkin && s.id !== durum.bolme.es && (s.adres || s.ad === "API istemcisi")) : [];
  $("karo-yanina").hidden = !acik.length;
  $("acik-sekmeler").replaceChildren(
    ...acik.map((s) => kart(s.adres ? harfi(kisaAdres(s.adres)) : simge(YEREL_SIMGELER[s.ad] || "not"), s.ad, kisaAdres(s.adres), s.adres, () => yolla("yanina", s.id))),
  );
  $("sunucular").replaceChildren(...(durum.sunucular.length ? durum.sunucular.slice(0, 5).map(sunucuSatiri) : [bosKaro("Bu makinede çalışan bir sunucu yok. Başlatınca kendiliğinden görünür.")]));
  $("imler").replaceChildren(
    ...durum.yer_imleri.map(([ad, kisa, url]) => {
      const el = kur("button", "", harfi(kisa), kur("b", "", ad || kisa));
      el.title = url;
      el.addEventListener("click", (event) => (event.ctrlKey || event.metaKey ? yolla("komut", "yeni " + url) : yolla("git", url)));
      return el;
    }),
  );
  const tasin = !durum.yer_imleri.length && !durum.gizli;
  $("karo-ziyaret").querySelector("h2").textContent = durum.ziyaretler.length || !tasin ? "Son ziyaretler" : "Hoş geldin";
  $("karo-ziyaret").querySelector("button").hidden = !durum.ziyaretler.length;
  $("ziyaretler").replaceChildren(...(durum.ziyaretler.length ? durum.ziyaretler.map(sayfaKarti) : [bosKaro(durum.gizli ? "Gizli pencerede geçmiş tutulmaz." : "Gezdiğin sayfalar burada durur, tek tıkla dönersin.")]));
  tasin && durum.ziyaretler.length < 6 ? $("ziyaretler").after(tasinma) : tasinma.remove();
}
const tasinma = kur("div", "tasinma", kur("span", "soluk", "Chrome, Edge ya da Brave kullanıyorsan:"), dugme("Yer imlerini al", () => yolla("komut", "yer-imi-al")), dugme("Şifrelerini al", () => yolla("komut", "sifre")));
function kilitCiz() {
  const kisi = durum.kisi;
  $("kisi").hidden = !kisi;
  if (kisi) {
    kisiBoya($("kisi"), kisi).textContent = kisi[1];
    $("kisi").title = kisiNotu(kisi);
  }
  const yerel = YEREL.test(durum.adres);
  const kilit = $("kilit");
  kilit.className = "";
  kilit.title = "";
  if (durum.tur === "bos") return kilit.replaceChildren(simge("ara"));
  if (durum.tur !== "sayfa" || !/^https?:/.test(durum.adres)) return kilit.replaceChildren();
  const guvenli = durum.adres.startsWith("https:") || yerel;
  kilit.className = guvenli ? "" : "kotu";
  kilit.title = yerel ? "Bu makinedeki sunucu" : guvenli ? "Bağlantı şifreli" : "Bağlantı şifresiz";
  kilit.replaceChildren(simge(yerel ? "yer" : guvenli ? "kilit" : "uyari"));
}

const ONERI_SIMGELERI = { git: "yer", ara: "ara", oneri: "ara", sekme: "sekme", imi: "yildiz", gecmis: "saat", komut: "komut" };
/** Komutların anlamı ve kısayolu listeden gelir */
function oneriSatiri([tur, ad, ayrinti, deger]) {
  const komutu = tur === "komut" && durum.komutlar.find(([ad]) => ">" + ad === deger);
  const el = komutu
    ? kur("li", "", simge("komut"), kur("b", "", komutu[1]), kur("small", "", ">" + komutu[0]), kur("kbd", "", tus(komutu[2])))
    : kur("li", "", simge(ONERI_SIMGELERI[tur]), kur("b", "", ad), kur("small", "", ayrinti.replace(/^https?:\/\/(www\.)?/, "")));
  el.dataset.deger = deger;
  el.dataset.yazilan = yazilan;
  // Okla gelince kutuda görünecek olan
  el.dataset.yazi = tur === "komut" ? deger : tur === "ara" ? yazilan : tur === "sekme" || tur === "oneri" ? ad : deger;
  el.addEventListener("mousedown", (event) => (event.preventDefault(), git(deger)));
  return el;
}

// --- Yer imi çubuğu ---
function cubukuCiz() {
  const imler = durum.cubuk || [];
  $("imcubugu").hidden = !imler.length;
  const gerisi = kur("button", "gerisi", "»");
  gerisi.title = "Sığmayan yer imleri";
  gerisi.addEventListener("click", () => yolla("cubuk-gerisi", [...$("imcubugu").children].filter((el) => !el.hidden).length - 1));
  $("imcubugu").replaceChildren(
    ...imler.map(([ad, url]) => {
      const el = kur("button", "", url ? harfi(kisaAdres(url)) : simge("klasor"), kur("span", "", ad));
      el.title = url ? `${ad}\n${url}` : ad;
      el.addEventListener("click", (event) => (url ? yolla("komut", (event.ctrlKey || event.metaKey ? "yeni " : "git ") + url) : yolla("klasor", ad)));
      if (url) {
        el.addEventListener("auxclick", (event) => event.button === 1 && yolla("komut", "yeni " + url));
        el.addEventListener("contextmenu", () => yolla("imi-menu", url));
      }
      return el;
    }),
    gerisi,
  );
  cubukSigdir();
}
function cubukSigdir() {
  const [gerisi, ...imler] = [...$("imcubugu").children].reverse();
  if (!gerisi) return;
  for (const el of imler) el.hidden = false;
  gerisi.hidden = true;
  const sinir = $("imcubugu").clientWidth - 38;
  const tasan = imler.filter((el) => el.offsetLeft + el.offsetWidth > sinir);
  if (!tasan.length) return;
  for (const el of tasan) el.hidden = true;
  gerisi.hidden = false;
}

// --- Tüy'ün kendi sayfaları: geçmiş, yer imleri, indirilenler, ayarlar ---
const YONETIM = { gecmis: ["Geçmiş", "saat"], "yer-imleri": ["Yer imleri", "yildiz"], indirilenler: ["İndirilenler", "indir"], ayarlar: ["Ayarlar", "ayar"] };
const SATIR_EN_COK = 300;
let yonetim = {}; // açık sayfanın verisi; sayfadan çıkınca bırakılır
let yonetimBoyu = SATIR_EN_COK;
let imiBeklenen = ""; // sayfa açılınca düzenlenecek adres
let imiEski = null; // düzenlenen yer iminin adresi, yenisinde ""
const yonetimSayfasi = () => (durum?.tur === "yonetim" ? durum.adres.slice(4) : "");
for (const [ad, [yazi, sekil]] of Object.entries(YONETIM)) {
  const el = kur("button", "", simge(sekil), kur("span", "", yazi));
  el.dataset.ad = ad;
  el.addEventListener("click", () => yolla("komut", "git tuy:" + ad));
  $("yonetim-nav").append(el);
}
function yonetimAc() {
  const ad = yonetimSayfasi();
  yonetim = {};
  yonetimBoyu = SATIR_EN_COK;
  silmeAc(false);
  imiAc(null);
  $("yonetim-liste").replaceChildren();
  if (!ad) return;
  $("yonetim-suz").value = "";
  $("yonetim-suz").hidden = ad === "ayarlar";
  $("yonetim-govde").querySelector("h1").textContent = YONETIM[ad][0];
  for (const el of $("yonetim-nav").children) el.classList.toggle("secili", el.dataset.ad === ad);
  yolla("yonetim");
}
function silmeAc(acik) {
  $("silme").hidden = !acik;
  if (acik) $("silme").reset();
}
const uyar = (...metin) => gecer("yonetim-suz", metin.join(" "));
function sayfaAc(el, url) {
  el.addEventListener("click", (event) => yolla("komut", (event.ctrlKey || event.metaKey ? "yeni " : "git ") + url));
  el.addEventListener("auxclick", (event) => event.button === 1 && yolla("komut", "yeni " + url));
}
function kayitSatiri(sol, ad, ayrinti, url, ...dugmeler) {
  const ac = kur("button", "kayit-ad", kur("b", "", ad), kur("small", "", ayrinti));
  ac.title = url;
  return [kur("div", "kayit-satiri", ...sol, ac, ...dugmeler), ac];
}
/** İlk tıklama sorar, ikincisi yapar */
function eminMisin(yazi, soru, is) {
  const el = dugme(yazi, () => (el.dataset.emin ? is() : ((el.dataset.emin = 1), (el.textContent = soru))));
  el.addEventListener("blur", () => (delete el.dataset.emin, (el.textContent = yazi)));
  return el;
}
const bosYazi = (yazi) => kur("p", "bos-yazi", $("yonetim-suz").value.trim() ? "Aramaya uyan kayıt yok." : yazi);
function dahasi(kalan) {
  return kalan > 0 ? [dugme(`${kalan} kayıt daha`, () => ((yonetimBoyu += 1000), yonetimCiz()))] : [];
}
function gecmisCiz() {
  const uyan = yonetim.gecmis.filter(([url, ad]) => uyar(ad, url));
  const [bugun, dun] = [0, 1].map((n) => new Date(Date.now() - n * 864e5).toDateString());
  let gun = "";
  const satirlar = uyan.slice(0, yonetimBoyu).flatMap(([url, ad, saniye]) => {
    const an = saniye ? new Date(saniye * 1000) : null;
    const yeni = !an ? "Daha önce" : an.toDateString() === bugun ? "Bugün" : an.toDateString() === dun ? "Dün" : an.toLocaleDateString("tr", { weekday: "long", day: "numeric", month: "long", year: "numeric" });
    const kisa = kisaAdres(url);
    const sil = dugme("Sil", () => yolla("gecmis-sil", url), "sil");
    const [satir, ac] = kayitSatiri([kur("time", "", an ? an.toLocaleTimeString("tr", { hour: "2-digit", minute: "2-digit" }) : ""), harfi(kisa)], ad || kisa, ad ? kisa : "", url, sil);
    sayfaAc(ac, url);
    const baslik = yeni === gun ? [] : [kur("h2", "", yeni)];
    gun = yeni;
    return [...baslik, satir];
  });
  $("yonetim-liste").replaceChildren(...(satirlar.length ? satirlar : [bosYazi(durum.gizli ? "Gizli pencerede geçmiş tutulmaz." : "Geçmiş boş.")]), ...dahasi(uyan.length - yonetimBoyu));
  $("yonetim-dugmeler").replaceChildren(dugme("Tarama verilerini sil…", () => silmeAc($("silme").hidden)));
}
function imiAc(kayit) {
  imiEski = kayit ? kayit[0] : null;
  $("imi-form").hidden = !kayit;
  if (!kayit) return;
  $("imi-form").firstElementChild.textContent = kayit[0] ? "Yer imini düzenle" : "Yeni yer imi";
  [$("imi-adres").value, $("imi-ad").value, $("imi-klasor").value] = kayit;
  $("imi-form").scrollIntoView({ block: "nearest" });
  $("imi-ad").focus();
  $("imi-ad").select();
}
function imleriCiz() {
  const { imler, kaynaklar } = yonetim["yer-imleri"];
  if (imiBeklenen) imiAc(imler.find(([url]) => url === imiBeklenen));
  imiBeklenen = "";
  const klasorler = [...new Set(imler.map((k) => k[2]))].sort((a, b) => (a === "" ? -1 : b === "" ? 1 : a.localeCompare(b, "tr")));
  $("klasorler").replaceChildren(...klasorler.filter(Boolean).map((ad) => new Option(ad)));
  const uyan = imler.filter((k) => uyar(...k));
  let kalan = yonetimBoyu;
  const satirlar = klasorler.flatMap((klasor) => {
    const icinde = uyan.filter((k) => k[2] === klasor).slice(0, Math.max(0, kalan));
    kalan -= icinde.length;
    if (!icinde.length) return [];
    const baslik = kur("h2", "", klasor ? klasor.replaceAll("/", " / ") : "Yer imi çubuğu", ...(klasor ? [eminMisin("Klasörü sil", "İçindekilerle silinsin mi?", () => yolla("klasor-sil", klasor))] : []));
    return [baslik, ...icinde.map((kayit) => {
      const kisa = kisaAdres(kayit[0]);
      const [satir, ac] = kayitSatiri([harfi(kisa)], kayit[1] || kisa, kayit[1] ? kisa : "", kayit[0], dugme("Düzenle", () => imiAc(kayit), "sil"), dugme("Sil", () => yolla("imi-sil", kayit[0]), "sil"));
      sayfaAc(ac, kayit[0]);
      return satir;
    })];
  });
  $("yonetim-liste").replaceChildren(...(satirlar.length ? satirlar : [bosYazi("Henüz yer imi yok. Bir sayfadayken yıldıza bas ya da başka tarayıcındakileri al.")]), ...dahasi(uyan.length - yonetimBoyu));
  $("yonetim-dugmeler").replaceChildren(
    dugme("Ekle", () => imiAc(["", "", ""])),
    ...kaynaklar.map((ad, i) => dugme(`${ad}: yer imlerini al`, () => yolla("imi-al", i), imler.length ? "ikincil" : "birincil")),
    dugme("Dosyadan al…", () => yolla("imi-al")),
  );
}
function indirilenlerCiz() {
  const uyan = yonetim.indirilenler.filter((k) => uyar(k.ad, k.adres));
  const satirlar = uyan.map((k) => {
    const yap = (yazi, is, sinif = "ikincil") => dugme(yazi, () => yolla("indirme", is, k.id), sinif);
    const iniyor = k.durum === "iniyor";
    const yuzde = k.toplam ? Math.floor((100 * k.bayt) / k.toplam) : null;
    const an = new Date(k.zaman * 1000).toLocaleString("tr", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
    const hal = iniyor ? `İniyor: ${boyut(k.bayt)}${k.toplam ? ` / ${boyut(k.toplam)} (%${yuzde})` : ""}` : k.durum === "hata" ? "Tamamlanmadı" : !k.var ? "Dosya silinmiş ya da taşınmış" : boyut(k.bayt);
    const [satir, ac] = kayitSatiri([kur("span", "dosya", simge(iniyor ? "indir" : "not"))], k.ad, [hal, k.yer, an].filter(Boolean).join(" · "), k.adres,
      yap("Adresi kopyala", "adres", "sil"), ...(iniyor ? [] : [yap("Listeden sil", "sil", "sil")]),
      ...(iniyor ? (sistem === "windows" ? [yap("İptal", "iptal")] : []) : k.var && k.durum === "bitti" ? [...(k.program ? [] : [yap("Aç", "ac")]), yap("Klasörde göster", "goster")] : []));
    ac.disabled = iniyor || !k.var || k.durum !== "bitti";
    ac.addEventListener("click", () => yolla("indirme", k.program ? "goster" : "ac", k.id));
    if (iniyor && yuzde != null) {
      const cizgi = kur("i", "indirme-cizgisi");
      cizgi.style.width = yuzde + "%";
      satir.append(cizgi);
    }
    return satir;
  });
  $("yonetim-liste").replaceChildren(...(satirlar.length ? satirlar : [bosYazi("Henüz indirilen dosya yok.")]));
  $("yonetim-dugmeler").replaceChildren(dugme("Klasörü aç", () => yolla("komut", "indirme-klasoru")));
}
function ayarlariCiz() {
  const a = yonetim.ayarlar;
  const satir = (yazi, aciklama, denetim) => kur(denetim.className === "renkler" ? "div" : "label", "ayar", kur("span", "", kur("b", "", yazi), ...(aciklama ? [kur("small", "", aciklama)] : [])), denetim);
  const ac = (ad, yazi, aciklama) => {
    const el = kur("input", "acma");
    el.type = "checkbox";
    el.checked = a[ad];
    el.addEventListener("change", () => yolla("ayar", ad, el.checked ? "evet" : "hayir"));
    return satir(yazi, aciklama, el);
  };
  const sayi = (ad, yazi, aciklama) => {
    const el = kur("input");
    el.type = "number";
    el.min = 0;
    el.max = 99999;
    el.value = a[ad];
    el.addEventListener("change", () => yolla("ayar", ad, String(Math.max(0, Math.min(99999, Math.round(Number(el.value) || 0))))));
    return satir(yazi, aciklama, el);
  };
  const sec = (deger, secenekler, is) => {
    const el = kur("select");
    el.append(...secenekler.map(([yazi, d]) => new Option(yazi, d)));
    el.value = deger;
    el.addEventListener("change", () => is(el.value));
    return el;
  };
  const islem = (yazi, ad) => dugme(yazi, () => yolla("komut", ad));
  const bilinen = a.motorlar.some(([, adres]) => adres === a.ara);
  const motor = sec(a.ara, bilinen ? a.motorlar : [...a.motorlar, ["Ayar dosyasındaki", a.ara]], (adres) => yolla("ayar", "ara", adres));
  const renkler = kur("span", "renkler", ...Object.entries(RENKLER).map(([ad, [yazi, ton, doy]]) => {
    const el = kur("button", a.arayuz_rengi === ad ? "secili" : "");
    el.type = "button";
    el.title = yazi;
    el.setAttribute("aria-label", yazi);
    el.style.background = ton === undefined ? "conic-gradient(from 210deg, #e5757a, #e0a44f, #7dbb7a, #5fb3c4, #7f94e6, #c07fd6, #e5757a)" : `hsl(${ton} ${doy}% 58%)`;
    el.addEventListener("click", () => yolla("ayar", "arayuz_rengi", ad));
    return el;
  }));
  const bolum = (baslik, ...satirlar) => [kur("h2", "", baslik), kur("div", "ayar-kutusu", ...satirlar)];
  const yer = $("yonetim").scrollTop;
  $("yonetim-liste").replaceChildren(
    ...bolum("Genel",
      satir("Arama motoru", "Adres kutusuna yazılan kelimeler burada aranır", motor),
      ac("arama_onerileri", "Yazarken arama önerileri", "Yazdığın kelimeler öneri için arama motoruna yollanır. Adresler, komutlar, anahtara benzeyen metinler ve gizli pencerede yazılanlar yollanmaz"),
      ac("oturumu_geri_yukle", "Açılışta kaldığım sekmeler gelsin", "Sekmeler uyur durumda gelir, seçince yüklenir")),
    ...bolum("Görünüm",
      satir("Tema", "", sec(a.koyu_tema ? "evet" : "hayir", [["Koyu", "evet"], ["Açık", "hayir"]], (deger) => yolla("ayar", "koyu_tema", deger))),
      satir("Renk", "Siteden: arayüz, açık sitenin rengini hafifçe alır", renkler),
      ac("yer_imi_cubugu", "Yer imi çubuğu", `Araç çubuğunun altında durur (${tus("Ctrl+Shift+B")})`),
      ac("yan_sekmeler", "Sekmeler solda", "")),
    ...bolum("Bellek",
      sayi("uyanik_sekme_siniri", "En çok kaç sekme uyanık kalsın", "Açık olan dahil. Fazlası uyutulur, seçince kaldığı yerden gelir"),
      sayi("bosta_uyut_dakika", "Kaç dakika bakılmayan sekme uyusun", "0: süreye bakılmaz"),
      sayi("ram_siniri_mb", "Toplam bellek sınırı (MB)", "Aşılınca en eski sekmeden başlanarak uyutulur. 0: sınır yok"),
      ac("arka_planda_yukle", "Arka planda açılan sekme hemen yüklensin", "Kapalıyken seçilene kadar bellek kullanmaz"),
      ...(sistem === "windows" ? [ac("ekran_karti", "Ekran kartını kullan", "Kapatınca bellek azalır ama videolar kasabilir. Yeniden başlatınca geçerli olur")] : [])),
    ...bolum("Gizlilik",
      ac("engelleyici", "Reklam ve izleyici engelleyici", ""),
      satir("Tarama verileri", "Geçmiş, çerezler ve önbellek", islem("Sil…", "tarama-sil")),
      satir("Şifreler", "Kayıtlı şifreler ve Chrome'dan alma", islem("Aç", "sifre"))),
    ...bolum("Tüy",
      satir(`Sürüm ${a.surum}`, `Motor ${a.motor}`, islem("Güncelleme denetle", "guncelle")),
      satir("Ayar dosyası", "Kendi arama kısaltmaların ve öteki ayarlar", islem("Aç", "ayar-dosyasi"))),
  );
  $("yonetim").scrollTop = yer;
  $("yonetim-dugmeler").replaceChildren();
}
function yonetimCiz() {
  const ad = yonetimSayfasi();
  if (yonetim[ad]) ({ gecmis: gecmisCiz, "yer-imleri": imleriCiz, indirilenler: indirilenlerCiz, ayarlar: ayarlariCiz })[ad]();
}
function yonetimVerisi(ad, veri) {
  if (yonetimSayfasi() !== ad) return;
  yonetim[ad] = veri;
  yonetimCiz();
}
$("yonetim-suz").addEventListener("input", yonetimCiz);
$("silme-kapat").addEventListener("click", () => silmeAc(false));
$("silme").addEventListener("submit", (event) => {
  event.preventDefault();
  silmeAc(false);
  yolla("tarama-sil", $("sil-gecmis").checked, $("sil-cerez").checked, $("sil-indirme").checked);
});
$("imi-kapat").addEventListener("click", () => imiAc(null));
$("imi-form").addEventListener("submit", (event) => {
  event.preventDefault();
  if (!$("imi-adres").value.trim()) return $("imi-adres").focus();
  yolla("imi-yaz", imiEski, $("imi-adres").value, $("imi-ad").value, $("imi-klasor").value);
  imiAc(null);
});

window.tuy = {
  durum(yeni) {
    const kutuda = document.activeElement === adres && [adres.selectionStart, adres.selectionEnd];
    const once = durum;
    durum = yeni;
    yeni.kisi = yeni.sekmeler.find((s) => s.id === yeni.etkin)?.kullanici;
    if (tasima && !yeni.sekmeler.some((s) => s.id === tasima.id)) tasima = null;
    const degisti = (...adlar) => !once || adlar.some((ad) => JSON.stringify(once[ad]) !== JSON.stringify(yeni[ad]));
    if (degisti("etkin")) adresAcik = false;
    if (degisti("yan")) yeni.yan ? document.querySelector("main").prepend($("sekmeler")) : $("ust-bosluk").before($("sekmeler"));
    if (degisti("sekmeler", "etkin", "yan", "tur", "bolme")) sekmeleriCiz();
    // Önceki sekmede açık kalan liste yenisinin üstünde durmasın
    if (degisti("etkin")) onerileriKapat();
    if (degisti("etkin", "adres") && (degisti("etkin") || document.activeElement !== adres)) adresYaz(yeni.adres);
    if (degisti("etkin", "tur", "adres", "kisi")) kilitCiz();
    if (degisti("etkin", "tur")) $("bul").hidden = true;
    if (degisti("koyu")) document.documentElement.dataset.tema = yeni.koyu ? "koyu" : "acik";
    document.body.toggleAttribute("data-buyuk", !!yeni.buyuk);
    boya();
    if (degisti("cubuk")) cubukuCiz();
    tamCiz();
    if (degisti("sifre")) anahtarCiz();
    if (panel === "sifre" && once && degisti("etkin", "adres")) yolla("sifre-listele");
    cerceveCiz();
    if (!once || once.ram !== yeni.ram) {
      bellekGecmisi.push(yeni.ram);
      if (bellekGecmisi.length > 60) bellekGecmisi.shift();
    }
    if ((yeni.tur === "bos" || yeni.bolme?.tur === "bos") && degisti("tur", "etkin", "bolme", "sunucular", "yer_imleri", "ziyaretler", "ram", "surecler", "gizli", "koyu", "renk", "kisi", ...(yeni.bolme ? ["sekmeler"] : []))) bosCiz();
    if (degisti("tur", "etkin", "adres") && (yeni.tur === "yonetim" || once?.tur === "yonetim")) yonetimAc();
    if (yeni.tur === "metin" && degisti("etkin", "metin")) $("metin").firstElementChild.textContent = yeni.metin;
    const hata = yeni.hata ? [...yeni.hata, yeni.adres] : yeni.bolme?.hata;
    if (hata) ["h1", "p", "code"].forEach((etiket, i) => ($("hata").querySelector(etiket).textContent = hata[i]));
    $("geri").disabled = !yeni.geri;
    $("ileri").disabled = !yeni.ileri;
    $("yildiz").hidden = yeni.tur !== "sayfa" && yeni.tur !== "hata";
    $("yildiz").classList.toggle("dolu", yeni.yer_imi);
    cubukCiz();
    cekmeceCiz();
    const suruyor = yukleniyor();
    $("ilerleme").hidden = !suruyor;
    if (!once || $("yenile").classList.contains("dur") !== suruyor) {
      $("yenile").classList.toggle("dur", suruyor);
      $("yenile").replaceChildren(simge(suruyor ? "kapat" : "yenile"));
      $("yenile").title = suruyor ? "Durdur" : `Yenile (${tus("Ctrl+R")})`;
    }
    if (degisti("indirme")) {
      const [suren, yuzde] = yeni.indirme || [0, null];
      $("indirme").hidden = !yeni.indirme;
      $("indirme").classList.toggle("suruyor", suren > 0);
      $("indirme").replaceChildren(simge("indir"), ...(suren ? [kur("span", "", yuzde != null ? `%${yuzde}` : String(suren))] : []));
      $("indirme").title = (suren ? `${suren} dosya iniyor` : "İndirilenler") + ` (${tus("Ctrl+J")})`;
    }
    $("ram").lastElementChild.textContent = yeni.ram + " MB";
    $("ram").className = yeni.ram_sinif;
    if (degisti("surecler", "koyu", "renk")) $("ram").firstElementChild.replaceChildren(...serit(yeni.surecler));
    if (panel) panelCiz();
    olc();
    // Kendi sayfalarımızdan birinden ötekine geçildi: odak öncekinin satırında kalmasın
    if (degisti("adres") && yeni.tur === "yonetim" && document.activeElement?.closest("#yonetim")) odakBekleyen = "yonetim";
    if (odakBekleyen) this.odak(odakBekleyen);
    // Kutunun taşındığı ekran şimdi görünür oldu
    if (kutuda && kutuGorunur() && document.activeElement !== adres) kutuyuKoru(() => (adres.focus(), adres.setSelectionRange(...kutuda)));
  },
  oneriler({ yazilan: icin, tamam: devam, satirlar }) {
    // Oklarla gezilirken gelen arama önerisi listeyi oynatmasın
    if (document.activeElement !== adres || gezildi || icin !== yazilan) return;
    if (devam && !siliyor && (adres.value === icin || tamam) && adres.selectionEnd === adres.value.length) {
      if (!tamam) {
        adres.value = devam[0];
        adres.setSelectionRange(icin.length, devam[0].length);
      }
      tamam = devam;
      satirlar = [["git", devam[1], "Adrese git", devam[1]], ...satirlar.filter(([, , , deger]) => deger !== devam[1])];
    }
    $("oneriler").hidden = !satirlar.length;
    $("oneriler").replaceChildren(...satirlar.map(oneriSatiri));
    satirSec(satirlar.length ? 0 : -1);
    olc();
  },
  bulunan(adet) {
    $("bul-sayi").textContent = adet ? `${adet} sonuç` : "Bulunamadı";
  },
  gecmis: (veri) => yonetimVerisi("gecmis", veri),
  imler: (veri) => yonetimVerisi("yer-imleri", veri),
  indirilenler: (veri) => yonetimVerisi("indirilenler", veri),
  ayarlar: (veri) => yonetimVerisi("ayarlar", veri),
  taramaSil: () => silmeAc(true),
  imiDuzenle(url) {
    imiBeklenen = url;
    yonetimCiz();
  },
  agTekrar([yontem, url]) {
    agBeklenen = [yontem, url, Math.max(0, ...agListe.keys())];
  },
  agSahte(n) {
    const v = agListe.get(n)?.veri;
    if (!v) return;
    sahteDuzenle(sahteler.find((k) => k.yontem === v.yontem && k.adres === v.adres) || { yontem: v.yontem || "GET", adres: v.adres, durum: v.durum >= 200 ? v.durum : 200 });
    sahteBolmesi(true);
  },
  bildir([metin, saniye, isler = []]) {
    clearTimeout(zamanlayici);
    const temizle = () => {
      $("ileti").replaceChildren();
      $("bildirim").hidden = true;
      document.body.classList.remove("iletili");
      olc();
    };
    const dugmeler = () => isler.map(([yazi, ad]) => dugme(yazi, () => (temizle(), yolla("komut", ad)), "is"));
    document.body.classList.add("iletili");
    // Kısa ileti alt çubukta görünür ve sayfayı oynatmaz; sığmayan için ayrı şerit açılır
    $("ileti").replaceChildren(metin, ...dugmeler());
    const sigar = !metin.includes("\n") && $("ileti").scrollWidth <= $("ileti").clientWidth;
    if (!sigar) $("ileti").replaceChildren();
    $("bildirim").replaceChildren(...(sigar ? [] : [metin, ...dugmeler()]));
    $("bildirim").hidden = sigar;
    // Altında sayfa değil arayüz varsa üstüne biner: düğmeler imlecin altından kaymasın
    $("bildirim").classList.toggle("ustte", !$("cekmece").hidden || durum?.tur !== "sayfa");
    zamanlayici = setTimeout(temizle, saniye * 1000);
    olc();
  },
  /** `>kimlik dil …` ve `>kimlik saat …`: böyle bir dil ya da saat dilimi var mı? */
  kimlikSina([ne, deger]) {
    if (!deger || deger === "gercek") return yolla("kimlik-yaz", ne, "");
    let bulunan;
    try {
      bulunan = ne === "dil" ? Intl.DateTimeFormat.supportedLocalesOf(deger)[0] : new Intl.DateTimeFormat("tr", { timeZone: deger }).resolvedOptions().timeZone;
    } catch {}
    if (bulunan) yolla("kimlik-yaz", ne, bulunan);
    else this.bildir([ne === "dil" ? `Böyle bir dil yok: ${deger} (örnek: ja-JP)` : `Böyle bir saat dilimi yok: ${deger} (örnek: Asia/Tokyo)`, 6]);
  },
  sor(url) {
    $("sor").firstElementChild.textContent = `Bu sayfa başka bir uygulama açmak istiyor: ${url}`;
    $("sor").hidden = false;
    olc();
  },
  sifreSor(soru) {
    $("sifre-sor").hidden = !soru;
    if (soru) {
      const [site, ad, degisti] = soru;
      $("sifre-sor").firstElementChild.textContent = degisti ? `${site} şifresi değişti, güncellensin mi?` : `${site} şifresi kaydedilsin mi?`;
      $("sifre-ad").value = ad;
      $("sifre-sor").querySelector(".birincil").textContent = degisti ? "Güncelle" : "Kaydet";
    }
    olc();
  },
  sifreler(yeni) {
    if (panel !== "sifre") return;
    sifreler = yeni;
    sifreCiz();
  },
  sifreAc() {
    if (panel !== "sifre") panelAc("sifre");
  },
  sifreGoster([site, ad, sifre]) {
    const kimlik = JSON.stringify([site, ad]);
    const el = [...$("sifre-listesi").querySelectorAll(".sifre")].find((s) => s.dataset.kimlik === kimlik)?.querySelector(".sifre-deger");
    if (el) el.textContent = sifre;
  },
  sahteler(yeni) {
    sahteler = yeni;
    sahteCiz();
  },
  sahteAc() {
    if (cekmece !== "ag") cekmeceAc("ag");
    sahteBolmesi(true);
    $("sahte-adres").focus();
  },
  sahteGovde([, kod, metin]) {
    if (!kod) return this.bildir([`Yanıt alınamadı: ${metin}`, 7]);
    $("sahte-durum").value = kod;
    try {
      metin = JSON.stringify(JSON.parse(metin), null, 2);
    } catch {}
    $("sahte-govde").value = metin;
  },
  gonder() {
    if (!$("gonder").disabled) gonder();
  },
  kayitlar(yeni) {
    kayitlar = yeni;
    const ortamlar = yeni.ortamlar.includes(yeni.ortam) || !yeni.ortam ? yeni.ortamlar : [yeni.ortam, ...yeni.ortamlar];
    $("ortam").replaceChildren(...["", ...ortamlar].map((ad) => new Option(ad || "Seçilmedi", ad)));
    $("ortam").value = yeni.ortam;
    if (document.activeElement !== $("degiskenler")) $("degiskenler").value = yeni.metin;
    kayitCiz();
    tamAdres();
    if (durum && !$("bos").hidden) masaIstekleri();
  },
  istek([yontem, url, basliklar, govde, ad]) {
    $("istek-adi").value = ad;
    if (![...$("yontem").options].some((o) => o.text === yontem)) $("yontem").append(new Option(yontem));
    $("yontem").value = yontem;
    $("istek-adresi").value = url;
    $("basliklar").value = basliklar;
    $("govde").value = govde;
    degiskenlerAc(false);
    kayitCiz();
    tamAdres();
  },
  yanit({ durum: yazi, sinif, basliklar, govde }) {
    $("gonder").disabled = false;
    $("yanit-durumu").textContent = yazi;
    $("yanit-durumu").className = sinif;
    $("yanit-basliklari").hidden = !basliklar;
    $("yanit-basliklari").lastElementChild.textContent = basliklar;
    $("yanit").textContent = govde;
  },
  cekmece(ad) {
    // Aynı kısayol açar ve kapatır
    const kapat = cekmece === ad;
    cekmeceAc(kapat ? "" : ad);
    if (!kapat && durum.tur !== "sayfa") this.bildir(["Bir site açınca burada görünecek", 5]);
    if (kapat) yolla("sayfaya");
  },
  cekmeceAc(ad) {
    if (cekmece !== ad) cekmeceAc(ad);
  },
  konsol({ bastan, satirlar }) {
    if (cekmece !== "konsol") return;
    const kutu = $("konsol-satirlar");
    const sonda = kutu.scrollTop + kutu.clientHeight > kutu.scrollHeight - 30;
    if (bastan) {
      konsolListe.clear();
      kutu.replaceChildren();
    }
    for (const veri of satirlar) {
      const el = konsolSatiri(veri);
      const eski = konsolListe.get(veri.n)?.el;
      eski ? eski.replaceWith(el) : kutu.append(el);
      konsolListe.set(veri.n, { veri, el });
    }
    if (sonda) kutu.scrollTop = kutu.scrollHeight;
  },
  depo(yeni) {
    if (cekmece !== "depo") return;
    if (depo && depo.adres !== yeni.adres) depoSecili = null;
    depo = yeni;
    // Yazılmakta olan değer, okuma bitti diye silinmesin
    const guncel = depoSecili && depoSatirlari().find((v) => (depoSecili.alan === undefined ? v.ad === depoSecili.ad : ayniKayit(v, depoSecili)));
    if (guncel && document.activeElement !== $("depo-deger")) depoAc(guncel);
    else {
      if (guncel) depoSecili = guncel;
      if (!depoSecili) $("depo-form").hidden = true;
      depoCiz();
    }
  },
  ag({ bastan, satirlar }) {
    if (cekmece !== "ag") return;
    const kutu = $("ag-satirlar");
    const sonda = kutu.scrollTop > 0 && kutu.scrollTop + kutu.clientHeight > kutu.scrollHeight - 30;
    if (bastan) {
      const secili = agSecili;
      agSil();
      if (satirlar.some((v) => v.n === secili)) agSecili = secili;
    }
    for (const veri of satirlar) {
      const el = agSatiri(veri);
      const eski = agListe.get(veri.n)?.el;
      eski ? eski.replaceWith(el) : kutu.append(el);
      agListe.set(veri.n, { veri, el });
    }
    if (sonda) kutu.scrollTop = kutu.scrollHeight;
    const yeni = agBeklenen && satirlar.find((v) => v.n > agBeklenen[2] && v.adres === agBeklenen[1] && v.yontem === agBeklenen[0]);
    if (yeni) {
      agBeklenen = null;
      agSec(yeni.n);
    }
    if (agSecili && satirlar.some((v) => v.n === agSecili)) yolla("ag-ayrinti", agSecili);
    agOzet();
  },
  agAyrinti({ n, basliklar, govde, yanit, icerik }) {
    const v = agListe.get(n)?.veri;
    if (!v || n !== agSecili) return;
    const dugme = (yazi, is) => {
      const el = kur("button", "ikincil", yazi);
      el.addEventListener("click", () => yolla("ag-yap", is, n));
      return el;
    };
    const sahte = kur("button", "ikincil", v.sahte ? "Sahte yanıtı düzenle" : "Sahte yanıt ver");
    sahte.addEventListener("click", () => this.agSahte(n));
    const genel = [
      ["Durum", v.engel ? "Engelleyici durdurdu" : v.hata || v.durum || (v.sure == null ? "Bekleniyor" : "Bilinmiyor")],
      ["Yöntem", v.yontem || "Bilinmiyor"], ["İçerik türü", icerik], ["Boyut", v.onbellek ? "Önbellekten geldi" : boyut(v.bayt)], ["Süre", sure(v.sure)],
      ["Gittiği yer", v.sahte ? "Sunucuya gitmedi, sahte yanıt döndü" : v.alan + (v.ucuncu ? " (başka site)" : " (bu site)")],
    ];
    const bolum = (baslik, icerik) => (icerik ? [kur("h2", "", baslik), icerik] : []);
    const kutu = $("ag-ayrinti");
    kutu.replaceChildren(
      kur("div", "adres", v.adres),
      kur("div", "satir", dugme("Tekrar gönder", "tekrar"), dugme("API istemcisinde aç", "api"), dugme("cURL kopyala", "curl"), dugme("Adresi kopyala", "adres"), sahte),
      ...bolum("Genel", ciftler(genel.filter(([, deger]) => deger).map(([ad, deger]) => `${ad}: ${deger}`).join("\n"))),
      ...bolum("Yanıt başlıkları", yanit && ciftler(yanit)),
      ...bolum("İstek başlıkları", basliklar && ciftler(basliklar)),
      ...bolum("Gönderilen gövde", govde && kur("pre", "", govde)),
      ...(v.onceki ? [kur("p", "soluk", "Bu istek izleyici açılmadan önce gitti. Başlıklarını görmek için sayfayı yenile.")] : []),
    );
    kutu.hidden = false;
  },
  notlar(metin) {
    if (!notZamani) $("panel-not").value = $("masa-not").value = metin;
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
    // Ekranı henüz görünmeyen alan, durum gelince odaklanır
    odakBekleyen = (alan === "istek" && durum?.tur !== "api") || (alan === "yonetim" && durum?.tur !== "yonetim") ? alan : "";
    if (odakBekleyen) return;
    if (alan === "adres" || alan[0] === ">") {
      adresAc(true);
      if (alan[0] === ">") {
        adres.value = yazilan = alan;
        yolla("yaz", alan);
      }
      adres.focus();
    } else if (alan === "yonetim") {
      (yonetimSayfasi() === "ayarlar" ? $("yonetim-nav").lastElementChild : $("yonetim-suz")).focus();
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
for (const [id, kisayol] of [["geri", mac ? "⌘[" : "Alt+Sol"], ["ileri", mac ? "⌘]" : "Alt+Sağ"], ["yildiz", tus("Ctrl+D")], ["ag-yenile", tus("Ctrl+R")]]) $(id).title += ` (${kisayol})`;
$("ram").title = `RAM dökümü (${tus("Ctrl+M")})`;
yolla("hazir");
olc();
