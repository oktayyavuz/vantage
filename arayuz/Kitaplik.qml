import QtQuick
import QtQuick.Controls.Basic as B

FocusScope {
    id: kok
    property var secili: []
    property string arama: ""
    property string suz: "hepsi"
    property string etiket: ""
    property int capa: -1
    signal ekleIstendi()
    signal bulIstendi()
    signal silIstendi(var ids)
    signal listeIstendi(var ids)
    signal etiketIstendi(var ids)

    readonly property var gorunen: {
        const a = arama.toLocaleLowerCase("tr").trim().split(/\s+/).filter(x => x), s = Depo.ayarlar.siralama;
        const l = Depo.sirali.filter(o => {
            if (suz === "favori" && !o.favori) return false;
            if (suz === "video" && o.tur === "gorsel") return false;
            if (suz === "gorsel" && o.tur !== "gorsel") return false;
            if (etiket && !o.etiketler.includes(etiket)) return false;
            if (!a.length) return true;
            const m = [o.ad, o.kaynak.yazar, o.kaynak.ad, ...o.etiketler].join(" ").toLocaleLowerCase("tr");
            return a.every(k => m.includes(k));
        });
        const f = { yeni: (x, y) => y.eklenme - x.eklenme, ad: (x, y) => x.ad.localeCompare(y.ad, "tr"), sure: (x, y) => y.sure - x.sure, boyut: (x, y) => y.boyut - x.boyut }[s] ?? ((x, y) => 0);
        return l.sort(f).map(o => o.id);
    }
    onGorunenChanged: Qt.callLater(esitle)
    // En az üç duvar kâğıdında geçen etiketler, kalabalıktan aza.
    readonly property var etiketler: {
        const n = {}; for (const o of Depo.sirali) for (const e of o.etiketler) n[e] = (n[e] ?? 0) + 1;
        return Object.keys(n).filter(e => n[e] > 2).sort((x, y) => n[y] - n[x] || x.localeCompare(y, "tr")).slice(0, 24);
    }
    onEtiketlerChanged: if (etiket && !etiketler.includes(etiket)) etiket = ""
    Component.onCompleted: esitle()

    function esitle() {
        Depo.esitle(model, gorunen);
        const y = secili.filter(i => Depo.ogeler[i]); if (y.length !== secili.length) secili = y;
    }
    function sec(id, i, tus) {
        if (tus & Qt.ShiftModifier && capa >= 0) { const [a, b] = capa < i ? [capa, i] : [i, capa]; secili = gorunen.slice(a, b + 1); }
        else if (tus & Qt.ControlModifier) { secili = secili.includes(id) ? secili.filter(x => x !== id) : [...secili, id]; capa = i; }
        else { secili = [id]; capa = i; }
        izgara.currentIndex = i;
    }
    function odakla() { izgara.forceActiveFocus(); }
    ListModel { id: model }

    // Araç çubuğu
    Item {
        id: cubuk
        width: parent.width; height: 58
        Alan { id: ara; x: 20; anchors.verticalCenter: parent.verticalCenter; width: cubuk.dar ? kok.width - sagd.width - 122 - 56 : Math.max(130, Math.min(260, kok.width - 460)); simge: "search"; silinir: true; placeholderText: "Kitaplıkta ara"; onTextChanged: kok.arama = text; Keys.onDownPressed: kok.odakla(); Keys.onEscapePressed: { clear(); kok.odakla(); } }
        readonly property var suzler: [{ deger: "hepsi", ad: "Hepsi" }, { deger: "favori", ad: "Favoriler" }, { deger: "video", ad: "Hareketli" }, { deger: "gorsel", ad: "Resim" }]
        readonly property bool dar: width < 540
        // Dar pencerede sekmeler açılır seçime döner.
        readonly property bool genis: width > ara.width + sek.width + sagd.width + 70
        Parcali { id: sek; visible: cubuk.genis; anchors.left: ara.right; anchors.leftMargin: 10; anchors.verticalCenter: parent.verticalCenter; deger: kok.suz; onSecildi: d => kok.suz = d; model: cubuk.suzler }
        Secim { visible: !cubuk.genis; anchors.left: ara.right; anchors.leftMargin: 8; anchors.verticalCenter: parent.verticalCenter; width: 122; deger: kok.suz; onSecildi: d => kok.suz = d; model: cubuk.suzler; Accessible.name: "Süzgeç" }
        Row {
            id: sagd
            anchors.right: parent.right; anchors.rightMargin: 20; anchors.verticalCenter: parent.verticalCenter; spacing: 8
            Secim { visible: cubuk.width > 420; width: 134; deger: Depo.ayarlar.siralama; onSecildi: d => Depo.ayarla({ siralama: d }); model: [{ deger: "yeni", ad: "Son eklenen" }, { deger: "ad", ad: "Ada göre" }, { deger: "sure", ad: "En uzun" }, { deger: "boyut", ad: "En büyük" }]; Accessible.name: "Sıralama" }
            Dugme { text: cubuk.dar ? "" : "Ekle"; ipucu: cubuk.dar ? "Ekle" : ""; simge: "list-add"; onClicked: kok.ekleIstendi() }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Tema.cizgi }
    }

    ListView {
        id: serit
        anchors { top: cubuk.bottom; left: parent.left; right: parent.right; leftMargin: 10; rightMargin: 10 }
        height: kok.etiketler.length ? 42 : 0; visible: height > 0
        orientation: ListView.Horizontal; clip: true; boundsBehavior: Flickable.StopAtBounds
        model: kok.etiketler
        delegate: Dugme {
            required property string modelData
            readonly property bool sec: kok.etiket === modelData
            y: 4; sade: true; height: 34; text: modelData.length < 4 ? modelData.toUpperCase() : modelData.replace(/(^|\s)\S/g, h => h.toUpperCase()); renk: sec ? Tema.vurgu : hovered ? Tema.yazi : Tema.soluk
            Accessible.checked: sec
            onClicked: { kok.etiket = sec ? "" : modelData; izgara.contentY = -izgara.topMargin; }
        }
    }
    GridView {
        id: izgara
        anchors { left: parent.left; right: parent.right; top: serit.bottom; bottom: parent.bottom; leftMargin: 14 }
        topMargin: 14; bottomMargin: kok.secili.length > 1 ? 80 : 20
        clip: true; focus: true
        readonly property int sutun: Math.max(1, Math.round((width - 14) / Depo.ayarlar.boy))
        cellWidth: Math.floor((width - 14) / sutun)
        cellHeight: Math.round((cellWidth - 12) * 9 / 16) + 54
        cacheBuffer: 400
        model: model
        currentIndex: -1
        boundsBehavior: Flickable.StopAtBounds
        keyNavigationEnabled: true
        B.ScrollBar.vertical: Kaydir {}
        move: Transition { enabled: !Tema.hareketsiz; NumberAnimation { properties: "x,y"; duration: 180; easing.type: Easing.OutCubic } }
        displaced: move
        Keys.onPressed: e => {
            const id = currentIndex >= 0 && currentIndex < model.count ? model.get(currentIndex).oid : "";
            if (e.key === Qt.Key_A && e.modifiers & Qt.ControlModifier) { kok.secili = kok.gorunen.slice(); e.accepted = true; }
            else if (e.key === Qt.Key_Escape) { kok.secili = []; e.accepted = true; }
            else if (!id) return;
            else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) { Depo.uygula({ oge: id }); e.accepted = true; }
            else if (e.key === Qt.Key_Space) { kok.sec(id, currentIndex, e.modifiers | Qt.ControlModifier); e.accepted = true; }
            else if (e.key === Qt.Key_Delete) { kok.silIstendi(kok.secili.length ? kok.secili : [id]); e.accepted = true; }
            else if (e.key === Qt.Key_F && !e.modifiers) { Depo.iste({ is: "oge_duzenle", ids: [id], favori: !Depo.ogeler[id].favori }); e.accepted = true; }
        }
        onCurrentIndexChanged: if (activeFocus && currentIndex >= 0 && kok.secili.length < 2 && currentIndex < model.count) { kok.secili = [model.get(currentIndex).oid]; kok.capa = currentIndex; }
        TapHandler { onTapped: (p) => { if (izgara.indexAt(p.position.x + izgara.contentX, p.position.y + izgara.contentY) < 0) kok.secili = []; } }

        delegate: Item {
            id: h
            required property int index
            required property string oid
            readonly property var o: Depo.ogeler[oid] ?? null
            readonly property bool secili: kok.secili.includes(oid)
            width: izgara.cellWidth; height: izgara.cellHeight
            Accessible.role: Accessible.ListItem; Accessible.name: o?.ad ?? ""
            HoverHandler { id: ust }
            Kare {
                id: kare
                x: 6; y: 2; width: h.width - 12; height: Math.round(width * 9 / 16)
                kapak: h.o?.kapak_yol ?? ""; klip: h.o?.klip_yol ?? ""
                oynat: ust.hovered; secili: h.secili
                odak: izgara.activeFocus && izgara.currentIndex === h.index
                Etiket { x: 6; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; readonly property var n: Depo.nerede(h.oid); visible: n.length > 0; text: n.length > 1 || Depo.ekranlar.length < 2 ? (n[0] === "Kilit ekranı" && n.length === 1 ? n[0] : "Ekranda") : n[0] ?? ""; nokta: true }
                Etiket { anchors.right: parent.right; anchors.rightMargin: 6; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; text: Depo.sureYaz(h.o?.sure ?? 0); visible: h.o?.tur !== "gorsel" && text !== "" && !ust.hovered }
            }
            TapHandler {
                acceptedButtons: Qt.LeftButton
                onTapped: (p, b) => { izgara.forceActiveFocus(); kok.sec(h.oid, h.index, point.modifiers); }
                onDoubleTapped: Depo.uygula({ oge: h.oid })
            }
            TapHandler { acceptedButtons: Qt.RightButton; onTapped: { if (!h.secili) kok.sec(h.oid, h.index, 0); menu.popup(); } }
            Text { id: ad; x: 6; y: kare.y + kare.height + 7; width: h.width - 12 - (yildiz.visible ? 30 : 0); text: h.o?.ad ?? ""; textFormat: Text.PlainText; font.pixelSize: 14; color: Tema.yazi; elide: Text.ElideRight }
            Text { x: 6; anchors.top: ad.bottom; anchors.topMargin: 1; width: ad.width; text: Depo.birles([h.o?.bicim ?? "", Depo.boyYaz(h.o?.genislik, h.o?.yukseklik)]); font.pixelSize: 13; color: Tema.soluk; elide: Text.ElideRight }
            Dugme {
                id: yildiz
                visible: ust.hovered || (h.o?.favori ?? false)
                anchors.right: parent.right; anchors.rightMargin: 2; y: kare.y + kare.height + 5; implicitWidth: 32; implicitHeight: 32; sade: true; focusPolicy: Qt.NoFocus
                simge: h.o?.favori ? "starred-symbolic" : "non-starred-symbolic"; renk: h.o?.favori ? Tema.vurgu : Tema.soluk
                ipucu: h.o?.favori ? "Favorilerden çıkar" : "Favorilere ekle"
                onClicked: Depo.iste({ is: "oge_duzenle", ids: [h.oid], favori: !h.o.favori })
            }
        }
    }

    Menu_ {
        id: menu
        Secenek { text: kok.secili.length > 1 ? kok.secili.length + " duvar kâğıdını listeye ekle…" : "Duvar kâğıdı yap"; onTriggered: kok.secili.length > 1 ? kok.listeIstendi(kok.secili) : Depo.uygula({ oge: kok.secili[0] }) }
        Secenek { text: "Kilit ekranına koy"; gizli: kok.secili.length > 1; onTriggered: Depo.uygula({ oge: kok.secili[0] }, null, true) }
        Secenek { text: "Listeye ekle…"; gizli: kok.secili.length > 1; onTriggered: kok.listeIstendi(kok.secili) }
        Secenek { text: "Etiketle…"; onTriggered: kok.etiketIstendi(kok.secili) }
        Secenek { text: "Sil"; onTriggered: kok.silIstendi(kok.secili) }
    }

    // Boş haller
    Column {
        anchors.centerIn: izgara; width: Math.min(380, izgara.width - 60); spacing: 12
        visible: Depo.hazir && kok.gorunen.length === 0
        readonly property bool bos: Depo.sirali.length === 0
        Text { width: parent.width; text: parent.bos ? "Kitaplık boş" : kok.arama ? "“" + kok.arama + "” için bir şey yok" : "Burada henüz bir şey yok"; font.pixelSize: 18; font.weight: Font.DemiBold; color: Tema.yazi; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; textFormat: Text.PlainText }
        Text { width: parent.width; text: parent.bos ? "Dosya ya da klasör sürükleyip bırakabilir, internetten indirebilirsin." : kok.arama ? "İnternetteki kaynaklarda da arayabilirsin." : "Yıldıza basınca duvar kâğıdı favorilere girer."; font.pixelSize: 14; color: Tema.soluk; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap }
        Row { anchors.horizontalCenter: parent.horizontalCenter; spacing: 8; topPadding: 4; visible: parent.bos || kok.arama !== ""
            Dugme { text: "İnternetten bul"; vurgu: true; onClicked: kok.bulIstendi() }
            Dugme { text: "Dosya ekle"; visible: Depo.sirali.length === 0; onClicked: kok.ekleIstendi() }
        }
    }

    // Çoklu seçim
    Rectangle {
        anchors.horizontalCenter: izgara.horizontalCenter
        y: kok.secili.length > 1 ? parent.height - height - 16 : parent.height + 4
        Behavior on y { NumberAnimation { duration: Tema.sure(180); easing.type: Easing.OutCubic } }
        width: s.width + 24; height: 52; radius: 8; color: Tema.koyu ? Tema.yuzey : Tema.zemin; border.width: 1; border.color: Tema.kenar
        Row {
            id: s; anchors.centerIn: parent; spacing: 6
            Text { text: kok.secili.length + " seçili"; font.pixelSize: 14; font.weight: Font.DemiBold; color: Tema.yazi; anchors.verticalCenter: parent.verticalCenter; rightPadding: 10; leftPadding: 6 }
            Dugme { sade: true; text: "Listeye ekle"; onClicked: kok.listeIstendi(kok.secili) }
            Dugme { sade: true; text: "Etiketle"; onClicked: kok.etiketIstendi(kok.secili) }
            Dugme { sade: true; text: "Sil"; onClicked: kok.silIstendi(kok.secili) }
            Dugme { sade: true; simge: "window-close"; ipucu: "Seçimi bırak"; onClicked: kok.secili = [] }
        }
    }
}
