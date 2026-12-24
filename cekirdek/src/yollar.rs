//! Klasörler. Her şey XDG kurallarına göre kullanıcının kendi klasörlerinde durur.
use std::{env, fs, io, path::{Path, PathBuf}};

#[derive(Clone, Debug)]
pub struct Yollar {
    pub veri: PathBuf,
    pub ayar: PathBuf,
    pub onbellek: PathBuf,
    pub durum: PathBuf,
    pub cop: PathBuf,
    /// Plasma'nın kilit ekranı ayarı
    pub kilit: PathBuf,
}

fn xdg(ad: &str, ev: &str) -> PathBuf {
    match env::var_os(ad) {
        Some(v) if Path::new(&v).is_absolute() => PathBuf::from(v),
        _ => PathBuf::from(env::var_os("HOME").unwrap_or_else(|| "/".into())).join(ev),
    }
}

impl Yollar {
    pub fn sistem() -> Self {
        let (veri, ayar) = (xdg("XDG_DATA_HOME", ".local/share"), xdg("XDG_CONFIG_HOME", ".config"));
        Self {
            cop: veri.join("Trash"),
            veri: veri.join("vantage"),
            kilit: ayar.join("kscreenlockerrc"),
            ayar: ayar.join("vantage"),
            onbellek: xdg("XDG_CACHE_HOME", ".cache").join("vantage"),
            durum: xdg("XDG_STATE_HOME", ".local/state").join("vantage"),
        }
    }
    /// Bütün klasörleri tek bir kök altında kurar (testler için).
    pub fn kokte(kok: &Path) -> Self {
        Self { veri: kok.join("veri"), ayar: kok.join("ayar"), onbellek: kok.join("onbellek"), durum: kok.join("durum"), cop: kok.join("cop"), kilit: kok.join("kscreenlockerrc") }
    }
    pub fn medya(&self) -> PathBuf { self.veri.join("medya") }
    pub fn onizleme(&self) -> PathBuf { self.veri.join("onizleme") }
    pub fn gecici(&self) -> PathBuf { self.veri.join("gecici") }
    pub fn kucuk(&self) -> PathBuf { self.onbellek.join("kucuk") }
    pub fn kur(&self) -> io::Result<()> {
        for k in [self.medya(), self.onizleme(), self.gecici(), self.kucuk(), self.ayar.clone(), self.durum.clone()] { fs::create_dir_all(k)?; }
        Ok(())
    }
}

/// Yarım yazılmış dosya bırakmadan yazar. `gizli` ise dosyayı yalnız sahibi okuyabilir.
pub fn guvenli_yaz(yol: &Path, icerik: &[u8], gizli: bool) -> io::Result<()> {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};
    let mut ad = yol.file_name().unwrap_or_default().to_os_string();
    ad.push(".yeni");
    let gecici = yol.with_file_name(ad);
    let _ = fs::remove_file(&gecici);
    let mut d = fs::OpenOptions::new().write(true).create_new(true).mode(if gizli { 0o600 } else { 0o644 }).open(&gecici)?;
    d.write_all(icerik)?;
    d.sync_all()?;
    fs::rename(&gecici, yol)
}
