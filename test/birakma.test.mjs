// Sürükle bırak ve yapıştırma: node --test test/birakma.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { ayikla, htmlden } from "../arayuz/birakma.mjs";

test("dosya yöneticisinden bırakılanlar", () => {
  assert.deepEqual(ayikla(["file:///a/b.mp4", "file:///a/klas%C3%B6r"], "", ""), { dosyalar: ["file:///a/b.mp4", "file:///a/klas%C3%B6r"], baglantilar: [] });
});
test("bağlantılı GIF: sayfa yerine asıl dosya", () => {
  const h = '<a href="https://site.com/sayfa"><img alt="x" src="https://cdn.site.com/a.gif?w=1&amp;h=2"></a>';
  assert.deepEqual(ayikla(["https://site.com/sayfa"], h, "").baglantilar, ["https://cdn.site.com/a.gif?w=1&h=2"]);
});
test("durağan küçük resim, videonun doğrudan bağlantısının önüne geçmez", () => {
  const h = '<a href="https://s.com/v.mp4"><img src="https://s.com/kucuk.jpg"></a>';
  assert.deepEqual(ayikla(["https://s.com/v.mp4"], h, "").baglantilar, ["https://s.com/v.mp4"]);
});
test("video ve source etiketleri, protokolsüz adres", () => {
  assert.deepEqual(htmlden(`<video poster="p.jpg" src='//x.com/v.webm'></video><source type="video/mp4" src="https://x.com/v.mp4"><img data-src="https://x.com/tembel.gif" src="data:image/gif;base64,AA">`), ["https://x.com/v.webm", "https://x.com/v.mp4"]);
});
test("düz metin ve çoklu bağlantı", () => {
  assert.deepEqual(ayikla([], "", "bak: https://a.com/x.gif güzel").baglantilar, ["https://a.com/x.gif"]);
  assert.equal(ayikla(["https://a.com/1.gif", "https://a.com/2.gif"], "", "").baglantilar.length, 2);
  assert.deepEqual(ayikla([], "", "merhaba"), { dosyalar: [], baglantilar: [] });
  assert.deepEqual(ayikla(["javascript:alert(1)"], "", ""), { dosyalar: [], baglantilar: [] });
});
