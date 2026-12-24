import QtQuick
import QtQuick.Controls.Basic as B

// Listeler: seçilen duvar kâğıtları sırayla ya da karışık değişir.
FocusScope {
    id: kok
    property string lid: ""
    readonly property var l: Depo.listeler.find(x => x.id === lid) ?? Depo.listeler[0] ?? null
    signal yeniIstendi()
    signal silIstendi(var liste)
    signal kitaplikIstendi()
    function yaz(ek) { Depo.iste({ is: "liste_kaydet", liste: Object.assign({}, l, ek) }); }
    function tasi(i, y) { const o = l.ogeler.slice(); const [x] = o.splice(i, 1); o.splice(y, 0, x); yaz({ ogeler: o }); }
    onLChanged: Depo.esitle(model, l?.ogeler ?? [])
    readonly property var calan: l ? Depo.ekranlar.filter(e => e.bizde && e.oynat.liste === l.id).map(Depo.ekranAdi) : []

    Item {
        id: sol
        width: 220; height: parent.height
        ListView {
            anchors.fill: parent; anchors.margins: 12; clip: true; spacing: 2; focus: true
            model: Depo.listeler
            header: Dugme { width: 196; text: "Yeni liste"; simge: "list-add"; onClicked: kok.yeniIstendi(); Rectangle { height: 10 } }
            headerPositioning: ListView.InlineHeader
            delegate: B.AbstractButton {
                id: d
                required property var modelData
                readonly property bool secili: kok.l?.id === modelData.id
                width: 196; height: 50; hoverEnabled: true; focusPolicy: Qt.TabFocus
                Accessible.name: modelData.ad
                onClicked: kok.lid = modelData.id
                background: Rectangle { y: 6; height: 44; radius: Tema.r; color: d.secili ? Tema.yuzey2 : d.hovered ? Tema.yuzey : "transparent"; Odak { hedef: d } }
                contentItem: Item {
                    Text { x: 6; y: 7; width: parent.width - 12; text: d.modelData.ad; textFormat: Text.PlainText; font.pixelSize: 14; font.weight: d.secili ? Font.DemiBold : Font.Normal; color: Tema.yazi; elide: Text.ElideRight }
                    Text { x: 6; y: 25; text: d.modelData.ogeler.length + " duvar kâğıdı"; font.pixelSize: 13; color: Tema.soluk }
                }
            }
        }
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Tema.cizgi }
    }
    Column {
        anchors.centerIn: sag; width: Math.min(380, sag.width - 40); spacing: 12; visible: kok.l === null
        Text { width: parent.width; text: "Henüz liste yok"; font.pixelSize: 18; font.weight: Font.DemiBold; color: Tema.yazi; horizontalAlignment: Text.AlignHCenter }
        Text { width: parent.width; text: "Kitaplıkta birkaç duvar kâğıdı seçip “Listeye ekle” de; belirlediğin aralıkla değişsinler."; font.pixelSize: 14; color: Tema.soluk; wrapMode: Text.Wrap; horizontalAlignment: Text.AlignHCenter }
        Dugme { anchors.horizontalCenter: parent.horizontalCenter; text: "Kitaplığa git"; vurgu: true; onClicked: kok.kitaplikIstendi() }
    }
    Item {
        id: sag
        anchors { left: sol.right; right: parent.right; top: parent.top; bottom: parent.bottom }
        ListView {
            id: liste
            anchors.fill: parent; visible: kok.l !== null; clip: true; boundsBehavior: Flickable.StopAtBounds
            model: ListModel { id: model }
            move: Transition { enabled: !Tema.hareketsiz; NumberAnimation { properties: "y"; duration: 160; easing.type: Easing.OutCubic } }
            displaced: move
            B.ScrollBar.vertical: Kaydir {}
            header: Item {
                width: liste.width; height: ust.height + 36
                Column {
                    id: ust
                    x: 24; y: 20; width: parent.width - 48; spacing: 16
                    Item {
                        width: parent.width; height: 38
                        TextInput { id: ad; width: parent.width - 330; anchors.verticalCenter: parent.verticalCenter; text: kok.l?.ad ?? ""; font.pixelSize: 20; font.weight: Font.DemiBold; color: Tema.yazi; clip: true; selectByMouse: true; selectionColor: Tema.vurgu; selectedTextColor: Tema.vurguYazi; maximumLength: 80; Accessible.name: "Liste adı"
                            onEditingFinished: { const y = text.trim(); if (y && y !== kok.l?.ad) kok.yaz({ ad: y }); text = Qt.binding(() => kok.l?.ad ?? ""); if (activeFocus) focus = false; }
                            Rectangle { anchors.top: parent.bottom; anchors.topMargin: 2; width: parent.width; height: parent.activeFocus ? 2 : 1; color: parent.activeFocus ? Tema.vurgu : au.hovered ? Tema.kenar : "transparent" } HoverHandler { id: au; cursorShape: Qt.IBeamCursor } }
                        Row { anchors.right: parent.right; spacing: 8
                            Dugme { text: "Sil"; height: 38; onClicked: kok.silIstendi(kok.l) }
                            Dugme { text: "Kilit ekranına"; height: 38; enabled: (kok.l?.ogeler.length ?? 0) > 0; onClicked: Depo.uygula({ liste: kok.l.id }, null, true) }
                            Dugme { text: "Listeyi oynat"; vurgu: true; height: 38; enabled: (kok.l?.ogeler.length ?? 0) > 0 && Depo.plasma; onClicked: Depo.uygula({ liste: kok.l.id }, ekran.ekran) }
                        }
                    }
                    Text { text: (kok.l?.ogeler.length ?? 0) + " duvar kâğıdı" + (kok.calan.length ? "  ·  " + (Depo.ekranlar.length < 2 ? "Şu an oynuyor" : "Şu an oynuyor: " + kok.calan.join(", ")) : ""); font.pixelSize: 13; color: kok.calan.length ? Tema.vurgu : Tema.soluk }
                    Flow {
                        width: parent.width; spacing: 18
                        Column { spacing: 2; Text { text: "Değişim"; font.pixelSize: 13; color: Tema.soluk }
                            Secim { width: 190; deger: kok.l?.degisim; onSecildi: d => kok.yaz({ degisim: d }); model: [{ deger: "dakika", ad: "Belli aralıkla" }, { deger: "gun", ad: "Her gün" }, { deger: "acilis", ad: "Her açılışta" }] } }
                        Column { spacing: 2; visible: kok.l?.degisim === "dakika"; Text { text: "Aralık"; font.pixelSize: 13; color: Tema.soluk }
                            Secim { width: 140; deger: kok.l?.dakika; onSecildi: d => kok.yaz({ dakika: d }); model: { const s = [1, 5, 10, 15, 30, 60, 120, 240, 480]; const d = kok.l?.dakika; if (d && !s.includes(d)) { s.push(d); s.sort((a, b) => a - b); } return s.map(x => ({ deger: x, ad: x < 60 || x % 60 ? x + " dakika" : x / 60 + " saat" })); } } }
                        Column { spacing: 2; Text { text: "Sıra"; font.pixelSize: 13; color: Tema.soluk }
                            Secim { width: 140; deger: kok.l?.karisik; onSecildi: d => kok.yaz({ karisik: d }); model: [{ deger: false, ad: "Sırayla" }, { deger: true, ad: "Karışık" }] } }
                        EkranSec { id: ekran; width: 230 }
                    }
                    Text { visible: kok.l?.ogeler.length === 0; text: "Liste boş. Kitaplıkta seçtiğin duvar kâğıtlarını “Listeye ekle” ile buraya koy."; font.pixelSize: 14; color: Tema.soluk }
                }
            }
            delegate: Item {
                id: s
                required property int index
                required property string oid
                readonly property var o: Depo.ogeler[oid] ?? null
                width: liste.width; height: 72
                HoverHandler { id: u }
                Rectangle { anchors.fill: parent; anchors.leftMargin: 14; anchors.rightMargin: 14; radius: Tema.r; color: u.hovered ? Tema.yuzey : "transparent" }
                Text { x: 24; width: 26; anchors.verticalCenter: parent.verticalCenter; text: s.index + 1; font.pixelSize: 13; color: Tema.soluk; font.features: { "tnum": 1 } }
                Image { id: kr; x: 54; anchors.verticalCenter: parent.verticalCenter; width: 100; height: 56; source: Depo.dosya(s.o?.kapak_yol ?? ""); fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 320; clip: true }
                Text { anchors.left: kr.right; anchors.leftMargin: 14; anchors.right: dg.left; y: 16; text: s.o?.ad ?? ""; textFormat: Text.PlainText; font.pixelSize: 14; color: Tema.yazi; elide: Text.ElideRight }
                Text { anchors.left: kr.right; anchors.leftMargin: 14; y: 37; text: Depo.birles([Depo.sureYaz(s.o?.tur === "gorsel" ? 0 : s.o?.sure ?? 0), Depo.boyYaz(s.o?.genislik, s.o?.yukseklik)]); font.pixelSize: 13; color: Tema.soluk }
                Row { id: dg; anchors.right: parent.right; anchors.rightMargin: 24; anchors.verticalCenter: parent.verticalCenter
                    Dugme { sade: true; simge: "go-up"; ipucu: "Yukarı"; enabled: s.index > 0; onClicked: kok.tasi(s.index, s.index - 1) }
                    Dugme { sade: true; simge: "go-down"; ipucu: "Aşağı"; enabled: s.index < liste.count - 1; onClicked: kok.tasi(s.index, s.index + 1) }
                    Dugme { sade: true; simge: "window-close"; ipucu: "Listeden çıkar"; onClicked: kok.yaz({ ogeler: kok.l.ogeler.filter(x => x !== s.oid) }) }
                }
            }
        }
    }
}
