import QtQuick
// Klavye odağı çerçevesi.
Rectangle { required property Item hedef; anchors.fill: parent; anchors.margins: -2; radius: Tema.r + 2; color: "transparent"; border.width: 2; border.color: Tema.vurgu; visible: hedef.visualFocus ?? false }
