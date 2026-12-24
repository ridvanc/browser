// Yalıtılmış dünyada çalışır: sayfanın kendi betikleri bunu göremez, değiştiremez.
// Görevi, yarım kalmış bir form varken sekmenin uyutulmasını engellemek.
(() => {
  const touched = new Set();
  let dirty = false;
  const filled = (el) => ((el.isContentEditable ? el.textContent : el.value) || "").trim() !== "";
  const check = () => {
    for (const el of touched) if (!el.isConnected || !filled(el)) touched.delete(el);
    if (touched.size > 0 === dirty) return;
    dirty = !dirty;
    window.webkit.messageHandlers.tuy.postMessage(dirty ? "kirli" : "temiz");
  };
  document.addEventListener("input", (event) => {
    const el = event.composedPath()[0];
    if (!event.isTrusted || !el || el.type === "search" || el.role === "searchbox") return;
    touched.add(el);
    check();
  }, true);
  document.addEventListener("submit", () => { touched.clear(); check(); }, true);
  // Sayfa kutuyu kendisi boşaltmış olabilir (gönderilen sohbet mesajı gibi)
  document.addEventListener("visibilitychange", check);
})();
