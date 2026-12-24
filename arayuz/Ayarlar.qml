import QtQuick
import QtQuick.Controls.Basic as B

Flickable {
    id: kok
    contentHeight: s.height + 60; clip: true; boundsBehavior: Flickable.StopAtBounds
    B.ScrollBar.vertical: Kaydir {}
    component Baslik: Text { font.pixelSize: 16; font.weight: Font.DemiBold; color: Tema.yazi; topPadding: 6 }
    component Not: Text { width: s.width; font.pixelSize: 13; color: Tema.soluk; wrapMode: Text.Wrap; lineHeight: 1.2 }
    component Cizgi: Rectangle { width: s.width; height: 1; color: Tema.cizgi }
    Column {
        id: s
        x: 28; y: 24; width: Math.min(620, kok.width - 56); spacing: 12
        Baslik { text: "Ne zaman dursun" }
        Item { width: parent.width; height: 34
            Text { text: "Bir pencere"; font.pixelSize: 14; color: Tema.yazi; anchors.verticalCenter: parent.verticalCenter }
            Secim { anchors.right: parent.right; width: 270; deger: Depo.ayarlar.pencere; onSecildi: d => Depo.ayarla({ pencere: d }); model: [{ deger: 2, ad: "ekranı kapladığında" }, { deger: 1, ad: "tam ekran olduğunda" }, { deger: 0, ad: "hiçbir zaman durdurmasın" }] } }
        Anahtar { width: parent.width; text: "Pilden çalışırken dur"; checked: Depo.ayarlar.pil ?? true; onToggled: Depo.ayarla({ pil: checked }) }
        Anahtar { width: parent.width; text: "Sistemde canlandırmalar kapalıyken dur"; checked: Depo.ayarlar.hareket ?? true; onToggled: Depo.ayarla({ hareket: checked }) }
        Not { text: "Ekran kilitliyken her zaman durur." }
        Cizgi {}
        Baslik { text: "Kaynak anahtarları" }
        Not { text: "Wikimedia Commons, NASA ve Wallhaven anahtarsız çalışır. Aşağıdakiler ücretsiz bir anahtar ister; anahtar yalnız bu bilgisayarda, yalnız senin okuyabildiğin bir dosyada durur." }
        Repeater {
            model: Depo.kaynaklar.filter(k => k.anahtar)
            Column {
                id: k
                required property var modelData
                width: s.width; spacing: 6
                function kaydet(d) { const y = Depo.iste({ is: "anahtar_kaydet", kaynak: modelData.kimlik, anahtar: d }); if (y) { Depo.kaynaklar = y.kaynaklar; Depo.bildirim("tamam", d ? modelData.ad + " aramaya katıldı" : modelData.ad + " anahtarı silindi"); } }
                Text { text: k.modelData.ad; font.pixelSize: 14; color: Tema.yazi }
                Row {
                    spacing: 8
                    Alan { id: an; width: s.width - an2.width - an3.width - 16; echoMode: TextInput.Password; enabled: !k.modelData.acik; placeholderText: k.modelData.acik ? "Anahtar kayıtlı" : "Anahtarını yapıştır"; onAccepted: if (text) k.kaydet(text); Accessible.name: k.modelData.ad + " anahtarı" }
                    Dugme { id: an2; text: k.modelData.acik ? "Anahtarı sil" : "Kaydet"; enabled: k.modelData.acik || an.text !== ""; onClicked: k.kaydet(k.modelData.acik ? "" : an.text) }
                    Dugme { id: an3; text: "Anahtar al"; ipucu: k.modelData.adres; onClicked: Depo.iste({ is: "ac", adres: k.modelData.adres }) }
                }
                Not { visible: k.modelData.kimlik === "coverr"; text: "Coverr anahtarı e-postayla istenir (team@coverr.co)." }
            }
        }
        Cizgi {}
        Baslik { text: "İndirme" }
        Item { width: parent.width; height: 34
            Text { text: "En büyük dosya"; font.pixelSize: 14; color: Tema.yazi; anchors.verticalCenter: parent.verticalCenter }
            Secim { anchors.right: parent.right; width: 150; deger: Depo.ayarlar.sinir_mb; onSecildi: d => Depo.ayarla({ sinir_mb: d }); model: [100, 250, 500, 1000, 2000, 5000].map(x => ({ deger: x, ad: x < 1000 ? x + " MB" : x / 1000 + " GB" })) } }
        Anahtar { width: parent.width; text: "İndirilenler klasörüne düşen video ve GIF'leri kitaplığa eklemeyi öner"; checked: Depo.ayarlar.indirilenler ?? true; onToggled: Depo.ayarla({ indirilenler: checked }) }
        Not { text: "Yalnız bu pencere açıkken bakılır; dosya sen onaylamadan eklenmez." }
        Cizgi {}
        Baslik { text: "Kitaplık" }
        Item { width: parent.width; height: 34
            Text { text: Depo.sirali.length + " duvar kâğıdı, " + Depo.boyutYaz(Depo.sirali.reduce((t, o) => t + o.boyut, 0)); font.pixelSize: 14; color: Tema.yazi; anchors.verticalCenter: parent.verticalCenter }
            Dugme { anchors.right: parent.right; text: "Klasörü aç"; onClicked: Depo.iste({ is: "klasoru_ac" }) } }
        Not { text: Depo.klasor }
        Item { width: parent.width; height: 34
            Text { text: "Önizleme boyu"; font.pixelSize: 14; color: Tema.yazi; anchors.verticalCenter: parent.verticalCenter }
            Secim { anchors.right: parent.right; width: 150; deger: Depo.ayarlar.boy; onSecildi: d => Depo.ayarla({ boy: d }); model: [{ deger: 190, ad: "Küçük" }, { deger: 240, ad: "Orta" }, { deger: 330, ad: "Büyük" }] } }
        Not { visible: !Depo.ffmpeg; color: Tema.hata; text: "ffmpeg kurulu değil: GIF'ler videoya çevrilemiyor (işlemciyi daha çok kullanır) ve önizlemeler oluşmuyor. Kurmak için: sudo pacman -S ffmpeg" }
    }
}
