pragma Singleton
import QtQuick
import org.kde.kirigami as Kirigami

QtObject {
    readonly property bool koyu: Qt.styleHints.colorScheme !== Qt.ColorScheme.Light
    readonly property color zemin: koyu ? "#17181b" : "#ffffff"
    readonly property color yan: koyu ? "#111214" : "#f2f3f5"
    readonly property color yuzey: koyu ? "#202226" : "#f2f3f5"
    readonly property color yuzey2: koyu ? "#2b2e33" : "#e4e6ea"
    readonly property color cizgi: koyu ? "#2a2d32" : "#dcdfe4"
    readonly property color kenar: koyu ? "#565c66" : "#8a909a"
    readonly property color yazi: koyu ? "#f1f2f4" : "#17181b"
    readonly property color soluk: koyu ? "#a5abb5" : "#565c66"
    readonly property color vurgu: koyu ? "#ff6b3d" : "#cf3d0b"
    readonly property color vurguUst: koyu ? "#ff8159" : "#b43306"
    readonly property color vurguYazi: koyu ? "#1d0a03" : "#ffffff"
    readonly property color hata: koyu ? "#ff8f86" : "#b3261e"
    readonly property int r: 5
    readonly property bool hareketsiz: Kirigami.Units.longDuration <= 1
    function sure(ms) { return hareketsiz ? 0 : ms; }
}
