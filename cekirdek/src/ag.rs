//! Ağ: yalnız https, içerik türü ve boyut denetimi, iptal edilebilen indirme.
use std::{fs, io::{self, Read, Write}, path::Path, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};
use ureq::{Agent, http::Response, Body};

const KIMLIK: &str = "desktop-wallpaper-app/2.0";

pub struct Ag { ajan: Agent, deneme: Option<String> }

#[derive(Debug, Clone, PartialEq)]
pub enum Hata {
    Iptal,
    /// İnternet yok ya da sunucuya ulaşılamadı.
    Baglanti(String),
    /// Sunucu şu an yoğun.
    Yogun,
    /// İstek sınırı doldu; hemen yeniden denemek sınırı uzatır.
    Sinir,
    Anahtar,
    Durum(u16),
    /// Bağlantı bir medya dosyası değil, web sayfası.
    Sayfa,
    Baska(String),
}
impl std::fmt::Display for Hata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Hata::Iptal => write!(f, "İptal edildi"),
            Hata::Baglanti(_) => write!(f, "İnternete ulaşılamadı. Bağlantını denetleyip yeniden dene."),
            Hata::Yogun => write!(f, "Kaynak şu an yoğun. Birkaç saniye sonra yeniden dene."),
            Hata::Sinir => write!(f, "Çok sık istek gitti, kaynak kısa bir ara istiyor. Bir dakika sonra yeniden dene."),
            Hata::Anahtar => write!(f, "Anahtar kabul edilmedi. Ayarlardan denetle."),
            Hata::Durum(404) => write!(f, "Dosya artık orada değil."),
            Hata::Durum(k) => write!(f, "Site isteği kabul etmedi ({k})."),
            Hata::Sayfa => write!(f, "Bu bağlantı bir web sayfası. Videoya sağ tıklayıp adresini kopyala ya da dosyayı indirip buraya bırak."),
            Hata::Baska(m) => write!(f, "{m}"),
        }
    }
}

pub fn https_mi(adres: &str) -> bool { url::Url::parse(adres).is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some()) }

impl Default for Ag { fn default() -> Self { Self::yeni() } }

impl Ag {
    /// VANTAGE_DENEME_SUNUCU yalnız 127.0.0.1 ise geçerlidir: bütün istekler oraya, /<alan adı>/<yol> olarak gider.
    pub fn yeni() -> Self { Self::sunucuyla(std::env::var("VANTAGE_DENEME_SUNUCU").ok()) }
    pub fn sunucuyla(deneme: Option<String>) -> Self {
        let deneme = deneme.filter(|d| url::Url::parse(d).is_ok_and(|u| u.scheme() == "http" && u.host_str() == Some("127.0.0.1")));
        let ajan = Agent::config_builder()
            .https_only(deneme.is_none())
            .user_agent(KIMLIK)
            .max_redirects(5)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(12)))
            .timeout_recv_response(Some(Duration::from_secs(25)))
            .timeout_recv_body(Some(Duration::from_secs(45 * 60)))
            .build()
            .into();
        Self { ajan, deneme }
    }
    fn hedef(&self, adres: &str) -> Result<String, Hata> {
        if !https_mi(adres) { return Err(Hata::Baska("Yalnız https:// ile başlayan bağlantılar indirilir.".into())); }
        Ok(match &self.deneme { Some(d) => format!("{}/{}", d.trim_end_matches('/'), &adres["https://".len()..]), None => adres.to_string() })
    }
    fn iste(&self, adres: &str, basliklar: &[(&str, &str)]) -> Result<Response<Body>, Hata> {
        let mut i = self.ajan.get(self.hedef(adres)?);
        for (a, d) in basliklar { i = i.header(*a, *d); }
        let y = i.call().map_err(|e| match e {
            ureq::Error::BadUri(_) | ureq::Error::RequireHttpsOnly(_) => Hata::Baska("Bağlantı güvenli değil, indirilmedi.".into()),
            e => Hata::Baglanti(e.to_string()),
        })?;
        match y.status().as_u16() {
            200..=299 => Ok(y),
            429 => Err(Hata::Sinir),
            502..=504 => Err(Hata::Yogun),
            401 | 403 if basliklar.iter().any(|(a, _)| a.eq_ignore_ascii_case("x-api-key")) => Err(Hata::Anahtar),
            k => Err(Hata::Durum(k)),
        }
    }
    pub fn json(&self, adres: &str, basliklar: &[(&str, &str)]) -> Result<serde_json::Value, Hata> {
        let mut y = self.iste(adres, basliklar)?;
        let mut ham = vec![];
        y.body_mut().as_reader().take(16 << 20).read_to_end(&mut ham).map_err(|e| Hata::Baglanti(e.to_string()))?;
        serde_json::from_slice(&ham).map_err(|_| Hata::Baska("Kaynağın yanıtı anlaşılamadı.".into()))
    }
    pub fn html(&self, adres: &str) -> Result<String, Hata> {
        let mut y = self.iste(adres, &[])?;
        let mut ham = vec![];
        y.body_mut().as_reader().take(8 << 20).read_to_end(&mut ham).map_err(|e| Hata::Baglanti(e.to_string()))?;
        Ok(String::from_utf8_lossy(&ham).into_owned())
    }
    /// Küçük resim ve kısa önizleme: en çok `sinir` bayt alınır, fazlası bırakılır.
    pub fn parca(&self, adres: &str, hedef: &Path, sinir: u64, video: bool) -> Result<(), Hata> {
        let aralik = format!("bytes=0-{}", sinir - 1);
        let bas: &[(&str, &str)] = if video { &[("range", &aralik)] } else { &[] };
        let mut y = self.iste(adres, bas)?;
        let tur = tur(&y);
        let uygun = if video { tur.starts_with("video/") || tur.starts_with("image/") || tur == "application/ogg" } else { tur.starts_with("image/") };
        if !uygun { return Err(Hata::Baska("Önizleme alınamadı.".into())); }
        yaz(&mut y.body_mut().as_reader().take(sinir), hedef).map_err(disk)
    }
    /// Dosyayı indirir. Hata ya da iptalde yarım dosya silinir. Sunucunun önerdiği ad döner.
    pub fn indir(&self, adres: &str, hedef: &Path, sinir: u64, iptal: &AtomicBool, mut ilerleme: impl FnMut(u64, Option<u64>)) -> Result<Option<String>, Hata> {
        let mut y = self.iste(adres, &[])?;
        let tur = tur(&y);
        if tur == "text/html" || tur == "application/xhtml+xml" { return Err(Hata::Sayfa); }
        if !(tur.is_empty() || tur.starts_with("video/") || tur.starts_with("image/") || ["application/ogg", "application/octet-stream", "binary/octet-stream", "application/mp4"].contains(&tur.as_str())) {
            return Err(Hata::Baska(format!("Bu bağlantı video ya da görsel değil ({tur}).")));
        }
        let boy = y.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
        let ad = y.headers().get("content-disposition").and_then(|v| v.to_str().ok()).and_then(|v| v.split("filename=").nth(1)).map(|v| v.split(';').next().unwrap_or("").trim_matches(|c| c == '"' || c == ' ').to_string()).filter(|a| !a.is_empty());
        let buyuk = || Hata::Baska(format!("Dosya sınırdan büyük ({}). Sınırı ayarlardan yükseltebilirsin.", boyut_yaz(boy.unwrap_or(sinir))));
        if boy.is_some_and(|b| b > sinir) { return Err(buyuk()); }
        let sonuc = (|| {
            let mut d = io::BufWriter::with_capacity(1 << 18, fs::File::create(hedef).map_err(disk)?);
            let mut o = y.body_mut().as_reader();
            let (mut t, mut n, mut son) = (vec![0u8; 1 << 16], 0u64, Instant::now());
            ilerleme(0, boy);
            loop {
                if iptal.load(Ordering::Relaxed) { return Err(Hata::Iptal); }
                let k = o.read(&mut t).map_err(|e| Hata::Baglanti(e.to_string()))?;
                if k == 0 { break; }
                n += k as u64;
                if n > sinir { return Err(buyuk()); }
                d.write_all(&t[..k]).map_err(disk)?;
                if son.elapsed() > Duration::from_millis(120) { son = Instant::now(); ilerleme(n, boy); }
            }
            d.flush().map_err(disk)?;
            if n == 0 { return Err(Hata::Baska("Site boş dosya gönderdi.".into())); }
            if boy.is_some_and(|b| b != n) { return Err(Hata::Baglanti("yarım kaldı".into())); }
            Ok(())
        })();
        if sonuc.is_err() { let _ = fs::remove_file(hedef); }
        sonuc.map(|()| ad)
    }
}

fn tur(y: &Response<Body>) -> String {
    y.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").split(';').next().unwrap_or("").trim().to_ascii_lowercase()
}
fn yaz(o: &mut impl Read, hedef: &Path) -> io::Result<()> {
    let g = hedef.with_extension("part");
    let r = fs::File::create(&g).and_then(|mut d| io::copy(o, &mut d)).and_then(|_| fs::rename(&g, hedef));
    if r.is_err() { let _ = fs::remove_file(&g); }
    r
}
pub fn disk(e: io::Error) -> Hata {
    Hata::Baska(match e.kind() {
        io::ErrorKind::StorageFull => "Diskte yer kalmadı.".into(),
        io::ErrorKind::PermissionDenied => "Dosyaya erişim izni yok.".into(),
        io::ErrorKind::NotFound => "Dosya bulunamadı.".into(),
        _ => format!("Dosya yazılamadı: {e}"),
    })
}
pub fn boyut_yaz(b: u64) -> String {
    let m = b as f64 / 1e6;
    if m >= 1000.0 { format!("{:.1} GB", m / 1000.0).replace('.', ",") } else if m >= 10.0 { format!("{m:.0} MB") } else { format!("{m:.1} MB").replace('.', ",") }
}
