import QtQuick

// Önizleme karesi: kapak, üzerine gelince oynayan klip, köşe, seçim çerçevesi.
Item {
    id: kok
    property string kapak
    property string klip
    property bool oynat: false
    property bool secili: false
    property bool odak: false
    property bool bekliyor: false
    property bool sigdir: false
    default property alias ust: ustKatman.data
    Rectangle { anchors.fill: parent; color: Tema.yuzey }
    Image {
        id: r
        anchors.fill: parent
        source: Depo.dosya(kok.kapak)
        fillMode: kok.sigdir ? Image.PreserveAspectFit : Image.PreserveAspectCrop
        asynchronous: true; smooth: true
        sourceSize.width: 640
        opacity: status === Image.Ready ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Tema.sure(160) } }
    }
    Simge { anchors.centerIn: parent; width: 28; height: 28; source: "video-x-generic"; color: Tema.kenar; visible: r.status === Image.Error || (kok.kapak === "" && !kok.bekliyor) }
    // Fare geçerken her karede oynatıcı kurulmasın.
    Timer { id: bekle; interval: 180; running: kok.oynat && kok.klip !== ""; onTriggered: oynar.active = true }
    onOynatChanged: if (!oynat) oynar.active = false
    onKlipChanged: if (!klip) oynar.active = false
    Loader { id: oynar; anchors.fill: parent; active: false; sourceComponent: Oynar { kaynak: Depo.dosya(kok.klip); doldurma: kok.sigdir ? 1 : 2 } }
    Item { id: ustKatman; anchors.fill: parent }
    // Köşeleri yuvarlatır: zemin renginde, içi boş çerçeve.
    Rectangle { anchors.fill: parent; anchors.margins: -Tema.r; radius: Tema.r * 2; color: "transparent"; border.width: Tema.r; border.color: Tema.zemin }
    Rectangle { anchors.fill: parent; anchors.margins: -3; radius: Tema.r + 3; color: "transparent"; border.width: 2; border.color: kok.secili ? Tema.vurgu : Tema.yazi; visible: kok.secili || kok.odak }
}
