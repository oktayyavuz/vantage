//! Vantage çekirdeği. Arayüz tek kapıdan konuşur: `cagir(istek) -> yanıt`; uzun işlerin sonucu olay olarak gelir.
pub mod ag;
pub mod cop;
pub mod kaynaklar;
pub mod kitaplik;
pub mod medya;
pub mod plasma;
pub mod sozluk;
pub mod yollar;

mod isler;
mod kapi;

use ag::Ag;
use kaynaklar::Sonuc;
use kitaplik::{Kitaplik, Oge};
use plasma::{Betik, EKLENTI, Masaustu, Oynat};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, path::PathBuf, sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError}, time::SystemTime};
use yollar::{Yollar, guvenli_yaz};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ayarlar {
    /// 0 durma, 1 yalnız tam ekran, 2 ekranı kaplayan pencere
    pub pencere: u8,
    pub pil: bool,
    pub hareket: bool,
    pub sinir_mb: u64,
    /// Pencere açıkken İndirilenler klasörüne düşen video ve GIF'ler için haber ver.
    pub indirilenler: bool,
    pub siralama: String,
    pub boy: u32,
}
impl Default for Ayarlar {
    fn default() -> Self { Self { pencere: 2, pil: true, hareket: true, sinir_mb: 1000, indirilenler: true, siralama: "yeni".into(), boy: 240 } }
}

/// Aynı anda en çok n iş.
struct Sira { bos: Mutex<usize>, haber: Condvar }
impl Sira {
    fn yeni(n: usize) -> Self { Self { bos: Mutex::new(n), haber: Condvar::new() } }
    fn al(&self) -> Yer<'_> {
        let mut b = kilitle(&self.bos);
        while *b == 0 { b = self.haber.wait(b).unwrap_or_else(PoisonError::into_inner); }
        *b -= 1;
        Yer(self)
    }
}
struct Yer<'a>(&'a Sira);
impl Drop for Yer<'_> { fn drop(&mut self) { *kilitle(&self.0.bos) += 1; self.0.haber.notify_one(); } }

fn kilitle<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

pub struct Cekirdek {
    pub y: Yollar,
    ag: Ag,
    kit: Mutex<Kitaplik>,
    ayar: Mutex<Ayarlar>,
    anahtar: Mutex<BTreeMap<String, String>>,
    isler: Mutex<Vec<isler::Is>>,
    suren: Mutex<HashSet<String>>,
    olay: Box<dyn Fn(Value) + Send + Sync>,
    betik: Betik,
    ekran: Mutex<()>,
    ag_sira: Sira,
    kucuk_sira: Sira,
    ff_sira: Sira,
    uyari: Option<String>,
    izlenen: Mutex<Option<HashMap<PathBuf, (u64, SystemTime)>>>,
}

impl Cekirdek {
    pub fn yeni(y: Yollar, ag: Ag, betik: Betik, olay: impl Fn(Value) + Send + Sync + 'static) -> std::io::Result<Arc<Self>> {
        y.kur()?;
        // Önceki oturumdan kalmış yarım dosyalar.
        for d in fs::read_dir(y.gecici())?.flatten() { let _ = fs::remove_file(d.path()); }
        let (kit, uyari) = Kitaplik::ac(&y);
        let oku = |ad: &str| fs::read(y.ayar.join(ad)).ok();
        let ayar = oku("ayarlar.json").and_then(|h| serde_json::from_slice(&h).ok()).unwrap_or_default();
        let anahtar = oku("anahtarlar.json").and_then(|h| serde_json::from_slice(&h).ok()).unwrap_or_default();
        let c = Arc::new(Self {
            y, ag, kit: Mutex::new(kit), ayar: Mutex::new(ayar), anahtar: Mutex::new(anahtar), isler: Mutex::default(), suren: Mutex::default(),
            olay: Box::new(olay), betik, ekran: Mutex::new(()), ag_sira: Sira::yeni(2), kucuk_sira: Sira::yeni(4), ff_sira: Sira::yeni(1), uyari, izlenen: Mutex::new(None),
        });
        c.onbellek_buda(400 << 20);
        Ok(c)
    }
    fn yay(&self, v: Value) { (self.olay)(v) }
    fn bildir(&self, tur: &str, metin: impl Into<String>) { self.yay(json!({"olay": "bildirim", "tur": tur, "metin": metin.into()})); }

    fn kaydet(&self, k: &mut Kitaplik) -> Result<(), String> { k.kaydet(&self.y).map_err(|e| ag::disk(e).to_string()) }
    fn kitaplik_olayi(&self) { let v = self.kitaplik_json(); self.yay(v); }
    fn kitaplik_json(&self) -> Value {
        let k = kilitle(&self.kit);
        let on = self.y.onizleme();
        let ogeler: Vec<Value> = k.ogeler.iter().map(|o| {
            let mut v = json!(o);
            v["yol"] = json!(self.y.medya().join(&o.dosya));
            // ffmpeg yoksa kapak da yoktur; resim ve GIF kendi kendinin kapağı olur.
            v["kapak_yol"] = if o.kapak.is_empty() { if o.tur == "video" { json!("") } else { v["yol"].clone() } } else { json!(on.join(&o.kapak)) };
            v["klip_yol"] = if o.klip.is_empty() { json!("") } else { json!(on.join(&o.klip)) };
            v
        }).collect();
        json!({"olay": "kitaplik", "ogeler": ogeler, "listeler": k.listeler})
    }

    /// Önizleme ve yanıt önbelleği büyümesin: en eski dosyalar silinir.
    fn onbellek_buda(&self, sinir: u64) {
        let mut l: Vec<_> = fs::read_dir(self.y.kucuk()).into_iter().flatten().flatten().filter_map(|d| { let m = d.metadata().ok()?; Some((m.modified().ok()?, m.len(), d.path())) }).collect();
        let mut top: u64 = l.iter().map(|x| x.1).sum();
        l.sort();
        for (_, b, y) in l { if top <= sinir { break; } if fs::remove_file(y).is_ok() { top -= b; } }
    }

    // ---- ekranlar ----
    fn masaustleri(&self) -> Result<Vec<Masaustu>, String> {
        let y = (self.betik)(&plasma::oku_betigi())?;
        serde_json::from_str(y.trim()).map_err(|_| "Plasma masaüstü bilgisi okunamadı.".into())
    }
    fn kurallar(&self) -> Value {
        let a = kilitle(&self.ayar);
        json!({"PencereDurdur": a.pencere, "PilDurdur": a.pil, "HareketUy": a.hareket})
    }
    fn onceki(&self) -> PathBuf { self.y.durum.join("onceki") }
    fn onceki_kilit(&self) -> PathBuf { self.y.durum.join("onceki-kilit") }

    fn durum_json(&self) -> Value {
        let ozet = |o: &Oynat| json!({"liste": o.liste, "ogeler": o.ogeler.iter().map(|x| &x.id).collect::<Vec<_>>()});
        let (m, hata) = match self.masaustleri() { Ok(m) => (m, Value::Null), Err(e) => (vec![], json!(e)) };
        let m: Vec<Value> = m.iter().filter(|d| d.ekran >= 0).map(|d| {
            let o: Oynat = serde_json::from_str(&d.oynat).unwrap_or_default();
            json!({"id": d.id, "ekran": d.ekran, "x": d.x, "y": d.y, "g": d.g, "yuk": d.yuk, "bizde": d.eklenti == EKLENTI, "oynat": ozet(&o)})
        }).collect();
        json!({"olay": "durum", "ekranlar": m, "hata": hata, "kilit": plasma::kilit_oku(&self.y.kilit).map(|o| ozet(&o))})
    }

    /// Bir işi ekranlara ve/veya kilit ekranına gönderir. `kim` boşsa bütün masaüstleri.
    fn gonder(&self, o: &Oynat, kim: &[i64], masa: bool, kilit: bool) -> Result<(), String> {
        let _sira = kilitle(&self.ekran);
        if o.ogeler.is_empty() { return Err("Bu listede duvar kâğıdı yok.".into()); }
        if masa {
            let m: Vec<Masaustu> = self.masaustleri().map_err(|_| "Plasma masaüstüne ulaşılamadı.".to_string())?.into_iter().filter(|d| if kim.is_empty() { true } else { kim.contains(&d.id) }).collect();
            if m.is_empty() { return Err("Bu ekran artık bağlı değil.".into()); }
            plasma::onceki_ekle(&self.onceki(), &m).map_err(|e| e.to_string())?;
            for (i, d) in m.iter().enumerate() {
                let mut a = self.kurallar();
                a["Oynat"] = json!(serde_json::to_string(&Oynat { sessiz: i > 0, ..o.clone() }).unwrap_or_default());
                a["Atla"] = json!(0);
                let y = (self.betik)(&plasma::yaz_betigi(&[d.id], &a, true))?;
                if y.trim() != "tamam" { return Err(format!("Plasma kabul etmedi: {}", y.trim())); }
            }
        }
        if kilit { plasma::kilit_uygula(&self.y.kilit, o, &self.onceki_kilit())?; }
        Ok(())
    }

    fn tazele(&self, k: &Kitaplik, o: &Oynat) -> Oynat {
        let medya = self.y.medya();
        if let Some(l) = k.listeler.iter().find(|l| l.id == o.liste && !o.liste.is_empty()) { return Oynat { sessiz: o.sessiz, ..Oynat::listeden(l, |i| k.bul(i), &medya, o.bas) }; }
        Oynat { ogeler: o.ogeler.iter().filter_map(|x| if x.id.is_empty() { Some(x.clone()) } else { k.bul(&x.id).map(|x| plasma::oynat_oge(x, &medya)) }).collect(), ..o.clone() }
    }
    /// Kitaplık değişince ekranda oynayanlar da değişir. Oynayacak bir şey kalmadıysa önceki duvar kâğıdına dönülür.
    fn esitle(&self) {
        let _sira = kilitle(&self.ekran);
        if let Ok(m) = self.masaustleri() {
            let (mut birak, geri) = (BTreeMap::new(), plasma::onceki_oku(&self.onceki()));
            for d in m.iter().filter(|d| d.eklenti == EKLENTI) {
                let Ok(o) = serde_json::from_str::<Oynat>(&d.oynat) else { continue };
                let y = self.tazele(&kilitle(&self.kit), &o);
                if y == o { continue; }
                if y.ogeler.is_empty() { birak.insert(d.id, geri.get(&d.id).cloned().unwrap_or_else(|| "org.kde.image".into())); continue; }
                let _ = (self.betik)(&plasma::yaz_betigi(&[d.id], &json!({"Oynat": serde_json::to_string(&y).unwrap_or_default()}), false));
            }
            if !birak.is_empty() { let _ = (self.betik)(&plasma::birak_betigi(&birak)); }
        }
        if let Some(o) = plasma::kilit_oku(&self.y.kilit) {
            let y = self.tazele(&kilitle(&self.kit), &o);
            if y.ogeler.is_empty() { let _ = plasma::kilit_birak(&self.y.kilit, &self.onceki_kilit()); } else if y != o { let _ = plasma::kilit_uygula(&self.y.kilit, &y, &self.onceki_kilit()); }
        }
        self.yay(self.durum_json());
    }
}

pub(crate) fn ozet(b: &[u8]) -> String { Sha256::digest(b).iter().take(12).map(|b| format!("{b:02x}")).collect() }

/// Arama sonucundan kitaplık kaydına geçen kaynak bilgisi.
pub(crate) fn kaynak_kaydi(s: &Sonuc) -> kitaplik::Kaynak {
    kitaplik::Kaynak {
        kimlik: s.id.clone(), ad: kaynaklar::tanim(&s.kaynak).map_or(s.kaynak.clone(), |k| k.ad.to_string()),
        sayfa: s.sayfa.clone(), yazar: s.yazar.clone(), lisans: s.lisans.clone(), lisans_adres: s.lisans_adres.clone(),
    }
}
pub(crate) fn dosyalari_sil(y: &Yollar, o: &Oge) {
    for a in [&o.kapak, &o.klip] { if !a.is_empty() { let _ = fs::remove_file(y.onizleme().join(a)); } }
}
pub(crate) fn json_yaz(y: &std::path::Path, v: &impl Serialize, gizli: bool) -> Result<(), String> {
    guvenli_yaz(y, &serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?, gizli).map_err(|e| ag::disk(e).to_string())
}
