import QtQuick
import QtQuick.Controls.Basic as B
B.MenuItem {
    id: kok
    property bool gizli: false
    visible: !gizli; height: gizli ? 0 : 34; implicitHeight: 34
    contentItem: Text { text: kok.text; font.pixelSize: 14; color: Tema.yazi; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; leftPadding: 6 }
    background: Rectangle { radius: 3; color: kok.highlighted ? Tema.yuzey2 : "transparent" }
}
