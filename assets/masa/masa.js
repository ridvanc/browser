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
  ag: "M2 8.5h2.5L6.5 3.5l3 9L11.5 8.5H14", api: "M6 3C4.5 3 4.5 4 4.5 5.5S4 8 2.5 8C4 8 4.5 9 4.5 10.5S4.5 13 6 13M10 3c1.5 0 1.5 1 1.5 2.5S12 8 13.5 8C12 8 11.5 9 11.5 10.5S11.5 13 10 13",
  not: "M4 2.5h5.5L12.5 5.5v8H4ZM6 8h4.5M6 10.5h3", bellek: "M4.5 4.5h7v7h-7ZM6.5 2v2.5M9.5 2v2.5M6.5 11.5V14M9.5 11.5V14M2 6.5h2.5M2 9.5h2.5M11.5 6.5H14M11.5 9.5H14",
  komut: "m3 4 4 4-4 4M8.5 12.5H13", kalkan: "M8 2l5 1.800v3.700c0 3-2 5.200-5 6.5-3-1.300-5-3.5-5-6.5V3.800Z", telefon: "M5 2h6v12H5ZM7.300 12h1.400", betik: "m5.5 4.5-3.5 3.5 3.5 3.5M10.5 4.5l3.5 3.5-3.5 3.5",
  cop: "M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5", isaret: "m6 3.5 4.5 4.5L6 12.5", konsol: "M2.5 3.5h11v9h-11ZM5 6.5 6.5 8 5 9.5M8 10h3", depo: "M3 4.5C3 3.4 5.2 2.5 8 2.5s5 .9 5 2-2.2 2-5 2-5-.9-5-2ZM3 4.5v7c0 1.1 2.2 2 5 2s5-.9 5-2v-7M3 8c0 1.1 2.2 2 5 2s5-.9 5-2",
  anahtar: "M10.500 2a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7ZM8 8l-5.500 5.500M4.500 11.500l1.700 1.700M11.300 4.700v.1",
  ara: "M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9ZM10.5 10.5 13.5 13.5", saat: "M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11ZM8 5v3l2 1.5", sekme: "M2.5 4h4l1 2h6v7h-11Z",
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
addEventListener("focus", () => yolla("oneri-kapat"));

// --- Adres kutusu ---
// Site açıkken görünmez: yeni sekmede, etkin sekmeye tıklanınca ya da Ctrl+L ile sekmenin yerinde açılır.
// Sekmeler soldayken üst satır boş kalacağı için hep oradadır.
const adres = $("adres");
const kutu = $("kutu");
let adresAcik = false;
const kutuGorunur = () => adresAcik || !durum || durum.tur === "bos" || durum.yan;
function adresAc(acik) {
  if (adresAcik === acik) return;
  adresAcik = acik;
  if (acik) adresYaz(durum.adres);
  sekmeleriCiz();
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
  adresAcik = false;
  adres.blur();
  adresYaz(durum ? durum.adres : "");
  sekmeleriCiz();
  yolla("git", metin);
}
adres.addEventListener("focus", () => setTimeout(() => adres.value !== ">" && adres.select()));
adres.addEventListener("blur", () => {
  onerileriKapat();
  adresCiz();
  // Yarım kalan adres durur: başka pencereden bir şey kopyalamaya gidilmiş olabilir
  if (adresAcik && adres.value.trim() === durum.adres) setTimeout(() => document.activeElement === adres && document.hasFocus() || adresAc(false));
});
adres.addEventListener("input", () => (adres.value.trim() ? yolla("yaz", adres.value) : onerileriKapat()));
adres.addEventListener("keydown", (event) => {
  const satirlar = [...$("oneriler").children];
  if (event.key === "Enter" && !event.isComposing) {
    git(satirlar[secili]?.dataset.deger ?? adres.value);
  } else if (event.key === "Escape") {
    if (!$("oneriler").hidden) return onerileriKapat();
    adresYaz(durum.adres);
    adresAc(false);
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
for (const [id, ad] of [["geri", "geri"], ["ileri", "ileri"], ["yenile", "yenile"], ["yildiz", "yer-imi"], ["yeniden", "yenile"], ["ag-yenile", "yenile"]]) komut(id, ad);
$("ram").addEventListener("click", () => (panel === "ram" ? panelAc("") : yolla("komut", "ram")));
$("menu").addEventListener("click", () => panelAc(panel === "menu" ? "" : "menu"));
// Basınca kutu odağını yitirip kapanmasın, tıklama yerini bulsun
$("kutu-kapat").addEventListener("mousedown", (event) => event.preventDefault());
$("kutu-kapat").addEventListener("click", () => yolla("kapat", durum.etkin));
$("panel-kapat").addEventListener("click", () => panelAc(""));
if (mac) {
  // Pencere, üst çubuğun boş yerinden taşınır
  const bosluk = (event) => ["ust", "sekmeler", "ust-bosluk"].includes(event.target.id);
  $("ust").addEventListener("mousedown", (event) => bosluk(event) && event.button === 0 && event.detail === 1 && yolla("surukle"));
  $("ust").addEventListener("dblclick", (event) => bosluk(event) && yolla("buyut"));
}

// --- Sağ panel ---
const PANELLER = { menu: "Menü", ram: "RAM dökümü", not: "Not defteri", sifre: "Şifreler" };
function panelAc(ad) {
  panel = ad;
  $("panel").hidden = !ad;
  $("panel-adi").textContent = PANELLER[ad] || "";
  for (const biri in PANELLER) $("panel-" + biri).hidden = biri !== ad;
  if (ad === "not") $("panel-not").focus();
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
// Burada adı geçmeyen komut "Diğer"e düşer
const GRUPLAR = {
  "Pencere": ["yeni", "gizli", "yan"],
  "Şifreler": ["sifre", "doldur", "sifre-al"],
  "Sayfa": ["bul", "oku", "gece", "ekran", "yazdir", "kaynak", "temizle", "cerez ", "yerel "],
  "Geliştirme": ["ag", "konsol", "depo", "api", "istek ", "ortam ", "sahte", "not", "mobil", "genislik ", "yan-yana", "izle ", "renk", "js", "resim"],
  "Bellek ve engelleme": ["ram", "uyut", "uyanik", "engelleyici", "engelle"],
  "Dönüştürücüler": ["b64 ", "b64coz ", "url ", "urlcoz ", "jwt ", "epoch ", "hex "],
};
const KAPALI_GRUPLAR = ["Dönüştürücüler"]; // az kullanılır: başlığına basınca açılır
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
    const el = kur("details", "", kur("summary", "", baslik), ...dugmeler);
    el.open = !KAPALI_GRUPLAR.includes(baslik);
    return el;
  };
  const bolumler = Object.entries(GRUPLAR).map(([baslik, adlar]) => grup(baslik, adlar.flatMap(cikar)));
  $("menu-listesi").replaceChildren(...bolumler, grup("Diğer", [...kalan.values()].map(dugme)));
}
function menuSuz() {
  const kelimeler = $("menu-suz").value.toLocaleLowerCase("tr").split(/\s+/).filter(Boolean);
  for (const grup of $("menu-listesi").children) {
    const dugmeler = [...grup.querySelectorAll("button")];
    for (const el of dugmeler) el.hidden = !kelimeler.every((k) => el.textContent.toLocaleLowerCase("tr").includes(k));
    grup.hidden = dugmeler.every((el) => el.hidden);
    grup.open = kelimeler.length ? true : !KAPALI_GRUPLAR.includes(grup.firstElementChild.textContent);
  }
}
$("menu-suz").addEventListener("input", menuSuz);
$("menu-suz").addEventListener("keydown", (event) => {
  if (event.key === "Enter" && $("menu-suz").value.trim()) $("menu-listesi").querySelector("details:not([hidden]) button:not([hidden])")?.click();
});
for (const el of $("yakinlik").querySelectorAll("button")) el.addEventListener("click", () => yolla("komut", "yakinlik " + el.dataset.kat));
function panelCiz() {
  if (panel === "ram") {
    const sirali = [...durum.surecler].sort((a, b) => b[1] - a[1]);
    const satirlar = sirali.map(([ad, mb]) => {
      const cizgi = kur("i");
      cizgi.style.width = (100 * mb) / Math.max(1, sirali[0][1]) + "%";
      return kur("div", "surec", kur("span", "", ad), kur("span", "soluk", mb + " MB"), cizgi);
    });
    const uyku = durum.sekmeler.filter((s) => s.uyuyor).length;
    const uyut = kur("button", "birincil", "Diğer sekmeleri uyut");
    uyut.addEventListener("click", () => yolla("komut", "uyut"));
    $("panel-ram").replaceChildren(kur("div", "toplam", durum.ram + " MB"), ...satirlar, kur("p", "", `${durum.sekmeler.length} sekme, ${uyku} tanesi uykuda. Uyuyan sekme bellek kullanmaz.`), uyut);
  } else if (panel === "menu") {
    $("yakinlik").hidden = durum.tur !== "sayfa";
    $("yakinlik").children[2].textContent = "%" + durum.yakinlik;
  }
}
let notZamani = 0;
const notKaydet = () => (clearTimeout(notZamani), yolla("not-yaz", $("panel-not").value));
$("panel-not").addEventListener("input", () => {
  clearTimeout(notZamani);
  notZamani = setTimeout(notKaydet, 600);
});
$("panel-not").addEventListener("blur", notKaydet);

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
  const kelimeler = $("sifre-suz").value.toLowerCase().split(/\s+/).filter(Boolean);
  const uyan = sifreler.kayitlar.filter(([site, ad]) => kelimeler.every((k) => `${site} ${ad}`.toLowerCase().includes(k)));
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
const SOL = [["ag", "ag", "Ağ", "Ağ izleyici", "Ctrl+Shift+E"], ["konsol", "konsol", "Konsol", "Konsol", "Ctrl+Shift+J"], ["depo", "depo", "Depo", "Çerezler ve sayfa depoları", "Ctrl+Shift+D"], ["api", "api", "API", "API istemcisi", "Ctrl+E"], ["not", "not", "Not", "Not defteri", "Ctrl+J"], ["komut", "komut", "Komut", "Komutlar", "Ctrl+K"]];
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
function cubukSec() {
  for (const el of $("cubuk-sol").children) {
    const ad = el.dataset.ad;
    el.classList.toggle("secili", ad === "api" ? durum?.tur === "api" : ad === cekmece || ad === panel);
  }
}
function cubukCiz() {
  const sayfa = durum.tur === "sayfa";
  $("genislikler").hidden = $("gecisler").hidden = !sayfa;
  cubukSec();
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
  const kelimeler = $("ag-suz").value.toLowerCase().split(/\s+/).filter(Boolean);
  const metin = `${v.adres} ${v.yontem} ${v.durum || ""} ${v.engel ? "engellendi" : ""} ${v.hata ? "hata " + v.hata : ""}`.toLowerCase();
  return kelimeler.every((kelime) => metin.includes(kelime));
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
  return `${v.metin} ${v.kaynak}`.toLowerCase().includes($("konsol-suz").value.trim().toLowerCase());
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
  const aranan = $("depo-suz").value.trim().toLowerCase();
  const satirlar = depoSatirlari().filter((v) => `${v.ad}=${v.deger}`.toLowerCase().includes(aranan));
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
const YEREL = /^https?:\/\/(localhost|127\.|\[::1\]|[^/:]*\.localhost)/;
function sekmeleriCiz() {
  if (!durum) return;
  const acik = kutuGorunur();
  const satirlar = durum.sekmeler.map((s) => {
    const etkin = s.id === durum.etkin;
    // Etkin sekme adres kutusuna dönüşür
    if (etkin && acik && !durum.yan) return kutu;
    const sekme = kur("div", "sekme" + (etkin ? " etkin" : "") + (s.uyuyor ? " uyuyor" : ""));
    sekme.title = (s.adres ? `${s.ad}\n${s.adres}` : s.ad) + (s.uyuyor ? "\n(uykuda, bellek kullanmıyor)" : "") + (s.uyanik ? "\n(uyutulmaz)" : "") + (etkin && !durum.yan ? `\nAdresi görmek ve değiştirmek için tıkla (${tus("Ctrl+L")})` : "");
    let resim = simge(!s.yerel ? "yer" : s.ad === "Yeni sekme" ? "sekme" : "ok");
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
      if (!etkin) return yolla("sekme", s.id);
      event.preventDefault();
      if (!durum.yan) adresAc(true);
      adres.focus();
    });
    sekme.addEventListener("auxclick", (event) => event.button === 1 && yolla("kapat", s.id));
    return sekme;
  });
  const yeni = kur("button", "", simge("arti"));
  yeni.dataset.simge = "arti";
  yeni.title = `Yeni sekme (${tus("Ctrl+T")})`;
  yeni.addEventListener("click", () => yolla("komut", "yeni"));
  dizilim($("sekmeler"), [...satirlar, yeni]);
  if (!satirlar.includes(kutu)) {
    kutu.hidden = !acik;
    if (kutu.parentNode !== $("ust")) $("sekmeler").parentNode === $("ust") ? $("sekmeler").before(kutu) : $("ust-bosluk").before(kutu);
  } else kutu.hidden = false;
  $("kutu-kapat").hidden = durum.tur !== "bos" || durum.yan;
  $("sekmeler").querySelector(".etkin")?.scrollIntoView({ block: "nearest" });
}
/** replaceChildren gibi, ama adres kutusu zaten oradaysa yerinden oynatmaz: yazarken odak kaybolmasın */
function dizilim(kap, sira) {
  const yer = sira.indexOf(kutu);
  if (yer < 0) return kap.replaceChildren(...sira.concat(kap.contains(kutu) ? kutu : []));
  if (kutu.parentNode !== kap) kap.append(kutu);
  for (const el of [...kap.children]) if (el !== kutu) el.remove();
  kutu.before(...sira.slice(0, yer));
  kutu.after(...sira.slice(yer + 1));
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
function sayfaKarti([ad, kisa, url]) {
  const alan = kisa.replace(/^(www\.|\/+)/, "").split(/[/?#]/)[0];
  const harf = kur("span", "harf", (alan[0] || "?").toUpperCase());
  harf.style.setProperty("--ton", [...alan].reduce((t, h) => (t * 31 + h.codePointAt(0)) % 360, 7));
  return kart(harf, ad || kisa, ad && ad !== kisa ? kisa : "", url);
}
function bosCiz() {
  $("altyazi").textContent = durum.gizli ? "Gizli pencere: kapanınca çerez, geçmiş ve oturum silinir." : `Yazılımcı için hafif tarayıcı · şu an ${durum.ram} MB`;
  kartlar("sunucular", "sunucu-bolumu", durum.sunucular, ([port, ad]) => kart(kur("span", "nokta"), "localhost:" + port, ad || "yerel sunucu", `http://localhost:${port}/`));
  kartlar("imler", "imler-bolumu", durum.yer_imleri, sayfaKarti);
  kartlar("ziyaretler", "ziyaret-bolumu", durum.ziyaretler, sayfaKarti);
  if (!$("araclar").childElementCount) {
    const araclar = [["komut", "komut", "Komutlar", "Ctrl+K"], ["api", "api", "API istemcisi", "Ctrl+E"], ["not", "not", "Not defteri", "Ctrl+J"], ["ram", "bellek", "RAM dökümü", "Ctrl+M"]];
    $("araclar").append(
      ...araclar.map(([ad, sekil, yazi, kisayol]) => {
        const el = kur("button", "", simge(sekil), kur("span", "", yazi), kur("kbd", "", tus(kisayol)));
        el.addEventListener("click", () => yolla("komut", ad));
        return el;
      }),
    );
  }
}
function kilitCiz() {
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

/** Rust "ad  —  ayrıntı" biçiminde yollar; komutların anlamı ve kısayolu listeden gelir */
function oneriSatiri(yazi, deger) {
  if (deger.startsWith(">")) {
    const [ad, anlam, kisayol] = durum.komutlar.find(([ad]) => ">" + ad === deger) || [deger.slice(1), yazi, ""];
    return kur("li", "", simge("komut"), kur("b", "", anlam), kur("small", "", ">" + ad), kur("kbd", "", tus(kisayol)));
  }
  if (deger.startsWith("sekme:")) return kur("li", "", simge("sekme"), kur("b", "", yazi.slice(yazi.indexOf(": ") + 2)), kur("small", "", "Açık sekmeye geç"));
  const ayrac = yazi.lastIndexOf("  —  ");
  return kur("li", "", simge("saat"), kur("b", "", ayrac < 0 ? yazi : yazi.slice(0, ayrac)), kur("small", "", ayrac < 0 ? "" : yazi.slice(ayrac + 5)));
}

window.tuy = {
  durum(yeni) {
    const once = durum;
    durum = yeni;
    const degisti = (...adlar) => !once || adlar.some((ad) => JSON.stringify(once[ad]) !== JSON.stringify(yeni[ad]));
    if (degisti("etkin")) adresAcik = false;
    if (degisti("yan")) yeni.yan ? document.querySelector("main").prepend($("sekmeler")) : $("ust-bosluk").before($("sekmeler"));
    if (degisti("sekmeler", "etkin", "yan", "tur")) sekmeleriCiz();
    if (degisti("etkin", "adres") && (degisti("etkin") || document.activeElement !== adres)) adresYaz(yeni.adres);
    if (degisti("etkin", "tur", "adres")) kilitCiz();
    if (degisti("etkin", "tur")) $("bul").hidden = true;
    if (degisti("sifre")) anahtarCiz();
    if (panel === "sifre" && once && degisti("etkin", "adres")) yolla("sifre-listele");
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
    cubukCiz();
    cekmeceCiz();
    $("ilerleme").hidden = !yeni.sekmeler.find((s) => s.id === yeni.etkin)?.yukleniyor;
    $("ram").textContent = yeni.ram + " MB";
    $("ram").className = yeni.ram_sinif;
    if (panel) panelCiz();
    olc();
  },
  oneriler(satirlar) {
    if (document.activeElement !== adres) return;
    secili = -1;
    $("oneriler").hidden = !satirlar.length;
    $("oneriler").replaceChildren(
      ...satirlar.map(([yazi, deger]) => {
        const satir = oneriSatiri(yazi, deger);
        satir.dataset.deger = deger;
        satir.addEventListener("mousedown", (event) => (event.preventDefault(), git(deger)));
        return satir;
      }),
    );
    olc();
  },
  bildir([metin, saniye]) {
    clearTimeout(zamanlayici);
    // Kısa ileti alt çubukta görünür ve sayfayı oynatmaz; sığmayan için ayrı şerit açılır
    $("ileti").textContent = metin;
    const sigar = !metin.includes("\n") && $("ileti").scrollWidth <= $("ileti").clientWidth;
    if (!sigar) $("ileti").textContent = "";
    $("bildirim").textContent = sigar ? "" : metin;
    $("bildirim").hidden = sigar;
    // Altında sayfa değil arayüz varsa üstüne biner: düğmeler imlecin altından kaymasın
    $("bildirim").classList.toggle("ustte", !$("cekmece").hidden || durum?.tur !== "sayfa");
    zamanlayici = setTimeout(() => {
      $("ileti").textContent = "";
      $("bildirim").hidden = true;
      olc();
    }, saniye * 1000);
    olc();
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
    sahte.addEventListener("click", () => {
      sahteDuzenle(sahteler.find((k) => k.yontem === v.yontem && k.adres === v.adres) || { yontem: v.yontem || "GET", adres: v.adres, durum: v.durum >= 200 ? v.durum : 200 });
      sahteBolmesi(true);
    });
    const genel = [
      ["Durum", v.engel ? "Engelleyici durdurdu" : v.hata || v.durum || (v.sure == null ? "Bekleniyor" : "Bilinmiyor")],
      ["Yöntem", v.yontem || "Bilinmiyor"], ["İçerik türü", icerik], ["Boyut", v.onbellek ? "Önbellekten geldi" : boyut(v.bayt)], ["Süre", sure(v.sure)],
      ["Gittiği yer", v.sahte ? "Sunucuya gitmedi, sahte yanıt döndü" : v.alan + (v.ucuncu ? " (başka site)" : " (bu site)")],
    ];
    const bolum = (baslik, icerik) => (icerik ? [kur("h2", "", baslik), icerik] : []);
    const kutu = $("ag-ayrinti");
    kutu.replaceChildren(
      kur("div", "adres", v.adres),
      kur("div", "satir", dugme("API istemcisinde aç", "api"), dugme("cURL kopyala", "curl"), dugme("Adresi kopyala", "adres"), sahte),
      ...bolum("Genel", ciftler(genel.filter(([, deger]) => deger).map(([ad, deger]) => `${ad}: ${deger}`).join("\n"))),
      ...bolum("Yanıt başlıkları", yanit && ciftler(yanit)),
      ...bolum("İstek başlıkları", basliklar && ciftler(basliklar)),
      ...bolum("Gönderilen gövde", govde && kur("pre", "", govde)),
      ...(v.onceki ? [kur("p", "soluk", "Bu istek izleyici açılmadan önce gitti. Başlıklarını görmek için sayfayı yenile.")] : []),
    );
    kutu.hidden = false;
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
      adresAc(true);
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
for (const [id, kisayol] of [["geri", mac ? "⌘[" : "Alt+Sol"], ["ileri", mac ? "⌘]" : "Alt+Sağ"], ["yenile", tus("Ctrl+R")], ["yildiz", tus("Ctrl+D")], ["ram", tus("Ctrl+M")], ["ag-yenile", tus("Ctrl+R")]]) $(id).title += ` (${kisayol})`;
yolla("hazir");
olc();
