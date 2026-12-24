// Pencereye bırakılan ya da yapıştırılan şeyden eklenecek adresleri çıkarır.
const MEDYA = /\.(gif|mp4|m4v|webm|mkv|mov|ogv|apng|webp|avif|jpe?g|png)(?:[?#]|$)/i;
const HAREKETLI = /\.(gif|mp4|m4v|webm|mkv|mov|ogv|apng)(?:[?#]|$)/i;

function coz(s) { return s.replace(/&amp;/g, "&").replace(/&quot;/g, '"').replace(/&#39;/g, "'"); }
/** Tarayıcı bir resmi bırakırken HTML parçasını da verir; asıl dosyanın adresi oradadır. */
export function htmlden(html) {
  const l = []; const d = /<(?:img|video|source)\b[^>]*?\ssrc\s*=\s*(?:"([^"]+)"|'([^']+)')/gi; let m;
  while ((m = d.exec(String(html || ""))) !== null) { let a = coz(m[1] ?? m[2]); if (a.startsWith("//")) a = "https:" + a; if (/^https?:\/\//i.test(a)) l.push(a); }
  return l;
}
/** Dönüş: { dosyalar: [...], baglantilar: [...] } */
export function ayikla(adresler, html, metin) {
  const u = (adresler || []).map(String).filter(a => a);
  const dosyalar = u.filter(a => a.startsWith("file://"));
  if (dosyalar.length) return { dosyalar, baglantilar: [] };
  let web = u.filter(a => /^https?:\/\//i.test(a));
  if (!web.length) web = String(metin || "").split(/\s+/).filter(a => /^https?:\/\//i.test(a));
  const h = htmlden(html);
  // Bağlantılı resimde adres sayfayı gösterir; HTML'deki dosya yeğlenir. Hareketli olan önce gelir.
  const sec = web.find(a => HAREKETLI.test(a)) || h.find(a => HAREKETLI.test(a)) || web.find(a => MEDYA.test(a)) || h[0] || web[0];
  if (!sec) return { dosyalar: [], baglantilar: [] };
  return { dosyalar: [], baglantilar: web.length > 1 && web.every(a => MEDYA.test(a)) ? web : [sec] };
}
