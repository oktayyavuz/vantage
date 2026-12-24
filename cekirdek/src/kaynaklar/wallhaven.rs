//! Wallhaven: durağan duvar kâğıtları. Genel (SFW) aramada anahtar istemez; dakikada 45 istek.
use super::{Sayfa, Sonuc, metin, sayi, sorgula};
use crate::ag::{Ag, Hata};

pub fn ara(ag: &Ag, sorgu: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    let n: u32 = sayfa.parse().unwrap_or(1);
    let no = n.to_string();
    let mut a = vec![("purity", "100"), ("categories", "110"), ("atleast", "1920x1080"), ("page", no.as_str())];
    if sorgu.is_empty() { a.extend([("sorting", "toplist"), ("topRange", "1M")]); } else { a.extend([("q", sorgu), ("sorting", "favorites")]); }
    let y = ag.json(&sorgula("https://wallhaven.cc/api/v1/search", &a), &[])?;
    let sonuclar = y["data"].as_array().into_iter().flatten().filter_map(oge).collect();
    Ok(Sayfa { sonuclar, sonraki: (n < sayi(&y["meta"]["last_page"])).then(|| (n + 1).to_string()) })
}

pub fn tek(ag: &Ag, id: &str) -> Result<Sonuc, Hata> {
    let id: String = id.chars().filter(char::is_ascii_alphanumeric).collect();
    oge(&ag.json(&format!("https://wallhaven.cc/api/v1/w/{id}"), &[])?["data"]).ok_or(Hata::Durum(404))
}

fn oge(d: &serde_json::Value) -> Option<Sonuc> {
    let id = d["id"].as_str()?;
    Some(Sonuc {
        id: format!("wallhaven:{id}"),
        kaynak: "wallhaven".into(),
        ad: format!("Wallhaven {id}"),
        sayfa: metin(&d["url"]),
        yazar: metin(&d["source"]),
        lisans: "Hakları eser sahibinde".into(),
        tur: "gorsel".into(),
        genislik: sayi(&d["dimension_x"]),
        yukseklik: sayi(&d["dimension_y"]),
        boyut: d["file_size"].as_u64().unwrap_or(0),
        kucuk: metin(&d["thumbs"]["large"]),
        indir: metin(&d["path"]),
        ..Default::default()
    })
}
