//! Coverr. Anahtar ister (e-postayla veriliyor); arayüzde "Videos by Coverr" bağlantısı şart.
use super::{Sayfa, Sonuc, metin, sayi, sorgula};
use crate::ag::{Ag, Hata};

pub fn ara(ag: &Ag, sorgu: &str, sayfa: &str, anahtar: &str) -> Result<Sayfa, Hata> {
    if anahtar.is_empty() { return Err(Hata::Anahtar); }
    let n: u32 = sayfa.parse().unwrap_or(0);
    let no = n.to_string();
    let y = ag.json(&sorgula("https://api.coverr.co/videos", &[("query", sorgu), ("page", &no), ("page_size", "24"), ("urls", "true"), ("filter", "is_vertical:false")]), &[("x-api-key", anahtar)])?;
    let sonuclar = y["hits"].as_array().into_iter().flatten().filter_map(|h| {
        let id = h["id"].as_str()?;
        let u = &h["urls"];
        Some(Sonuc {
            id: format!("coverr:{id}"),
            kaynak: "coverr".into(),
            ad: metin(&h["title"]),
            sayfa: "https://coverr.co".into(),
            yazar: "Videos by Coverr".into(),
            lisans: "Coverr Lisansı".into(),
            lisans_adres: "https://coverr.co/license".into(),
            tur: "video".into(),
            genislik: sayi(&h["max_width"]), yukseklik: sayi(&h["max_height"]),
            sure: h["duration"].as_f64().unwrap_or(0.0),
            boyut: 0,
            kucuk: Some(metin(&h["thumbnail"])).filter(|t| !t.is_empty()).unwrap_or_else(|| metin(&h["poster"])),
            onizleme: metin(&u["mp4_preview"]),
            indir: Some(metin(&u["mp4_download"])).filter(|t| !t.is_empty()).unwrap_or_else(|| metin(&u["mp4"])),
            etiketler: h["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(String::from).collect(),
        })
    }).collect();
    Ok(Sayfa { sonuclar, sonraki: (n + 1 < sayi(&y["pages"])).then(|| (n + 1).to_string()) })
}
