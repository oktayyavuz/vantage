import QtQuick
import QtQuick.Controls.Basic as B

// İnternetten bul: canlılar MotionBGS'ten, resimler Wallhaven'dan; öbür siteler tarayıcıda açılır.
FocusScope {
    id: kok
    property string tur: "video"
    property string sorgu: ""
    property string konu: ""
    property var sonuclar: []
    property var secili: null
    property var sonraki: ({})
    property var bekleyen: ({})
    property var hatalar: ({})
    property int no: 0
    property bool basladi: false
    property string ingilizce: ""
    readonly property bool yukleniyor: Object.keys(bekleyen).length > 0
    signal anahtarIstendi()

    readonly property var turler: [{ deger: "video", ad: "Canlı" }, { deger: "gorsel", ad: "Resim" }]
    readonly property var resimler: ["anime", "demon slayer", "jujutsu kaisen", "cyberpunk 2077", "elden ring", "genshin impact", "jdm", "porsche", "spider-man", "batman", "star wars", "samurai"]
    readonly property var resimAd: ({ anime: "Anime", "demon slayer": "Demon Slayer", "jujutsu kaisen": "Jujutsu Kaisen", "cyberpunk 2077": "Cyberpunk", "elden ring": "Elden Ring", "genshin impact": "Genshin Impact", jdm: "JDM", porsche: "Porsche", "spider-man": "Örümcek Adam", batman: "Batman", "star wars": "Star Wars", samurai: "Samuray" })

    function basla() { if (!basladi) { basladi = true; if (Depo.konular.length) konuAc(Depo.konular[0]); } }
    function temizle() { no++; sonuclar = []; model.clear(); secili = null; sonraki = {}; bekleyen = {}; hatalar = {}; izgara.contentY = -izgara.topMargin; ingilizce = ""; }
    function konuAc(k) { temizle(); konu = k; sorgu = ""; ara.text = ""; iste("commons", ""); }
    function araBaslat(s) {
        temizle(); konu = ""; sorgu = s.trim();
        if (!sorgu && tur === "video") { konuAc(Depo.konular[0]); return; }
        if (!sorgu) sorgu = resimler[0];
        for (const k of Depo.kaynaklar) if (k.acik && k.turler.includes(tur)) iste(k.kimlik, "");
    }
    function iste(kaynak, sayfa) {
        const b = Object.assign({}, bekleyen); b[kaynak] = true; bekleyen = b;
        const h = Object.assign({}, hatalar); delete h[kaynak]; hatalar = h;
        const y = Depo.cagir(konu ? { is: "konu", no, ad: konu, sayfa, kaynak } : { is: "ara", no, kaynak, tur, sorgu, sayfa });
        if (!konu && y.ingilizce && y.ingilizce !== sorgu) ingilizce = y.ingilizce;
    }
    function devam() { if (yukleniyor) return; for (const k in sonraki) if (sonraki[k]) { const s = sonraki[k]; sonraki[k] = null; iste(k, s); } }
    function etiketler() { return konu ? [konu] : sorgu ? [sorgu] : []; }
    function indir(s, uygula) { const o = { is: "indir", sonuc: s, etiketler: etiketler() }; if (uygula) o.uygula = []; Depo.iste(o); }
    function odakla() { ara.forceActiveFocus(); ara.selectAll(); }

    Connections {
        target: Depo
        function onArama(o) {
            if (o.no !== kok.no) return;
            const b = Object.assign({}, kok.bekleyen); delete b[o.kaynak]; kok.bekleyen = b;
            if (o.hata) { const h = Object.assign({}, kok.hatalar); h[o.kaynak] = o.hata; kok.hatalar = h; return; }
            const var_ = new Set(kok.sonuclar.map(s => s.id)), y = o.sonuclar.filter(s => !var_.has(s.id));
            const n = kok.sonuclar.length; kok.sonuclar = kok.sonuclar.concat(y);
            for (let i = 0; i < y.length; i++) model.append({ sira: n + i });
            kok.sonraki[o.kaynak] = o.sonraki ?? null;
            // Eleme sonrası sayfa boş ya da ekranı doldurmuyorsa sıradakini al.
            if (o.sonraki && izgara.contentHeight < izgara.height) Qt.callLater(kok.devam);
        }
        function onAyrinti(o) { if (o.sonuc && kok.secili?.id === o.sonuc.id) kok.secili = o.sonuc; }
    }
    ListModel { id: model }

    Item {
        id: cubuk
        width: parent.width; height: 58
        readonly property bool dar: width < 440
        Alan {
            id: ara; focus: true
            x: 20; anchors.verticalCenter: parent.verticalCenter; width: Math.min(420, kok.width - (cubuk.dar ? 144 : 230)); simge: "search"; silinir: true
            placeholderText: kok.tur === "gorsel" ? "Resim ara" : "Anime, oyun, araba, karakter adı…"
            onAccepted: kok.araBaslat(text)
            onEditingFinished: if (text === "" && kok.sorgu !== "" && kok.konu === "") kok.araBaslat("")
            Keys.onDownPressed: izgara.forceActiveFocus()
        }
        Parcali { visible: !cubuk.dar; anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; model: kok.turler; deger: kok.tur; onSecildi: d => { kok.tur = d; kok.araBaslat(ara.text); } }
        Secim { visible: cubuk.dar; width: 96; anchors.right: parent.right; anchors.rightMargin: 20; anchors.verticalCenter: parent.verticalCenter; model: kok.turler; deger: kok.tur; onSecildi: d => { kok.tur = d; kok.araBaslat(ara.text); }; Accessible.name: "Tür" }
    }
    // Hazır konular
    ListView {
        id: konular
        anchors { top: cubuk.bottom; left: parent.left; right: parent.right; leftMargin: 10; rightMargin: 10 }
        height: 40; orientation: ListView.Horizontal; clip: true; boundsBehavior: Flickable.StopAtBounds
        model: kok.tur === "video" ? Depo.konular : kok.resimler
        delegate: Dugme {
            required property string modelData
            readonly property bool sec: kok.tur === "video" ? kok.konu === modelData : kok.sorgu === modelData
            sade: true; height: 34; text: kok.resimAd[modelData] ?? modelData; renk: sec ? Tema.vurgu : hovered ? Tema.yazi : Tema.soluk
            onClicked: { if (kok.tur === "video") kok.konuAc(modelData); else { ara.text = ""; kok.araBaslat(modelData); } }
        }
    }
    Rectangle { id: cizgi; anchors.top: konular.bottom; width: parent.width; height: 1; color: Tema.cizgi }
    // İnce ilerleme çizgisi
    Rectangle { id: ilerle; anchors.top: cizgi.top; height: 2; width: parent.width * 0.25; color: Tema.vurgu; visible: kok.yukleniyor; NumberAnimation on x { running: kok.yukleniyor && kok.visible && !Tema.hareketsiz; loops: Animation.Infinite; from: 0; to: kok.width * 0.75; duration: 900; easing.type: Easing.InOutSine } }

    GridView {
        id: izgara
        anchors { left: parent.left; right: parent.right; top: cizgi.bottom; bottom: parent.bottom; leftMargin: 14 }
        topMargin: 14; clip: true
        readonly property int sutun: Math.max(1, Math.round((width - 14) / Depo.ayarlar.boy))
        cellWidth: Math.floor((width - 14) / sutun)
        cellHeight: Math.round((cellWidth - 12) * 9 / 16) + 54
        cacheBuffer: 300
        model: model
        currentIndex: -1
        boundsBehavior: Flickable.StopAtBounds
        B.ScrollBar.vertical: Kaydir {}
        onAtYEndChanged: if (atYEnd && model.count > 0) kok.devam()
        onCurrentIndexChanged: if (activeFocus && currentIndex >= 0) kok.sec(currentIndex)
        Keys.onPressed: e => { if (currentIndex >= 0 && (e.key === Qt.Key_Return || e.key === Qt.Key_Enter)) { kok.indir(kok.sonuclar[currentIndex], false); e.accepted = true; } else if (e.key === Qt.Key_Escape) { kok.secili = null; e.accepted = true; } }
        header: Column {
            width: izgara.width - 14; leftPadding: 6
            Text { visible: kok.ingilizce !== "" && kok.sonuclar.length > 0; bottomPadding: 12; text: "Yabancı kaynaklarda “" + kok.ingilizce + "” diye arandı"; font.pixelSize: 13; color: Tema.soluk; textFormat: Text.PlainText }
            Repeater {
                model: Object.keys(kok.hatalar)
                Row {
                    required property string modelData
                    spacing: 10; height: 42
                    Text { anchors.verticalCenter: parent.verticalCenter; text: (Depo.kaynaklar.find(k => k.kimlik === modelData)?.ad ?? "") + ": " + kok.hatalar[modelData]; font.pixelSize: 13; color: Tema.hata; width: Math.min(implicitWidth, izgara.width - 170); elide: Text.ElideRight }
                    Dugme { text: "Yeniden dene"; anchors.verticalCenter: parent.verticalCenter; onClicked: kok.iste(modelData, "") }
                }
            }
        }
        footer: Column {
            width: izgara.width - 14; topPadding: 22; bottomPadding: 10; leftPadding: 6
            visible: !kok.yukleniyor
            Text { text: "Başka sitelerde ara"; font.pixelSize: 15; font.weight: Font.DemiBold; color: Tema.yazi }
            Text { width: parent.width - 20; topPadding: 3; text: "Tarayıcıda açılır. Beğendiğini indir: İndirilenler klasörüne düşünce Vantage eklemeyi önerir. Videoyu bu pencereye sürükleyebilirsin de."; font.pixelSize: 13; color: Tema.soluk; wrapMode: Text.Wrap }
            Flow {
                width: parent.width - 20; spacing: 8; topPadding: 8; bottomPadding: 16
                Repeater {
                    model: [["MoeWalls", "https://moewalls.com/?s=%s"], ["DesktopHut", "https://www.desktophut.com/search/%s"], ["Pixabay", "https://pixabay.com/videos/search/%s/"], ["Pexels", "https://www.pexels.com/search/videos/%s/"], ["GIPHY", "https://giphy.com/search/%s"], ["Reddit", "https://www.reddit.com/r/LivingBackgrounds/search/?q=%s&restrict_sr=1"]]
                    Dugme { required property var modelData; text: modelData[0]; ipucu: "Tarayıcıda aç"; onClicked: Depo.iste({ is: "ac", adres: modelData[1].replace("%s", encodeURIComponent(kok.ingilizce || kok.sorgu || "anime")) }) }
                }
            }
        }
        delegate: Item {
            id: h
            required property int index
            required property int sira
            readonly property var s: kok.sonuclar[sira] ?? ({})
            readonly property bool kitaplikta: Depo.kimlikler[s.id] !== undefined
            readonly property var is: { Depo.isler; return Depo.isBul(s.id); }
            property string kucuk: ""
            property string klip: ""
            width: izgara.cellWidth; height: izgara.cellHeight
            Component.onCompleted: kucuk = Depo.kucukAl(s.kucuk)
            Connections {
                target: Depo
                function onKucuk(a, y) { if (a === h.s.kucuk) h.kucuk = y; else if (a === h.s.onizleme) h.klip = y; }
            }
            HoverHandler { id: ust }
            // Kısa duraklamadan sonra küçük önizleme indirilir (en çok 6 MB).
            Timer { interval: 350; running: ust.hovered && h.klip === "" && (h.s.onizleme ?? "") !== ""; onTriggered: { const y = Depo.cagir({ is: "onizle", adres: h.s.onizleme }); if (y.yol) h.klip = y.yol; } }
            Kare {
                id: kare
                x: 6; y: 2; width: h.width - 12; height: Math.round(width * 9 / 16)
                kapak: h.kucuk; klip: h.klip; oynat: ust.hovered; bekliyor: h.kucuk === ""
                secili: kok.secili?.id === h.s.id; odak: izgara.activeFocus && izgara.currentIndex === h.index
                Etiket { anchors.right: parent.right; anchors.rightMargin: 6; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; text: Depo.sureYaz(h.s.sure ?? 0); visible: text !== "" && !ust.hovered && !h.is }
                Etiket { x: 6; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; visible: h.kitaplikta && !h.is; text: "Kitaplıkta" }
                Rectangle { visible: h.is !== null; anchors.fill: parent; color: "#8c101113"; Text { anchors.centerIn: parent; text: h.is?.durum === "isleniyor" ? "Hazırlanıyor" : h.is?.durum === "sirada" ? "Sırada" : "%" + Math.round((h.is?.oran ?? 0) * 100); font.pixelSize: 15; font.weight: Font.DemiBold; color: "#f4f5f7"; font.features: { "tnum": 1 } } Rectangle { anchors.bottom: parent.bottom; height: 3; color: Tema.vurgu; width: parent.width * (h.is?.oran ?? 0) } }
            }
            TapHandler { onTapped: { izgara.forceActiveFocus(); izgara.currentIndex = h.index; kok.sec(h.index); } }
            Text { id: ad; x: 6; y: kare.y + kare.height + 7; width: h.width - 12 - (dug.visible ? 38 : 0); text: h.s.ad ?? ""; textFormat: Text.PlainText; font.pixelSize: 14; color: Tema.yazi; elide: Text.ElideRight }
            Text { x: 6; anchors.top: ad.bottom; anchors.topMargin: 1; width: ad.width; text: Depo.birles([Depo.kaynaklar.find(k => k.kimlik === h.s.kaynak)?.ad ?? "", Depo.boyYaz(h.s.genislik, h.s.yukseklik)]); font.pixelSize: 13; color: Tema.soluk; elide: Text.ElideRight }
            Dugme { id: dug; visible: ust.hovered && !h.kitaplikta && !h.is; anchors.right: parent.right; anchors.rightMargin: 6; y: kare.y + kare.height + 8; simge: "download"; ipucu: "Kitaplığa indir"; focusPolicy: Qt.NoFocus; onClicked: kok.indir(h.s, false) }
        }
    }
    function sec(i) { const s = sonuclar[i]; if (!s || secili?.id === s.id) return; secili = s; if (!s.indir) Depo.cagir({ is: "ayrinti", sonuc: s }); }

    Text { anchors.centerIn: izgara; visible: !kok.yukleniyor && kok.basladi && kok.sonuclar.length === 0 && Object.keys(kok.hatalar).length === 0; text: "Sonuç yok. Başka bir sözcük dene."; font.pixelSize: 16; color: Tema.soluk }
}
