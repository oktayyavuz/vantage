import QtQuick
import org.kde.kirigami as Kirigami
import "../mantik/duraklat.mjs" as Mantik

// Bütün durma sebeplerini tek karara indirir. Bir izleyici bu sistemde yoksa öbürleri çalışır.
Item {
    id: kok
    property rect ekran
    property int pencereKurali: 2
    property bool pilKurali: true
    property bool hareketKurali: true
    property bool elle: false
    // Kilit ekranının kendi duvar kâğıdı olarak seçildiyse kilit yüzünden durmaz.
    readonly property bool kilitEkraninda: Qt.application.name === "kscreenlocker_greet"

    readonly property string neden: Mantik.neden({
        kilitli: !kilitEkraninda && (kilit.item?.kilitli ?? false),
        pencereler: kilitEkraninda ? [] : pencere.item?.pencereler ?? [],
        masaustuGosteriliyor: pencere.item?.masaustuGosteriliyor ?? false,
        pilde: pil.item?.pilde ?? false,
        hareketKapali: Kirigami.Units.longDuration <= 1,
        elle: elle
    }, { pencere: pencereKurali, pil: pilKurali, hareket: hareketKurali })
    readonly property bool duruyor: neden !== ""
    readonly property bool gorunur: Mantik.gorunur(neden)

    Loader { id: kilit; source: "KilitIzleyici.qml"; active: !kok.kilitEkraninda }
    Loader { id: pil; source: "PilIzleyici.qml"; active: kok.pilKurali }
    Loader { id: pencere; source: "PencereIzleyici.qml"; active: !kok.kilitEkraninda && kok.pencereKurali > 0; onLoaded: item.ekran = Qt.binding(() => kok.ekran) }
}
