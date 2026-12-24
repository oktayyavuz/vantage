import QtQuick
import QtQuick.Controls.Basic as B

// Ortadaki soru penceresi.
B.Popup {
    id: kok
    property string baslik
    property string metin
    property string tamam: "Tamam"
    property bool hazir: true
    default property alias icerik: govde.data
    signal onaylandi()
    parent: B.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(440, parent ? parent.width - 40 : 440)
    padding: 20
    modal: true; focus: true
    B.Overlay.modal: Rectangle { color: "#99000000" }
    background: Rectangle { radius: 8; color: Tema.zemin; border.color: Tema.kenar; border.width: 1 }
    enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Tema.sure(110) } }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: Tema.sure(80) } }
    function onayla() { if (hazir) { onaylandi(); close(); } }
    contentItem: Column {
        spacing: 12
        Text { width: parent.width; text: kok.baslik; font.pixelSize: 17; font.weight: Font.DemiBold; color: Tema.yazi; wrapMode: Text.Wrap; textFormat: Text.PlainText }
        Text { width: parent.width; visible: text !== ""; text: kok.metin; font.pixelSize: 14; color: Tema.soluk; wrapMode: Text.Wrap; lineHeight: 1.25; textFormat: Text.PlainText }
        Column { id: govde; width: parent.width; spacing: 10 }
        Row {
            anchors.right: parent.right; topPadding: 6; spacing: 8
            Dugme { text: "Vazgeç"; onClicked: kok.close() }
            Dugme { id: t; text: kok.tamam; vurgu: true; enabled: kok.hazir; focus: true; onClicked: kok.onayla() }
        }
    }
    onOpened: if (!govde.children.length) t.forceActiveFocus()
}
