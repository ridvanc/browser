// Her sayfada, sayfanın kendi betiklerinden önce çalışır (Windows ve macOS).
// Buradan giden iletiler güvenilmez sayılır: sayfa da aynı yoldan yazabilir.
(() => {
  if (window !== window.top || !window.ipc) return;
  const post = (text) => window.ipc.postMessage(text);

  // Tek sayfalık uygulamalar adresi yükleme olmadan değiştirir
  for (const name of ["pushState", "replaceState"]) {
    const original = history[name];
    history[name] = function (...args) {
      const result = original.apply(this, args);
      post("adres");
      return result;
    };
  }
  for (const name of ["popstate", "hashchange"]) addEventListener(name, () => post("adres"));

  // Uyuyan sekme aynı yerden açılsın
  let timer = 0;
  addEventListener("scroll", () => {
    clearTimeout(timer);
    timer = setTimeout(() => post("kaydir:" + Math.round(scrollY)), 300);
  }, { passive: true });

  // Ctrl/Cmd+tık ve orta tuş: arka planda, yüklenmeden açılan sekme
  const background = (event) => {
    const link = event.isTrusted && event.target.closest?.("a[href]");
    if (!link || !/^https?:$/.test(link.protocol) || event.defaultPrevented) return;
    if (event.button === 1 || (event.button === 0 && (event.ctrlKey || event.metaKey))) {
      event.preventDefault();
      post("arka:" + link.href);
    }
  };
  addEventListener("click", background);
  addEventListener("auxclick", background);

  addEventListener("DOMContentLoaded", () => {
    const icon = [...document.querySelectorAll("link[rel~=icon]")].find((link) => !/svg/.test(link.type)) || document.querySelector("link[rel~=icon]");
    if (icon) post("simge:" + icon.href);
    else if (/^https?:$/.test(location.protocol)) post("simge:" + location.origin + "/favicon.ico");
    /*JSON*/
  });
})();
