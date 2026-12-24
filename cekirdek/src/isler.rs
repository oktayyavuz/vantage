//! Ekleme işleri: indir (ya da kopyala) → tanı → gerekirse çevir → önizleme üret → kitaplığa yaz.
use crate::{Cekirdek, ag::{Hata, boyut_yaz, disk}, dosyalari_sil, kaynak_kaydi, kaynaklar::{self, Sonuc}, kilitle, kitaplik::{Kaynak, Oge, etiketler, simdi}, medya::{self, Tur}, ozet, plasma::Oynat};
use serde::Serialize;
use serde_json::json;
use std::{fs, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, AtomicU64, Ordering}}, thread};

#[derive(Clone, Serialize)]
pub struct Is {
    pub id: String,
    pub ad: String,
    /// sirada, iniyor, isleniyor, bitti, zaten, hata, iptal
    pub durum: &'static str,
    pub oran: f64,
    pub inen: u64,
    pub boy: u64,
    pub hata: String,
    /// Arama sonucunun kimliği ya da bağlantı
    pub kimlik: String,
    /// Kitaplıktaki kayıt
    pub oge: String,
    #[serde(skip)]
    pub iptal: Arc<AtomicBool>,
}

pub enum Girdi { Dosya(PathBuf), Baglanti(String), Sonuc(Box<Sonuc>) }

/// Eklenince hemen duvar kâğıdı yapılacaksa: hangi masaüstleri (boş = hepsi).
pub type Sonra = Option<Vec<i64>>;

static SAYAC: AtomicU64 = AtomicU64::new(1);

impl Cekirdek {
    fn is_degis(&self, id: &str, f: impl FnOnce(&mut Is)) {
        let v = {
            let mut l = kilitle(&self.isler);
            let Some(i) = l.iter_mut().find(|i| i.id == id) else { return };
            // İptal edilen iş arka planda toparlanırken durumunu değiştiremez.
            if i.durum == "iptal" { return; }
            f(i);
            json!({"olay": "is", "is": i.clone()})
        };
        self.yay(v);
    }
    pub fn is_iptal(&self, id: &str) {
        self.is_degis(id, |i| if !matches!(i.durum, "bitti" | "hata" | "zaten") { i.iptal.store(true, Ordering::Relaxed); i.durum = "iptal"; });
    }
    pub fn is_temizle(&self) { kilitle(&self.isler).retain(|i| matches!(i.durum, "sirada" | "iniyor" | "isleniyor")); }

    pub fn ekle(self: &Arc<Self>, g: Girdi, etiket: Vec<String>, sonra: Sonra) -> String {
        let (ad, kimlik) = match &g {
            Girdi::Dosya(y) => (kok_ad(y), y.to_string_lossy().to_string()),
            Girdi::Baglanti(a) => (baglanti_adi(a), a.clone()),
            Girdi::Sonuc(s) => (s.ad.clone(), s.id.clone()),
        };
        // Aynı şeye iki kez basılırsa ikinci iş açılmaz.
        if let Some(i) = kilitle(&self.isler).iter().find(|i| i.kimlik == kimlik && matches!(i.durum, "sirada" | "iniyor" | "isleniyor")) { return i.id.clone(); }
        let id = format!("is{}", SAYAC.fetch_add(1, Ordering::Relaxed));
        let iptal = Arc::new(AtomicBool::new(false));
        let is = Is { id: id.clone(), ad, durum: "sirada", oran: 0.0, inen: 0, boy: 0, hata: String::new(), kimlik, oge: String::new(), iptal: iptal.clone() };
        self.yay(json!({"olay": "is", "is": is}));
        kilitle(&self.isler).push(is);
        let (c, i) = (self.clone(), id.clone());
        thread::spawn(move || {
            let gecici = c.y.gecici().join(&i);
            let s = c.yurut(&i, g, etiket, &gecici, &iptal);
            for u in ["", "mp4"] { let _ = fs::remove_file(if u.is_empty() { gecici.clone() } else { gecici.with_extension(u) }); }
            match s {
                Ok((oge, yeni)) => {
                    c.is_degis(&i, |x| { x.durum = if yeni { "bitti" } else { "zaten" }; x.oran = 1.0; x.oge = oge.clone(); });
                    if let Some(kim) = sonra {
                        let o = kilitle(&c.kit).bul(&oge).map(|o| Oynat::tek(o, &c.y.medya(), simdi()));
                        if let Some(o) = o { c.uygula(&o, &kim, true, false); }
                    }
                }
                Err(Hata::Iptal) => c.is_degis(&i, |x| x.durum = "iptal"),
                Err(e) => c.is_degis(&i, |x| { x.durum = "hata"; x.hata = e.to_string(); }),
            }
        });
        id
    }

    pub fn uygula(&self, o: &Oynat, kim: &[i64], masa: bool, kilit: bool) {
        match self.gonder(o, kim, masa, kilit) {
            Ok(()) => {
                let ad = if o.ogeler.len() == 1 { o.ogeler[0].ad.clone() } else { kilitle(&self.kit).listeler.iter().find(|l| l.id == o.liste).map(|l| l.ad.clone()).unwrap_or_default() };
                self.bildir("tamam", format!("“{ad}” {}", if masa { "ekranda" } else { "kilit ekranında" }));
            }
            Err(e) => self.bildir("hata", e),
        }
        self.yay(self.durum_json());
    }

    /// Dönüş: kitaplıktaki kimlik ve yeni mi eklendi.
    fn yurut(&self, id: &str, g: Girdi, etiket: Vec<String>, gecici: &Path, iptal: &AtomicBool) -> Result<(String, bool), Hata> {
        let bak = || if iptal.load(Ordering::Relaxed) { Err(Hata::Iptal) } else { Ok(()) };
        let sinir = kilitle(&self.ayar).sinir_mb.max(1) * 1_000_000;
        let (mut ad, mut kaynak, mut etk) = (String::new(), Kaynak::default(), etiket);
        match g {
            Girdi::Dosya(y) => {
                ad = kok_ad(&y);
                let _yer = self.ff_sira.al();
                bak()?;
                medya::tani(&y).ok_or_else(|| if y.exists() { Hata::Baska("Bu dosya video ya da görsel değil.".into()) } else { Hata::Baska("Dosya bulunamadı.".into()) })?;
                if let Some(o) = self.ayni(&parmak(&y).map_err(disk)?) { return Ok((o, false)); }
                self.is_degis(id, |i| i.durum = "isleniyor");
                // Aynı diskte btrfs/xfs kopyayı yer kaplamadan yapar.
                fs::copy(&y, gecici).map_err(disk)?;
            }
            g => {
                let _yer = self.ag_sira.al();
                bak()?;
                self.is_degis(id, |i| i.durum = "iniyor");
                let s = match g {
                    Girdi::Sonuc(mut s) => { kaynaklar::ayrinti(&self.ag, &mut s)?; Some(*s) }
                    Girdi::Baglanti(a) => {
                        let a = a.trim().replacen("http://", "https://", 1);
                        match kaynaklar::sayfadan(&self.ag, &a)? { Some(s) => Some(s), None => { kaynak = Kaynak { ad: alan_adi(&a), sayfa: a.clone(), kimlik: a, ..Default::default() }; None } }
                    }
                    Girdi::Dosya(_) => unreachable!(),
                };
                let adres = match &s {
                    Some(s) => {
                        kaynak = kaynak_kaydi(s);
                        ad = s.ad.clone();
                        etk.extend(s.etiketler.iter().take(6).cloned());
                        let var = kilitle(&self.kit).ogeler.iter().find(|o| o.kaynak.kimlik == s.id).map(|o| o.id.clone());
                        if let Some(o) = var { return Ok((o, false)); }
                        s.indir.clone()
                    }
                    None => kaynak.sayfa.clone(),
                };
                let onerilen = self.ag.indir(&adres, gecici, sinir, iptal, |n, boy| self.is_degis(id, |i| { i.inen = n; i.boy = boy.unwrap_or(0); i.oran = boy.map_or(0.0, |b| n as f64 / b.max(1) as f64); }))?;
                if ad.is_empty() { ad = onerilen.map(|o| kok_ad(Path::new(&o))).unwrap_or_else(|| baglanti_adi(&adres)); }
            }
        }
        bak()?;
        let _yer = self.ff_sira.al();
        bak()?;
        self.is_degis(id, |i| { i.durum = "isleniyor"; i.oran = 0.0; });
        self.yerlestir(id, gecici, ad, kaynak, etk, iptal).map(|o| (o.0, o.1))
    }

    fn ayni(&self, p: &str) -> Option<String> { kilitle(&self.kit).ogeler.iter().find(|o| o.ozet == p).map(|o| o.id.clone()) }

    fn yerlestir(&self, is: &str, gecici: &Path, ad: String, kaynak: Kaynak, etk: Vec<String>, iptal: &AtomicBool) -> Result<(String, bool), Hata> {
        let (tur, uz) = medya::tani(gecici).ok_or_else(|| Hata::Baska("Gelen dosya video ya da görsel değil.".into()))?;
        let p = parmak(gecici).map_err(disk)?;
        if let Some(o) = self.ayni(&p) { return Ok((o, false)); }
        let id = ozet(format!("{p}{}{is}", simdi()).as_bytes());
        let mut o = Oge {
            id: id.clone(), ad, ozet: p, kaynak, etiketler: etiketler(etk.iter().map(String::as_str)), eklenme: simdi(),
            bicim: uz.to_uppercase().replace("JPG", "JPEG"),
            tur: match tur { Tur::Video => "video", Tur::Hareketli => "hareketli", Tur::Gorsel => "gorsel" }.into(),
            ..Default::default()
        };
        let mut asil = gecici.to_path_buf();
        let mut uz = uz;
        if medya::ffmpeg_var() {
            let b = medya::bilgi(gecici)?;
            (o.genislik, o.yukseklik, o.sure, o.kare, o.sesli) = (b.genislik, b.yukseklik, b.sure, b.kare, b.sesli);
            if tur == Tur::Hareketli || (tur == Tur::Video && medya::cevrilmeli(&b)) {
                let y = gecici.with_extension("mp4");
                match medya::cevir(gecici, &y, &b, tur == Tur::Hareketli, iptal, |r| self.is_degis(is, |i| i.oran = r)) {
                    Ok(()) => {
                        let s = medya::bilgi(&y)?;
                        if o.sure == 0.0 { o.sure = s.sure; }
                        if tur == Tur::Hareketli { o.sesli = false; }
                        (o.tur, uz, asil) = ("video".into(), "mp4", y);
                    }
                    Err(Hata::Iptal) => return Err(Hata::Iptal),
                    // Çevrilemediyse asıl dosya olduğu gibi oynatılır.
                    Err(_) if b.kare <= 61.0 => {}
                    Err(e) => return Err(e),
                }
            }
            let on = self.y.onizleme();
            let hareketli = o.tur != "gorsel";
            let (kapak, klip) = (format!("{id}.jpg"), format!("{id}.mp4"));
            let sb = medya::bilgi(&asil).unwrap_or(b);
            match medya::onizle(&asil, &on.join(&kapak), hareketli.then(|| on.join(&klip)).as_deref(), &sb, iptal) {
                Ok(()) => { o.kapak = kapak; if hareketli { o.klip = klip; } }
                Err(Hata::Iptal) => { for a in [kapak, klip] { let _ = fs::remove_file(on.join(a)); } return Err(Hata::Iptal); }
                Err(_) => { if on.join(&kapak).exists() { o.kapak = kapak; } }
            }
        }
        o.dosya = format!("{id}.{uz}");
        o.boyut = fs::metadata(&asil).map_err(disk)?.len();
        if iptal.load(Ordering::Relaxed) { dosyalari_sil(&self.y, &o); return Err(Hata::Iptal); }
        fs::rename(&asil, self.y.medya().join(&o.dosya)).map_err(disk)?;
        {
            let mut k = kilitle(&self.kit);
            k.ogeler.push(o);
            self.kaydet(&mut k).map_err(Hata::Baska)?;
        }
        self.kitaplik_olayi();
        Ok((id, true))
    }

    /// Dosya ve klasörleri tarar. Çok sayıda ya da büyükse önce sayısını döner, `onay` ile eklenir.
    pub fn yollar_ekle(self: &Arc<Self>, yollar: Vec<PathBuf>, onay: bool) -> serde_json::Value {
        let (mut l, mut boy, mut klasor) = (vec![], 0u64, false);
        for y in yollar { klasor |= y.is_dir(); topla(&y, 0, &mut l, &mut boy); }
        if l.is_empty() { return json!({"hata": if klasor { "Bu klasörde video ya da görsel yok." } else { "Bu dosya video ya da görsel değil." }}); }
        if klasor && !onay && (l.len() > 30 || boy > 2_000_000_000) { return json!({"sor": {"adet": l.len(), "boyut": boyut_yaz(boy)}}); }
        for y in &l { self.ekle(Girdi::Dosya(y.clone()), vec![], None); }
        json!({"adet": l.len()})
    }
}

fn topla(y: &Path, derinlik: u8, l: &mut Vec<PathBuf>, boy: &mut u64) {
    if l.len() >= 2000 { return; }
    if y.is_dir() {
        if derinlik > 4 { return; }
        let mut d: Vec<_> = fs::read_dir(y).into_iter().flatten().flatten().filter(|d| !d.file_name().to_string_lossy().starts_with('.') && !d.file_type().is_ok_and(|t| t.is_symlink() && d.path().is_dir())).map(|d| d.path()).collect();
        d.sort();
        for d in d { if d.is_dir() || medya::uzanti_uygun(&d) { topla(&d, derinlik + 1, l, boy); } }
    } else if y.is_file() { *boy += fs::metadata(y).map_or(0, |m| m.len()); l.push(y.to_path_buf()); }
}

/// Aynı dosyayı tanımak için: boy + baştan ve sondan birer megabayt.
fn parmak(y: &Path) -> std::io::Result<String> {
    let mut d = fs::File::open(y)?;
    let n = d.metadata()?.len();
    let mut b = n.to_le_bytes().to_vec();
    d.by_ref().take(1 << 20).read_to_end(&mut b)?;
    if n > 2 << 20 { d.seek(SeekFrom::End(-(1 << 20)))?; d.read_to_end(&mut b)?; }
    Ok(ozet(&b))
}
fn kok_ad(y: &Path) -> String { let s = y.file_stem().unwrap_or_default().to_string_lossy().replace('_', " ").trim().chars().take(120).collect::<String>(); if s.is_empty() { "Adsız".into() } else { s } }
fn alan_adi(a: &str) -> String { url::Url::parse(a).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default() }
fn baglanti_adi(a: &str) -> String {
    let son = url::Url::parse(a).ok().and_then(|u| u.path_segments()?.rfind(|p| !p.is_empty()).map(String::from)).unwrap_or_default();
    let coz = url::form_urlencoded::parse(format!("a={}", son.replace('+', "%2B").replace('&', "%26")).as_bytes()).next().map(|(_, d)| d.to_string()).unwrap_or(son);
    if coz.is_empty() { alan_adi(a) } else { kok_ad(Path::new(&coz)) }
}
