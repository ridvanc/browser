// Giriş formunu ve formda kullanılan bilgiyi haber verir (Windows ve macOS). Kayıtlı şifreleri okuyamaz ve isteyemez:
// öneri listesini sayfa değil Tüy çizer, seçimi ve kaydı kullanıcı yapar, bilginin hangi siteye ait olduğunu motor söyler.
(() => {
  if (window !== window.top || !window.ipc || !/^https?:$/.test(location.protocol)) return;
  const yolla = (metin) => window.ipc.postMessage(metin);
  const gorunur = (el) => el.isConnected && el.getClientRects().length > 0;
  // Bazı siteler (ör. Reddit) alanları gölge DOM'a koyar: odaklanılan alanın kökü de aranır
  const kokler = new Set([document]);
  const yeri = (el) => (el.getRootNode() instanceof ShadowRoot ? yeri(el.getRootNode().host) : el);
  const ara = (secici) => {
    const bulunan = [...kokler].flatMap((kok) => [...kok.querySelectorAll(secici)]);
    // Sayfadaki sırayla: kullanıcı adı şifrenin önünde aranır
    return kokler.size < 2 ? bulunan : bulunan.sort((a, b) => (yeri(a) === yeri(b) ? 0 : yeri(a).compareDocumentPosition(yeri(b)) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
  };

  // --- Bu sayfada giriş var mı? ---
  let bildirildi = false;
  const bak = () => {
    if (bildirildi || !ara("input[type=password], input[type=email], input[autocomplete~=username]").some(gorunur)) return;
    bildirildi = true;
    yolla("giris");
  };
  addEventListener("load", () => [0, 700, 2500, 6000].forEach((ms) => setTimeout(bak, ms)));

  // --- Odaklanılan alan: altında öneri açılsın ---
  // "Göster" düğmesi türünü değiştirse de şifre alanı olarak kalsın
  const sifreAlanlari = new WeakSet();
  const metin = (el) => ["text", "email", "tel"].includes(el.type);
  const adGibi = (el) => el.type === "email" || /username|email/.test(el.autocomplete);
  const KAYIT = /sign-?_?up|regist|kay[ıi]t[-_ ]?ol|uye[-_]?ol|üye ol|create[-_ ]?(an )?account|hesap[-_ ]?olu[sş]tur/i;
  /** "giris": kayıtlı hesap, "yeni": kayıt ya da şifre değiştirme, "": ilgisiz alan */
  const turu = (el) => {
    const komsular = ara("input").filter((b) => b.form === el.form && gorunur(b));
    const sifreler = komsular.filter((b) => b.type === "password" || sifreAlanlari.has(b));
    if (sifreler.includes(el)) {
      if (/new-password/.test(el.autocomplete)) return "yeni";
      if (/current-password/.test(el.autocomplete)) return "giris";
      // İki şifre alanı yeni ve tekrarıdır; üç alan varsa ilki eski şifredir
      if (sifreler.length > 1) return sifreler.length > 2 && el === sifreler[0] ? "giris" : "yeni";
      const f = el.form;
      const dugme = f?.querySelector("button[type=submit], button:not([type]), input[type=submit]");
      return KAYIT.test([location.pathname, f?.getAttribute("action"), f?.id, f?.getAttribute("name"), dugme?.textContent || dugme?.value].join(" ")) ? "yeni" : "giris";
    }
    if (!metin(el)) return "";
    // Kullanıcı adı: öyle etiketli, adı öyle ya da şifrenin hemen üstünde
    const ustundeki = sifreler.length && komsular[komsular.indexOf(sifreler[0]) - 1] === el;
    return ustundeki || /username/.test(el.autocomplete) || (adGibi(el) && (sifreler.length || /login|sign-?in|giris|oturum|auth/i.test(location.href))) || /^(user(name)?|login|identifier|kullanici_?adi)$/i.test(el.name || el.id) ? "giris" : "";
  };
  let onerilen = null;
  const kapat = () => {
    if (onerilen) yolla("alan:");
    onerilen = null;
  };
  const oner = (el) => {
    // Doldurma da odaklar: yazılan değer yerleşsin, dolu alana öneri açılmasın
    setTimeout(() => {
      let etkin = document.activeElement;
      while (etkin?.shadowRoot?.activeElement) etkin = etkin.shadowRoot.activeElement;
      if (etkin !== el || el.value || el.readOnly || el.disabled || !gorunur(el)) return;
      const tur = turu(el);
      if (!tur) return;
      const k = el.getBoundingClientRect();
      onerilen = el;
      yolla("alan:" + JSON.stringify([k.left, k.top, k.width, k.height, tur, el.maxLength]));
    }, 60);
  };
  const alan = (olay) => (olay.composedPath()[0] instanceof HTMLInputElement ? olay.composedPath()[0] : null);
  addEventListener("focusin", (olay) => {
    const el = alan(olay);
    if (onerilen && onerilen !== el) kapat();
    if (!el) return;
    if (el.getRootNode() instanceof ShadowRoot) kokler.add(el.getRootNode());
    if (el.type === "password") sifreAlanlari.add(el);
    bak();
    oner(el);
  }, true);
  // Listeye basınca pencere odağı gider ama alan değişmez: o zaman kapatılmaz
  addEventListener("focusout", () => setTimeout(() => document.hasFocus() && onerilen && document.activeElement === document.body && kapat()), true);
  addEventListener("mousedown", (olay) => (alan(olay) && alan(olay) !== onerilen ? oner(alan(olay)) : alan(olay) || kapat()), true);
  addEventListener("input", (olay) => alan(olay) === onerilen && kapat(), true);
  addEventListener("scroll", kapat, true);
  // Alttaki şerit açılıp kapanınca sayfanın boyu değişir: liste alanın yanında kalsın
  addEventListener("resize", () => onerilen && oner(onerilen));
  addEventListener("keydown", (olay) => ["Escape", "Tab"].includes(olay.key) && kapat(), true);

  // --- Kullanılan bilgi ---
  let aday = null; // { ad, sifre, el }
  let sonAd = ""; // iki adımlı girişte ilk adımda yazılan
  const topla = () => {
    const hepsi = ara("input");
    const dolu = hepsi.filter((el) => (el.type === "password" || sifreAlanlari.has(el)) && el.value && gorunur(el));
    if (!dolu.length) {
      sonAd = hepsi.find((el) => metin(el) && adGibi(el) && el.value)?.value || sonAd;
      return;
    }
    // Kayıt ve şifre değiştirme formlarında yeni şifre: iki kez yazılan, öyle etiketlenen ya da en sondaki
    const el = dolu.find((a, i) => dolu.some((b, j) => j > i && a.value === b.value)) || dolu.find((a) => /new-password/.test(a.autocomplete)) || dolu[dolu.length - 1];
    const oncekiler = hepsi.slice(0, hepsi.indexOf(dolu[0])).filter((a) => metin(a) && !sifreAlanlari.has(a) && a.value && a.form === el.form);
    aday = { ad: (oncekiler.filter(adGibi).pop() || oncekiler.pop())?.value || sonAd, sifre: el.value, el };
    // Sayfa hemen değişirse son sözü söylemeye vakit kalmaz: Tüy bunu, sayfa değişince sormak üzere kısa süre tutar
    yolla("aday:" + JSON.stringify([aday.ad, aday.sifre]));
  };
  const gonder = () => {
    if (aday) yolla("sifre:" + JSON.stringify([aday.ad, aday.sifre]));
    aday = null;
  };
  // Sayfa yenilenmeden giriş yapılıyorsa şifre alanının kalkması girişin başarılı olduğunu gösterir
  let sayac = 0;
  const izle = () => {
    clearInterval(sayac);
    let kalan = 30;
    sayac = setInterval(() => {
      if (aday && !gorunur(aday.el)) gonder();
      if (!aday || !--kalan) clearInterval(sayac);
      if (!kalan) aday = null;
    }, 400);
  };
  addEventListener("submit", (olay) => {
    topla();
    setTimeout(() => (olay.defaultPrevented ? izle() : gonder()), 0);
  }, true);
  addEventListener("keydown", (olay) => olay.key === "Enter" && alan(olay) && (kapat(), topla(), izle()), true);
  const DUGME = "button, a:not([href]), a[href^='#'], a[href^=javascript], [role=button], input[type=submit], input[type=button]";
  addEventListener("click", (olay) => olay.composedPath().some((el) => el instanceof Element && el.matches(DUGME)) && (topla(), izle()), true);
})();
