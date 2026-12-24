import QtQuick
import QtQuick.Controls.Basic as B

// Açılır seçim. model: [{ deger, ad }]
B.ComboBox {
    id: kok
    property var deger
    signal secildi(var deger)
    textRole: "ad"; valueRole: "deger"
    implicitHeight: 34
    implicitWidth: 150
    font.pixelSize: 14
    hoverEnabled: true
    currentIndex: { const l = model ?? []; for (let i = 0; i < l.length; i++) if (l[i].deger === deger) return i; return -1; }
    onActivated: i => secildi(model[i].deger)
    background: Rectangle { radius: Tema.r; color: kok.hovered || kok.down ? Tema.yuzey2 : Tema.yuzey; border.width: kok.visualFocus ? 2 : 1; border.color: kok.visualFocus ? Tema.vurgu : Tema.cizgi }
    contentItem: Text { leftPadding: 11; rightPadding: 26; text: kok.displayText; font: kok.font; color: Tema.yazi; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }
    indicator: Simge { source: "arrow-down"; color: Tema.soluk; x: kok.width - width - 9; anchors.verticalCenter: parent.verticalCenter }
    delegate: B.ItemDelegate {
        required property var modelData
        required property int index
        width: ListView.view.width; height: 34
        highlighted: kok.highlightedIndex === index
        contentItem: Text { text: modelData.ad; font.pixelSize: 14; color: Tema.yazi; font.weight: kok.currentIndex === index ? Font.DemiBold : Font.Normal; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }
        background: Rectangle { radius: 3; color: highlighted ? Tema.yuzey2 : "transparent" }
    }
    popup: B.Popup {
        y: kok.height + 4; width: Math.max(kok.width, 190); padding: 4
        implicitHeight: Math.min(contentItem.implicitHeight + 8, 340)
        contentItem: ListView { clip: true; implicitHeight: contentHeight; model: kok.popup.visible ? kok.delegateModel : null; currentIndex: kok.highlightedIndex; B.ScrollBar.vertical: Kaydir {} }
        background: Rectangle { radius: Tema.r; color: Tema.koyu ? Tema.yuzey : Tema.zemin; border.color: Tema.kenar; border.width: 1 }
    }
}
