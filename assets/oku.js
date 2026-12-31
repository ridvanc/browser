// Okuma görünümü: sayfadaki en dolu metin bloğunu bırakır, gerisini atar. Yenileyince eski haline döner.
(() => {
  let best = null, most = 0;
  for (const el of document.querySelectorAll("article, main, [role=main], .markdown-body, #content, .post, .content")) {
    const links = [...el.querySelectorAll("a")].reduce((n, a) => n + a.textContent.length, 0);
    const score = el.textContent.length - 2 * links;
    if (score > most) [best, most] = [el, score];
  }
  if (!best || most < 200) return false;
  const copy = best.cloneNode(true);
  copy.querySelectorAll("script, style, link, iframe, nav, aside, form, button, noscript, [hidden], [aria-hidden=true]").forEach((el) => el.remove());
  copy.querySelectorAll("*").forEach((el) => { el.removeAttribute("style"); el.removeAttribute("class"); });
  const css = `:root{color-scheme:light dark}
    body{max-width:44em;margin:40px auto;padding:0 20px;font:18px/1.65 Georgia,serif;background:Canvas;color:CanvasText}
    img,video,table{max-width:100%;height:auto} pre{overflow:auto;padding:12px 14px;border-radius:8px;background:color-mix(in srgb,CanvasText 8%,Canvas)}
    pre,code{font:14px/1.5 ui-monospace,monospace} a{color:LinkText} h1,h2,h3{line-height:1.25;font-family:system-ui,sans-serif}`;
  document.head.replaceChildren();
  try {
    // Sayfanın güvenlik kuralı (CSP) <style> etiketini engelleyebilir, bunu engellemez
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    document.adoptedStyleSheets = [sheet];
  } catch (error) { document.head.append(Object.assign(document.createElement("style"), { textContent: css })); }
  document.body.replaceChildren(copy);
  document.documentElement.removeAttribute("class");
  document.body.removeAttribute("class");
  scrollTo(0, 0);
  return true;
})();
