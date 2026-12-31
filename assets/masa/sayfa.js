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

  // Bölünmüş ekranda basılan yarı etkin olur. Gömülü çerçeveye basılınca pencere odağı yitirir
  addEventListener("pointerdown", () => post("odak"), true);
  addEventListener("focus", () => post("odak"));
  addEventListener("blur", () => document.activeElement?.tagName === "IFRAME" && post("odak"));

  // Arayüz sitenin renginin tonunu alır: sitenin bildirdiği renk, yoksa üstteki belirgin ilk renk. Gri tonlar sayılmaz
  let brush;
  const vivid = (text) => {
    if (!text) return "";
    brush ||= Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
    if (!brush) return "";
    brush.clearRect(0, 0, 1, 1);
    brush.fillStyle = "#000";
    brush.fillStyle = text;
    brush.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = brush.getImageData(0, 0, 1, 1).data;
    return a > 127 && Math.max(r, g, b) - Math.min(r, g, b) > 28 ? [r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("") : "";
  };
  const tint = (loaded) => {
    const told = [...document.querySelectorAll("meta[name=theme-color]")].filter((meta) => !meta.media || matchMedia(meta.media).matches).map((meta) => vivid(meta.content)).find(Boolean);
    if (told || !loaded) return told && post("renk:" + told);
    for (const [where, what] of [["header", "backgroundColor"], ["nav", "backgroundColor"], ["body", "backgroundColor"], ["html", "backgroundColor"], ["button, [type=submit]", "backgroundColor"], ["a[href]", "color"]]) {
      const el = document.querySelector(where);
      const found = el && vivid(getComputedStyle(el)[what]);
      // 0000ee: stil verilmemiş bağlantı
      if (found && found !== "0000ee") return post("renk:" + found);
    }
    post("renk:");
  };
  addEventListener("load", () => tint(true));

  addEventListener("DOMContentLoaded", () => {
    tint(false);
    const icon = [...document.querySelectorAll("link[rel~=icon]")].find((link) => !/svg/.test(link.type)) || document.querySelector("link[rel~=icon]");
    const address = icon ? icon.href : /^https?:$/.test(location.protocol) ? location.origin + "/favicon.ico" : "";
    post("simge:" + (address.length < 4000 ? address : "")); // sayfaya gömülü büyük simge iletiye sığmaz
    /*JSON*/
  });
})();
