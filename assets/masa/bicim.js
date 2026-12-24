// Bir değeri konsoldaki gibi tek metne çevirir. Alıcıları (getter) çalıştırmaz, sayfayı değiştirmez.
((deger, derin = 0) => {
  const bicim = (deger, derin) => {
    const tur = typeof deger;
    if (tur === "string") return derin ? JSON.stringify(deger.length > 300 ? deger.slice(0, 300) + "…" : deger) : deger.slice(0, 8000);
    if (deger === null || (tur !== "object" && tur !== "function")) return tur === "bigint" ? deger + "n" : Object.is(deger, -0) ? "-0" : String(deger);
    try {
      if (tur === "function") return `ƒ ${deger.name || ""}()`;
      if (deger instanceof Error) return derin || !deger.stack ? `${deger.name}: ${deger.message}` : `${deger.name}: ${deger.message}\n${deger.stack}`.slice(0, 8000);
      if (deger instanceof Element) return derin ? `<${deger.localName}>` : deger.outerHTML.slice(0, 500);
      if (deger instanceof Date || deger instanceof RegExp) return String(deger);
      const ad = Object.getPrototypeOf(deger)?.constructor?.name || "";
      const liste = (parcalar, adet) => parcalar.join(", ") + (adet > parcalar.length ? ", …" : "");
      if (Array.isArray(deger) || (ArrayBuffer.isView(deger) && deger.length !== undefined)) {
        const bas = ad === "Array" ? "" : `${ad}(${deger.length}) `;
        return derin > 2 ? `Array(${deger.length})` : `${bas}[${liste(Array.from(deger.slice(0, 100), (d) => bicim(d, derin + 1)), deger.length)}]`;
      }
      if (derin > 2) return ad || "Object";
      if (deger instanceof Map) return `Map(${deger.size}) {${liste([...deger].slice(0, 50).map(([a, d]) => bicim(a, derin + 1) + " => " + bicim(d, derin + 1)), deger.size)}}`;
      if (deger instanceof Set) return `Set(${deger.size}) {${liste([...deger].slice(0, 50).map((d) => bicim(d, derin + 1)), deger.size)}}`;
      const adlar = Object.keys(deger);
      const parcalar = adlar.slice(0, 50).map((alan) => {
        const tanim = Object.getOwnPropertyDescriptor(deger, alan);
        return `${alan}: ${tanim && "value" in tanim ? bicim(tanim.value, derin + 1) : "(…)"}`;
      });
      return `${ad && ad !== "Object" ? ad + " " : ""}{${liste(parcalar, adlar.length)}}`;
    } catch {
      return "[okunamadı]";
    }
  };
  return bicim(deger, derin);
})
