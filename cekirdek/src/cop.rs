//! Dosyayı masaüstünün çöp kutusuna taşır (freedesktop.org çöp kutusu düzeni).
use std::{fs, io::{self, Write}, path::Path, process::Command};

pub fn tasi(dosya: &Path, cop: &Path, gorunen_ad: &str) -> io::Result<()> {
    let (files, info) = (cop.join("files"), cop.join("info"));
    fs::create_dir_all(&files)?;
    fs::create_dir_all(&info)?;
    let uz = dosya.extension().map(|u| format!(".{}", u.to_string_lossy())).unwrap_or_default();
    let ad: String = gorunen_ad.chars().map(|c| if c == '/' || c.is_control() { '_' } else { c }).take(80).collect();
    let ad = if ad.trim_matches('.').is_empty() { "duvar-kagidi".to_string() } else { ad };
    let tarih = Command::new("date").arg("+%Y-%m-%dT%H:%M:%S").output().ok().map(|c| String::from_utf8_lossy(&c.stdout).trim().to_string()).unwrap_or_default();
    for n in 1..10_000 {
        let aday = if n == 1 { format!("{ad}{uz}") } else { format!("{ad} {n}{uz}") };
        // Bilgi dosyası "yoksa oluştur" ile açılır; aynı adı başkası alamaz.
        let bilgi = info.join(format!("{aday}.trashinfo"));
        let mut b = match fs::OpenOptions::new().write(true).create_new(true).open(&bilgi) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        write!(b, "[Trash Info]\nPath={}\nDeletionDate={tarih}\n", kodla(&dosya.to_string_lossy()))?;
        let hedef = files.join(&aday);
        if hedef.exists() { let _ = fs::remove_file(&bilgi); continue; }
        if let Err(e) = fs::rename(dosya, &hedef) { let _ = fs::remove_file(&bilgi); return Err(e); }
        return Ok(());
    }
    Err(io::Error::other("çöp kutusunda uygun ad bulunamadı"))
}

fn kodla(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
