import QtQuick
import QtQuick.Controls.Basic as B
import QtQuick.Dialogs
import vantage
import "birakma.mjs" as Birak

B.ApplicationWindow {
    id: ana
    width: 1240; height: 780; minimumWidth: 860; minimumHeight: 520
    visible: true
    title: "Vantage"
    color: Tema.zemin
    property string sayfa: "kitaplik"

    Component.onCompleted: {
        Depo.ac();
        sayfa = Depo.sirali.length ? "kitaplik" : "bul";
        if (sayfa === "bul") bul.basla();
        for (const a of JSON.parse(Arka.acilis())) disaridan(a);
    }
    onSayfaChanged: if (sayfa === "bul") bul.basla()
    onActiveChanged: if (active) Depo.cagir({ is: "durum" })

    function git(s) { sayfa = s; ({ kitaplik: kitaplik, bul: bul, listeler: listeler })[s]?.forceActiveFocus(); }
    function yolEkle(l, onay) {
        const y = Depo.iste({ is: "ekle", yollar: l, onay: onay === true });
        if (y?.sor) { klasorSor.yollar = l; klasorSor.metin = y.sor.adet + " dosya kitaplığa kopyalanacak (" + y.sor.boyut + ")."; klasorSor.open(); }
        else if (y) sayfa = "kitaplik";
    }
    function baglantiEkle(a) { return Depo.iste({ is: "baglanti", adres: a }) !== null; }
    function birak(adresler, html, metin) {
        const r = Birak.ayikla(adresler, html, metin);
        if (r.dosyalar.length) yolEkle(r.dosyalar); else if (r.baglantilar.length) r.baglantilar.forEach(baglantiEkle);
        return r.dosyalar.length + r.baglantilar.length > 0;
    }
    /** Komut satırından ya da ikinci açılıştan gelen adres. */
    function disaridan(a) { if (a.startsWith("vantage:")) return; if (a.startsWith("https://")) baglantiEkle(a); else yolEkle([a]); }

    Connections {
        target: Arka
        function onOlay(ham) { const o = JSON.parse(ham); if (o.olay === "ac") { o.adresler.forEach(ana.disaridan); ana.raise(); ana.requestActivate(); } }
    }
    Connections { target: Depo; function onBildirim(t, m) { serit.goster(t, m); } }

    // İndirilenler'e düşen yeni dosya
    Timer {
        interval: 2500; repeat: true; running: Depo.hazir && (Depo.ayarlar.indirilenler ?? false); triggeredOnStart: true
        onTriggered: { const y = Depo.cagir({ is: "indirilenler" }).yeni ?? []; if (y.length) serit.goster("sor", y.length > 1 ? y.length + " yeni dosya indi" : "İndi: " + y[0].split("/").pop(), "Kitaplığa ekle", () => ana.yolEkle(y, true)); }
    }

    Shortcut { sequences: [StandardKey.Paste]; enabled: !(ana.activeFocusItem instanceof TextInput); onActivated: { pano.clear(); pano.paste(); if (pano.text && !ana.birak(pano.text.split(/\s*\n\s*/).filter(x => /^(file|https?):\/\//.test(x)), "", pano.text)) serit.goster("hata", "Panoda dosya ya da bağlantı yok"); } }
    Shortcut { sequences: [StandardKey.Find]; onActivated: { if (ana.sayfa !== "bul") ana.sayfa = "bul"; bul.odakla(); } }
    Shortcut { sequences: [StandardKey.Open]; onActivated: dosyaSec.open() }
    Shortcut { sequences: ["Ctrl+1"]; onActivated: ana.git("kitaplik") }
    Shortcut { sequences: ["Ctrl+2"]; onActivated: ana.git("bul") }
    Shortcut { sequences: ["Ctrl+3"]; onActivated: ana.git("listeler") }
    Shortcut { sequences: [StandardKey.Quit]; onActivated: Qt.quit() }
    TextEdit { id: pano; visible: false }

    // Kenar
    Rectangle {
        id: kenar
        width: 212; height: parent.height; color: Tema.yan
        Column {
            x: 10; y: 14; width: parent.width - 20; spacing: 2
            component Madde: B.AbstractButton {
                id: m
                required property string kod
                property string simge
                property int sayi: 0
                readonly property bool secili: ana.sayfa === kod
                width: parent.width; height: 38; hoverEnabled: true; focusPolicy: Qt.TabFocus
                Accessible.name: text; Accessible.role: Accessible.PageTab
                onClicked: ana.git(kod)
                Keys.onReturnPressed: click()
                background: Rectangle { radius: Tema.r; color: m.secili ? Tema.yuzey2 : m.hovered ? Tema.yuzey : "transparent"; Odak { hedef: m } }
                contentItem: Item {
                    Simge { x: 8; source: m.simge; color: m.secili ? Tema.vurgu : Tema.soluk; anchors.verticalCenter: parent.verticalCenter }
                    Text { x: 36; text: m.text; font.pixelSize: 14; font.weight: m.secili ? Font.DemiBold : Font.Normal; color: Tema.yazi; anchors.verticalCenter: parent.verticalCenter }
                    Text { anchors.right: parent.right; anchors.rightMargin: 8; visible: m.sayi > 0; text: m.sayi; font.pixelSize: 13; color: Tema.soluk; anchors.verticalCenter: parent.verticalCenter }
                }
            }
            Madde { kod: "kitaplik"; text: "Kitaplık"; simge: "folder-videos-symbolic"; sayi: Depo.sirali.length }
            Madde { kod: "bul"; text: "İnternetten bul"; simge: "globe" }
            Madde { kod: "listeler"; text: "Listeler"; simge: "view-media-playlist"; sayi: Depo.listeler.length }
            Madde { kod: "ayarlar"; text: "Ayarlar"; simge: "configure" }
        }
        // Süren işler
        Column {
            id: isListe
            readonly property var gorunen: Depo.isler.filter(i => i.durum !== "sirada").concat(Depo.isler.filter(i => i.durum === "sirada").slice(0, 1)).slice(0, 4)
            readonly property int kalan: Depo.isler.length - gorunen.length
            anchors.bottom: parent.bottom; anchors.bottomMargin: 14; x: 14; width: parent.width - 28; spacing: 12
            Repeater {
                // Bekleyenler sayıyla geçilir; süren ve sorunlu işler ayrı ayrı görünür.
                model: isListe.gorunen
                Column {
                    id: i
                    required property var modelData
                    readonly property bool surer: ["sirada", "iniyor", "isleniyor"].includes(modelData.durum)
                    width: parent.width; spacing: 4
                    Item {
                        width: parent.width; height: 32
                        Text { width: parent.width - 34; anchors.verticalCenter: parent.verticalCenter; text: i.modelData.ad; textFormat: Text.PlainText; font.pixelSize: 13; color: Tema.yazi; elide: Text.ElideMiddle }
                        Dugme { visible: i.surer || i.modelData.durum === "hata"; anchors.right: parent.right; implicitWidth: 32; implicitHeight: 32; sade: true; simge: "window-close"; ipucu: i.surer ? "İptal et" : "Kapat"; onClicked: i.surer ? Depo.iste({ is: "iptal", id: i.modelData.id }) : Depo.isKapat(i.modelData.id) }
                    }
                    Rectangle { visible: i.surer; width: parent.width; height: 3; radius: 1.5; color: Tema.yuzey2; Rectangle { height: 3; radius: 1.5; color: Tema.vurgu; width: parent.width * i.modelData.oran; Behavior on width { NumberAnimation { duration: Tema.sure(120) } } } }
                    Text { width: parent.width; font.pixelSize: 13; wrapMode: Text.Wrap; color: i.modelData.durum === "hata" ? Tema.hata : Tema.soluk; font.features: { "tnum": 1 }
                        text: ({ sirada: "Sırada", iniyor: Depo.boyutYaz(i.modelData.inen) + (i.modelData.boy ? " / " + Depo.boyutYaz(i.modelData.boy) : ""), isleniyor: i.modelData.oran > 0 ? "Hazırlanıyor, %" + Math.round(i.modelData.oran * 100) : "Hazırlanıyor", bitti: "Eklendi", zaten: "Zaten kitaplıkta", iptal: "İptal edildi", hata: i.modelData.hata })[i.modelData.durum] }
                }
            }
            Item {
                visible: isListe.kalan > 0; width: parent.width; height: 32
                Text { anchors.verticalCenter: parent.verticalCenter; text: isListe.kalan + " iş daha"; font.pixelSize: 13; color: Tema.soluk }
                Dugme { anchors.right: parent.right; anchors.rightMargin: -6; implicitHeight: 32; sade: true; text: "Hepsini durdur"; onClicked: Depo.isler.forEach(i => Depo.cagir({ is: "iptal", id: i.id })) }
            }
        }
    }
    Rectangle { x: kenar.width - 1; width: 1; height: parent.height; color: Tema.cizgi }

    // Sayfalar
    Item {
        id: govde
        anchors { left: kenar.right; right: panel.left; top: parent.top; bottom: parent.bottom }
        Kitaplik {
            id: kitaplik; anchors.fill: parent; visible: ana.sayfa === "kitaplik"; focus: visible
            onEkleIstendi: ekleMenu.popup(kitaplik.width - 260, 52)
            onBulIstendi: { const a = arama; ana.git("bul"); if (a) bul.araBaslat(a); }
            onSilIstendi: ids => { silSor.ids = ids; silSor.baslik = ids.length > 1 ? ids.length + " duvar kâğıdı silinsin mi?" : "“" + Depo.ogeler[ids[0]].ad + "” silinsin mi?"; silSor.open(); }
            onListeIstendi: ids => { listeSor.ids = ids; listeSor.open(); }
            onEtiketIstendi: ids => { etiketSor.ids = ids; etiketSor.open(); }
        }
        Bul { id: bul; anchors.fill: parent; visible: ana.sayfa === "bul"; focus: visible }
        Listeler { id: listeler; anchors.fill: parent; visible: ana.sayfa === "listeler"; focus: visible; onKitaplikIstendi: ana.git("kitaplik"); onYeniIstendi: { listeSor.ids = []; listeSor.open(); } onSilIstendi: l => { listeSil.liste = l; listeSil.open(); } }
        Ayarlar { anchors.fill: parent; visible: ana.sayfa === "ayarlar" }
    }
    Item {
        id: panel
        readonly property bool acik: (ana.sayfa === "kitaplik" && kitaplik.secili.length === 1) || (ana.sayfa === "bul" && bul.secili !== null)
        width: 320; height: parent.height
        x: ana.width - (acik ? width : 0)
        Behavior on x { enabled: ana.visible; NumberAnimation { duration: Tema.sure(170); easing.type: Easing.OutCubic } }
        Ayrinti { anchors.fill: parent; visible: ana.sayfa === "kitaplik" && kitaplik.secili.length === 1; oid: kitaplik.secili.length === 1 ? kitaplik.secili[0] : ""; onSilIstendi: ids => kitaplik.silIstendi(ids); onListeIstendi: ids => kitaplik.listeIstendi(ids); onKapat: kitaplik.secili = [] }
        SonucAyrinti { anchors.fill: parent; visible: ana.sayfa === "bul" && bul.secili !== null; s: bul.secili; onIndir: (s, u) => bul.indir(s, u); onKapat: bul.secili = null; onKitaplikta: oid => { ana.git("kitaplik"); kitaplik.secili = [oid]; } }
    }

    // Bildirim şeridi
    Rectangle {
        id: serit
        property string tur; property string metin; property string eylem; property var is: null
        property bool acik: false
        function goster(t, m, e, f) { tur = t; metin = m; eylem = e ?? ""; is = f ?? null; acik = true; kapan.interval = e ? 12000 : t === "hata" ? 7000 : 3200; kapan.restart(); }
        Timer { id: kapan; onTriggered: serit.acik = false }
        x: kenar.width + (govde.width - width) / 2; y: ana.height - (acik ? height + 20 : -8); z: 20
        opacity: acik ? 1 : 0; visible: opacity > 0
        Behavior on y { NumberAnimation { duration: Tema.sure(180); easing.type: Easing.OutCubic } }
        Behavior on opacity { NumberAnimation { duration: Tema.sure(140) } }
        width: ic.width + 28; height: Math.max(44, yz.height + 20); radius: 6; color: Tema.koyu ? "#f1f2f4" : "#202226"
        Row {
            id: ic; anchors.centerIn: parent; spacing: 10
            Simge { source: serit.tur === "hata" ? "emblem-warning" : serit.tur === "sor" ? "download" : "checkmark"; color: yz.color; anchors.verticalCenter: parent.verticalCenter }
            Text { id: yz; text: serit.metin; textFormat: Text.PlainText; font.pixelSize: 14; color: Tema.koyu ? "#17181b" : "#ffffff"; width: Math.min(implicitWidth, govde.width - (serit.eylem ? 240 : 100)); wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter; Accessible.role: Accessible.AlertMessage; Accessible.name: text }
            Dugme { visible: serit.eylem !== ""; text: serit.eylem; vurgu: true; implicitHeight: 32; onClicked: { serit.acik = false; serit.is(); } }
        }
    }

    // Sürükle bırak
    DropArea {
        anchors.fill: parent
        onEntered: d => { d.accepted = d.hasUrls || d.hasText || d.hasHtml; }
        onDropped: d => { if (!ana.birak(d.urls, d.hasHtml ? d.html : "", d.hasText ? d.text : "")) serit.goster("hata", "Bırakılan şeyde video, GIF ya da bağlantı yok"); d.accept(Qt.CopyAction); }
        Rectangle {
            anchors.fill: parent; visible: parent.containsDrag; color: Tema.koyu ? "#e617181b" : "#e6ffffff"
            Rectangle { anchors.fill: parent; anchors.margins: 12; radius: 8; color: "transparent"; border.width: 2; border.color: Tema.vurgu }
            Text { anchors.centerIn: parent; text: "Kitaplığa eklemek için bırak"; font.pixelSize: 20; font.weight: Font.DemiBold; color: Tema.yazi }
        }
    }

    Menu_ {
        id: ekleMenu
        Secenek { text: "Dosya seç…"; onTriggered: dosyaSec.open() }
        Secenek { text: "Klasör seç…"; onTriggered: klasorSec.open() }
        Secenek { text: "Bağlantı yapıştır…"; onTriggered: { baglantiSor.open(); } }
    }
    FileDialog { id: dosyaSec; title: "Kitaplığa ekle"; fileMode: FileDialog.OpenFiles; nameFilters: ["Video, GIF ve resim (*.mp4 *.m4v *.webm *.mkv *.mov *.avi *.ogv *.gif *.apng *.webp *.avif *.png *.jpg *.jpeg *.jxl)", "Bütün dosyalar (*)"]; onAccepted: ana.yolEkle(selectedFiles.map(String)) }
    FolderDialog { id: klasorSec; title: "Klasör ekle"; onAccepted: ana.yolEkle([String(selectedFolder)]) }

    Pencere { id: klasorSor; property var yollar: []; baslik: "Klasörün tamamı eklensin mi?"; tamam: "Ekle"; onOnaylandi: ana.yolEkle(yollar, true) }
    Pencere { id: silSor; property var ids: []; metin: "Vantage'ın kendi kopyası çöp kutusuna taşınır. Eklediğin asıl dosyaya dokunulmaz."; tamam: "Sil"; onOnaylandi: { kitaplik.secili = []; Depo.iste({ is: "sil", ids }); kitaplik.odakla(); } }
    Pencere { id: listeSil; property var liste: null; baslik: "“" + (liste?.ad ?? "") + "” listesi silinsin mi?"; metin: "Duvar kâğıtları kitaplıkta kalır."; tamam: "Sil"; onOnaylandi: Depo.iste({ is: "liste_sil", id: liste.id }) }
    Pencere {
        id: baglantiSor; baslik: "Bağlantıdan ekle"; metin: "Doğrudan .gif, .mp4 ya da .webm adresi; ya da Wikimedia Commons, NASA, Wallhaven sayfası."; tamam: "İndir"; hazir: bg.text.trim() !== ""
        Alan { id: bg; width: parent.width; placeholderText: "https://"; onAccepted: baglantiSor.onayla(); Accessible.name: "Bağlantı" }
        onOpened: { bg.clear(); bg.forceActiveFocus(); pano.clear(); pano.paste(); if (/^https?:\/\/\S+$/.test(pano.text.trim())) { bg.text = pano.text.trim(); bg.selectAll(); } }
        onOnaylandi: ana.baglantiEkle(bg.text)
    }
    Pencere {
        id: etiketSor; property var ids: []; baslik: ids.length > 1 ? ids.length + " duvar kâğıdını etiketle" : "Etiket ekle"; metin: "Virgülle ayır. Var olan etiketler kalır."; tamam: "Ekle"; hazir: et.text.trim() !== ""
        Alan { id: et; width: parent.width; onAccepted: etiketSor.onayla(); Accessible.name: "Etiketler" }
        onOpened: { et.clear(); et.forceActiveFocus(); }
        onOnaylandi: Depo.iste({ is: "oge_duzenle", ids, etiket_ekle: et.text.split(",") })
    }
    Pencere {
        id: listeSor; property var ids: []; property string sec: ""
        baslik: ids.length ? "Listeye ekle" : "Yeni liste"; tamam: ids.length && sec ? "Ekle" : "Oluştur"; hazir: sec !== "" || la.text.trim() !== ""
        Secim { width: parent.width; visible: listeSor.ids.length > 0 && Depo.listeler.length > 0; deger: listeSor.sec; onSecildi: d => { listeSor.sec = d; if (!d) la.forceActiveFocus(); } model: Depo.listeler.map(l => ({ deger: l.id, ad: l.ad })).concat([{ deger: "", ad: "Yeni liste…" }]) }
        Alan { id: la; width: parent.width; visible: listeSor.sec === ""; placeholderText: "Liste adı"; onAccepted: listeSor.onayla(); Accessible.name: "Liste adı" }
        onOpened: { la.clear(); sec = ids.length && Depo.listeler.length ? Depo.listeler[0].id : ""; if (!sec) la.forceActiveFocus(); }
        onOnaylandi: {
            const e = Depo.listeler.find(l => l.id === sec);
            const y = Depo.iste({ is: "liste_kaydet", liste: e ? Object.assign({}, e, { ogeler: e.ogeler.concat(ids) }) : { ad: la.text, ogeler: ids } });
            if (y) { listeler.lid = y.id; if (!ids.length) ana.git("listeler"); else serit.goster("tamam", "“" + (e?.ad ?? la.text.trim()) + "” listesine eklendi"); kitaplik.secili = []; }
        }
    }
}
