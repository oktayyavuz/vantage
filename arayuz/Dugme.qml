import QtQuick
import QtQuick.Controls.Basic as B

B.AbstractButton {
    id: kok
    property string simge: ""
    property bool vurgu: false
    property bool sade: false
    property bool dolu: false
    property color renk: vurgu ? Tema.vurguYazi : Tema.yazi
    property string ipucu: ""
    implicitHeight: 34
    implicitWidth: text === "" ? 34 : ic.implicitWidth + 26
    leftPadding: 0; rightPadding: 0
    hoverEnabled: true
    focusPolicy: Qt.TabFocus
    opacity: enabled ? 1 : 0.45
    Accessible.name: text || ipucu
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()
    background: Rectangle {
        radius: Tema.r
        color: kok.vurgu ? (kok.down || kok.hovered ? Tema.vurguUst : Tema.vurgu) : kok.down ? Tema.yuzey2 : kok.hovered ? Tema.yuzey2 : kok.sade ? "transparent" : Tema.yuzey
        border.width: kok.vurgu || kok.sade ? 0 : 1
        border.color: Tema.cizgi
        Behavior on color { ColorAnimation { duration: Tema.sure(90) } }
        Odak { hedef: kok }
    }
    contentItem: Item {
        Row {
            id: ic
            anchors.centerIn: parent
            spacing: 8
            Simge { source: kok.simge; visible: kok.simge !== ""; color: kok.renk; anchors.verticalCenter: parent.verticalCenter }
            Text { text: kok.text; visible: text !== ""; color: kok.renk; font.pixelSize: 14; font.weight: kok.vurgu ? Font.DemiBold : Font.Normal; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; width: Math.min(implicitWidth, Math.max(20, kok.width > 0 ? kok.width - 20 - (kok.simge ? 24 : 0) : implicitWidth)) }
        }
    }
    B.ToolTip.visible: ipucu !== "" && hovered && !down
    B.ToolTip.delay: 600
    B.ToolTip.text: ipucu
}
