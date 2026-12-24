//! Kitaplık kaydı: duvar kâğıtları, her birinin ayarı, listeler.
use crate::yollar::{Yollar, guvenli_yaz};
use serde::{Deserialize, Serialize};
use std::{fs, io, time::{SystemTime, UNIX_EPOCH}};

pub fn simdi() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ayar {
    /// doldur, sigdir, ortala
    pub doldurma: String,
    /// Kırpılan ya da boş kalan kısımda görüntünün yeri, yüzde.
    pub kx: u8,
    pub ky: u8,
    pub hiz: u16,
    /// 0 sessiz
    pub ses: u8,
    pub karartma: u8,
    pub yumusak: bool,
}
impl Default for Ayar {
    fn default() -> Self { Self { doldurma: "doldur".into(), kx: 50, ky: 50, hiz: 100, ses: 0, karartma: 0, yumusak: true } }
}
impl Ayar {
    pub fn duzelt(mut self) -> Self {
        if !["doldur", "sigdir", "ortala"].contains(&self.doldurma.as_str()) { self.doldurma = "doldur".into(); }
        self.kx = self.kx.min(100);
        self.ky = self.ky.min(100);
        self.hiz = self.hiz.clamp(25, 200);
        self.ses = self.ses.min(100);
        self.karartma = self.karartma.min(80);
        self
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Kaynak {
    /// Arama sonucundaki kimlik ("commons:123"); yerel dosyada boş.
    pub kimlik: String,
    pub ad: String,
    pub sayfa: String,
    pub yazar: String,
    pub lisans: String,
    pub lisans_adres: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Oge {
    pub id: String,
    pub ad: String,
    /// medya/ içindeki dosya adı
    pub dosya: String,
    /// video, hareketli (çevrilemeyen GIF gibi), gorsel
    pub tur: String,
    /// Kullanıcının eklediği dosyanın biçimi: GIF, MP4…
    pub bicim: String,
    pub genislik: u32,
    pub yukseklik: u32,
    pub sure: f64,
    pub kare: f64,
    pub boyut: u64,
    pub sesli: bool,
    pub etiketler: Vec<String>,
    pub favori: bool,
    pub eklenme: u64,
    pub ozet: String,
    /// onizleme/ içindeki dosya adları
    pub kapak: String,
    pub klip: String,
    pub kaynak: Kaynak,
    pub ayar: Ayar,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Liste {
    pub id: String,
    pub ad: String,
    pub ogeler: Vec<String>,
    /// dakika, gun, acilis
    pub degisim: String,
    pub dakika: u32,
    pub karisik: bool,
}
impl Default for Liste {
    fn default() -> Self { Self { id: String::new(), ad: String::new(), ogeler: vec![], degisim: "dakika".into(), dakika: 30, karisik: false } }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kitaplik {
    pub surum: u32,
    pub ogeler: Vec<Oge>,
    pub listeler: Vec<Liste>,
}

impl Kitaplik {
    /// Kayıt bozuksa üstüne yazılmaz; yanına kopyası bırakılıp boş başlanır.
    pub fn ac(y: &Yollar) -> (Self, Option<String>) {
        let yol = y.veri.join("kitaplik.json");
        let Ok(ham) = fs::read(&yol) else { return (Self::default(), None) };
        match serde_json::from_slice(&ham) {
            Ok(k) => (k, None),
            Err(_) => {
                let yedek = y.veri.join(format!("kitaplik.bozuk-{}.json", simdi() / 1000));
                let _ = fs::rename(&yol, &yedek);
                (Self::default(), Some(format!("Kitaplık kaydı okunamadı. Eski kayıt burada duruyor: {}", yedek.display())))
            }
        }
    }
    pub fn kaydet(&mut self, y: &Yollar) -> io::Result<()> {
        self.surum = 2;
        guvenli_yaz(&y.veri.join("kitaplik.json"), &serde_json::to_vec_pretty(self)?, false)
    }
    pub fn bul(&self, id: &str) -> Option<&Oge> { self.ogeler.iter().find(|o| o.id == id) }
    pub fn bul_mut(&mut self, id: &str) -> Option<&mut Oge> { self.ogeler.iter_mut().find(|o| o.id == id) }
    pub fn liste_mut(&mut self, id: &str) -> Option<&mut Liste> { self.listeler.iter_mut().find(|l| l.id == id) }
    /// Kaydı siler, listelerden de çıkarır.
    pub fn cikar(&mut self, id: &str) -> Option<Oge> {
        let i = self.ogeler.iter().position(|o| o.id == id)?;
        for l in &mut self.listeler { l.ogeler.retain(|x| x != id); }
        Some(self.ogeler.remove(i))
    }
}

/// Etiketleri tek biçime sokar: kırpılmış, küçük harf, tekrarsız.
pub fn etiketler<'a>(ham: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut s: Vec<String> = vec![];
    for e in ham {
        let e = kucult(e.trim().trim_start_matches('#').trim());
        let e: String = e.chars().take(40).collect();
        if !e.is_empty() && !s.contains(&e) { s.push(e); }
    }
    s
}

/// Türkçe küçük harf: I → ı, İ → i.
pub fn kucult(s: &str) -> String {
    s.chars().flat_map(|c| match c { 'I' => vec!['ı'], 'İ' => vec!['i'], c => c.to_lowercase().collect() }).collect()
}
