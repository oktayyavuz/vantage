// Oynatıcının saf mantığı: node --test test/oynatici.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { neden, gorunur, ortuyor, PENCERE } from "../paket/contents/ui/mantik/duraklat.mjs";
import { adim, gunNo, kalan, karisik, secili } from "../paket/contents/ui/mantik/sira.mjs";
import { adres, coz, kapak, tur } from "../paket/contents/ui/mantik/is.mjs";
import { yer } from "../paket/contents/ui/mantik/yerlesim.mjs";

const AYAR = { pencere: PENCERE.KAPLAYAN, pil: true, hareket: true };
const liste = (n, ek = {}) => ({ degisim: "dakika", dakika: 10, karisik: false, bas: 0, ogeler: Array(n).fill({}), ...ek });

test("durma sebeplerinin önceliği", () => {
  const p = [{ tamEkran: true }];
  assert.equal(neden({}, AYAR), "");
  assert.equal(neden({ kilitli: true, pencereler: p, elle: true, pilde: true }, AYAR), "kilit");
  assert.equal(neden({ pencereler: p, elle: true }, AYAR), "pencere");
  assert.equal(neden({ pencereler: p, masaustuGosteriliyor: true, pilde: true }, AYAR), "pil");
  assert.equal(neden({ pilde: true, hareketKapali: true }, { ...AYAR, pil: false, hareket: false }), "");
  assert.ok(gorunur("pil") && !gorunur("pencere") && !gorunur("kilit"));
});
test("küçültülmüş pencere örtmez; büyütülmüş yalnız ikinci kuralda sayılır", () => {
  assert.equal(ortuyor([{ simge: true, tamEkran: true }], 2), false);
  assert.equal(ortuyor([{ buyuk: true }], 1), false);
  assert.equal(ortuyor([{ buyuk: true }], 2), true);
  assert.equal(ortuyor([{ tamEkran: true }], 0), false);
});
test("dakikada bir değişen liste uygulandığı andan sayar", () => {
  const l = liste(3, { bas: 1000 });
  assert.equal(secili(l, 1000), 0);
  assert.equal(secili(l, 1000 + 10 * 60000 - 1), 0);
  assert.equal(secili(l, 1000 + 10 * 60000), 1);
  assert.equal(secili(l, 1000 + 35 * 60000), 0);
  assert.equal(secili(l, 1000, 2), 2);
  assert.equal(adim(l, 0), 0, "saat geri alınırsa eksiye düşmez");
  assert.equal(kalan(l, 1000 + 4 * 60000), 6 * 60000 + 50);
  assert.equal(kalan(liste(1), 5), 0);
  assert.equal(kalan(liste(3, { dakika: 600 }), 0), 18e5, "uzun beklemede ara ara denetlenir");
});
test("her gün: yerel gece yarısında değişir", () => {
  const b = new Date(2026, 2, 28, 23, 50).getTime(), l = liste(4, { degisim: "gun", bas: b });
  assert.equal(secili(l, b), 0);
  assert.equal(secili(l, b + 11 * 60000), 1);
  assert.equal(gunNo(new Date(2026, 9, 26)) - gunNo(new Date(2026, 9, 24)), 2);
  assert.ok(kalan(l, b) <= 10 * 60000 + 50);
});
test("her açılışta: yalnız sayaçla ilerler", () => {
  const l = liste(3, { degisim: "acilis" });
  assert.deepEqual([0, 1, 2, 3].map(a => secili(l, 9e12, a)), [0, 1, 2, 0]);
  assert.equal(kalan(l, 0), 0);
});
test("karışık: her turda hepsi çıkar, art arda aynısı gelmez", () => {
  for (const n of [2, 3, 5, 8]) for (const t of [0, 7, 4321]) {
    let once = -1;
    for (let tur = 0; tur < 40; tur++) {
      const g = Array.from({ length: n }, (_, i) => karisik(n, tur * n + i, t));
      assert.equal(new Set(g).size, n);
      for (const x of g) { assert.notEqual(x, once, `n=${n} tur=${tur}`); once = x; }
    }
  }
  assert.equal(karisik(1, 9), 0);
});
test("yöneticinin yazdığı iş okunur, bozuk değerler düzelir", () => {
  const i = coz(JSON.stringify({ s: 2, degisim: "gun", bas: 5, ogeler: [{ yol: "/a/b.mp4", tur: "video", ses: 400, hiz: "x", karartma: 20 }, { yol: "" }, null] }));
  assert.equal(i.ogeler.length, 1);
  assert.deepEqual([i.ogeler[0].ses, i.ogeler[0].hiz, i.ogeler[0].karartma, i.degisim], [100, 100, 20, "gun"]);
  assert.equal(coz(JSON.stringify({ sessiz: true, ogeler: [{ yol: "/a.mp4", ses: 50 }] })).ogeler[0].ses, 0);
  assert.equal(coz("{bozuk"), null);
  assert.equal(coz(""), null);
});
test("kapak yalnız kitaplıktaki dosya için bilinir", () => {
  assert.equal(kapak({ id: "ab1", yol: "/ev/Müzik x/vantage/medya/ab1.mp4" }), "file:///ev/M%C3%BCzik%20x/vantage/onizleme/ab1.jpg");
  assert.equal(kapak({ id: "", yol: "/ev/medya/ab1.mp4" }), "");
  assert.equal(kapak({ id: "ab1", yol: "/ev/İndirilenler/video.mp4" }), "");
  assert.equal(kapak(null), "");
});
test("adres ve tür", () => {
  assert.equal(adres("/a b/ş#1.mp4"), "file:///a%20b/%C5%9F%231.mp4");
  assert.equal(adres("file:///a%20b"), "file:///a%20b");
  assert.deepEqual(["x.GIF", "x.webm", "x.JPG", "x.txt", "x"].map(tur), ["hareketli", "video", "gorsel", "", ""]);
});
test("yerleşim: doldur taşar, sığdır sığar, ortala boyunu korur", () => {
  const o = { doldurma: "doldur", kx: 50, ky: 50 };
  assert.deepEqual(yer(1920, 1080, 1280, 720, o), { x: 0, y: 0, w: 1920, h: 1080 });
  assert.deepEqual(yer(1000, 1000, 2000, 1000, { ...o, kx: 0 }), { x: 0, y: 0, w: 2000, h: 1000 });
  assert.deepEqual(yer(1000, 1000, 2000, 1000, { ...o, kx: 100 }), { x: -1000, y: 0, w: 2000, h: 1000 });
  assert.deepEqual(yer(1000, 1000, 2000, 1000, { ...o, doldurma: "sigdir", ky: 100 }), { x: 0, y: 500, w: 1000, h: 500 });
  assert.deepEqual(yer(1000, 1000, 400, 200, { ...o, doldurma: "ortala" }, 2), { x: 400, y: 450, w: 200, h: 100 });
  assert.deepEqual(yer(10, 20, 0, 0, o), { x: 0, y: 0, w: 10, h: 20 });
});
