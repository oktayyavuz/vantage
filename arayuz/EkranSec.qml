import QtQuick
// Birden çok ekran varsa hangisine uygulanacağı.
Column {
    id: kok
    property var ekran: null
    visible: Depo.ekranlar.length > 1
    spacing: 2
    Text { text: "Ekran"; font.pixelSize: 13; color: Tema.soluk }
    Secim { width: parent.width; deger: kok.ekran; onSecildi: d => kok.ekran = d; model: [{ deger: null, ad: "Bütün ekranlar" }].concat(Depo.ekranlar.map(e => ({ deger: e.id, ad: Depo.ekranAdi(e) + "  " + e.g + "×" + e.yuk }))) }
}
