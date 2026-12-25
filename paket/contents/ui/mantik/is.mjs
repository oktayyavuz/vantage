// Yöneticinin gönderdiği iş ("Oynat" ayarı) denetlenip oynatıcının kullandığı biçime çevrilir.
const VIDEO = ["mp4", "m4v", "mkv", "webm", "mov", "avi", "ogv", "mpg", "mpeg", "ts", "wmv", "flv"];
const HAREKETLI = ["gif", "apng", "webp"];
const DURAGAN = ["png", "jpg", "jpeg", "bmp", "svg", "svgz", "jxl", "heic", "heif", "avif", "tif", "tiff"];
export const VARSAYILAN = { id: "", ad: "", yol: "", tur: "video", w: 0, h: 0, doldurma: "doldur", kx: 50, ky: 50, hiz: 100, ses: 0, karartma: 0, yumusak: true };

export function uzanti(ad) { const m = /\.([a-z0-9]+)(?:[?#].*)?$/i.exec(String(ad || "")); return m ? m[1].toLowerCase() : ""; }
export function tur(ad) { const u = uzanti(ad); return VIDEO.includes(u) ? "video" : HAREKETLI.includes(u) ? "hareketli" : DURAGAN.includes(u) ? "gorsel" : ""; }
/** Düz yol da file:// adresi de kabul edilir; boşluk ve Türkçe harfler bozulmaz. */
export function adres(yol) {
  yol = String(yol || "").trim();
  if (!yol || /^[a-z]+:\/\//i.test(yol)) return yol;
  return "file://" + yol.split("/").map(encodeURIComponent).join("/");
}
/** Kitaplıktaki dosyanın küçük kapağı (medya/<id>.mp4 → onizleme/<id>.jpg); kitaplıkta değilse boş. */
export function kapak(o) {
  const m = /^(.*)\/medya\/([^/]+)\.[^./]+$/.exec(o?.yol ?? "");
  return m && o.id && m[2] === o.id ? adres(m[1] + "/onizleme/" + o.id + ".jpg") : "";
}
const sayi = (v, az, cok, yoksa) => typeof v === "number" && isFinite(v) ? Math.min(cok, Math.max(az, v)) : yoksa;

export function tekOge(yol, ek) { return { s: 2, liste: "", degisim: "yok", dakika: 30, karisik: false, bas: 0, sessiz: false, ogeler: [Object.assign({}, VARSAYILAN, { yol, tur: tur(yol) }, ek)] }; }

/** Oynayacak bir şey yoksa ya da ayar bozuksa null. */
export function coz(oynat) {
  if (oynat) {
    try {
      const o = JSON.parse(oynat);
      const l = (Array.isArray(o.ogeler) ? o.ogeler : []).filter(x => x && typeof x.yol === "string" && x.yol).map(x => {
        const v = Object.assign({}, VARSAYILAN, x);
        v.hiz = sayi(v.hiz, 25, 200, 100); v.ses = o.sessiz ? 0 : sayi(v.ses, 0, 100, 0); v.karartma = sayi(v.karartma, 0, 80, 0);
        v.kx = sayi(v.kx, 0, 100, 50); v.ky = sayi(v.ky, 0, 100, 50);
        return v;
      });
      if (l.length) return { liste: String(o.liste || ""), degisim: String(o.degisim || "yok"), dakika: sayi(o.dakika, 1, 1440, 30), karisik: Boolean(o.karisik), bas: sayi(o.bas, 0, 1e15, 0), ogeler: l };
    } catch (e) { console.warn("Vantage: ayar okunamadı"); }
  }
  return null;
}
