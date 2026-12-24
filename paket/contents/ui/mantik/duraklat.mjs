// Duvar kâğıdı ne zaman durmalı? Saf işlevler: girdi durum, çıktı neden ("" = oynar).
export const PENCERE = { DURMA: 0, TAM_EKRAN: 1, KAPLAYAN: 2 };

/** Görünen bir pencere ekranı örtüyor mu? pencereler: [{ simge, gizli, tamEkran, buyuk }] */
export function ortuyor(pencereler, kural) {
  if (kural === PENCERE.DURMA) return false;
  return pencereler.some(p => !p.simge && !p.gizli && (p.tamEkran || (kural === PENCERE.KAPLAYAN && p.buyuk)));
}
/**
 * Öncelik sırası önemlidir: arkada kalınan durumlar (kilit, pencere) görünür duruşlardan
 * (elle, pil, hareket) önce gelir; ikincilerde liste sırası işlemeyi sürdürür.
 */
export function neden(d, ayar) {
  if (d.kilitli) return "kilit";
  if (!d.masaustuGosteriliyor && ortuyor(d.pencereler || [], ayar.pencere)) return "pencere";
  if (d.elle) return "elle";
  if (ayar.pil && d.pilde) return "pil";
  if (ayar.hareket && d.hareketKapali) return "hareket";
  return "";
}
export const gorunur = n => n !== "kilit" && n !== "pencere";
