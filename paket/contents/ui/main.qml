import QtQuick
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid
import "ogeler"
import "mantik/is.mjs" as Is
import "mantik/sira.mjs" as Sira
import "mantik/yerlesim.mjs" as Yerlesim

// Oynatıcı. Ne oynayacağını Vantage uygulaması "Oynat" ayarına yazar; burası yalnız oynatır ve gerektiğinde durur.
WallpaperItem {
    id: kok

    readonly property var ayar: kok.configuration
    readonly property var is: Is.coz(ayar.Oynat)
    property int sira: 0
    // Açılmayan dosya atlanır; hiçbiri açılmazsa yedek resim görünür.
    property var bozuk: ({})
    property bool elle: false
    readonly property bool bos: !is || is.ogeler.every(o => bozuk[o.yol])
    property Item ust: y1
    property Item alt: y2

    loading: true
    Timer { interval: 8000; running: kok.loading; onTriggered: kok.loading = false }

    onIsChanged: { bozuk = {}; Qt.callLater(yenile); }
    Component.onCompleted: {
        if (is?.degisim === "acilis" && is.ogeler.length > 1) { ayar.Atla++; ayar.writeConfig(); }
        yenile();
    }

    function yenile() {
        if (!is) { ust.ver(null); alt.ver(null); loading = false; return; }
        const simdi = Date.now(), n = is.ogeler.length;
        let i = Sira.secili(is, simdi, ayar.Atla);
        for (let k = 0; k < n && bozuk[is.ogeler[i].yol]; k++) i = (i + 1) % n;
        sira = i;
        goster(is.ogeler[i]);
        const k = Sira.kalan(is, simdi);
        saat.stop(); if (k > 0) { saat.interval = k; saat.start(); }
    }
    function goster(o) {
        if (bozuk[o.yol]) { ust.ver(null); loading = false; return; }
        if (ust.ayni(o) && !gecis.running) { alt.ver(null); ust.ver(o); return; }
        if (gecis.running) gecis.complete();
        if (ust.ayni(o)) { ust.ver(o); return; }
        alt.opacity = 0; alt.ver(o);
        if (alt.hazir) ac(); else if (alt.hata !== "") Qt.callLater(atla, alt);
    }
    function ac() { if (alt.oge === null || gecis.running) return; loading = false; gecis.start(); }
    function atla(y) {
        if (y.oge === null || y.hata === "") return;
        const b = Object.assign({}, bozuk); b[y.oge.yol] = true; bozuk = b;
        console.warn("Vantage: " + y.hata + ": " + y.oge.yol);
        y.ver(null); Qt.callLater(yenile);
    }
    Timer { id: saat; onTriggered: kok.yenile() }
    // Uykudan dönünce ya da pencere altından çıkınca sıra yeniden hesaplanır.
    Connections { target: durdurucu; function onGorunurChanged() { if (durdurucu.gorunur && kok.is?.ogeler.length > 1) kok.yenile(); } }

    // Masaüstüne bırakılan dosya hemen oynar.
    onOpenUrlRequested: url => {
        if (!Is.tur(url)) return;
        ayar.Oynat = JSON.stringify(Is.tekOge(String(url))); ayar.Atla = 0; ayar.writeConfig();
    }
    contextualActions: [sonraki, durdur, ac_]
    PlasmaCore.Action {
        id: sonraki
        text: "Sonraki duvar kâğıdı"
        icon.name: "media-skip-forward"
        visible: (kok.is?.ogeler.length ?? 0) > 1
        onTriggered: { kok.ayar.Atla++; kok.ayar.writeConfig(); kok.yenile(); }
    }
    PlasmaCore.Action {
        id: durdur
        text: kok.elle ? "Duvar kâğıdını sürdür" : "Duvar kâğıdını durdur"
        icon.name: kok.elle ? "media-playback-start" : "media-playback-pause"
        visible: kok.is !== null
        onTriggered: kok.elle = !kok.elle
    }
    PlasmaCore.Action {
        id: ac_
        text: "Vantage'ı aç"
        icon.name: "io.github.oktayyavuz.vantage"
        onTriggered: Qt.openUrlExternally("vantage:ac")
    }

    Durdurucu {
        id: durdurucu
        ekran: Qt.rect(kok.Screen.virtualX, kok.Screen.virtualY, kok.Screen.width, kok.Screen.height)
        pencereKurali: kok.ayar.PencereDurdur
        pilKurali: kok.ayar.PilDurdur
        hareketKurali: kok.ayar.HareketUy
        elle: kok.elle
    }

    Rectangle { anchors.fill: parent; color: "black" }
    // Hiçbir şey seçili değilken (ya da dosya silinmişse) Plasma'nın kendi resmi.
    Image {
        anchors.fill: parent
        visible: kok.bos && kok.ust.oge === null
        source: visible ? "file:///usr/share/wallpapers/Next/contents/images/" + (width > height * 2.4 ? "7680x2160.png" : height > width ? "1440x2960.png" : "5120x2880.png") : ""
        sourceSize: Qt.size(Math.ceil(width * Screen.devicePixelRatio), 0)
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
    }

    // Oturum açılırken video hazır olana dek kendi kapağı durur; küçük dosya olduğu için ilk karede yetişir.
    Image {
        id: kapak
        readonly property var oge: kok.is?.ogeler[kok.sira] ?? null
        readonly property var yer: oge ? Yerlesim.yer(parent.width, parent.height, oge.w || implicitWidth, oge.h || implicitHeight, oge, Screen.devicePixelRatio) : null
        x: yer?.x ?? 0; y: yer?.y ?? 0; width: yer?.w ?? 0; height: yer?.h ?? 0
        visible: !kok.bos && kok.ust.oge === null
        source: visible ? Is.kapak(oge) : ""
        fillMode: Image.Stretch; smooth: true
        Rectangle { anchors.fill: parent; color: "black"; opacity: (kapak.oge?.karartma ?? 0) / 100; visible: opacity > 0 }
    }

    component Katman: Yuva {
        anchors.fill: parent
        clip: true
        oynuyor: !durdurucu.duruyor
        z: kok.ust === this ? 0 : 1
        onHazirChanged: if (hazir) { if (kok.alt === this) kok.ac(); }
        onHataChanged: if (hata !== "") Qt.callLater(kok.atla, this)
    }
    Katman { id: y1 }
    Katman { id: y2; opacity: 0 }
    NumberAnimation {
        id: gecis
        target: kok.alt; property: "opacity"; from: 0; to: 1
        // Hareket kapalıyken beklemeden görünür; ilk açılışta kapağın üstüne kısa geçişle açılır.
        duration: durdurucu.neden === "hareket" || !durdurucu.gorunur ? 0 : kok.ust.oge === null ? (kapak.status === Image.Ready ? 300 : 0) : 700
        easing.type: Easing.InOutQuad
        onFinished: { const e = kok.ust; kok.ust = kok.alt; kok.alt = e; e.ver(null); e.opacity = 0; kok.ust.opacity = 1; }
    }
}
