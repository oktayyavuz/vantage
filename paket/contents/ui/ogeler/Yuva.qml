import QtQuick
import "../mantik/is.mjs" as Is

// Tek duvar kâğıdı. main.qml'de iki tane vardır: yenisi hazır olunca eskisinin üstüne açılır.
Item {
    id: kok
    property var oge: null
    property bool oynuyor: true
    readonly property string hata: !yukle.active ? "" : yukle.status === Loader.Error ? "Video oynatmak için qt6-multimedia gerekli" : yukle.item?.hata ?? ""
    readonly property bool hazir: yukle.item?.hazir ?? false

    function ayni(o) { return oge !== null && o !== null && oge.yol === o.yol && oge.tur === o.tur; }
    /** Aynı dosyaysa yalnız ayarı değişir, oynatma kesilmez. */
    function ver(o) {
        if (ayni(o)) { oge = o; return; }
        yukle.active = false; oge = o;
        if (o === null) return;
        yukle.setSource(o.tur === "video" ? "Medya.qml" : "Resim.qml", { oge: o, kaynak: Is.adres(o.yol), oynuyor: oynuyor });
        yukle.active = true;
    }
    Loader {
        id: yukle
        anchors.fill: parent
        active: false
        onLoaded: { item.oge = Qt.binding(() => kok.oge ?? Is.VARSAYILAN); item.oynuyor = Qt.binding(() => kok.oynuyor); }
    }
    Rectangle { anchors.fill: parent; color: "black"; opacity: (kok.oge?.karartma ?? 0) / 100; visible: opacity > 0 }
}
