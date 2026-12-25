// Kayıtlı bilgiyi giriş alanlarına yazar; yalnızca kullanıcı isteyince çalışır (bkz. vault::fill).
// Dönen metin: "s" şifre yazıldı, "a" kullanıcı adı yazıldı, "" uygun alan yok.
// `yeni` ise `sifre` önerilen yeni şifredir, yeni şifre alanlarının hepsine yazılır; dönen: "y" ve formdaki kullanıcı adı.
(kok, ad, sifre, yeni) => {
  "use strict";
  // Bu arada başka siteye geçildiyse şifre oraya gitmesin. `location` sayfa tarafından değiştirilemez.
  if (location.origin !== kok) return "";
  const yazilir = (el) => !el.disabled && !el.readOnly && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== "hidden";
  const derin = (k) => [...k.querySelectorAll("*")].flatMap((el) => (el instanceof HTMLInputElement ? [el] : el.shadowRoot ? derin(el.shadowRoot) : []));
  const alanlar = derin(document).filter(yazilir);
  let etkin = document.activeElement;
  while (etkin?.shadowRoot?.activeElement) etkin = etkin.shadowRoot.activeElement;
  // React gibi kitaplıklar değeri ancak asıl yazıcıdan geçip olay gelince görür
  const yazici = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
  const yaz = (el, deger) => {
    el.focus();
    yazici.call(el, deger);
    for (const olay of ["input", "change"]) el.dispatchEvent(new Event(olay, { bubbles: true, composed: true }));
  };
  const metin = (el) => ["text", "email", "tel"].includes(el.type);
  const adGibi = (el) => metin(el) && (el.type === "email" || /user|e-?mail|login|kullanici|eposta/i.test(`${el.autocomplete} ${el.name} ${el.id}`));
  const sifreler = alanlar.filter((el) => el.type === "password");
  const sifreAlani = sifreler.includes(etkin) ? etkin : sifreler.find((el) => !/new-password/.test(el.autocomplete)) || sifreler[0];
  // Kullanıcı adı, şifrenin üstündeki son yazı alanıdır; şifre sonraki adımdaysa adından tanınır
  const oncekiler = sifreAlani ? alanlar.slice(0, alanlar.indexOf(sifreAlani)).filter((el) => metin(el) && el.form === sifreAlani.form) : [];
  const adAlani = sifreAlani ? oncekiler.filter(adGibi).pop() || oncekiler.pop() : alanlar.find(adGibi);
  if (yeni) {
    const form = sifreler.filter((el) => el.form === sifreAlani?.form);
    const etiketli = form.filter((el) => /new-password/.test(el.autocomplete));
    // Üç alandan ilki eski şifredir
    const hedef = etiketli.length ? etiketli : form.filter((el, i) => !/current-password/.test(el.autocomplete) && !(form.length > 2 && !i));
    hedef.forEach((el) => yaz(el, sifre));
    return hedef.length ? "y" + (adAlani?.value || "") : "";
  }
  if (adAlani && ad) yaz(adAlani, ad);
  if (sifreAlani) yaz(sifreAlani, sifre);
  return (sifreAlani ? "s" : "") + (adAlani && ad ? "a" : "");
};
