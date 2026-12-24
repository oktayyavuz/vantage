import QtQuick
import QtMultimedia
import "../mantik/yerlesim.mjs" as Yerlesim

// Video döngüsü. Yumuşak döngüde ikinci oynatıcı sona yaklaşınca baştan başlar ve üstüne açılır.
Item {
    id: kok
    property var oge
    property url kaynak
    property bool oynuyor: true
    readonly property bool hazir: _basladi && ca.sourceRect.width > 0
    readonly property string hata: a.error === MediaPlayer.ResourceError ? "Dosya bulunamadı" : a.error !== MediaPlayer.NoError || a.mediaStatus === MediaPlayer.InvalidMedia ? "Bu video oynatılamıyor" : ""
    readonly property int gecis: 900
    // Çok kısa videoda üst üste bindirme yerine düz döngü.
    readonly property bool capraz: oge.yumusak && a.duration > gecis * 4
    property bool _basladi: false
    property MediaPlayer etkin: a
    readonly property var yer: Yerlesim.yer(width, height, ca.sourceRect.width || oge.w, ca.sourceRect.height || oge.h, oge, Screen.devicePixelRatio)

    function digeri() { return etkin === a ? b : a; }
    onOynuyorChanged: {
        if (gecisAnim.running) gecisAnim.paused = !oynuyor;
        if (oynuyor) { etkin.play(); if (gecisAnim.running) digeri().play(); } else { a.pause(); b.pause(); }
    }

    component Ses: AudioOutput { required property real acik; volume: kok.oge.ses / 100 * acik }
    component Oynatici: MediaPlayer {
        loops: kok.capraz ? 1 : MediaPlayer.Infinite
        playbackRate: kok.oge.hiz / 100
        // Geçiş kaçarsa (çok yoğun an, bozuk süre bilgisi) video siyahta kalmasın.
        onPlaybackStateChanged: if (playbackState === MediaPlayer.StoppedState && kok._basladi && kok.etkin === this && kok.oynuyor && error === MediaPlayer.NoError && !gecisAnim.running) { position = 0; play(); }
    }
    Oynatici {
        id: a; source: kok.kaynak; videoOutput: ca
        // Sessizken ses hiç çözülmez.
        audioOutput: kok.oge.ses > 0 ? sesA : null
        onMediaStatusChanged: if (mediaStatus === MediaPlayer.LoadedMedia && !kok._basladi) { kok._basladi = true; play(); if (!kok.oynuyor) ilkKare.start(); }
    }
    Oynatici { id: b; source: kok.capraz ? kok.kaynak : ""; videoOutput: cb; audioOutput: kok.oge.ses > 0 ? sesB : null }
    Ses { id: sesA; acik: kok.etkin === a ? 1 - cb.opacity : ca.opacity }
    Ses { id: sesB; acik: kok.etkin === b ? 1 - ca.opacity : cb.opacity }
    // Dururken de ilk kare görünsün.
    Timer { id: ilkKare; interval: 250; onTriggered: if (!kok.oynuyor) a.pause() }

    component Cikis: VideoOutput { x: kok.yer.x; y: kok.yer.y; width: kok.yer.w; height: kok.yer.h; fillMode: VideoOutput.Stretch }
    Cikis { id: ca; z: kok.etkin === a ? 0 : 1 }
    Cikis { id: cb; opacity: 0; z: kok.etkin === b ? 0 : 1 }

    Connections {
        target: kok.etkin
        enabled: kok.capraz && kok.oynuyor
        function onPositionChanged() {
            const e = kok.etkin;
            if (gecisAnim.running || e.duration <= 0 || e.position < e.duration - kok.gecis * e.playbackRate - 120) return;
            const d = kok.digeri(), c = d === a ? ca : cb;
            c.opacity = 0; d.position = 0; d.play(); gecisAnim.target = c; gecisAnim.start();
        }
    }
    NumberAnimation {
        id: gecisAnim
        property: "opacity"; from: 0; to: 1; duration: kok.gecis; easing.type: Easing.InOutQuad
        onFinished: { const eski = kok.etkin; kok.etkin = kok.digeri(); eski.stop(); (eski === a ? ca : cb).opacity = 0; }
    }
}
