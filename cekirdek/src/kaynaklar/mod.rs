//! Herkese açık, izin veren API'si olan kaynaklar. Her biri yanıtı tek biçime (`Sonuc`) çevirir.
mod commons;
mod coverr;
mod motionbgs;
mod nasa;
mod pixabay;
mod wallhaven;

use crate::{ag::{Ag, Hata}, sozluk::ingilizce};
use serde::{Deserialize, Serialize};
use std::{thread, time::Duration};
use url::form_urlencoded::byte_serialize;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sonuc {
    /// "commons:123"
    pub id: String,
    pub kaynak: String,
    pub ad: String,
    pub sayfa: String,
    pub yazar: String,
    pub lisans: String,
    pub lisans_adres: String,
    /// video, gif, gorsel
    pub tur: String,
    pub genislik: u32,
    pub yukseklik: u32,
    pub sure: f64,
    pub boyut: u64,
    pub kucuk: String,
    /// Fare üzerindeyken oynayan küçük video. Boş olabilir.
    pub onizleme: String,
    /// İndirilecek dosya. Boşsa `ayrinti` ile öğrenilir.
    pub indir: String,
    pub etiketler: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Sayfa { pub sonuclar: Vec<Sonuc>, pub sonraki: Option<String> }

pub struct Tanim {
    pub kimlik: &'static str,
    pub ad: &'static str,
    pub turler: &'static [&'static str],
    pub anahtar: bool,
    /// Anahtarın alındığı sayfa.
    pub adres: &'static str,
}
pub const KAYNAKLAR: &[Tanim] = &[
    Tanim { kimlik: "motionbgs", ad: "MotionBGS", turler: &["video"], anahtar: false, adres: "https://motionbgs.com" },
    // Türü olmayan kaynaklar aramada çıkmaz (belgesel ve doğa ağırlıklı); yalnız bağlantısı yapıştırılınca kullanılır.
    Tanim { kimlik: "commons", ad: "Wikimedia Commons", turler: &[], anahtar: false, adres: "https://commons.wikimedia.org" },
    Tanim { kimlik: "pixabay", ad: "Pixabay", turler: &["video"], anahtar: true, adres: "https://pixabay.com/api/docs/" },
    Tanim { kimlik: "coverr", ad: "Coverr", turler: &["video"], anahtar: true, adres: "https://api.coverr.co/docs/auth/" },
    Tanim { kimlik: "nasa", ad: "NASA", turler: &[], anahtar: false, adres: "https://images.nasa.gov" },
    Tanim { kimlik: "wallhaven", ad: "Wallhaven", turler: &["gorsel"], anahtar: false, adres: "https://wallhaven.cc" },
];
pub fn tanim(kimlik: &str) -> Option<&'static Tanim> { KAYNAKLAR.iter().find(|k| k.kimlik == kimlik) }

pub struct Konu { pub ad: &'static str, pub etiket: &'static str }
/// Hazır konular: MotionBGS etiketleri.
pub const KONULAR: &[Konu] = &[
    Konu { ad: "Anime", etiket: "anime" },
    Konu { ad: "Demon Slayer", etiket: "demon-slayer" },
    Konu { ad: "Jujutsu Kaisen", etiket: "jujutsu-kaisen" },
    Konu { ad: "One Piece", etiket: "one-piece" },
    Konu { ad: "Solo Leveling", etiket: "solo-leveling" },
    Konu { ad: "Dragon Ball", etiket: "dragon-ball" },
    Konu { ad: "Oyun", etiket: "games" },
    Konu { ad: "Genshin Impact", etiket: "genshin-impact" },
    Konu { ad: "Cyberpunk", etiket: "cyberpunk-2077" },
    Konu { ad: "Araba", etiket: "car" },
    Konu { ad: "JDM", etiket: "jdm" },
    Konu { ad: "Marvel", etiket: "marvel" },
    Konu { ad: "Örümcek Adam", etiket: "spiderman" },
    Konu { ad: "DC", etiket: "dc-comics" },
    Konu { ad: "Star Wars", etiket: "star-wars" },
    Konu { ad: "Samuray", etiket: "samurai" },
    Konu { ad: "Uzay", etiket: "space" },
    Konu { ad: "Attack on Titan", etiket: "attack-on-titan" },
    Konu { ad: "Bleach", etiket: "bleach" },
    Konu { ad: "Frieren", etiket: "frieren" },
    Konu { ad: "Arcane", etiket: "arcane" },
];

/// `sayfa` boşsa baştan; değilse önceki yanıtın `sonraki` değeri.
pub fn ara(ag: &Ag, kaynak: &str, tur: &str, sorgu: &str, sayfa: &str, anahtar: &str) -> Result<Sayfa, Hata> {
    let en = ingilizce(sorgu);
    match kaynak {
        "motionbgs" => motionbgs::ara(ag, &en, sayfa),
        "commons" => commons::ara(ag, tur, &en, sayfa),
        "nasa" => nasa::ara(ag, &en, sayfa),
        "wallhaven" => wallhaven::ara(ag, &en, sayfa),
        "pixabay" => pixabay::ara(ag, sorgu, sayfa, anahtar),
        "coverr" => coverr::ara(ag, &en, sayfa, anahtar),
        _ => Err(Hata::Baska("Bilinmeyen kaynak".into())),
    }
}
pub fn konu(ag: &Ag, ad: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    let k = KONULAR.iter().find(|k| k.ad == ad).ok_or_else(|| Hata::Baska("Bilinmeyen konu".into()))?;
    tekrarla(|| motionbgs::etiket(ag, k.etiket, sayfa))
}
/// İndirme adresi aramada gelmeyen kaynaklar (NASA) için.
pub fn ayrinti(ag: &Ag, s: &mut Sonuc) -> Result<(), Hata> {
    if s.indir.is_empty() && s.kaynak == "nasa" { nasa::ayrinti(ag, s)?; }
    if s.indir.is_empty() { return Err(Hata::Baska("Bu kaydın indirilebilir videosu yok.".into())); }
    Ok(())
}

/// Kaynak o an yoğunsa bir kez daha denenir.
fn tekrarla(mut f: impl FnMut() -> Result<Sayfa, Hata>) -> Result<Sayfa, Hata> {
    match f() { Err(Hata::Yogun) => { thread::sleep(Duration::from_millis(1500)); f() } s => s }
}

pub(crate) fn sorgula(kok: &str, alanlar: &[(&str, &str)]) -> String {
    let k = |s: &str| byte_serialize(s.as_bytes()).collect::<String>();
    format!("{kok}?{}", alanlar.iter().map(|(a, d)| format!("{}={}", k(a), k(d))).collect::<Vec<_>>().join("&"))
}
pub(crate) fn metin(v: &serde_json::Value) -> String { v.as_str().unwrap_or("").to_string() }
pub(crate) fn sayi(v: &serde_json::Value) -> u32 { v.as_u64().or_else(|| v.as_f64().map(|f| f as u64)).unwrap_or(0) as u32 }

/// Yazar alanı HTML gelebiliyor: etiketler atılır, sık varlıklar çözülür, boşluklar toplanır.
pub(crate) fn duz(html: &str) -> String {
    let mut s = String::new();
    let mut etiket = false;
    for c in html.chars() { match c { '<' => { etiket = true; s.push(' ') } '>' if etiket => etiket = false, c if !etiket => s.push(c), _ => {} } }
    for (a, b) in [("&nbsp;", " "), ("&quot;", "\""), ("&#39;", "'"), ("&#039;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")] { s = s.replace(a, b); }
    // "[1]" gibi dipnot işaretleri yazar adı değildir.
    let s = s.split_whitespace().filter(|k| !(k.starts_with('[') && k.ends_with(']') && k[1..k.len() - 1].bytes().all(|b| b.is_ascii_digit()))).collect::<Vec<_>>().join(" ");
    if s.chars().count() > 120 { s.chars().take(119).collect::<String>() + "…" } else { s }
}
/// "File:Ocean_surface waves 02.ogv" → "Ocean surface waves 02"
pub(crate) fn dosya_adi(baslik: &str) -> String {
    let b = baslik.split_once(':').map_or(baslik, |(_, b)| b);
    let b = b.rsplit_once('.').filter(|(_, u)| u.len() <= 5).map_or(b, |(a, _)| a);
    b.replace('_', " ").trim().to_string()
}

/// Bu kaynakların kendi sayfalarının bağlantısı yapıştırılırsa asıl dosya API'den bulunur.
pub fn sayfadan(ag: &Ag, adres: &str) -> Result<Option<Sonuc>, Hata> {
    let Ok(u) = url::Url::parse(adres) else { return Ok(None) };
    let p: Vec<&str> = u.path_segments().map(|p| p.filter(|x| !x.is_empty()).collect()).unwrap_or_default();
    match (u.host_str().unwrap_or(""), p.as_slice()) {
        ("commons.wikimedia.org" | "commons.m.wikimedia.org", ["wiki", b, ..]) if b.starts_with("File:") || b.starts_with("Dosya:") => commons::dosya(ag, b).map(Some),
        ("motionbgs.com", [s]) if !s.contains(':') => motionbgs::tek(ag, s).map(Some),
        ("wallhaven.cc", ["w", id]) => wallhaven::tek(ag, id).map(Some),
        ("images.nasa.gov", ["details", id]) => {
            let id = url::form_urlencoded::parse(format!("a={id}").as_bytes()).next().map(|(_, d)| d.to_string()).unwrap_or_default();
            let mut s = Sonuc { id: format!("nasa:{id}"), kaynak: "nasa".into(), ad: id, sayfa: adres.into(), yazar: "NASA".into(), lisans: "NASA medya kullanım koşulları".into(), tur: "video".into(), ..Default::default() };
            nasa::ayrinti(ag, &mut s)?;
            Ok(Some(s))
        }
        _ => Ok(None),
    }
}
