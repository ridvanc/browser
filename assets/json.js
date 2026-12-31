// JSON yanıtlarını katlanabilir, renkli ağaca çevirir. Çok büyük dosyada metin olarak bırakır.
(() => {
  if (!/^(application|text)\/([\w.-]+\+)?json$/.test(document.contentType)) return;
  // JSON her zaman UTF-8'dir; sunucu bunu yazmadıysa WebKit harfleri Latin-1 sanıp bozar
  const repair = (text) => {
    if (document.characterSet === "UTF-8" || !/[^\0-\x7f]/.test(text)) return text;
    try {
      const high = new TextDecoder(document.characterSet).decode(Uint8Array.from({ length: 128 }, (_, i) => i + 128));
      const bytes = Uint8Array.from(text, (ch) => (ch < "\x80" ? ch.charCodeAt(0) : high.indexOf(ch) + 128));
      return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } catch (error) { return text; }
  };
  const raw = repair((document.querySelector("body > pre") || document.body || document).textContent || "");
  if (!raw.trim() || raw.length > 5e6) return;
  // JavaScript 12345678901234567890'ı ve 10.50'yi değiştirir: böyle sayılar yazıldığı gibi tutulur
  class Exact { constructor(text) { this.text = text; } }
  const keep = (key, value, context) => (typeof value === "number" && context?.source && context.source !== String(value) ? new Exact(context.source) : value);
  let data;
  try { data = JSON.parse(raw, keep); } catch (error) { return; }

  const el = (tag, cls, text) => {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text !== undefined) node.textContent = text;
    return node;
  };
  const leaf = (value) => {
    if (value instanceof Exact) return el("span", "number", value.text);
    const kind = value === null ? "null" : typeof value;
    const node = el("span", kind, JSON.stringify(value));
    if (kind === "string" && /^https?:\/\/\S+$/.test(value)) {
      const link = el("a", "string", JSON.stringify(value));
      link.href = value;
      return link;
    }
    return node;
  };
  // Çocuklar ancak açılınca oluşturulur; büyük yanıtlar böylece az yer tutar.
  const tree = (key, value, open) => {
    const label = () => (key === null ? [] : [el("span", "key", key), ": "]);
    if (value === null || typeof value !== "object" || value instanceof Exact) {
      const row = el("div", "row");
      row.append(...label(), leaf(value));
      return row;
    }
    const list = Array.isArray(value);
    const keys = Object.keys(value);
    const node = el("details");
    const head = el("summary");
    head.append(...label(), el("span", "size", list ? `[${keys.length}]` : `{${keys.length}}`));
    node.append(head);
    let filled = false;
    const fill = () => {
      if (filled || !node.open) return;
      filled = true;
      let next = 0;
      const more = () => {
        for (const end = Math.min(next + 500, keys.length); next < end; next++) {
          node.append(tree(keys[next], value[keys[next]], false));
        }
        if (next < keys.length) {
          const button = el("button", "", `${keys.length - next} öğe daha`);
          button.onclick = () => { button.remove(); more(); };
          node.append(button);
        }
      };
      more();
    };
    node.addEventListener("toggle", fill);
    node.open = open;
    fill();
    return node;
  };

  const css = `
    :root { color-scheme: light dark; }
    body { font: 13px/1.6 ui-monospace, monospace; margin: 12px 16px; }
    details > details, details > .row { margin-left: 18px; }
    summary { cursor: pointer; } .row { padding-left: 14px; overflow-wrap: anywhere; }
    .key { color: light-dark(#7a3e9d, #c792ea); } .string { color: light-dark(#2a7d3f, #a5d6a7); }
    .number { color: light-dark(#0b62c4, #82aaff); } .boolean, .null { color: light-dark(#b3541e, #f78c6c); }
    .size { opacity: .6; } nav { margin-bottom: 8px; } pre { white-space: pre-wrap; }`;
  const nav = el("nav");
  const view = el("main");
  const show = (pretty) => view.replaceChildren(pretty ? tree(null, data, true) : el("pre", "", raw));
  for (const [name, pretty] of [["Ağaç", true], ["Ham", false]]) {
    const button = el("button", "", name);
    button.onclick = () => show(pretty);
    nav.append(button, " ");
  }
  document.head.replaceChildren();
  try {
    // Sayfanın güvenlik kuralı (CSP) <style> etiketini engelleyebilir, bunu engellemez
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    document.adoptedStyleSheets = [sheet];
  } catch (error) { document.head.append(el("style", "", css)); }
  document.body.replaceChildren(nav, view);
  show(true);
})();
