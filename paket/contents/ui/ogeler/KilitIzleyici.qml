import QtQuick
import org.kde.plasma.workspace.dbus as DBus

// Ekran kilitlendi mi?
Item {
    id: kok
    property bool kilitli: false
    DBus.SignalWatcher {
        busType: DBus.BusType.Session
        service: "org.freedesktop.ScreenSaver"
        path: "/ScreenSaver"
        iface: "org.freedesktop.ScreenSaver"
        function dbusActiveChanged(etkin) { kok.kilitli = Boolean(etkin?.value ?? etkin); }
    }
}
