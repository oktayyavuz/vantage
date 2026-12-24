// Deneme yardımcısı: verilen veri yolunda ekran kilidi ya da UPower gibi davranır.
// node sahte-dbus.mjs <adres> kilit | pil     stdin'den "1"/"0" satırları durumu değiştirir.
import net from "node:net";
import readline from "node:readline";
const [, , adres, rol] = process.argv;
const T = rol === "kilit" ? { ad: "org.freedesktop.ScreenSaver", yol: "/ScreenSaver" } : { ad: "org.freedesktop.UPower", yol: "/org/freedesktop/UPower" };
const yol = /path=([^,;]+)/.exec(adres)?.[1] ?? "\0" + /abstract=([^,;]+)/.exec(adres)[1];
class Yaz { constructor() { this.b = []; } hiza(n) { while (this.b.length % n) this.b.push(0); } u8(v) { this.b.push(v); } u32(v) { this.hiza(4); this.b.push(v & 255, v >> 8 & 255, v >> 16 & 255, v >>> 24); } s(v) { const x = Buffer.from(v); this.u32(x.length); this.b.push(...x, 0); } g(v) { this.b.push(v.length, ...Buffer.from(v), 0); } dizi(n, f) { this.u32(0); const i = this.b.length - 4; this.hiza(n); const j = this.b.length; f(); const l = this.b.length - j; this.b[i] = l & 255; this.b[i + 1] = l >> 8 & 255; this.b[i + 2] = l >> 16 & 255; } }
let seri = 0; const s = net.connect(yol); let durum = false, tampon = Buffer.alloc(0), hazir = false;
function gonder(tip, alan, imza, govde) {
  const g = new Yaz(); govde?.(g); const m = new Yaz(); m.b.push(108, tip, tip === 2 ? 1 : 0, 1); m.u32(g.b.length); m.u32(++seri);
  m.dizi(8, () => { for (const [k, t, v] of [...alan, ...(imza ? [[8, "g", imza]] : [])]) { m.hiza(8); m.u8(k); m.g(t); t === "u" ? m.u32(v) : t === "g" ? m.g(v) : m.s(v); } }); m.hiza(8); s.write(Buffer.from([...m.b, ...g.b]));
}
const cagir = (uye, imza, f) => gonder(1, [[1, "o", "/org/freedesktop/DBus"], [2, "s", "org.freedesktop.DBus"], [3, "s", uye], [6, "s", "org.freedesktop.DBus"]], imza, f);
const ozellik = g => g.dizi(8, () => { g.hiza(8); g.s("OnBattery"); g.g("b"); g.u32(durum ? 1 : 0); });
function bildir() {
  if (rol === "kilit") gonder(4, [[1, "o", T.yol], [2, "s", T.ad], [3, "s", "ActiveChanged"]], "b", g => g.u32(durum ? 1 : 0));
  else gonder(4, [[1, "o", T.yol], [2, "s", "org.freedesktop.DBus.Properties"], [3, "s", "PropertiesChanged"]], "sa{sv}as", g => { g.s(T.ad); ozellik(g); g.dizi(4, () => {}); });
}
function oku(b) { // yalnız başlık alanları
  const u = o => b.readUInt32LE(o), hl = u(12), alan = {}; let i = 16; const son = 16 + hl;
  while (i < son) { i = i + 7 & ~7; if (i >= son) break; const k = b[i++], n = b[i++], t = b.toString("latin1", i, i + n); i += n + 1; if (t === "g") { const l = b[i++]; alan[k] = b.toString("latin1", i, i + l); i += l + 1; } else { i = i + 3 & ~3; const l = u(i); i += 4; if (t === "u") alan[k] = l; else { alan[k] = b.toString("utf8", i, i + l); i += l + 1; } } }
  return { tip: b[1], seri: u(8), alan };
}
s.on("connect", () => { s.write("\0AUTH EXTERNAL " + Buffer.from(String(process.getuid())).toString("hex") + "\r\n"); });
s.on("data", d => {
  if (!hazir) { if (d.toString().startsWith("OK")) { hazir = true; s.write("BEGIN\r\n"); cagir("Hello"); cagir("RequestName", "su", g => { g.s(T.ad); g.u32(7); }); console.log("hazır"); } return; }
  tampon = Buffer.concat([tampon, d]);
  while (tampon.length >= 16) {
    const boy = 16 + tampon.readUInt32LE(12) + 7 & ~7, top = boy + tampon.readUInt32LE(4); if (tampon.length < top) break;
    const m = oku(tampon.subarray(0, top)); tampon = tampon.subarray(top); if (m.tip !== 1) continue;
    const kime = [[5, "u", m.seri], [6, "s", m.alan[7]]]; console.log("çağrı", m.alan[3]);
    if (m.alan[3] === "GetAll") gonder(2, kime, "a{sv}", ozellik); else if (m.alan[3] === "Get") gonder(2, kime, "v", g => { g.g("b"); g.u32(durum ? 1 : 0); }); else if (m.alan[3] === "GetActive") gonder(2, kime, "b", g => g.u32(durum ? 1 : 0)); else gonder(2, kime);
  }
});
readline.createInterface({ input: process.stdin }).on("line", l => { durum = l.trim() === "1"; bildir(); });
