import QtQuick
// Ad / değer satırı; uzun değer alt satıra iner. Adresi varsa tıklanır.
Item {
    id: kok
    property string ad
    property string deger
    property string adres
    width: parent.width; height: visible ? Math.max(20, d.implicitHeight) : 0
    visible: deger !== ""
    Text { text: kok.ad; font.pixelSize: 13; color: Tema.soluk; width: 84 }
    Text {
        id: d
        x: 88; width: parent.width - 88
        text: kok.deger; textFormat: Text.PlainText; font.pixelSize: 13; color: Tema.yazi; wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight
        font.underline: kok.adres !== "" ; activeFocusOnTab: kok.adres !== ""
        Accessible.role: kok.adres ? Accessible.Link : Accessible.StaticText; Accessible.name: kok.ad + ": " + text
        Keys.onReturnPressed: if (kok.adres) Depo.iste({ is: "ac", adres: kok.adres })
        Rectangle { visible: d.activeFocus; anchors.fill: parent; anchors.margins: -3; color: "transparent"; border.width: 2; border.color: Tema.vurgu; radius: 3 }
        HoverHandler { enabled: kok.adres !== ""; cursorShape: Qt.PointingHandCursor }
        TapHandler { enabled: kok.adres !== ""; onTapped: Depo.iste({ is: "ac", adres: kok.adres }) }
    }
}
