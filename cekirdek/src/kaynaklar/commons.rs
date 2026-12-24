//! Wikimedia Commons (MediaWiki API). Anahtar istemez.
use super::{Sayfa, Sonuc, dosya_adi, duz, metin, sayi, sorgula};
use crate::ag::{Ag, Hata};
use serde_json::Value;

const API: &str = "https://commons.wikimedia.org/w/api.php";
const ORTAK: &[(&str, &str)] = &[
    ("action", "query"), ("format", "json"), ("formatversion", "2"), ("prop", "videoinfo"), ("viurlwidth", "480"),
    ("viprop", "url|size|mime|extmetadata|derivatives"), ("viextmetadatafilter", "Artist|LicenseShortName|LicenseUrl"),
];

/// Tam metin araması sık sık "yoğunum" der; o zaman aynı sözcükler dosya adında aranır, bu yol açık kalır.
/// Sayfa biçimi: "<sıra>" ya da adla aramada "ad|<sıra>"
pub fn ara(ag: &Ag, tur: &str, sorgu: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    if let Some(s) = sayfa.strip_prefix("ad|") { return adla(ag, tur, sorgu, s); }
    match sorgula_ara(ag, tur, sorgu, sayfa) {
        // Sonraki sayfada yol değişirse aynı videolar yeniden gelirdi.
        Err(Hata::Yogun) if sayfa.is_empty() => adla(ag, tur, sorgu, ""),
        s => s,
    }
}
fn adla(ag: &Ag, tur: &str, sorgu: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    let ad: Vec<String> = sorgu.split(|c: char| !c.is_alphanumeric()).filter(|k| !k.is_empty()).map(|k| format!("intitle:{k}")).collect();
    if ad.is_empty() { return Err(Hata::Yogun); }
    let mut s = sorgula_ara(ag, tur, &ad.join(" "), sayfa)?;
    s.sonraki = s.sonraki.map(|n| format!("ad|{n}"));
    Ok(s)
}
fn sorgula_ara(ag: &Ag, tur: &str, sorgu: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    let ek = if tur == "gif" { "filemime:image/gif filew:>479" } else { "filetype:video filew:>1279" };
    let s = format!("{sorgu} {ek}");
    let mut a = ORTAK.to_vec();
    a.extend([("generator", "search"), ("gsrsearch", s.as_str()), ("gsrnamespace", "6"), ("gsrlimit", "30")]);
    if !sayfa.is_empty() { a.push(("gsroffset", sayfa)); }
    let y = ag.json(&sorgula(API, &a), &[])?;
    let sonraki = y["continue"]["gsroffset"].as_u64().map(|n| n.to_string());
    Ok(Sayfa { sonuclar: coz(&y)?, sonraki })
}

fn coz(y: &Value) -> Result<Vec<Sonuc>, Hata> {
    if let Some(k) = y["error"]["code"].as_str() {
        return Err(if k.contains("ratelimited") { Hata::Sinir } else if k.contains("busy") || k == "maxlag" { Hata::Yogun } else { Hata::Baska(format!("Wikimedia Commons: {k}")) });
    }
    let mut s: Vec<&Value> = y["query"]["pages"].as_array().into_iter().flatten().collect();
    s.sort_by_key(|p| p["index"].as_i64().unwrap_or(0));
    Ok(s.into_iter().filter_map(oge).collect())
}

fn oge(p: &Value) -> Option<Sonuc> {
    let v = &p["videoinfo"][0];
    let mime = v["mime"].as_str()?;
    let (g, yuk, sure) = (sayi(&v["width"]), sayi(&v["height"]), v["duration"].as_f64().unwrap_or(0.0));
    let tur = if mime == "image/gif" { "gif" } else if mime.starts_with("video/") || mime == "application/ogg" { "video" } else { return None };
    if g == 0 || yuk == 0 { return None; }
    let asil = metin(&v["url"]);
    let mut aday: Vec<(u32, u64, String)> = v["derivatives"].as_array().into_iter().flatten()
        .filter(|d| d["type"].as_str().is_some_and(|t| t.starts_with("video/webm") || t.starts_with("video/mp4")))
        .map(|d| (sayi(&d["height"]), (d["bandwidth"].as_f64().unwrap_or(0.0) * sure / 8.0) as u64, metin(&d["src"]))).collect();
    aday.sort_by_key(|a| (a.0, a.1));
    let onizleme = if tur == "gif" { asil.clone() } else { aday.iter().find(|a| a.0 >= 240).map(|a| a.2.clone()).unwrap_or_default() };
    // Asıl dosya çoğu kez çok büyük ya da eski biçimde; 1080 satırı (varsa 1440) tutan en küçük kopya yeter.
    let hedef = yuk.min(1080);
    let mut sec = (yuk, v["size"].as_u64().unwrap_or(0), asil);
    if tur == "video" {
        if let Some(a) = aday.into_iter().filter(|a| a.0 >= hedef && a.0 <= 1440 && a.1 > 0 && a.1 < sec.1).min_by_key(|a| (std::cmp::Reverse(a.0), a.1)) { sec = a; }
    }
    let e = &v["extmetadata"];
    Some(Sonuc {
        id: format!("commons:{}", p["pageid"].as_u64()?),
        kaynak: "commons".into(),
        ad: dosya_adi(p["title"].as_str().unwrap_or("")),
        sayfa: metin(&v["descriptionurl"]),
        yazar: duz(e["Artist"]["value"].as_str().unwrap_or("")),
        lisans: duz(e["LicenseShortName"]["value"].as_str().unwrap_or("")),
        lisans_adres: metin(&e["LicenseUrl"]["value"]),
        tur: tur.into(),
        genislik: (g as u64 * sec.0 as u64 / yuk as u64) as u32,
        yukseklik: sec.0,
        sure, boyut: sec.1,
        kucuk: metin(&v["thumburl"]),
        onizleme, indir: sec.2, etiketler: vec![],
    })
}

/// Dosya sayfasının adından ("File:Ad.webm") tek kayıt.
pub fn dosya(ag: &Ag, baslik: &str) -> Result<Sonuc, Hata> {
    let b = url::form_urlencoded::parse(format!("a={}", baslik.replace('+', "%2B").replace('&', "%26")).as_bytes()).next().map(|(_, d)| d.to_string()).unwrap_or_default();
    let mut a = ORTAK.to_vec();
    a.push(("titles", &b));
    coz(&ag.json(&sorgula(API, &a), &[])?)?.into_iter().next().ok_or_else(|| Hata::Baska("Bu Commons sayfasında video ya da GIF yok.".into()))
}
