import QtQuick
import QtQuick.Controls.Basic as B

B.TextField {
    id: kok
    property string simge: ""
    property bool silinir: false
    implicitHeight: 34
    leftPadding: simge ? 34 : 11
    rightPadding: silinir && text ? 34 : 11
    font.pixelSize: 14
    color: Tema.yazi
    placeholderTextColor: Tema.soluk
    selectionColor: Tema.vurgu
    selectedTextColor: Tema.vurguYazi
    selectByMouse: true
    background: Rectangle {
        radius: Tema.r; color: Tema.yuzey
        border.width: kok.activeFocus ? 2 : 1
        border.color: kok.activeFocus ? Tema.vurgu : Tema.kenar
        Simge { source: kok.simge; visible: kok.simge !== ""; color: Tema.soluk; x: 10; anchors.verticalCenter: parent.verticalCenter }
    }
    Dugme { visible: kok.silinir && kok.text !== ""; sade: true; simge: "edit-clear"; ipucu: "Temizle"; focusPolicy: Qt.NoFocus; anchors.right: parent.right; height: parent.height; onClicked: { kok.clear(); kok.forceActiveFocus(); kok.editingFinished(); } }
}
