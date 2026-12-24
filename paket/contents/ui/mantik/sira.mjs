// Listede sıra kimde? Saatten hesaplanır: bilgisayar kapanıp açılsa da sıra bozulmaz, ekranlar aynı şeyi gösterir.

/** Yerel takvime göre gün numarası; gece yarısı değişir. */
export function gunNo(t) { t = new Date(t); return Math.floor(Date.UTC(t.getFullYear(), t.getMonth(), t.getDate()) / 864e5); }

function karistir(n, tohum) {
  const l = Array.from({ length: n }, (_, i) => i); let s = (Math.imul(tohum + 1, 2654435761) >>> 0) || 1;
  for (let i = n - 1; i > 0; i--) { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const j = s % (i + 1); [l[i], l[j]] = [l[j], l[i]]; }
  return l;
}
/** Karışık sırada her turda hepsi bir kez görünür, art arda aynısı gelmez. */
export function karisik(n, adim, tohum = 0) {
  if (n < 2) return 0;
  const tur = Math.floor(adim / n), l = karistir(n, tohum + tur);
  if (tur > 0) {
    // Son eleman sabit kalsın diye değişim başta yapılır.
    const o = karistir(n, tohum + tur - 1);
    if (n > 2 && l[0] === o[n - 1]) [l[0], l[1]] = [l[1], l[0]];
    else if (n === 2) return karistir(2, tohum)[adim % 2];
  }
  return l[adim % n];
}
/** Uygulandığından beri kaç kez değişmesi gerekti? "açılış"ta sayaç yalnız `atla` ile ilerler. */
export function adim(is, simdi) {
  if (is.degisim === "dakika") return Math.max(0, Math.floor((simdi - is.bas) / (Math.max(1, is.dakika) * 60000)));
  if (is.degisim === "gun") return Math.max(0, gunNo(simdi) - gunNo(is.bas));
  return 0;
}
export function secili(is, simdi, atla = 0) {
  const n = is.ogeler.length; if (n < 2) return 0;
  const a = Math.max(0, adim(is, simdi) + atla);
  return is.karisik ? karisik(n, a, Math.floor(is.bas / 1000) % 100000) : a % n;
}
/** Bir sonraki değişime kalan süre (ms); değişmeyecekse 0. En çok yarım saat: uykudan sonra saat kayabilir. */
export function kalan(is, simdi) {
  if (is.ogeler.length < 2) return 0;
  const enCok = 18e5;
  if (is.degisim === "dakika") { const a = Math.max(1, is.dakika) * 60000; return Math.min(enCok, a - ((simdi - is.bas) % a + a) % a + 50); }
  if (is.degisim === "gun") { const t = new Date(simdi); return Math.min(enCok, new Date(t.getFullYear(), t.getMonth(), t.getDate() + 1) - simdi + 50); }
  return 0;
}
