//! Uçtan uca mantık denemeleri: sahte yerel sunucu, ffmpeg ile üretilen örnekler, sahte Plasma.
use serde_json::{Value, json};
use std::{collections::HashMap, fs, io::{BufRead, BufReader, Write}, net::TcpListener, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command, sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}, mpsc::{Receiver, channel}}, thread, time::{Duration, Instant}};
use vantage_cekirdek::{Cekirdek, ag::{Ag, Hata, https_mi}, kaynaklar, kitaplik::{Ayar, Kitaplik, Liste, Oge, etiketler, kucult}, medya, plasma, sozluk::ingilizce, yollar::Yollar};

struct Gecici(PathBuf);
impl Gecici {
    fn yeni(ad: &str) -> Self { let y = std::env::temp_dir().join(format!("vantage-deneme-{ad}-{}", std::process::id())); let _ = fs::remove_dir_all(&y); fs::create_dir_all(&y).unwrap(); Self(y) }
}
impl Drop for Gecici { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

type Yanit = (u16, &'static str, Vec<u8>);
/// Yavaş gönderim: "slow" yolu parça parça gelir, iptal denenebilsin.
fn sunucu(yanit: impl Fn(&str, &str) -> Yanit + Send + Sync + 'static) -> (String, Arc<Mutex<Vec<String>>>) {
    let d = TcpListener::bind("127.0.0.1:0").unwrap();
    let adres = format!("http://{}", d.local_addr().unwrap());
    let (kayit, y) = (Arc::new(Mutex::new(vec![])), Arc::new(yanit));
    let k = kayit.clone();
    thread::spawn(move || for mut s in d.incoming().flatten() {
        let (y, k) = (y.clone(), k.clone());
        thread::spawn(move || {
            let mut o = BufReader::new(s.try_clone().unwrap());
            let (mut ilk, mut bas) = (String::new(), String::new());
            o.read_line(&mut ilk).unwrap();
            loop { let mut l = String::new(); if o.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" { break; } bas += &l; }
            let yol = ilk.split(' ').nth(1).unwrap_or("").to_string();
            k.lock().unwrap().push(format!("{yol}\n{}", bas.to_lowercase()));
            let (kod, tur, govde) = y(&yol, &bas);
            let ek = if kod == 302 { format!("Location: {}\r\n", String::from_utf8_lossy(&govde)) } else { String::new() };
            let _ = write!(s, "HTTP/1.1 {kod} X\r\nContent-Type: {tur}\r\nContent-Length: {}\r\n{ek}Connection: close\r\n\r\n", govde.len());
            for p in govde.chunks(16 << 10) { if s.write_all(p).is_err() { return; } if yol.contains("slow") { thread::sleep(Duration::from_millis(60)); } }
        });
    });
    (adres, kayit)
}
fn ornek(yol: &Path, girdi: &str, ek: &[&str]) { assert!(Command::new("ffmpeg").args(["-v", "error", "-y", "-f", "lavfi", "-i", girdi]).args(ek).arg(yol).status().unwrap().success()); }

struct Duzen { c: Arc<Cekirdek>, o: Receiver<Value>, y: Yollar }
fn duzen(kok: &Path, sunucu: Option<String>, betik: plasma::Betik) -> Duzen {
    let (g, o) = channel();
    let g = Mutex::new(g);
    let y = Yollar::kokte(kok);
    Duzen { c: Cekirdek::yeni(y.clone(), Ag::sunucuyla(sunucu), betik, move |v| { let _ = g.lock().unwrap().send(v); }).unwrap(), o, y }
}
fn plasmasiz() -> plasma::Betik { Box::new(|_| Err("yok".into())) }
impl Duzen {
    fn bekle(&self, f: impl Fn(&Value) -> bool) -> Value {
        let son = Instant::now() + Duration::from_secs(40);
        while let Ok(v) = self.o.recv_timeout(son.saturating_duration_since(Instant::now())) { if f(&v) { return v; } }
        panic!("beklenen olay gelmedi")
    }
    fn is_bitsin(&self, id: &str) -> Value { self.bekle(|v| v["olay"] == "is" && v["is"]["id"] == id && !["sirada", "iniyor", "isleniyor"].contains(&v["is"]["durum"].as_str().unwrap()))["is"].clone() }
    fn ogeler(&self) -> Vec<Value> { self.c.cagir(json!({"is": "acilis"}))["ogeler"].as_array().unwrap().clone() }
}

#[test]
fn turkce_arama_ve_etiket() {
    assert_eq!(ingilizce("Yağmur"), "rain");
    assert_eq!(ingilizce("gün batımı deniz"), "sunset sea");
    assert_eq!(ingilizce("Northern Lights"), "Northern Lights");
    assert_eq!(ingilizce("KIŞ ORMANI"), "winter ormanı");
    assert_eq!(ingilizce("yagmur"), "rain");
    assert_eq!(ingilizce("gun batimi"), "sunset");
    assert_eq!(ingilizce("look at the sea"), "look at the sea");
    assert_eq!(kucult("IŞIK İzi"), "ışık izi");
    assert_eq!(etiketler([" Deniz ", "#deniz", "", "Gece"]), ["deniz", "gece"]);
}

#[test]
fn yalniz_https() {
    assert!(https_mi("https://a.b/x.gif"));
    for a in ["http://a.b/x.gif", "ftp://a.b/x", "file:///etc/passwd", "https:", "abc"] { assert!(!https_mi(a), "{a}"); }
    // Deneme sunucusu yalnız bu makine olabilir; başka adres verilirse yok sayılır ve http kapalı kalır.
    let ag = Ag::sunucuyla(Some("http://10.0.0.1".into()));
    assert!(matches!(ag.json("http://10.0.0.1/a", &[]), Err(Hata::Baska(_))));
}

#[test]
fn ayar_sinirlari() {
    let a = Ayar { doldurma: "x".into(), kx: 200, hiz: 5000, ses: 255, karartma: 100, ..Ayar::default() }.duzelt();
    assert_eq!((a.doldurma.as_str(), a.kx, a.hiz, a.ses, a.karartma), ("doldur", 100, 200, 100, 80));
    // Eksik alanlı eski kayıt da açılır.
    let o: Oge = serde_json::from_value(json!({"id": "a", "ayar": {"ses": 30}})).unwrap();
    assert_eq!((o.ayar.ses, o.ayar.hiz, o.ayar.yumusak), (30, 100, true));
}

#[test]
fn bozuk_kayit_ezilmez() {
    let g = Gecici::yeni("bozuk"); let y = Yollar::kokte(&g.0); y.kur().unwrap();
    fs::write(y.veri.join("kitaplik.json"), "{yarim").unwrap();
    let (k, uyari) = Kitaplik::ac(&y);
    assert!(k.ogeler.is_empty() && uyari.is_some());
    assert!(fs::read_dir(&y.veri).unwrap().flatten().any(|d| d.file_name().to_string_lossy().starts_with("kitaplik.bozuk-")));
}

#[test]
fn listeden_cikar() {
    let mut k = Kitaplik::default();
    k.ogeler = ["a", "b"].map(|i| Oge { id: i.into(), ..Default::default() }).to_vec();
    k.listeler = vec![Liste { id: "l".into(), ogeler: vec!["a".into(), "b".into()], ..Default::default() }];
    k.cikar("a");
    assert_eq!(k.listeler[0].ogeler, ["b"]);
    assert!(k.cikar("yok").is_none());
}

#[test]
fn tur_baytlardan_taninir() {
    use medya::{Tur, tani_bayt};
    let b = |bas: &[u8]| { let mut v = bas.to_vec(); v.resize(64, 0); v };
    assert_eq!(tani_bayt(&b(b"GIF89a")), Some((Tur::Hareketli, "gif")));
    assert_eq!(tani_bayt(&b(b"\0\0\0\x20ftypisom")), Some((Tur::Video, "mp4")));
    assert_eq!(tani_bayt(&b(b"\0\0\0\x14ftypqt  ")), Some((Tur::Video, "mov")));
    assert_eq!(tani_bayt(&b(b"\x1a\x45\xdf\xa3\x01\0\0\0webm")), Some((Tur::Video, "webm")));
    assert_eq!(tani_bayt(&b(b"\x89PNG\r\n\x1a\n")), Some((Tur::Gorsel, "png")));
    assert_eq!(tani_bayt(&b(b"<!DOCTYPE html>")), None);
    assert_eq!(tani_bayt(b"#!/bin/sh"), None);
}

#[test]
fn ne_zaman_cevrilir() {
    let b = |k: &str, p: &str, w, f| medya::Bilgi { kodek: k.into(), piksel: p.into(), genislik: w, yukseklik: 1080, kare: f, ..Default::default() };
    assert!(!medya::cevrilmeli(&b("h264", "yuv420p", 1920, 60.0)));
    assert!(!medya::cevrilmeli(&b("av1", "yuv420p10le", 3840, 30.0)));
    for x in [b("h264", "yuv444p", 1920, 30.0), b("h264", "yuv420p10le", 1920, 30.0), b("theora", "yuv420p", 1920, 25.0), b("prores", "yuv422p10le", 1920, 25.0), b("h264", "yuv420p", 7680, 30.0), b("h264", "yuv420p", 1920, 120.0)] { assert!(medya::cevrilmeli(&x), "{x:?}"); }
    // Dik çekilmiş telefon videosu
    let v = json!({"streams": [{"codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080, "avg_frame_rate": "30/1", "side_data_list": [{"rotation": -90}]}], "format": {"duration": "3.5"}});
    let x = medya::bilgi_coz(&v).unwrap();
    assert_eq!((x.genislik, x.yukseklik, x.sure, x.kare, x.sesli), (1080, 1920, 3.5, 30.0, false));
}

#[test]
fn kaynak_yanitlari() {
    let commons = json!({"continue": {"gsroffset": 30}, "query": {"pages": [
        {"pageid": 2, "title": "File:Ikinci.webm", "index": 2, "videoinfo": [{"size": 900, "width": 1920, "height": 1080, "duration": 8.0, "mime": "video/webm", "url": "https://upload.wikimedia.org/i.webm", "derivatives": []}]},
        {"pageid": 1, "title": "File:Ocean_surface waves 02.ogv", "index": 1, "videoinfo": [{"size": 61_631_351, "width": 3840, "height": 2160, "duration": 20.0, "mime": "application/ogg", "thumburl": "https://thumb.wikimedia.org/a.jpg", "url": "https://upload.wikimedia.org/a.ogv", "descriptionurl": "https://commons.wikimedia.org/wiki/File:A.ogv",
            "extmetadata": {"Artist": {"value": "<a href=\"//x\" title=\"U\">Mostafa &amp; Co</a>"}, "LicenseShortName": {"value": "CC0"}, "LicenseUrl": {"value": "http://creativecommons.org/x"}},
            "derivatives": [
                {"src": "https://u/240", "type": "video/webm; codecs=\"vp9, opus\"", "height": 240, "width": 426, "bandwidth": 253_800},
                {"src": "https://u/360mov", "type": "video/quicktime", "height": 360, "width": 640, "bandwidth": 1},
                {"src": "https://u/1080", "type": "video/webm; codecs=\"vp9, opus\"", "height": 1080, "width": 1920, "bandwidth": 4_000_000},
                {"src": "https://u/2160", "type": "video/webm; codecs=\"vp9, opus\"", "height": 2160, "width": 3840, "bandwidth": 9_000_000}]}]},
        {"pageid": 3, "title": "File:Ses.ogg", "index": 3, "videoinfo": [{"size": 9, "width": 0, "height": 0, "mime": "application/ogg", "url": "https://u/s"}]}]}});
    let n = Arc::new(AtomicUsize::new(0));
    let nn = n.clone();
    let (a, kayit) = sunucu(move |y, _| {
        let j = |v: &Value| (200, "application/json", v.to_string().into_bytes());
        if y.starts_with("/commons.wikimedia.org") {
            // İlk istekte "yoğunum" der, ikincide yanıtlar.
            if nn.fetch_add(1, Ordering::SeqCst) == 0 { return j(&json!({"error": {"code": "cirrussearch-too-busy-error"}})); }
            return j(&commons);
        }
        if y.starts_with("/wallhaven.cc") { return j(&json!({"data": [{"id": "96w8e8", "url": "https://wallhaven.cc/w/96w8e8", "dimension_x": 2560, "dimension_y": 1440, "file_size": 2_073_805, "path": "https://w.wallhaven.cc/x.png", "thumbs": {"large": "https://th.wallhaven.cc/x.jpg"}}], "meta": {"current_page": 1, "last_page": 2}})); }
        if y.starts_with("/pixabay.com") { return if y.contains("key=dogru") { j(&json!({"totalHits": 31, "hits": [{"id": 125, "pageURL": "https://pixabay.com/videos/id-125/", "tags": "flowers, yellow, blossom, x", "duration": 12, "user": "Coverr-Free", "videos": {"large": {"url": "", "width": 0, "height": 0, "size": 0, "thumbnail": ""}, "medium": {"url": "https://cdn.pixabay.com/m.mp4", "width": 1920, "height": 1080, "size": 6_615_235, "thumbnail": "https://cdn.pixabay.com/m.jpg"}, "tiny": {"url": "https://cdn.pixabay.com/t.mp4", "thumbnail": "https://cdn.pixabay.com/t.jpg"}}}]})) } else { (400, "text/plain", b"[ERROR 400] Invalid API key".to_vec()) }; }
        if y.starts_with("/api.coverr.co") { return j(&json!({"page": 0, "pages": 1, "hits": [{"id": "abc", "title": "City", "thumbnail": "https://c/t.jpg", "duration": 11.6, "max_width": 2048, "max_height": 1152, "tags": ["city"], "urls": {"mp4": "https://c/v.mp4", "mp4_preview": "https://c/p.mp4", "mp4_download": "https://c/d.mp4"}}]})); }
        if y.starts_with("/images-api.nasa.gov/search") { return j(&json!({"collection": {"metadata": {"total_hits": 99}, "items": [{"data": [{"nasa_id": "a b", "title": "Earth", "center": "JSC"}], "links": [{"href": "https://i/a~large.jpg", "render": "image", "width": 800}, {"href": "https://i/a b~medium.jpg", "render": "image", "width": 400, "rel": "alternate"}, {"href": "https://i/a.srt", "rel": "captions"}]}]}})); }
        j(&json!({"collection": {"items": [{"href": "http://images-assets.nasa.gov/v/a b~orig.mp4"}, {"href": "http://images-assets.nasa.gov/v/a b~medium.mp4"}, {"href": "http://images-assets.nasa.gov/v/a b~preview.mp4"}]}}))
    });
    let ag = Ag::sunucuyla(Some(a));

    let s = kaynaklar::ara(&ag, "commons", "video", "dalga", "", "").unwrap();
    assert_eq!(n.load(Ordering::SeqCst), 2, "yoğunluk yanıtından sonra dosya adında aranmalı");
    assert_eq!(s.sonraki.as_deref(), Some("ad|30"));
    assert_eq!(s.sonuclar.len(), 2, "ses dosyası elenmeli");
    let o = &s.sonuclar[0];
    assert_eq!((o.ad.as_str(), o.yazar.as_str(), o.lisans.as_str()), ("Ocean surface waves 02", "Mostafa & Co", "CC0"));
    assert_eq!((o.indir.as_str(), o.onizleme.as_str(), o.genislik, o.yukseklik, o.boyut), ("https://u/1080", "https://u/240", 1920, 1080, 10_000_000));
    assert_eq!(s.sonuclar[1].indir, "https://upload.wikimedia.org/i.webm");
    {
        let k = kayit.lock().unwrap();
        assert!(k[0].contains("waves+filetype%3Avideo"), "{}", k[0]);
        assert!(k[1].contains("intitle%3Awaves+filetype%3Avideo"), "{}", k[1]);
        assert!(k[0].contains("user-agent: desktop-wallpaper-app/2.0"));
    }

    kaynaklar::ara(&ag, "commons", "video", "dalga", "ad|30", "").unwrap();
    { let k = kayit.lock().unwrap(); let k = k.last().unwrap(); assert!(k.contains("intitle%3Awaves") && k.contains("gsroffset=30"), "{k}"); }

    let w = kaynaklar::ara(&ag, "wallhaven", "gorsel", "deniz", "", "").unwrap();
    assert_eq!((w.sonuclar[0].tur.as_str(), w.sonraki.as_deref()), ("gorsel", Some("2")));
    assert_eq!(kaynaklar::ara(&ag, "wallhaven", "gorsel", "deniz", "2", "").unwrap().sonraki, None);

    assert_eq!(kaynaklar::ara(&ag, "pixabay", "video", "a", "", "").unwrap_err(), Hata::Anahtar);
    assert_eq!(kaynaklar::ara(&ag, "pixabay", "video", "a", "", "yanlis").unwrap_err(), Hata::Anahtar);
    let p = kaynaklar::ara(&ag, "pixabay", "video", "a", "", "dogru").unwrap();
    assert_eq!((p.sonuclar[0].indir.as_str(), p.sonuclar[0].kucuk.as_str(), p.sonraki.as_deref()), ("https://cdn.pixabay.com/m.mp4", "https://cdn.pixabay.com/m.jpg", Some("2")));

    let c = kaynaklar::ara(&ag, "coverr", "video", "şehir", "", "gizli").unwrap();
    assert_eq!(c.sonuclar[0].indir, "https://c/d.mp4");
    let k = kayit.lock().unwrap().last().unwrap().clone();
    assert!(k.contains("x-api-key: gizli") && !k.lines().next().unwrap().contains("gizli"), "anahtar adreste değil başlıkta gitmeli");

    let mut x = kaynaklar::ara(&ag, "nasa", "video", "dünya", "", "").unwrap().sonuclar.remove(0);
    assert_eq!((x.indir.as_str(), x.kucuk.as_str()), ("", "https://i/a%20b~medium.jpg"));
    kaynaklar::ayrinti(&ag, &mut x).unwrap();
    assert_eq!((x.indir.as_str(), x.onizleme.as_str()), ("https://images-assets.nasa.gov/v/a%20b~medium.mp4", "https://images-assets.nasa.gov/v/a%20b~preview.mp4"));
}

#[test]
fn indirme_ve_iptal() {
    let g = Gecici::yeni("indir");
    let v = g.0.join("v.mp4");
    ornek(&v, "testsrc2=s=1280x720:r=30:d=3", &["-c:v", "libx264", "-pix_fmt", "yuv420p"]);
    let ham = fs::read(&v).unwrap();
    let (a, _) = sunucu(move |y, _| match y {
        y if y.contains("sayfa") => (200, "text/html; charset=utf-8", b"<html>".to_vec()),
        y if y.contains("pdf") => (200, "application/pdf", b"%PDF".to_vec()),
        y if y.contains("yalan") => (200, "video/mp4", b"<html>bu video degil</html>".to_vec()),
        y if y.contains("yok") => (404, "text/html", vec![]),
        y if y.contains("kacak") => (302, "text/plain", b"http://10.255.255.1/x.mp4".to_vec()),
        y if y.contains("buyuk") => (200, "video/mp4", vec![0; 3_000_000]),
        _ => (200, "video/mp4", ham.clone()),
    });
    let d = duzen(&g.0, Some(a), plasmasiz());
    let bag = |a: &str| d.c.cagir(json!({"is": "baglanti", "adres": a}))["id"].as_str().unwrap().to_string();
    let bos = |d: &Duzen| fs::read_dir(d.y.gecici()).unwrap().count() == 0;

    for (a, h) in [("https://site.com/sayfa", "web sayfası"), ("https://site.com/a.pdf", "video ya da görsel değil"), ("https://site.com/yalan.mp4", "video ya da görsel değil"), ("https://site.com/yok.mp4", "artık orada değil")] {
        let i = d.is_bitsin(&bag(a));
        assert!(i["durum"] == "hata" && i["hata"].as_str().unwrap().contains(h), "{a}: {i}");
    }
    for a in ["merhaba dünya", "javascript:alert(1)", "https://tekkelime"] { assert!(d.c.cagir(json!({"is": "baglanti", "adres": a}))["hata"].is_string(), "{a}"); }

    d.c.cagir(json!({"is": "ayar_kaydet", "ayarlar": {"sinir_mb": 1}}));
    let i = d.is_bitsin(&bag("https://site.com/buyuk.mp4"));
    assert!(i["hata"].as_str().unwrap().contains("sınırdan büyük"), "{i}");
    d.c.cagir(json!({"is": "ayar_kaydet", "ayarlar": {"sinir_mb": 100}}));

    let id = bag("https://site.com/slow.mp4");
    d.bekle(|v| v["is"]["id"] == id.as_str() && v["is"]["inen"].as_u64().unwrap_or(0) > 0);
    d.c.cagir(json!({"is": "iptal", "id": id}));
    assert_eq!(d.is_bitsin(&id)["durum"], "iptal");
    thread::sleep(Duration::from_millis(400));
    assert!(bos(&d), "yarım dosya kalmamalı");
    assert!(d.ogeler().is_empty());

    let i = d.is_bitsin(&bag("http://site.com/Deniz_kenar%C4%B1.mp4"));
    assert_eq!(i["durum"], "bitti", "{i}");
    let o = d.ogeler().remove(0);
    assert_eq!((o["ad"].as_str().unwrap(), o["kaynak"]["ad"].as_str().unwrap(), o["genislik"].as_u64()), ("Deniz kenarı", "site.com", Some(1280)));
    assert!(Path::new(o["kapak_yol"].as_str().unwrap()).exists() && Path::new(o["klip_yol"].as_str().unwrap()).exists());
    // Aynı dosya başka adresten gelirse ikinci kopya olmaz.
    assert_eq!(d.is_bitsin(&bag("https://baska.com/kopya.mp4"))["durum"], "zaten");
    assert!(bos(&d) && d.ogeler().len() == 1);
}

#[test]
fn gif_videoya_cevrilir_ve_cope_gider() {
    let g = Gecici::yeni("gif");
    let k = g.0.join("girdi"); fs::create_dir_all(k.join("alt")).unwrap();
    ornek(&k.join("kısa döngü.gif"), "testsrc2=s=321x181:r=20:d=2", &[]);
    ornek(&k.join("alt/hareketli.apng"), "testsrc2=s=320x180:r=10:d=1", &["-f", "apng", "-plays", "0"]);
    ornek(&k.join("alt/canli.webp"), "testsrc2=s=320x180:r=10:d=1", &["-c:v", "libwebp_anim", "-loop", "0"]);
    ornek(&k.join("resim.png"), "testsrc2=s=640x360:d=1", &["-frames:v", "1"]);
    ornek(&k.join("eski.ogv"), "testsrc2=s=640x360:r=25:d=2", &["-c:v", "libtheora"]);
    fs::write(k.join("not.txt"), "x").unwrap();
    fs::write(k.join("sahte.mp4"), "bu bir video değil, yalnızca metin").unwrap();
    let d = duzen(&g.0, None, plasmasiz());
    assert_eq!(d.c.cagir(json!({"is": "ekle", "yollar": [k]}))["adet"], 6);
    let mut son = HashMap::new();
    while son.len() < 6 { let v = d.bekle(|v| v["olay"] == "is" && ["bitti", "hata"].contains(&v["is"]["durum"].as_str().unwrap())); son.insert(v["is"]["ad"].as_str().unwrap().to_string(), v["is"].clone()); }
    assert_eq!(son["sahte"]["durum"], "hata");
    assert_eq!(son.values().filter(|i| i["durum"] == "bitti").count(), 5, "{son:?}");
    let l = d.ogeler();
    let bul = |a: &str| l.iter().find(|o| o["ad"] == a).unwrap().clone();
    for a in ["kısa döngü", "hareketli", "canli", "eski"] {
        let o = bul(a);
        assert!(o["tur"] == "video" && o["dosya"].as_str().unwrap().ends_with(".mp4"), "{o}");
        let b = medya::bilgi(Path::new(o["yol"].as_str().unwrap())).unwrap();
        assert!(b.kodek == "h264" && b.piksel == "yuv420p" && b.genislik % 2 == 0 && b.yukseklik % 2 == 0, "{b:?}");
        if a != "eski" { assert!(b.sure >= 11.0, "{a}: kısa döngü uzatılmalı, {}", b.sure); }
    }
    assert_eq!((bul("kısa döngü")["bicim"].as_str(), bul("resim")["tur"].as_str(), bul("resim")["klip"].as_str()), (Some("GIF"), Some("gorsel"), Some("")));
    assert!(k.join("kısa döngü.gif").exists(), "kullanıcının dosyasına dokunulmaz");

    let o = bul("kısa döngü");
    assert_eq!(d.c.cagir(json!({"is": "sil", "ids": [o["id"]]}))["silinen"], 1);
    assert!(!Path::new(o["yol"].as_str().unwrap()).exists() && !Path::new(o["kapak_yol"].as_str().unwrap()).exists());
    assert!(d.y.cop.join("files/kısa döngü.mp4").exists());
    let b = fs::read_to_string(d.y.cop.join("info/kısa döngü.mp4.trashinfo")).unwrap();
    assert!(b.starts_with("[Trash Info]\nPath=/") && b.contains("DeletionDate=20"), "{b}");
}

#[test]
fn anahtar_gizli_durur() {
    let g = Gecici::yeni("anahtar");
    let d = duzen(&g.0, None, plasmasiz());
    assert!(d.c.cagir(json!({"is": "anahtar_kaydet", "kaynak": "pixabay", "anahtar": "a b"}))["hata"].is_string());
    let y = d.c.cagir(json!({"is": "anahtar_kaydet", "kaynak": "pixabay", "anahtar": " 123-abc "}));
    assert!(y["kaynaklar"].as_array().unwrap().iter().any(|k| k["kimlik"] == "pixabay" && k["acik"] == true));
    let yol = d.y.ayar.join("anahtarlar.json");
    assert_eq!(fs::metadata(&yol).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(fs::read_to_string(&yol).unwrap().contains("123-abc"));
    assert!(!d.c.cagir(json!({"is": "acilis"})).to_string().contains("123-abc"), "anahtar arayüze geri verilmez");
}

/// Plasma'nın yerine geçen, betikleri kaydeden sahte masaüstü.
#[test]
fn ekrana_uygula_ve_esitle() {
    let g = Gecici::yeni("ekran");
    ornek(&g.0.join("a.png"), "testsrc2=s=640x360:d=1", &["-frames:v", "1"]);
    ornek(&g.0.join("b.png"), "testsrc=s=640x360:d=1", &["-frames:v", "1"]);
    let masa = Arc::new(Mutex::new((String::from("org.kde.image"), String::new())));
    let m = masa.clone();
    let betik: plasma::Betik = Box::new(move |b| {
        let mut m = m.lock().unwrap();
        if b.starts_with("print(") { return Ok(json!([{"id": 7, "ekran": 0, "x": 0, "y": 0, "g": 1920, "yuk": 1080, "eklenti": m.0, "oynat": m.1}]).to_string()); }
        if let Some(a) = b.split("A=").nth(1).and_then(|a| a.split(",P=").next()) {
            let v: Value = serde_json::from_str(a).unwrap();
            if let Some(o) = v["Oynat"].as_str() { m.1 = o.into(); }
            if b.contains("if(true)") { m.0 = plasma::EKLENTI.into(); }
        } else if b.starts_with("var G=") { *m = ("org.kde.image".into(), String::new()); }
        Ok("tamam\n".into())
    });
    let d = duzen(&g.0, None, betik);
    d.c.cagir(json!({"is": "ekle", "yollar": [g.0.join("a.png"), g.0.join("b.png")]}));
    while d.ogeler().len() < 2 { thread::sleep(Duration::from_millis(50)); }
    let l: Vec<String> = d.ogeler().iter().map(|o| o["id"].as_str().unwrap().to_string()).collect();
    let oynat = || serde_json::from_str::<Value>(&masa.lock().unwrap().1).unwrap_or_default();

    d.c.cagir(json!({"is": "uygula", "oge": l[0]}));
    let s = d.bekle(|v| v["olay"] == "durum");
    assert!(s["ekranlar"][0]["bizde"] == true && s["ekranlar"][0]["oynat"]["ogeler"][0] == l[0].as_str());
    assert_eq!(fs::read_to_string(d.y.durum.join("onceki")).unwrap(), "7 org.kde.image\n");

    d.c.cagir(json!({"is": "oge_ayar", "id": l[0], "ayar": {"karartma": 40, "doldurma": "sigdir"}}));
    d.bekle(|v| v["olay"] == "durum");
    assert_eq!((oynat()["ogeler"][0]["karartma"].as_u64(), oynat()["ogeler"][0]["doldurma"].as_str()), (Some(40), Some("sigdir")));

    let li = d.c.cagir(json!({"is": "liste_kaydet", "liste": {"ad": " Akşam ", "ogeler": [l[1], l[0], l[1], "yok"], "degisim": "dakika", "dakika": 0}}))["id"].clone();
    d.c.cagir(json!({"is": "uygula", "liste": li}));
    d.bekle(|v| v["olay"] == "durum" && v["ekranlar"][0]["oynat"]["liste"] == li);
    assert_eq!((oynat()["ogeler"].as_array().unwrap().len(), oynat()["dakika"].as_u64()), (2, Some(1)));

    // Kilit ekranı: Plasma'nın ayar dosyasına yazılır, önceki tür hatırlanır.
    fs::write(&d.y.kilit, "[Greeter]\nWallpaperPlugin=org.kde.potd\n").unwrap();
    d.c.cagir(json!({"is": "uygula", "oge": l[0], "kilit": true}));
    let s = d.bekle(|v| v["olay"] == "durum" && !v["kilit"].is_null());
    assert_eq!(s["kilit"]["ogeler"][0], l[0].as_str());
    let k = fs::read_to_string(&d.y.kilit).unwrap();
    assert!(k.contains(&format!("WallpaperPlugin={}", plasma::EKLENTI)) && k.contains(&format!("[Greeter][Wallpaper][{}][General]", plasma::EKLENTI)), "{k}");

    // Biri silinince liste öbürüyle sürer; ikisi de silinince önceki duvar kâğıdına dönülür.
    d.c.cagir(json!({"is": "sil", "ids": [l[1]]}));
    d.bekle(|v| v["olay"] == "durum");
    assert_eq!(oynat()["ogeler"][0]["id"], l[0].as_str());
    d.c.cagir(json!({"is": "sil", "ids": [l[0]]}));
    d.bekle(|v| v["olay"] == "durum");
    assert_eq!(masa.lock().unwrap().0, "org.kde.image");
    assert!(fs::read_to_string(&d.y.kilit).unwrap().contains("WallpaperPlugin=org.kde.potd"));
}

#[test]
fn betige_zararli_metin_sizmaz() {
    let b = plasma::yaz_betigi(&[1], &json!({"Oynat": "\"});alert(1);//\u{2028}\n"}), true);
    assert!(b.contains(r#"\"});alert(1);//\u2028\n"#) && !b.contains('\u{2028}') && !b.contains('\n'));
}
