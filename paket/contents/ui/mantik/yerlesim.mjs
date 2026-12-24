// Görüntünün ekrandaki yeri. kx/ky: yüzde; doldurmada kırpılan, ötekilerde boş kalan payı bölüştürür.
export function yer(alanW, alanH, w, h, oge, oran = 1) {
  if (!(w > 0 && h > 0)) return { x: 0, y: 0, w: alanW, h: alanH };
  const k = oge.doldurma === "ortala" ? 1 / oran : oge.doldurma === "sigdir" ? Math.min(alanW / w, alanH / h) : Math.max(alanW / w, alanH / h);
  const gw = w * k, gh = h * k;
  return { x: Math.round((alanW - gw) * oge.kx / 100) + 0, y: Math.round((alanH - gh) * oge.ky / 100) + 0, w: Math.ceil(gw), h: Math.ceil(gh) };
}
