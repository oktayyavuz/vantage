import QtQuick
import QtQuick.Controls.Basic as B

B.Switch {
    id: kok
    implicitHeight: 34
    font.pixelSize: 14
    spacing: 10; padding: 0
    indicator: Rectangle {
        x: 0; anchors.verticalCenter: parent.verticalCenter
        width: 36; height: 20; radius: 10
        color: kok.checked ? Tema.vurgu : "transparent"; border.width: kok.checked ? 0 : 1; border.color: Tema.kenar
        Rectangle { width: 14; height: 14; radius: 7; y: 3; x: kok.checked ? 19 : 3; color: kok.checked ? Tema.vurguYazi : Tema.soluk; Behavior on x { NumberAnimation { duration: Tema.sure(130); easing.type: Easing.OutCubic } } }
        Odak { hedef: kok; radius: 12 }
    }
    contentItem: Text { leftPadding: 46; text: kok.text; font: kok.font; color: Tema.yazi; verticalAlignment: Text.AlignVCenter; wrapMode: Text.Wrap }
}
