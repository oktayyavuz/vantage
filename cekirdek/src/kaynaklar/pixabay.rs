//! Pixabay video. Ücretsiz anahtar ister; 60 saniyede 100 istek, yanıtlar 24 saat saklanır (bkz. ag önbelleği).
use super::{Sayfa, Sonuc, metin, sayi, sorgula};
use crate::ag::{Ag, Hata};

pub fn ara(ag: &Ag, sorgu: &str, sayfa: &str, anahtar: &str) -> Result<Sayfa, Hata> {
    if anahtar.is_empty() { return Err(Hata::Anahtar); }
    let n: u32 = sayfa.parse().unwrap_or(1);
    let no = n.to_string();
    let q: String = sorgu.chars().take(100).collect();
    let y = ag.json(&sorgula("https://pixabay.com/api/videos/", &[("key", anahtar), ("q", &q), ("lang", "tr"), ("safesearch", "true"), ("min_width", "1280"), ("per_page", "30"), ("page", &no)]), &[])
        .map_err(|e| if matches!(e, Hata::Durum(400 | 401 | 403)) { Hata::Anahtar } else { e })?;
    let sonuclar = y["hits"].as_array().into_iter().flatten().filter_map(|h| {
        let v = &h["videos"];
        // "large" boş gelebiliyor.
        let s = ["large", "medium", "small"].iter().map(|b| &v[*b]).find(|b| b["url"].as_str().is_some_and(|u| !u.is_empty()))?;
        let etiketler: Vec<String> = h["tags"].as_str().unwrap_or("").split(',').map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect();
        Some(Sonuc {
            id: format!("pixabay:{}", h["id"].as_u64()?),
            kaynak: "pixabay".into(),
            ad: if etiketler.is_empty() { "Pixabay videosu".into() } else { etiketler.iter().take(3).cloned().collect::<Vec<_>>().join(", ") },
            sayfa: metin(&h["pageURL"]),
            yazar: metin(&h["user"]),
            lisans: "Pixabay İçerik Lisansı".into(),
            lisans_adres: "https://pixabay.com/service/license-summary/".into(),
            tur: "video".into(),
            genislik: sayi(&s["width"]), yukseklik: sayi(&s["height"]),
            sure: h["duration"].as_f64().unwrap_or(0.0),
            boyut: s["size"].as_u64().unwrap_or(0),
            kucuk: ["small", "medium", "tiny", "large"].iter().map(|b| metin(&v[*b]["thumbnail"])).find(|t| !t.is_empty()).unwrap_or_default(),
            onizleme: metin(&v["tiny"]["url"]),
            indir: metin(&s["url"]),
            etiketler,
        })
    }).collect();
    Ok(Sayfa { sonuclar, sonraki: (n * 30 < sayi(&y["totalHits"])).then(|| (n + 1).to_string()) })
}
