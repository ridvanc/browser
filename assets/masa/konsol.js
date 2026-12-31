// macOS'te konsolu dinler; yalnızca konsol paneli açıkken eklenir, kapanınca kendini geri alır.
// Windows'ta gerekmez: orada kayıtlar DevTools protokolünden gelir.
(() => {
  const isaret = Symbol.for("tuy.konsol");
  const kapi = window.webkit?.messageHandlers?.ipc;
  if (!kapi || console[isaret]) return;
  const bicim = /*BICIM*/;
  let saniye = 0, adet = 0;
  const yolla = (tur, metin, kaynak = "") => {
    // Döngüde yazan sayfa tarayıcıyı boğmasın
    const simdi = Math.floor(performance.now() / 1000);
    if (simdi !== saniye) [saniye, adet] = [simdi, 0];
    if (++adet > 300) return;
    if (adet === 300) [tur, metin, kaynak] = ["warn", "Çok hızlı yazıyor: bu saniyedeki öteki satırlar atlandı", ""];
    kapi.postMessage("konsol:" + JSON.stringify([tur, metin.slice(0, 8000), kaynak]));
  };
  const yer = (yigin) => {
    const eslesen = /((?:https?|file):\/\/\S+?):(\d+)(?::\d+)?$/m.exec(yigin || "");
    return eslesen ? `${eslesen[1]}:${eslesen[2]}` : "";
  };
  const birlestir = (degerler) => {
    const kalan = [...degerler];
    if (typeof kalan[0] === "string" && /%[sdifoOc]/.test(kalan[0])) {
      const bas = kalan.shift().replace(/%([sdifoOc%])/g, (tam, t) => {
        if (t === "%") return "%";
        if (!kalan.length) return tam;
        const deger = kalan.shift();
        return t === "c" ? "" : t === "d" || t === "i" ? String(Math.trunc(Number(deger))) : t === "f" ? String(Number(deger)) : bicim(deger);
      });
      kalan.unshift(bas);
    }
    return kalan.map((deger) => bicim(deger)).join(" ");
  };

  const eski = {};
  const sar = (ad, is) => {
    const asil = console[ad];
    if (typeof asil !== "function") return;
    eski[ad] = asil;
    console[ad] = function (...degerler) {
      asil.apply(console, degerler);
      try {
        is(degerler, yer(new Error().stack));
      } catch {}
    };
  };
  for (const [ad, tur] of [["log", "log"], ["info", "info"], ["warn", "warn"], ["error", "error"], ["debug", "debug"], ["dir", "log"], ["table", "log"], ["trace", "log"], ["group", "log"], ["groupCollapsed", "log"]])
    sar(ad, (degerler, kaynak) => yolla(tur, birlestir(degerler), kaynak));
  sar("assert", ([kosul, ...kalan], kaynak) => kosul || yolla("error", "Doğrulama tutmadı: " + birlestir(kalan), kaynak));
  sar("clear", () => yolla("temizle", ""));

  const hata = (olay) => {
    if (olay instanceof ErrorEvent) {
      const ayrinti = olay.error instanceof Error ? bicim(olay.error) : olay.message;
      yolla("error", "Yakalanmamış " + ayrinti, olay.filename ? `${olay.filename}:${olay.lineno}` : "");
    } else if (olay.target !== window && (olay.target?.src || olay.target?.href)) {
      yolla("error", "Yüklenemedi: " + (olay.target.src || olay.target.href));
    }
  };
  const soz = (olay) => yolla("error", "Yakalanmamış söz (promise): " + bicim(olay.reason), yer(olay.reason?.stack));
  // Konsola yazılanın türüne bakarken engellenen bizim denememizdi (bkz. console::kind)
  const deneme = Symbol.for("tuy-deneme");
  const kural = (olay) => {
    if (olay.blockedURI === "eval" && document[deneme]) return void delete document[deneme];
    yolla("error", `Güvenlik kuralı (CSP) engelledi: ${olay.blockedURI} (${olay.violatedDirective})`, olay.sourceFile ? `${olay.sourceFile}:${olay.lineNumber}` : "");
  };
  addEventListener("error", hata, true);
  addEventListener("unhandledrejection", soz);
  document.addEventListener("securitypolicyviolation", kural);

  Object.defineProperty(console, isaret, {
    configurable: true,
    value: () => {
      Object.assign(console, eski);
      delete console[isaret];
      removeEventListener("error", hata, true);
      removeEventListener("unhandledrejection", soz);
      document.removeEventListener("securitypolicyviolation", kural);
    },
  });
})();
