// fetch ve XMLHttpRequest isteklerine, kuralı varsa ağa çıkmadan yanıt verir. Yalnızca sahte yanıt tanımlıyken eklenir.
// Açık sayfada yeniden çalışınca kuralları yeniler.
((yeni) => {
  const isaret = Symbol.for("tuy.sahte");
  if (window.fetch?.[isaret]) return window.fetch[isaret](yeni);
  if (!yeni.length || !window.fetch) return;
  let kurallar;
  const kur = (liste) => {
    // "*" her şeyle eşleşir
    kurallar = liste.map((k) => ({ ...k, desen: new RegExp("^" + k.adres.split("*").map((p) => p.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join(".*") + "$") }));
  };
  kur(yeni);
  const kapi = window.ipc || window.webkit?.messageHandlers?.ipc;
  const bul = (yontem, adres) => {
    let tam;
    try {
      tam = new URL(adres, document.baseURI);
    } catch {
      return;
    }
    tam.hash = "";
    yontem = String(yontem).toUpperCase();
    const kural = kurallar.find((k) => k.yontem === yontem && k.desen.test(tam.href));
    return kural && { ...kural, yontem, tam: tam.href };
  };
  const bildir = (k) => kapi?.postMessage("sahte:" + JSON.stringify([k.yontem, k.tam, k.durum, new Blob([k.govde]).size, k.gecikme]));

  const asilFetch = window.fetch;
  const fetch = async function fetch(girdi, secenek) {
    const istek = girdi instanceof Request ? girdi : null;
    const k = !secenek?.[isaret] && bul(secenek?.method || istek?.method || "GET", istek ? istek.url : String(girdi));
    if (!k) return asilFetch.apply(this, arguments);
    const iptal = secenek?.signal || istek?.signal;
    iptal?.throwIfAborted();
    await new Promise((tamam, hata) => {
      const sayac = setTimeout(tamam, k.gecikme);
      iptal?.addEventListener("abort", () => (clearTimeout(sayac), hata(iptal.reason)), { once: true });
    });
    bildir(k);
    const yanit = new Response([204, 205, 304].includes(k.durum) ? null : k.govde, { status: k.durum, headers: { "content-type": k.tur } });
    Object.defineProperty(yanit, "url", { value: k.tam });
    return yanit;
  };
  fetch[isaret] = kur;
  window.fetch = fetch;

  const X = XMLHttpRequest.prototype;
  const { open, send, abort } = X;
  const acilan = new WeakMap();
  const alanlar = ["readyState", "status", "responseURL", "response", "responseText", "getResponseHeader", "getAllResponseHeaders", "abort"];
  X.open = function (yontem, adres, eszamansiz = true) {
    clearTimeout(acilan.get(this)?.sayac);
    acilan.set(this, { yontem, adres, eszamansiz });
    for (const ad of alanlar) delete this[ad];
    return open.apply(this, arguments.length < 3 ? [yontem, adres, true] : arguments);
  };
  X.send = function () {
    const kayit = acilan.get(this);
    const k = kayit && bul(kayit.yontem, kayit.adres);
    if (!k) return send.apply(this, arguments);
    const koy = (ad, value) => Object.defineProperty(this, ad, { configurable: true, value });
    const olay = (ad, sinif = ProgressEvent) => this.dispatchEvent(new sinif(ad, sinif === ProgressEvent ? { loaded: k.govde.length, total: k.govde.length, lengthComputable: true } : {}));
    const bitir = () => {
      bildir(k);
      const cevir = { json: () => JSON.parse(k.govde), blob: () => new Blob([k.govde], { type: k.tur }), arraybuffer: () => new TextEncoder().encode(k.govde).buffer };
      let govde = k.govde;
      try {
        govde = cevir[this.responseType]?.() ?? govde;
      } catch {
        govde = null; // tarayıcı da bozuk JSON'da böyle yapar
      }
      koy("readyState", 4);
      koy("status", k.durum);
      koy("responseURL", k.tam);
      koy("response", govde);
      if (!this.responseType || this.responseType === "text") koy("responseText", k.govde);
      koy("getResponseHeader", (ad) => (String(ad).toLowerCase() === "content-type" ? k.tur : null));
      koy("getAllResponseHeaders", () => `content-type: ${k.tur}\r\n`);
      olay("readystatechange", Event);
      olay("load");
      olay("loadend");
    };
    if (!kayit.eszamansiz) return bitir();
    kayit.sayac = setTimeout(bitir, k.gecikme);
    koy("abort", () => {
      clearTimeout(kayit.sayac);
      delete this.abort;
      olay("abort");
      olay("loadend");
      abort.call(this);
    });
  };
})(/*KURALLAR*/);
