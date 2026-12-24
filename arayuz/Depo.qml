pragma Singleton
import QtQuick
import vantage

// Arka uçla konuşan tek yer. Rust olayları buraya düşer, sayfalar buradan okur.
QtObject {
    id: kok
    property var ogeler: ({})
    property var sirali: []
    property var listeler: []
    property var isler: []
    property var ayarlar: ({})
    property var kaynaklar: []
    property var konular: []
    property var ekranlar: []
    property var kilit: null
    property bool plasma: true
    property bool ffmpeg: true
    property string klasor: ""
    property var kucukler: ({})
    // Kitaplıktaki kaynak kimlikleri: arama sonucunda "Kitaplıkta" yazabilmek için.
    property var kimlikler: ({})
    property bool hazir: false

    signal bildirim(string tur, string metin)
    signal arama(var o)
    signal ayrinti(var o)
    signal kucuk(string adres, string yol)
    signal isBitti(var is)

    function cagir(o) { const y = JSON.parse(Arka.cagir(JSON.stringify(o))); return y; }
    /** Hata varsa bildirir ve null döner. */
    function iste(o) { const y = cagir(o); if (y.hata) { bildirim("hata", y.hata); return null; } return y; }

    function kitaplikAl(v) {
        const m = {}, k = {};
        for (const o of v.ogeler) { m[o.id] = o; if (o.kaynak.kimlik) k[o.kaynak.kimlik] = o.id; }
        ogeler = m; sirali = v.ogeler; kimlikler = k; listeler = v.listeler;
    }
    function ac() {
        const v = cagir({ is: "acilis" });
        kitaplikAl(v); ayarlar = v.ayarlar; kaynaklar = v.kaynaklar; konular = v.konular; ffmpeg = v.ffmpeg; klasor = v.klasor;
        hazir = true;
        if (v.uyari) Qt.callLater(() => bildirim("hata", v.uyari));
        cagir({ is: "durum" });
    }
    function ayarla(ek) { ayarlar = Object.assign({}, ayarlar, ek); iste({ is: "ayar_kaydet", ayarlar: ayarlar }); }

    function isAl(i) {
        const l = isler.slice(), n = l.findIndex(x => x.id === i.id);
        if (n < 0) l.push(i); else l[n] = i;
        isler = l;
        if (["bitti", "zaten", "iptal"].includes(i.durum)) { isBitti(i); temizle.start(); }
        if (i.durum === "zaten") bildirim("tamam", "“" + i.ad + "” zaten kitaplıkta");
    }
    property Timer temizle: Timer { interval: 2500; onTriggered: { kok.isler = kok.isler.filter(i => !["bitti", "zaten", "iptal"].includes(i.durum)); kok.cagir({ is: "isleri_temizle" }); } }
    function isKapat(id) { isler = isler.filter(i => i.id !== id); }
    function isBul(kimlik) { return isler.find(i => i.kimlik === kimlik && ["sirada", "iniyor", "isleniyor"].includes(i.durum)) ?? null; }

    /** Küçük resmin yerel yolu; daha inmediyse boş (inince kucukler değişir). */
    function kucukAl(adres) {
        if (!adres) return "";
        const v = kucukler[adres]; if (v !== undefined) return v;
        const y = cagir({ is: "kucuk", adres });
        if (y.yol) { kucukler[adres] = y.yol; return y.yol; }
        return "";
    }
    function dosya(yol) { return yol ? "file://" + yol.split("/").map(encodeURIComponent).join("/") : ""; }

    function ekranAdi(e) {
        for (const s of Application.screens) if (s.virtualX === e.x && s.virtualY === e.y) return s.name;
        return "Ekran " + (e.ekran + 1);
    }
    /** Bu kayıt nerede oynuyor? */
    function nerede(id) {
        const l = ekranlar.filter(e => e.bizde && e.oynat.ogeler.includes(id)).map(ekranAdi);
        if (kilit?.ogeler.includes(id)) l.push("Kilit ekranı");
        return l;
    }
    function uygula(ne, ekran, kilitMi) { iste(Object.assign({ is: "uygula", ekranlar: ekran === undefined || ekran === null ? [] : [ekran], kilit: kilitMi === true }, ne)); }

    /** Modeli kimlik listesine uydurur. Yeniden kurulmaz; yalnız eklenen, çıkan ve yeri değişen oynar, kaydırma yeri bozulmaz. */
    function esitle(model, ids) {
        const s = new Set(ids);
        for (let i = model.count - 1; i >= 0; i--) if (!s.has(model.get(i).oid)) model.remove(i);
        for (let i = 0; i < ids.length; i++) {
            if (i < model.count && model.get(i).oid === ids[i]) continue;
            let j = -1; for (let k = i + 1; k < model.count; k++) if (model.get(k).oid === ids[i]) { j = k; break; }
            if (j >= 0) model.move(j, i, 1); else model.insert(i, { oid: ids[i] });
        }
    }

    function sureYaz(s) { s = Math.round(s); if (s <= 0) return ""; const d = Math.floor(s / 60); return (d >= 60 ? Math.floor(d / 60) + ":" + String(d % 60).padStart(2, "0") : d) + ":" + String(s % 60).padStart(2, "0"); }
    function boyutYaz(b) { const m = b / 1e6; return m >= 1000 ? (m / 1000).toFixed(1).replace(".", ",") + " GB" : m >= 10 ? Math.round(m) + " MB" : m.toFixed(1).replace(".", ",") + " MB"; }
    function boyYaz(w, h) { return w > 0 && h > 0 ? w + "×" + h : ""; }
    function birles(l) { return l.filter(x => x).join("  ·  "); }

    property Connections olaylar: Connections {
        target: Arka
        function onOlay(ham) {
            const o = JSON.parse(ham);
            if (o.olay === "kitaplik") kok.kitaplikAl(o);
            else if (o.olay === "is") kok.isAl(o.is);
            else if (o.olay === "durum") { kok.ekranlar = o.ekranlar; kok.kilit = o.kilit; kok.plasma = o.hata === null; }
            else if (o.olay === "bildirim") kok.bildirim(o.tur, o.metin);
            else if (o.olay === "arama") kok.arama(o);
            else if (o.olay === "ayrinti") kok.ayrinti(o);
            else if (o.olay === "kucuk") { kok.kucukler[o.adres] = o.yol; kok.kucuk(o.adres, o.yol); }
        }
    }
}
