import QtQuick
import QtQuick.Controls.Basic as B
B.ScrollBar {
    id: kok
    minimumSize: 0.06
    implicitWidth: 10
    contentItem: Rectangle { radius: 3; color: Tema.kenar; opacity: kok.size < 1 ? (kok.pressed || kok.hovered ? 0.95 : 0.55) : 0; Behavior on opacity { NumberAnimation { duration: Tema.sure(120) } } }
}
