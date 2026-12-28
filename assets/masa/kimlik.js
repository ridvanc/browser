// Kimlik: sayfanın gördüğü cihaz, dil, saat dilimi ve çizim izi. Sayfanın kendi betiklerinden önce,
// bütün çerçevelerde çalışır. Aynı kimlik aynı sitede hep aynı değeri verir, başka sitede başkasını.
(() => {
  const { cihaz, tohum, dil, diller, saat } = /*KIMLIK*/;
  const cagir = Reflect.apply;
  /** İşlevin yerine geçer; `Proxy` olduğu için adı, uzunluğu ve metni ("[native code]") bozulmaz */
  const sar = (nesne, ad, apply) => {
    const tanim = nesne && Object.getOwnPropertyDescriptor(nesne, ad);
    if (typeof tanim?.value === "function") Object.defineProperty(nesne, ad, { ...tanim, value: new Proxy(tanim.value, { apply }) });
  };
  /** Özelliğin değerini değiştirir. Asıl işlev yine çağrılır: yanlış nesnede kullanılırsa hata versin */
  const deger = (nesne, ad, oku) => {
    const tanim = nesne && Object.getOwnPropertyDescriptor(nesne, ad);
    if (tanim?.get) Object.defineProperty(nesne, ad, { ...tanim, get: new Proxy(tanim.get, { apply: (asil, bu, a) => (cagir(asil, bu, a), oku(bu)) }) });
  };
  const N = Navigator.prototype;
  /** `undefined`: bu tarayıcıda böyle bir özellik yoktur */
  const gezgin = (ad, yeni) => {
    if (navigator[ad] === yeni) return;
    if (yeni === undefined) delete N[ad];
    else if (ad in N) deger(N, ad, () => yeni);
    else Object.defineProperty(N, ad, { ...Object.getOwnPropertyDescriptor({ get [ad]() { return yeni; } }, ad), enumerable: true });
  };

  if (cihaz) {
    gezgin("userAgent", cihaz.ajan);
    gezgin("appVersion", cihaz.surum);
    gezgin("platform", cihaz.platform);
    gezgin("vendor", cihaz.uretici);
    gezgin("productSub", cihaz.firefox ? "20100101" : "20030107");
    gezgin("oscpu", cihaz.firefox ? cihaz.platform : undefined);
    gezgin("hardwareConcurrency", cihaz.cekirdek);
    gezgin("maxTouchPoints", cihaz.telefon ? 5 : 0);
    gezgin("deviceMemory", (isSecureContext && cihaz.bellek) || undefined);
    const { ipucu } = cihaz;
    if (!ipucu || !isSecureContext) gezgin("userAgentData", undefined);
    else if (navigator.userAgentData?.platform !== ipucu.platform || !navigator.userAgentData.brands.some((b) => b.brand === "Google Chrome")) {
      const temel = { brands: ipucu.brands, mobile: ipucu.mobile, platform: ipucu.platform };
      class NavigatorUAData {
        get brands() { return temel.brands.map((b) => ({ ...b })); }
        get mobile() { return temel.mobile; }
        get platform() { return temel.platform; }
        getHighEntropyValues(istenen) {
          const ek = [...istenen].filter((ad) => ad in ipucu).map((ad) => [ad, ipucu[ad]]);
          return Promise.resolve({ ...this.toJSON(), ...Object.fromEntries(ek) });
        }
        toJSON() { return { brands: this.brands, mobile: this.mobile, platform: this.platform }; }
        get [Symbol.toStringTag]() { return "NavigatorUAData"; }
      }
      gezgin("userAgentData", new NavigatorUAData());
    }

    // Pencere sonradan büyütülürse ekrandan büyük görünmesin. Ekranı kaplayan pencerenin çerçevesi birkaç piksel taşar
    const [en, boy, cubuk] = cihaz.ekran;
    const sigdir = (ekran, pencere) => (cihaz.telefon || pencere <= ekran + 20 ? ekran : pencere);
    const genislik = () => sigdir(en, outerWidth);
    const yukseklik = () => sigdir(boy, outerHeight + cubuk);
    deger(Screen.prototype, "width", genislik);
    deger(Screen.prototype, "availWidth", genislik);
    deger(Screen.prototype, "height", yukseklik);
    deger(Screen.prototype, "availHeight", () => yukseklik() - cubuk);
    deger(Screen.prototype, "availLeft", () => 0);
    deger(Screen.prototype, "availTop", () => 0);
    if (cihaz.telefon && !("ontouchstart" in window)) window.ontouchstart = null;

    // VENDOR, RENDERER, UNMASKED_VENDOR_WEBGL, UNMASKED_RENDERER_WEBGL
    const ekranKarti = { 7936: cihaz.gl[0], 7937: cihaz.gl[1], 37445: cihaz.kart[0], 37446: cihaz.kart[1] };
    for (const tur of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) {
      sar(tur?.prototype, "getParameter", (asil, bu, a) => {
        const gercek = cagir(asil, bu, a);
        return (gercek && ekranKarti[a[0]]) || gercek;
      });
    }

    // --- Çizim ve ses izi ---
    const ust = location.ancestorOrigins?.length ? location.ancestorOrigins[location.ancestorOrigins.length - 1] : location.origin;
    const parca = ust.replace(/^\w+:\/\/|:\d+$/g, "").split(".");
    const site = /^\d+$/.test(parca.at(-1)) ? parca.join(".") : parca.slice(parca.at(-2)?.length <= 3 ? -3 : -2).join(".");
    const karistir = (a, b) => {
      let h = Math.imul(a ^ b, 0x9e3779b1);
      h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
      return (h ^ (h >>> 13)) >>> 0;
    };
    let anahtar = tohum >>> 0;
    for (const harf of site) anahtar = karistir(anahtar, harf.codePointAt(0));

    const EN_COK = 600000; // daha büyüğü çizim programıdır, iz ölçümü değil: dokunulmaz, bekletilmez
    /** Yalnızca kenar noktalarının bir bölümü, bir renk basamağı oynar: düz boyanmış yer olduğu gibi kalır */
    const oynat = (d, w, h, sol = 0, ustten = 0) => {
      const n = new Uint32Array(d.buffer, d.byteOffset, w * h);
      for (let y = 0, i = 0; y < h; y++) {
        let onceki = n[i];
        for (let x = 0; x < w; x++, i++) {
          const renk = n[i];
          if (renk !== onceki && renk >>> 24) {
            const z = karistir(karistir(anahtar, renk), ((ustten + y) << 16) ^ (sol + x));
            if (!(z & 3)) d[i * 4 + ((z >>> 2) % 3)] ^= 1;
          }
          onceki = renk;
        }
      }
    };
    const getImageData = window.CanvasRenderingContext2D?.prototype.getImageData;
    const kopya = (tuval) => {
      const { width: w, height: h } = tuval;
      if (!(w * h) || w * h > EN_COK) return null;
      try {
        const yeni = Object.assign(document.createElement("canvas"), { width: w, height: h });
        const kalem = yeni.getContext("2d", { willReadFrequently: true });
        kalem.drawImage(tuval, 0, 0);
        const resim = cagir(getImageData, kalem, [0, 0, w, h]);
        oynat(resim.data, w, h);
        kalem.putImageData(resim, 0, 0);
        return yeni;
      } catch {
        return null; // başka sitenin resmi çizilmiş: asıl işlev de aynı hatayı verecek
      }
    };
    for (const ad of ["toDataURL", "toBlob"]) sar(HTMLCanvasElement.prototype, ad, (asil, bu, a) => cagir(asil, (bu instanceof HTMLCanvasElement && kopya(bu)) || bu, a));
    sar(window.OffscreenCanvas?.prototype, "convertToBlob", (asil, bu, a) => {
      const tuval = bu instanceof OffscreenCanvas && kopya(bu);
      if (!tuval) return cagir(asil, bu, a);
      const yeni = new OffscreenCanvas(tuval.width, tuval.height);
      yeni.getContext("2d").drawImage(tuval, 0, 0);
      return cagir(asil, yeni, a);
    });
    for (const tur of [window.CanvasRenderingContext2D, window.OffscreenCanvasRenderingContext2D]) {
      sar(tur?.prototype, "getImageData", (asil, bu, a) => {
        const resim = cagir(asil, bu, a);
        const { data, width, height } = resim;
        if (data instanceof Uint8ClampedArray && width * height <= EN_COK) oynat(data, width, height, a[0] | 0, a[1] | 0);
        return resim;
      });
    }
    for (const tur of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) {
      sar(tur?.prototype, "readPixels", (asil, bu, a) => {
        cagir(asil, bu, a);
        const [, , w, h, , , d] = a;
        if (d instanceof Uint8Array && !(d.byteOffset & 3) && w * h * 4 <= d.length && w * h <= EN_COK) oynat(d, w, h);
      });
    }

    const oynanan = new WeakMap(); // ses: her kanal bir kez, duyulmayacak kadar
    const kanal = window.AudioBuffer?.prototype.getChannelData;
    const sesiOynat = (ses, no) => {
      const d = cagir(kanal, ses, [no]);
      const biten = oynanan.get(ses) ?? new Set();
      if (biten.has(no) || d.length > EN_COK) return d;
      oynanan.set(ses, biten.add(no));
      for (let i = 0; i < d.length; i++) if (d[i]) d[i] *= 1 + ((karistir(anahtar, i) & 1023) - 512) * 1e-8;
      return d;
    };
    sar(window.AudioBuffer?.prototype, "getChannelData", (asil, bu, a) => (bu instanceof AudioBuffer && a[0] < bu.numberOfChannels ? sesiOynat(bu, a[0] | 0) : cagir(asil, bu, a)));
    sar(window.AudioBuffer?.prototype, "copyFromChannel", (asil, bu, a) => {
      if (bu instanceof AudioBuffer && a[1] < bu.numberOfChannels) sesiOynat(bu, a[1] | 0);
      return cagir(asil, bu, a);
    });
    sar(window.AnalyserNode?.prototype, "getFloatFrequencyData", (asil, bu, a) => {
      cagir(asil, bu, a);
      for (let i = 0; i < a[0].length; i++) a[0][i] += ((karistir(anahtar, i) & 1023) - 512) * 1e-5;
    });
  }

  // --- Dil ---
  if (dil) {
    const liste = Object.freeze([...diller]);
    if (String(navigator.languages) !== String(liste)) deger(N, "languages", () => liste);
    if (navigator.language !== dil) deger(N, "language", () => dil);
    for (const [nesne, ad, sira] of [
      [Number.prototype, "toLocaleString", 0], [window.BigInt?.prototype, "toLocaleString", 0], [String.prototype, "localeCompare", 1],
      [String.prototype, "toLocaleUpperCase", 0], [String.prototype, "toLocaleLowerCase", 0],
    ]) {
      sar(nesne, ad, (asil, bu, a) => {
        if (a[sira] === undefined) a[sira] = dil;
        return cagir(asil, bu, a);
      });
    }
  }

  // --- Saat dilimi ---
  const { DateTimeFormat } = Intl;
  /** Dili ya da saat dilimi yazılmamış çağrıya kimliğinkini ekler */
  const tamamla = ([yer, secenek, ...kalan], dilimli) => {
    if (dilimli && saat && secenek?.timeZone === undefined) {
      secenek = Object.create(secenek === undefined ? null : Object(secenek));
      Object.defineProperty(secenek, "timeZone", { value: saat, enumerable: true });
    }
    return [yer === undefined && dil ? dil : yer, secenek, ...kalan];
  };
  if (dil || saat) {
    for (const ad of ["DateTimeFormat", "NumberFormat", "Collator", "PluralRules", "RelativeTimeFormat", "ListFormat", "Segmenter", "DurationFormat"]) {
      const Asil = Intl[ad];
      if (!Asil || (ad !== "DateTimeFormat" && !dil)) continue;
      const dilimli = ad === "DateTimeFormat";
      const vekil = new Proxy(Asil, {
        apply: (_, bu, a) => cagir(Asil, bu, tamamla(a, dilimli)),
        construct: (_, a, yeni) => Reflect.construct(Asil, tamamla(a, dilimli), yeni),
      });
      Object.defineProperty(Intl, ad, { ...Object.getOwnPropertyDescriptor(Intl, ad), value: vekil });
      Object.defineProperty(Asil.prototype, "constructor", { value: vekil, writable: true, configurable: true });
    }
    for (const ad of ["toLocaleString", "toLocaleDateString", "toLocaleTimeString"]) sar(Date.prototype, ad, (asil, bu, a) => cagir(asil, bu, tamamla(a, true)));
  }
  if (!saat || new DateTimeFormat().resolvedOptions().timeZone === saat) return;

  const AsilDate = Date;
  const P = Date.prototype;
  const ilk = Object.fromEntries(Object.getOwnPropertyNames(P).map((ad) => [ad, P[ad]]));
  const an = (d) => cagir(ilk.getTime, d, []);
  const olcer = new DateTimeFormat("en-US", { timeZone: saat, timeZoneName: "longOffset" });
  const bilinen = new Map(); // fark en çok 15 dakikada bir değişir
  /** O anda saat dilimiyle UTC arasındaki fark, ms */
  const fark = (t) => {
    if (!(Math.abs(t) <= 8.64e15)) return NaN;
    const dilim = Math.floor(t / 900000);
    let f = bilinen.get(dilim);
    if (f === undefined) {
      const [, isaret, sa, dk = 0, sn = 0] = olcer.format(t).match(/GMT([+-])(\d+):?(\d+)?:?(\d+)?/) ?? [0, "+", 0];
      f = (isaret === "-" ? -1 : 1) * (sa * 3600 + dk * 60 + +sn) * 1000;
      if (bilinen.size > 2000) bilinen.clear();
      bilinen.set(dilim, f);
    }
    return f;
  };
  /** Yerel saatten ana. İleri alınırken atlanan saat de, geri alınırken iki kez yaşanan saat de önceki farkla okunur */
  const coz = (yerel) => {
    const [once, sonra] = [fark(yerel - 864e5), fark(yerel + 864e5)];
    return yerel - (fark(yerel - once) !== once && fark(yerel - sonra) === sonra ? sonra : once);
  };
  const kaydir = (d) => new AsilDate(an(d) + fark(an(d)));

  for (const ad of ["FullYear", "Month", "Date", "Day", "Hours", "Minutes", "Seconds", "Milliseconds"]) {
    const [oku, yaz] = [ilk["getUTC" + ad], ilk["setUTC" + ad]];
    sar(P, "get" + ad, (_, bu) => cagir(oku, kaydir(bu), []));
    if (yaz) {
      sar(P, "set" + ad, (_, bu, a) => {
        const yerel = ad === "FullYear" && isNaN(an(bu)) ? new AsilDate(0) : kaydir(bu);
        return cagir(ilk.setTime, bu, [coz(cagir(yaz, yerel, a))]);
      });
    }
  }
  sar(P, "getYear", (_, bu) => bu.getFullYear() - 1900);
  sar(P, "getTimezoneOffset", (_, bu) => fark(an(bu)) / -60000 + 0);
  const iki = (n) => String(n).padStart(2, "0");
  const gunu = (d) => cagir(ilk.toUTCString, kaydir(d), []).replace(/^(\w+), (\d+) (\w+) (-?\d+).*/, "$1 $3 $2 $4");
  const saati = (d) => {
    const dk = Math.abs(d.getTimezoneOffset());
    const ad = new DateTimeFormat(dil || undefined, { timeZone: saat, timeZoneName: "long" }).formatToParts(d).find((p) => p.type === "timeZoneName").value;
    const im = d.getTimezoneOffset() > 0 ? "-" : "+";
    return `${iki(d.getHours())}:${iki(d.getMinutes())}:${iki(d.getSeconds())} GMT${im}${iki((dk / 60) | 0)}${iki(dk % 60)} (${ad})`;
  };
  const yaz = (d, ...parcalar) => (isNaN(an(d)) ? "Invalid Date" : parcalar.map((parcasi) => parcasi(d)).join(" "));
  sar(P, "toString", (_, bu) => yaz(bu, gunu, saati));
  sar(P, "toDateString", (_, bu) => yaz(bu, gunu));
  sar(P, "toTimeString", (_, bu) => yaz(bu, saati));

  const KESIN = /(?:Z|[+-]\d{2}:?\d{2}|GMT|UTC?|[ECMP][SD]T)\s*(?:\([^)]*\)\s*)?$|^\s*[+-]?\d{4,6}(?:-\d\d){0,2}\s*$/i;
  const { parse } = AsilDate;
  /** Dilimi yazılmamış metin yerel saattir */
  const metin = (yazi) => {
    const t = parse(yazi);
    if (isNaN(t) || KESIN.test(yazi)) return t;
    const yerel = parse(yazi + (/^\s*[+-]?\d{4,6}-\d\d-\d\dT/.test(yazi) ? "Z" : " UTC"));
    return isNaN(yerel) ? t : coz(yerel);
  };
  sar(AsilDate, "parse", (_, bu, [yazi]) => metin(String(yazi)));
  const SahteDate = new Proxy(AsilDate, {
    apply: () => new AsilDate().toString(),
    construct(_, a, yeni) {
      if (a.length > 1) a = [coz(AsilDate.UTC(...a))];
      else if (a.length) {
        let deger = a[0];
        if (!(deger instanceof AsilDate) && typeof deger === "object" && deger) deger = deger[Symbol.toPrimitive]?.("default") ?? deger.valueOf();
        a = [typeof deger === "string" ? metin(deger) : deger];
      }
      return Reflect.construct(AsilDate, a, yeni);
    },
  });
  Object.defineProperty(window, "Date", { value: SahteDate, writable: true, configurable: true });
  Object.defineProperty(P, "constructor", { value: SahteDate, writable: true, configurable: true });

  const simdi = window.Temporal?.Now;
  sar(simdi, "timeZoneId", () => saat);
  for (const ad of ["zonedDateTimeISO", "plainDateTimeISO", "plainDateISO", "plainTimeISO"]) sar(simdi, ad, (asil, bu, a) => cagir(asil, bu, [a[0] === undefined ? saat : a[0]]));
})();
