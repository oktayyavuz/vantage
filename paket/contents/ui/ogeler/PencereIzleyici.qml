import QtQuick
import org.kde.taskmanager as TaskManager
import org.kde.kwindowsystem

// Bu ekranda, bu masaüstünde duran pencerelerin durumu.
Item {
    id: kok
    property rect ekran
    property var pencereler: []
    readonly property bool masaustuGosteriliyor: KWindowSystem.showingDesktop

    function say() {
        const R = TaskManager.AbstractTasksModel, l = [];
        for (let i = 0; i < gorevler.count; i++) {
            const s = gorevler.index(i, 0), al = r => gorevler.data(s, r) === true;
            if (!al(R.IsWindow)) continue;
            l.push({ simge: al(R.IsMinimized), gizli: al(R.IsHidden), tamEkran: al(R.IsFullScreen), buyuk: al(R.IsMaximized) });
        }
        pencereler = l;
    }
    TaskManager.VirtualDesktopInfo { id: masaustu }
    TaskManager.ActivityInfo { id: etkinlik }
    TaskManager.TasksModel {
        id: gorevler
        groupMode: TaskManager.TasksModel.GroupDisabled
        sortMode: TaskManager.TasksModel.SortDisabled
        screenGeometry: kok.ekran
        virtualDesktop: masaustu.currentDesktop
        activity: etkinlik.currentActivity
        filterByScreen: true
        filterByVirtualDesktop: true
        filterByActivity: true
        onCountChanged: gecikme.restart()
        onDataChanged: gecikme.restart()
        onModelReset: gecikme.restart()
    }
    // Büyütme/masaüstü değiştirme canlandırması sürerken ileri geri gitmesin.
    Timer { id: gecikme; interval: 180; running: true; onTriggered: kok.say() }
    onEkranChanged: gecikme.restart()
}
