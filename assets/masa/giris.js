// Giriş formunu ve formda kullanılan bilgiyi haber verir (Windows ve macOS). Kayıtlı şifreleri okuyamaz ve isteyemez:
// kaydetmeyi kullanıcı onaylar, doldurmayı kullanıcı başlatır, bilginin hangi siteye ait olduğunu motor söyler.
(() => {
  if (window !== window.top || !window.ipc || !/^https?:$/.test(location.protocol)) return;
  const yolla = (metin) => window.ipc.postMessage(metin);
  const gorunur = (el) => el.isConnected && el.getClientRects().length > 0;

  // --- Bu sayfada giriş var mı? ---
  let bildirildi = false;
  const bak = () => {
    if (bildirildi || ![...document.querySelectorAll("input[type=password], input[type=email], input[autocomplete~=username]")].some(gorunur)) return;
    bildirildi = true;
    yolla("giris");
  };
  addEventListener("load", () => [0, 700, 2500, 6000].forEach((ms) => setTimeout(bak, ms)));

  // --- Kullanılan bilgi ---
  // "Göster" düğmesi türünü değiştirse de şifre alanı olarak kalsın
  const sifreAlanlari = new WeakSet();
  addEventListener("focusin", (olay) => {
    const el = olay.composedPath()[0];
    if (!(el instanceof HTMLInputElement)) return;
    if (el.type === "password") sifreAlanlari.add(el);
    bak();
  }, true);

  let aday = null; // { ad, sifre, el }
  let sonAd = ""; // iki adımlı girişte ilk adımda yazılan
  const metin = (el) => ["text", "email", "tel"].includes(el.type);
  const topla = () => {
    const hepsi = [...document.querySelectorAll("input")];
    const adGibi = (el) => el.type === "email" || /username|email/.test(el.autocomplete);
    const dolu = hepsi.filter((el) => (el.type === "password" || sifreAlanlari.has(el)) && el.value && gorunur(el));
    if (!dolu.length) {
      sonAd = hepsi.find((el) => metin(el) && adGibi(el) && el.value)?.value || sonAd;
      return;
    }
    // Kayıt ve şifre değiştirme formlarında yeni şifre: iki kez yazılan, öyle etiketlenen ya da en sondaki
    const el = dolu.find((a, i) => dolu.some((b, j) => j > i && a.value === b.value)) || dolu.find((a) => /new-password/.test(a.autocomplete)) || dolu[dolu.length - 1];
    const oncekiler = hepsi.slice(0, hepsi.indexOf(dolu[0])).filter((a) => metin(a) && !sifreAlanlari.has(a) && a.value && a.form === el.form);
    aday = { ad: (oncekiler.filter(adGibi).pop() || oncekiler.pop())?.value || sonAd, sifre: el.value, el };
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
  addEventListener("keydown", (olay) => olay.key === "Enter" && olay.composedPath()[0] instanceof HTMLInputElement && (topla(), izle()), true);
  addEventListener("click", (olay) => olay.target.closest?.("button, a:not([href]), a[href^='#'], a[href^=javascript], [role=button], input[type=submit], input[type=button]") && (topla(), izle()), true);
  addEventListener("pagehide", gonder);
})();
