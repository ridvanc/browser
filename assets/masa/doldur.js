// Kayıtlı bilgiyi giriş alanlarına yazar; yalnızca kullanıcı isteyince çalışır (bkz. vault::fill).
// Dönen metin: "s" şifre yazıldı, "a" kullanıcı adı yazıldı, "" uygun alan yok.
(kok, ad, sifre) => {
  "use strict";
  // Bu arada başka siteye geçildiyse şifre oraya gitmesin. `location` sayfa tarafından değiştirilemez.
  if (location.origin !== kok) return "";
  const yazilir = (el) => !el.disabled && !el.readOnly && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== "hidden";
  const alanlar = [...document.querySelectorAll("input")].filter(yazilir);
  // React gibi kitaplıklar değeri ancak asıl yazıcıdan geçip olay gelince görür
  const yazici = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
  const yaz = (el, deger) => {
    el.focus();
    yazici.call(el, deger);
    for (const olay of ["input", "change"]) el.dispatchEvent(new Event(olay, { bubbles: true }));
  };
  const metin = (el) => ["text", "email", "tel"].includes(el.type);
  const adGibi = (el) => metin(el) && (el.type === "email" || /user|e-?mail|login|kullanici|eposta/i.test(`${el.autocomplete} ${el.name} ${el.id}`));
  const sifreler = alanlar.filter((el) => el.type === "password");
  const sifreAlani = sifreler.includes(document.activeElement) ? document.activeElement : sifreler.find((el) => !/new-password/.test(el.autocomplete)) || sifreler[0];
  // Kullanıcı adı, şifrenin üstündeki son yazı alanıdır; şifre sonraki adımdaysa adından tanınır
  const oncekiler = sifreAlani ? alanlar.slice(0, alanlar.indexOf(sifreAlani)).filter((el) => metin(el) && el.form === sifreAlani.form) : [];
  const adAlani = sifreAlani ? oncekiler.filter(adGibi).pop() || oncekiler.pop() : alanlar.find(adGibi);
  if (adAlani && ad) yaz(adAlani, ad);
  if (sifreAlani) yaz(sifreAlani, sifre);
  return (sifreAlani ? "s" : "") + (adAlani && ad ? "a" : "");
};
