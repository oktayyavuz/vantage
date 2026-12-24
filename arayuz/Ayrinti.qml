import QtQuick
import QtQuick.Controls.Basic as B

// Seçili duvar kâğıdının büyük önizlemesi, uygulama düğmesi ve ayarları.
Rectangle {
    id: kok
    property string oid
    readonly property var o: Depo.ogeler[oid] ?? null
    readonly property bool hareketli: o !== null && o.tur !== "gorsel"
    property var a: ({})
    signal silIstendi(var ids)
    signal listeIstendi(var ids)
    signal kapat()
    color: Tema.zemin

    onOidChanged: { if (gecikme.running) { gecikme.stop(); yaz(); } a = Object.assign({}, Depo.ogeler[oid]?.ayar); yazilan = oid; kay.contentY = 0; }
    property string yazilan: ""
    function degis(ek) { a = Object.assign({}, a, ek); gecikme.restart(); }
    function yaz() { if (Depo.ogeler[yazilan]) Depo.iste({ is: "oge_ayar", id: yazilan, ayar: a }); }
    // Kaydırıcı sürerken her adımda diske ve Plasma'ya gidilmesin.
    Timer { id: gecikme; interval: 260; onTriggered: kok.yaz() }

    Rectangle { width: 1; height: parent.height; color: Tema.cizgi; z: 2 }
    Flickable {
        id: kay
        anchors.fill: parent; contentHeight: s.height + 40; clip: true; boundsBehavior: Flickable.StopAtBounds
        B.ScrollBar.vertical: Kaydir {}
        Column {
            id: s
            x: 20; y: 16; width: kok.width - 40; spacing: 14
            Item {
                width: parent.width; height: 32
                TextInput {
                    id: ad
                    width: parent.width - 40; anchors.verticalCenter: parent.verticalCenter
                    text: kok.o?.ad ?? ""; font.pixelSize: 16; font.weight: Font.DemiBold; color: Tema.yazi; clip: true; selectByMouse: true; selectionColor: Tema.vurgu; selectedTextColor: Tema.vurguYazi; maximumLength: 120
                    Accessible.name: "Ad"
                    // Uzun ad baştan okunur.
                    onTextChanged: if (!activeFocus) cursorPosition = 0
                    onActiveFocusChanged: if (!activeFocus) cursorPosition = 0
                    onEditingFinished: { const y = text.trim(); if (kok.o && y && y !== kok.o.ad) Depo.iste({ is: "oge_duzenle", ids: [kok.oid], ad: y }); text = Qt.binding(() => kok.o?.ad ?? ""); if (activeFocus) focus = false; }
                    Rectangle { anchors.top: parent.bottom; anchors.topMargin: 2; width: parent.width; height: parent.activeFocus ? 2 : 1; color: parent.activeFocus ? Tema.vurgu : adUst.hovered ? Tema.kenar : "transparent" }
                    HoverHandler { id: adUst; cursorShape: Qt.IBeamCursor }
                }
                Dugme { anchors.right: parent.right; anchors.rightMargin: -6; sade: true; simge: "window-close"; ipucu: "Kapat"; onClicked: kok.kapat() }
            }
            Kare {
                width: parent.width; height: Math.round(width * 9 / 16)
                kapak: kok.o?.kapak_yol ?? ""; klip: kok.o?.klip_yol ?? ""; oynat: kok.visible && !Tema.hareketsiz; sigdir: kok.a.doldurma === "sigdir"
                Rectangle { anchors.fill: parent; color: "black"; opacity: (kok.a.karartma ?? 0) / 100 }
            }
            EkranSec { id: ekran; width: parent.width }
            Dugme { width: parent.width; height: 38; vurgu: true; enabled: Depo.plasma; text: Depo.plasma ? "Duvar kâğıdı yap" : "Plasma masaüstü bulunamadı"; onClicked: { if (gecikme.running) { gecikme.stop(); kok.yaz(); } Depo.uygula({ oge: kok.oid }, ekran.ekran); } }
            Row {
                width: parent.width; spacing: 8
                Dugme { width: (parent.width - 8) / 2; text: "Kilit ekranına"; onClicked: Depo.uygula({ oge: kok.oid }, null, true) }
                Dugme { width: (parent.width - 8) / 2; text: "Listeye ekle"; onClicked: kok.listeIstendi([kok.oid]) }
            }
            Text { width: parent.width; readonly property var n: Depo.nerede(kok.oid); visible: n.length > 0; text: n.length === 1 && Depo.ekranlar.length < 2 ? (n[0] === "Kilit ekranı" ? "Kilit ekranında" : "Şu an ekranda") : "Şu an: " + n.join(", "); font.pixelSize: 13; color: Tema.vurgu; wrapMode: Text.Wrap }

            Rectangle { width: parent.width; height: 1; color: Tema.cizgi }
            Column {
                width: parent.width; spacing: 4
                Text { text: "Yerleşim"; font.pixelSize: 13; color: Tema.soluk }
                Parcali { x: -10; deger: kok.a.doldurma; onSecildi: d => kok.degis({ doldurma: d }); model: [{ deger: "doldur", ad: "Doldur" }, { deger: "sigdir", ad: "Sığdır" }, { deger: "ortala", ad: "Ortala" }] }
            }
            Kaydirici { width: parent.width; ad: "Yatay konum"; from: 0; to: 100; deger: kok.a.kx ?? 50; yazi: kok.a.kx === 50 ? "Orta" : kok.a.kx < 50 ? "Sol " + (50 - kok.a.kx) * 2 + "%" : "Sağ " + (kok.a.kx - 50) * 2 + "%"; onDegisti: d => kok.degis({ kx: d }) }
            Kaydirici { width: parent.width; ad: "Dikey konum"; from: 0; to: 100; deger: kok.a.ky ?? 50; yazi: kok.a.ky === 50 ? "Orta" : kok.a.ky < 50 ? "Yukarı " + (50 - kok.a.ky) * 2 + "%" : "Aşağı " + (kok.a.ky - 50) * 2 + "%"; onDegisti: d => kok.degis({ ky: d }) }
            Kaydirici { width: parent.width; ad: "Karartma"; from: 0; to: 80; deger: kok.a.karartma ?? 0; onDegisti: d => kok.degis({ karartma: d }) }
            Kaydirici { width: parent.width; visible: kok.hareketli; ad: "Hız"; from: 25; to: 200; deger: kok.a.hiz ?? 100; yazi: "×" + ((kok.a.hiz ?? 100) / 100).toFixed(2).replace(".", ","); onDegisti: d => kok.degis({ hiz: d }) }
            Kaydirici { width: parent.width; visible: kok.o?.sesli ?? false; ad: "Ses"; from: 0; to: 100; deger: kok.a.ses ?? 0; yazi: kok.a.ses ? kok.a.ses + "%" : "Sessiz"; onDegisti: d => kok.degis({ ses: d }) }
            Anahtar { width: parent.width; visible: kok.hareketli; text: "Sonunu başına yumuşak bağla"; checked: kok.a.yumusak ?? true; onToggled: kok.degis({ yumusak: checked }) }

            Rectangle { width: parent.width; height: 1; color: Tema.cizgi }
            Column {
                width: parent.width; spacing: 6
                Text { text: "Etiketler"; font.pixelSize: 13; color: Tema.soluk }
                Alan { width: parent.width; text: (kok.o?.etiketler ?? []).join(", "); placeholderText: "deniz, gece, sakin"; onEditingFinished: { const y = text.split(","); if (kok.o && text !== kok.o.etiketler.join(", ")) Depo.iste({ is: "oge_duzenle", ids: [kok.oid], etiketler: y }); text = Qt.binding(() => (kok.o?.etiketler ?? []).join(", ")); } Accessible.name: "Etiketler" }
            }
            Column {
                width: parent.width; spacing: 5
                Bilgi { ad: "Kaynak"; deger: kok.o?.kaynak.ad ?? ""; adres: kok.o?.kaynak.sayfa ?? "" }
                Bilgi { ad: "Yapan"; deger: kok.o?.kaynak.yazar ?? "" }
                Bilgi { ad: "Lisans"; deger: kok.o?.kaynak.lisans ?? ""; adres: (kok.o?.kaynak.lisans_adres ?? "").replace("http://", "https://") }
                Bilgi { ad: "Görüntü"; deger: Depo.birles([kok.o?.bicim ?? "", Depo.boyYaz(kok.o?.genislik, kok.o?.yukseklik), kok.o?.kare ? Math.round(kok.o.kare) + " kare/sn" : ""]) }
                Bilgi { ad: "Süre"; deger: kok.hareketli ? Depo.sureYaz(kok.o?.sure ?? 0) : "" }
                Bilgi { ad: "Yer"; deger: Depo.boyutYaz(kok.o?.boyut ?? 0) }
            }
            Dugme { width: parent.width; text: "Sil"; simge: "user-trash"; onClicked: kok.silIstendi([kok.oid]) }
        }
    }
}
