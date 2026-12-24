import QtQuick
import "../mantik/yerlesim.mjs" as Yerlesim

// Durağan resim, ya da ffmpeg olmadığı için çevrilememiş GIF/WebP.
Item {
    id: kok
    property var oge
    property url kaynak
    property bool oynuyor: true
    readonly property bool canli: oge.tur === "hareketli"
    readonly property Item g: canli ? gif : resim
    readonly property bool hazir: g.status === Image.Ready
    readonly property string hata: g.status === Image.Error ? "Dosya açılamadı" : ""
    readonly property real oran: Screen.devicePixelRatio
    readonly property var yer: Yerlesim.yer(width, height, oge.w || g.implicitWidth, oge.h || g.implicitHeight, oge, oran)

    Image {
        id: resim
        x: kok.yer.x; y: kok.yer.y; width: kok.yer.w; height: kok.yer.h
        source: kok.canli ? "" : kok.kaynak
        // Büyük resim ekran boyunda açılır; bellekte 8K kopya tutulmaz.
        sourceSize: kok.oge.w > 0 && kok.width > 0 ? Qt.size(Math.min(kok.oge.w, Math.ceil(kok.yer.w * kok.oran)), Math.min(kok.oge.h, Math.ceil(kok.yer.h * kok.oran))) : undefined
        asynchronous: true; cache: false; autoTransform: true; fillMode: Image.Stretch; smooth: true
    }
    AnimatedImage {
        id: gif
        x: kok.yer.x; y: kok.yer.y; width: kok.yer.w; height: kok.yer.h
        source: kok.canli ? kok.kaynak : ""
        asynchronous: true; cache: false; fillMode: Image.Stretch; smooth: true
        speed: kok.oge.hiz / 100
        paused: !kok.oynuyor
    }
}
