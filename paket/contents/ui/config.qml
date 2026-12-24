import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "mantik/is.mjs" as Is

// Plasma'nın ayar sayfası: seçim Vantage uygulamasında yapılır, burada yalnız ne oynadığı ve durma kuralları var.
ColumnLayout {
    id: root
    property var configDialog
    property var wallpaperConfiguration: wallpaper.configuration
    property var parentLayout

    property string cfg_Oynat
    property string cfg_OynatDefault: ""
    property int cfg_Atla
    property int cfg_AtlaDefault: 0
    property int cfg_PencereDurdur
    property int cfg_PencereDurdurDefault: 2
    property bool cfg_PilDurdur
    property bool cfg_PilDurdurDefault: true
    property bool cfg_HareketUy
    property bool cfg_HareketUyDefault: true
    signal configurationChanged()

    readonly property var is: Is.coz(cfg_Oynat)
    spacing: 0

    Kirigami.FormLayout {
        id: appearanceRoot
        twinFormLayouts: root.parentLayout
        Layout.fillWidth: true

        QQC2.Label {
            Kirigami.FormData.label: "Şimdi:"
            text: !root.is ? "Seçili duvar kâğıdı yok" : root.is.ogeler.length > 1 ? root.is.ogeler.length + " duvar kâğıtlık liste" : root.is.ogeler[0].ad || decodeURIComponent(root.is.ogeler[0].yol.split("/").pop())
            textFormat: Text.PlainText
            elide: Text.ElideRight
            Layout.maximumWidth: Kirigami.Units.gridUnit * 22
        }
        QQC2.Button { text: "Vantage'ı aç"; icon.name: "io.github.oktayyavuz.vantage"; onClicked: Qt.openUrlExternally("vantage:ac") }
        QQC2.ComboBox {
            Kirigami.FormData.label: "Şu olunca dur:"
            model: ["Hiçbir pencere durdurmasın", "Tam ekran pencere", "Ekranı kaplayan her pencere"]
            currentIndex: root.cfg_PencereDurdur
            onActivated: root.cfg_PencereDurdur = currentIndex
        }
        QQC2.CheckBox { text: "Pilden çalışırken"; checked: root.cfg_PilDurdur; onToggled: root.cfg_PilDurdur = checked }
        QQC2.CheckBox { text: "Sistemde canlandırmalar kapalıyken"; checked: root.cfg_HareketUy; onToggled: root.cfg_HareketUy = checked }
    }
    Item { Layout.fillHeight: true }
}
