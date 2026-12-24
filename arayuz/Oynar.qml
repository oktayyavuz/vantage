import QtQuick
import QtMultimedia

// Kapağın üstünde sessizce dönen küçük video. Hazır olana kadar görünmez, kapak titremez.
Item {
    id: kok
    property url kaynak
    property int doldurma: VideoOutput.PreserveAspectCrop
    readonly property bool hazir: c.sourceRect.width > 0 && p.playbackState === MediaPlayer.PlayingState
    readonly property bool hata: p.error !== MediaPlayer.NoError
    opacity: hazir ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Tema.sure(140) } }
    MediaPlayer { id: p; source: kok.kaynak; videoOutput: c; loops: MediaPlayer.Infinite; onSourceChanged: if (String(source)) play(); Component.onCompleted: if (String(source)) play() }
    VideoOutput { id: c; anchors.fill: parent; fillMode: kok.doldurma }
}
