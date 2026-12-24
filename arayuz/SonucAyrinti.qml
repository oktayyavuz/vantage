import QtQuick
import QtQuick.Controls.Basic as B

// Aranan bir videonun büyük önizlemesi ve indirme düğmeleri.
Rectangle {
    id: kok
    property var s: null
    property string kucuk: ""
    property string klip: ""
    readonly property string oid: Depo.kimlikler[s?.id] ?? ""
    readonly property var is: { Depo.isler; return s ? Depo.isBul(s.id) : null; }
    signal indir(var s, bool uygula)
    signal kapat()
    signal kitaplikta(string oid)
    color: Tema.zemin
    onSChanged: {
        if (!s) return;
        kucuk = Depo.kucukAl(s.kucuk); klip = "";
        if (s.onizleme) { const y = Depo.cagir({ is: "onizle", adres: s.onizleme }); if (y.yol) klip = y.yol; }
    }
    Connections { target: Depo; function onKucuk(a, y) { if (a === kok.s?.onizleme) kok.klip = y; else if (a === kok.s?.kucuk) kok.kucuk = y; } }
    Rectangle { width: 1; height: parent.height; color: Tema.cizgi; z: 2 }
    Flickable {
        anchors.fill: parent; contentHeight: c.height + 40; clip: true; boundsBehavior: Flickable.StopAtBounds
        B.ScrollBar.vertical: Kaydir {}
        Column {
            id: c
            x: 20; y: 16; width: kok.width - 40; spacing: 14
            Item {
                width: parent.width; height: Math.max(32, b.height)
                Text { id: b; width: parent.width - 40; text: kok.s?.ad ?? ""; textFormat: Text.PlainText; font.pixelSize: 16; font.weight: Font.DemiBold; color: Tema.yazi; wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter }
                Dugme { anchors.right: parent.right; anchors.rightMargin: -6; sade: true; simge: "window-close"; ipucu: "Kapat"; onClicked: kok.kapat() }
            }
            Kare { width: parent.width; height: Math.round(width * 9 / 16); kapak: kok.kucuk; klip: kok.klip; oynat: kok.visible; bekliyor: kok.kucuk === "" }
            Column {
                width: parent.width; spacing: 8
                Dugme { width: parent.width; height: 38; vurgu: true; visible: !kok.is && kok.oid === ""; text: "İndir ve duvar kâğıdı yap"; onClicked: kok.indir(kok.s, true) }
                Dugme { width: parent.width; visible: !kok.is && kok.oid === ""; text: "Yalnız kitaplığa indir"; simge: "download"; onClicked: kok.indir(kok.s, false) }
                Dugme { width: parent.width; height: 38; vurgu: true; visible: !kok.is && kok.oid !== ""; text: "Duvar kâğıdı yap"; onClicked: Depo.uygula({ oge: kok.oid }) }
                Dugme { width: parent.width; visible: !kok.is && kok.oid !== ""; text: "Kitaplıkta göster"; onClicked: kok.kitaplikta(kok.oid) }
                Item {
                    visible: kok.is !== null; width: parent.width; height: 62
                    Text { text: kok.is?.durum === "isleniyor" ? "Hazırlanıyor" : kok.is?.durum === "sirada" ? "Sırada bekliyor" : Depo.boyutYaz(kok.is?.inen ?? 0) + (kok.is?.boy ? " / " + Depo.boyutYaz(kok.is.boy) : ""); font.pixelSize: 13; color: Tema.yazi; font.features: { "tnum": 1 } }
                    Rectangle { y: 24; width: parent.width; height: 4; radius: 2; color: Tema.yuzey2; Rectangle { height: 4; radius: 2; color: Tema.vurgu; width: parent.width * (kok.is?.oran ?? 0) } }
                    Dugme { y: 34; anchors.right: parent.right; implicitHeight: 32; sade: true; text: "İptal et"; onClicked: Depo.iste({ is: "iptal", id: kok.is.id }) }
                }
            }
            Rectangle { width: parent.width; height: 1; color: Tema.cizgi }
            Column {
                width: parent.width; spacing: 5
                Bilgi { ad: "Kaynak"; deger: Depo.kaynaklar.find(k => k.kimlik === kok.s?.kaynak)?.ad ?? ""; adres: kok.s?.sayfa ?? "" }
                Bilgi { ad: "Yapan"; deger: kok.s?.yazar ?? "" }
                Bilgi { ad: "Lisans"; deger: kok.s?.lisans ?? ""; adres: (kok.s?.lisans_adres ?? "").replace("http://", "https://") }
                Bilgi { ad: "Görüntü"; deger: Depo.boyYaz(kok.s?.genislik, kok.s?.yukseklik) }
                Bilgi { ad: "Süre"; deger: Depo.sureYaz(kok.s?.sure ?? 0) }
                Bilgi { ad: "İndirme"; deger: kok.s?.boyut ? "yaklaşık " + Depo.boyutYaz(kok.s.boyut) : "" }
            }
        }
    }
}
