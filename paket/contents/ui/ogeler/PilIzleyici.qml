import QtQuick
import org.kde.plasma.workspace.dbus as DBus

// Bilgisayar pilden mi çalışıyor? (UPower)
Item {
    id: kok
    property bool pilde: false
    DBus.Properties {
        id: guc
        busType: DBus.BusType.System
        service: "org.freedesktop.UPower"
        path: "/org/freedesktop/UPower"
        iface: "org.freedesktop.UPower"
        function oku() { const v = properties.OnBattery; kok.pilde = Boolean(v?.value ?? v); }
        onRefreshed: oku()
        onPropertiesChanged: oku()
    }
}
