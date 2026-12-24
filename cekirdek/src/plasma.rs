//! Plasma ile konuşma. plasmashell'in kendi betik arayüzü kullanılır; yeniden başlatmak gerekmez.
use crate::kitaplik::{Ayar, Liste, Oge};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, process::Command};

/// Oynatıcı eklentisi. 1.x'in kimliği (sonunda ".oynatici" yok) bilerek kullanılmıyor: Plasma eski dosyaları
/// oturum boyunca bellekte tutuyor, aynı kimlikle yeni oynatıcı ancak yeniden girişte görünürdü.
pub const EKLENTI: &str = "io.github.oktayyavuz.vantage.oynatici";
pub const ESKI_EKLENTI: &str = "io.github.oktayyavuz.vantage";

/// Oynatıcıya gönderilen iş. `ogeler` tek ise hep o oynar.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Oynat {
    pub s: u32,
    pub liste: String,
    /// yok, dakika, gun, acilis
    pub degisim: String,
    pub dakika: u32,
    pub karisik: bool,
    /// Sıranın başladığı an (ms); uygulanınca ilk öğeden başlasın.
    pub bas: u64,
    /// Aynı iş birkaç ekrandaysa ses yalnız birinden çıkar.
    pub sessiz: bool,
    pub ogeler: Vec<OynatOge>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OynatOge {
    pub id: String,
    pub ad: String,
    pub yol: String,
    pub tur: String,
    pub w: u32,
    pub h: u32,
    #[serde(flatten)]
    pub ayar: Ayar,
}
pub fn oynat_oge(o: &Oge, medya: &Path) -> OynatOge {
    OynatOge { id: o.id.clone(), ad: o.ad.clone(), yol: medya.join(&o.dosya).to_string_lossy().into(), tur: o.tur.clone(), w: o.genislik, h: o.yukseklik, ayar: o.ayar.clone() }
}
impl Oynat {
    pub fn tek(o: &Oge, medya: &Path, simdi: u64) -> Self {
        Self { s: 2, degisim: "yok".into(), bas: simdi, ogeler: vec![oynat_oge(o, medya)], ..Default::default() }
    }
    pub fn listeden<'a>(l: &Liste, bul: impl Fn(&str) -> Option<&'a Oge>, medya: &Path, simdi: u64) -> Self {
        Self { s: 2, liste: l.id.clone(), degisim: l.degisim.clone(), dakika: l.dakika.max(1), karisik: l.karisik, bas: simdi, sessiz: false, ogeler: l.ogeler.iter().filter_map(|i| bul(i)).map(|o| oynat_oge(o, medya)).collect() }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Masaustu { pub id: i64, pub ekran: i64, pub x: i64, pub y: i64, pub g: i64, pub yuk: i64, pub eklenti: String, pub oynat: String }

/// Metni Plasma betiğinin içine güvenle gömer.
fn js(v: &Value) -> String { v.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029") }

pub fn oku_betigi() -> String {
    format!(r#"print(JSON.stringify(desktops().map(function(d){{var g=d.screen>=0?screenGeometry(d.screen):{{x:0,y:0,width:0,height:0}},o="";if(d.wallpaperPlugin==={p}){{d.currentConfigGroup=["Wallpaper",{p},"General"];o=String(d.readConfig("Oynat",""))}}return{{id:d.id,ekran:d.screen,x:g.x,y:g.y,g:g.width,yuk:g.height,eklenti:d.wallpaperPlugin,oynat:o}}}})))"#, p = js(&json!(EKLENTI)))
}
/// `kim`: masaüstü kimlikleri. `anahtarlar` eklentinin ayarlarına yazılır; `sec` ise eklenti de seçilir.
pub fn yaz_betigi(kim: &[i64], anahtarlar: &Value, sec: bool) -> String {
    format!(r#"var K={k},A={a},P={p};desktops().forEach(function(d){{if(K.indexOf(Number(d.id))<0)return;if({sec})d.wallpaperPlugin=P;else if(d.wallpaperPlugin!==P)return;d.currentConfigGroup=["Wallpaper",P,"General"];for(var a in A)d.writeConfig(a,A[a]);d.reloadConfig()}});print("tamam")"#, k = js(&json!(kim)), a = js(anahtarlar), p = js(&json!(EKLENTI)))
}
pub fn birak_betigi(geri: &BTreeMap<i64, String>) -> String {
    let g: BTreeMap<String, &String> = geri.iter().map(|(i, e)| (i.to_string(), e)).collect();
    format!(r#"var G={g};desktops().forEach(function(d){{var e=G[String(d.id)];if(e){{d.wallpaperPlugin=e;d.reloadConfig()}}}});print("tamam")"#, g = js(&json!(g)))
}

pub type Betik = Box<dyn Fn(&str) -> Result<String, String> + Send + Sync>;
pub fn dbus_betik() -> Betik {
    Box::new(|b| {
        zbus::block_on(async {
            let c = zbus::Connection::session().await?;
            let y = c.call_method(Some("org.kde.plasmashell"), "/PlasmaShell", Some("org.kde.PlasmaShell"), "evaluateScript", &(b,)).await?;
            y.body().deserialize::<String>()
        }).map_err(|e: zbus::Error| e.to_string())
    })
}

/// "masaüstü-kimliği eklenti" satırları; 1.x sürümüyle aynı biçim, kaldir.sh da bunu okur.
pub fn onceki_oku(yol: &Path) -> BTreeMap<i64, String> {
    fs::read_to_string(yol).unwrap_or_default().lines().filter_map(|l| { let (a, b) = l.trim().split_once(' ')?; Some((a.parse().ok()?, b.trim().to_string())) }).collect()
}
pub fn onceki_ekle(yol: &Path, m: &[Masaustu]) -> std::io::Result<()> {
    let mut o = onceki_oku(yol);
    let n = o.len();
    for d in m { if ![EKLENTI, ESKI_EKLENTI, ""].contains(&d.eklenti.as_str()) { o.insert(d.id, d.eklenti.clone()); } }
    if o.is_empty() || (n == o.len() && m.iter().all(|d| d.eklenti == EKLENTI)) { return Ok(()); }
    crate::yollar::guvenli_yaz(yol, o.iter().map(|(i, e)| format!("{i} {e}\n")).collect::<String>().as_bytes(), false)
}

fn kconfig(dosya: &Path, yaz: bool, grup: &[&str], anahtar: &str, deger: Option<&str>) -> Result<String, String> {
    let mut c = Command::new(if yaz { "kwriteconfig6" } else { "kreadconfig6" });
    c.arg("--file").arg(dosya);
    for g in grup { c.args(["--group", g]); }
    c.args(["--key", anahtar]);
    if let Some(d) = deger { c.arg("--").arg(d); }
    let c = c.output().map_err(|_| "KDE ayar aracı (kwriteconfig6) bulunamadı.".to_string())?;
    if !c.status.success() { return Err(String::from_utf8_lossy(&c.stderr).trim().to_string()); }
    Ok(String::from_utf8_lossy(&c.stdout).trim_end().to_string())
}
/// Kilit ekranı: Plasma'nın kendi ayarı yazılır; bir sonraki kilitlemede geçerli olur.
pub fn kilit_uygula(dosya: &Path, o: &Oynat, onceki: &Path) -> Result<(), String> {
    let simdiki = kconfig(dosya, false, &["Greeter"], "WallpaperPlugin", None)?;
    if ![EKLENTI, ESKI_EKLENTI].contains(&simdiki.as_str()) && !onceki.exists() { let _ = fs::write(onceki, if simdiki.is_empty() { "org.kde.image" } else { &simdiki }); }
    kconfig(dosya, true, &["Greeter", "Wallpaper", EKLENTI, "General"], "Oynat", Some(&serde_json::to_string(o).map_err(|e| e.to_string())?))?;
    kconfig(dosya, true, &["Greeter"], "WallpaperPlugin", Some(EKLENTI)).map(|_| ())
}
pub fn kilit_oku(dosya: &Path) -> Option<Oynat> {
    if kconfig(dosya, false, &["Greeter"], "WallpaperPlugin", None).ok()? != EKLENTI { return None; }
    serde_json::from_str(&kconfig(dosya, false, &["Greeter", "Wallpaper", EKLENTI, "General"], "Oynat", None).ok()?).ok()
}
pub fn kilit_birak(dosya: &Path, onceki: &Path) -> Result<(), String> {
    let e = fs::read_to_string(onceki).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "org.kde.image".into());
    kconfig(dosya, true, &["Greeter"], "WallpaperPlugin", Some(&e))?;
    let _ = fs::remove_file(onceki);
    Ok(())
}
