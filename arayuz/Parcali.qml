import QtQuick
import QtQuick.Controls.Basic as B

// Yan yana seçenekler; seçilenin altı çizilir. model: [{ deger, ad }]
Row {
    id: kok
    property var model: []
    property var deger
    signal secildi(var deger)
    spacing: 2
    Accessible.role: Accessible.PageTabList
    Repeater {
        model: kok.model
        B.AbstractButton {
            id: d
            required property var modelData
            readonly property bool secili: modelData.deger === kok.deger
            implicitHeight: 34; implicitWidth: y.implicitWidth + 20
            hoverEnabled: true; focusPolicy: Qt.TabFocus
            Accessible.role: Accessible.PageTab; Accessible.name: modelData.ad; Accessible.checked: secili
            onClicked: kok.secildi(modelData.deger)
            Keys.onReturnPressed: click()
            contentItem: Text { id: y; text: d.modelData.ad; font.pixelSize: 14; font.weight: d.secili ? Font.DemiBold : Font.Normal; color: d.secili || d.hovered ? Tema.yazi : Tema.soluk; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
            background: Item {
                Rectangle { width: parent.width - 20; x: 10; height: 2; anchors.bottom: parent.bottom; color: Tema.vurgu; scale: d.secili ? 1 : 0; Behavior on scale { NumberAnimation { duration: Tema.sure(160); easing.type: Easing.OutCubic } } }
                Odak { hedef: d }
            }
        }
    }
}
