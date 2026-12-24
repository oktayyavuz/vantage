import QtQuick
import QtQuick.Controls.Basic as B

// Ad, değer ve kaydırıcı. Bırakınca değil, sürerken de bildirir (gecikmeyi alan taraf koyar).
Column {
    id: kok
    property string ad
    property string birim: "%"
    property alias from: s.from
    property alias to: s.to
    property alias adim: s.stepSize
    property real deger
    property string yazi: Math.round(s.value) + birim
    signal degisti(real deger)
    spacing: 0
    Item {
        width: parent.width; height: 20
        Text { text: kok.ad; font.pixelSize: 13; color: Tema.soluk }
        Text { anchors.right: parent.right; text: kok.yazi; font.pixelSize: 13; color: Tema.yazi; font.features: { "tnum": 1 } }
    }
    B.Slider {
        id: s
        width: parent.width; height: 32; padding: 0
        value: kok.deger
        stepSize: 5; snapMode: B.Slider.SnapAlways
        Accessible.name: kok.ad
        onMoved: kok.degisti(value)
        background: Rectangle { y: 14; width: s.width; height: 4; radius: 2; color: Tema.yuzey2; Rectangle { width: s.visualPosition * parent.width; height: 4; radius: 2; color: Tema.vurgu } }
        handle: Rectangle { x: s.visualPosition * (s.width - width); y: 8; width: 16; height: 16; radius: 8; color: Tema.yazi; Odak { hedef: s; radius: 10 } }
    }
}
