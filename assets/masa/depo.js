// Sayfanın depolarını okur: [localStorage, sessionStorage]; her satır [ad, değer, kesildi mi]
(() => {
  let kalan = 2e6;
  const oku = (depo) => {
    try {
      return Object.keys(window[depo]).slice(0, 500).map((ad) => {
        const deger = String(window[depo].getItem(ad));
        const parca = deger.slice(0, Math.min(100000, Math.max(0, kalan)));
        kalan -= parca.length;
        return [ad, parca, parca.length < deger.length];
      });
    } catch {
      return null; // korumalı çerçeve ya da kapalı depo
    }
  };
  return JSON.stringify([oku("localStorage"), oku("sessionStorage")]);
})()
