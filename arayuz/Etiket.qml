import QtQuick
// Görüntünün üstünde okunabilen küçük yazı.
Rectangle {
    id: kok
    property alias text: t.text
    property bool nokta: false
    width: t.width + (nokta ? 25 : 12); height: 22; radius: 3; color: "#d9101113"
    Rectangle { visible: kok.nokta; x: 7; width: 7; height: 7; radius: 3.5; color: "#ff6b3d"; anchors.verticalCenter: parent.verticalCenter }
    Text { id: t; anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter; font.pixelSize: 13; color: "#f4f5f7"; font.features: { "tnum": 1 } }
}
