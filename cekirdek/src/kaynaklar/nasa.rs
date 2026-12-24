//! NASA görüntü kitaplığı (images-api.nasa.gov). Anahtar istemez; dosya adresi ikinci istekle öğrenilir.
use super::{Sayfa, Sonuc, duz, metin, sayi, sorgula};
use crate::ag::{Ag, Hata};

pub fn ara(ag: &Ag, sorgu: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    let n: u32 = sayfa.parse().unwrap_or(1);
    let no = n.to_string();
    let q = if sorgu.is_empty() { "earth timelapse" } else { sorgu };
    let y = ag.json(&sorgula("https://images-api.nasa.gov/search", &[("q", q), ("media_type", "video"), ("page_size", "24"), ("page", &no)]), &[])?;
    let c = &y["collection"];
    let sonuclar: Vec<Sonuc> = c["items"].as_array().into_iter().flatten().filter_map(|i| {
        let d = &i["data"][0];
        let id = d["nasa_id"].as_str()?;
        let g: Vec<_> = i["links"].as_array()?.iter().filter(|l| l["render"] == "image").collect();
        let k = g.iter().find(|l| l["width"].as_u64().is_some_and(|w| (320..=640).contains(&w))).or(g.iter().find(|l| l["rel"] == "preview")).or(g.first())?;
        let merkez = metin(&d["center"]);
        Some(Sonuc {
            id: format!("nasa:{id}"),
            kaynak: "nasa".into(),
            ad: duz(d["title"].as_str().unwrap_or(id)),
            sayfa: format!("https://images.nasa.gov/details/{}", yol(id)),
            yazar: if merkez.is_empty() { "NASA".into() } else { format!("NASA / {merkez}") },
            lisans: "NASA medya kullanım koşulları".into(),
            lisans_adres: "https://www.nasa.gov/nasa-brand-center/images-and-media/".into(),
            tur: "video".into(),
            genislik: 0, yukseklik: 0,
            kucuk: guvenli(&metin(&k["href"])),
            ..Default::default()
        })
    }).collect();
    let toplam = sayi(&c["metadata"]["total_hits"]);
    Ok(Sayfa { sonraki: (!sonuclar.is_empty() && n * 24 < toplam).then(|| (n + 1).to_string()), sonuclar })
}

pub fn ayrinti(ag: &Ag, s: &mut Sonuc) -> Result<(), Hata> {
    let y = ag.json(&format!("https://images-api.nasa.gov/asset/{}", yol(s.id.trim_start_matches("nasa:"))), &[])?;
    let l: Vec<String> = y["collection"]["items"].as_array().into_iter().flatten().filter_map(|i| i["href"].as_str()).filter(|h| h.ends_with(".mp4")).map(guvenli).collect();
    let bul = |adlar: &[&str]| adlar.iter().find_map(|a| l.iter().find(|h| h.ends_with(&format!("~{a}.mp4")))).cloned();
    // "orig" kimi zaman gigabaytlarca; önce ekran boyundaki kopya.
    s.indir = bul(&["large", "medium", "orig", "small"]).or_else(|| l.first().cloned()).unwrap_or_default();
    s.onizleme = bul(&["preview", "mobile", "small"]).unwrap_or_default();
    Ok(())
}
/// API adresleri http:// ile veriyor; aynı dosya https'te de var.
fn guvenli(a: &str) -> String { a.strip_prefix("http://").map_or(a.to_string(), |k| format!("https://{k}")).replace(' ', "%20") }
fn yol(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
