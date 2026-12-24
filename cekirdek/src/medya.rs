//! Medya dosyaları: tür tanıma, ffprobe ile bilgi, ffmpeg ile donanımın çözebildiği videoya çevirme, küçük önizlemeler.
use crate::ag::{Hata, disk};
use serde_json::Value;
use std::{fs, io::{BufRead, BufReader, Read}, path::Path, process::{Command, Stdio}, sync::{OnceLock, atomic::{AtomicBool, Ordering}}, thread};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tur { Video, Hareketli, Gorsel }

/// Dosyanın ilk baytlarından tür ve uzantı. Uzantıya güvenilmez; tanınmayan dosya kitaplığa girmez.
pub fn tani(yol: &Path) -> Option<(Tur, &'static str)> {
    let mut b = vec![0u8; 64 * 1024];
    let mut d = fs::File::open(yol).ok()?;
    let mut n = 0;
    while n < b.len() { match d.read(&mut b[n..]).ok()? { 0 => break, k => n += k } }
    b.truncate(n);
    tani_bayt(&b)
}
pub fn tani_bayt(b: &[u8]) -> Option<(Tur, &'static str)> {
    let var = |a: &[u8]| b.windows(a.len()).any(|p| p == a);
    if b.len() < 12 { return None; }
    if b.starts_with(b"GIF8") { return Some((Tur::Hareketli, "gif")); }
    if b.starts_with(b"\x89PNG\r\n\x1a\n") { return Some(if b.windows(4).take(4096).any(|p| p == b"acTL") { (Tur::Hareketli, "apng") } else { (Tur::Gorsel, "png") }); }
    if b.starts_with(b"\xff\xd8\xff") { return Some((Tur::Gorsel, "jpg")); }
    if b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" { return Some((if b.len() > 20 && &b[12..16] == b"VP8X" && b[20] & 2 != 0 { Tur::Hareketli } else { Tur::Gorsel }, "webp")); }
    if b.starts_with(b"RIFF") && &b[8..12] == b"AVI " { return Some((Tur::Video, "avi")); }
    if b.starts_with(b"\x1a\x45\xdf\xa3") { return Some((Tur::Video, if var(b"webm") { "webm" } else { "mkv" })); }
    if &b[4..8] == b"ftyp" {
        return Some(match &b[8..12] { b"avif" => (Tur::Gorsel, "avif"), b"avis" => (Tur::Hareketli, "avif"), b"heic" | b"heix" | b"mif1" => (Tur::Gorsel, "heic"), b"qt  " => (Tur::Video, "mov"), _ => (Tur::Video, "mp4") });
    }
    if [&b"moov"[..], b"mdat", b"wide", b"free"].contains(&&b[4..8]) { return Some((Tur::Video, "mov")); }
    if b.starts_with(b"OggS") { return Some((Tur::Video, "ogv")); }
    if b.starts_with(b"FLV\x01") { return Some((Tur::Video, "flv")); }
    if b.starts_with(b"\x30\x26\xb2\x75\x8e\x66\xcf\x11") { return Some((Tur::Video, "wmv")); }
    if b.starts_with(b"\x00\x00\x01\xba") { return Some((Tur::Video, "mpg")); }
    if b.len() > 377 && b[0] == 0x47 && b[188] == 0x47 && b[376] == 0x47 { return Some((Tur::Video, "ts")); }
    if b.starts_with(b"\xff\x0a") || b.starts_with(b"\x00\x00\x00\x0cJXL ") { return Some((Tur::Gorsel, "jxl")); }
    if b.starts_with(b"BM") { return Some((Tur::Gorsel, "bmp")); }
    None
}
pub const UZANTILAR: &[&str] = &["mp4", "m4v", "webm", "mkv", "mov", "avi", "ogv", "mpg", "mpeg", "ts", "wmv", "flv", "gif", "apng", "webp", "avif", "png", "jpg", "jpeg", "bmp", "jxl", "heic"];
pub fn uzanti_uygun(y: &Path) -> bool { y.extension().is_some_and(|u| UZANTILAR.contains(&u.to_string_lossy().to_lowercase().as_str())) }

fn komut_var(ad: &str) -> bool { Command::new(ad).arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) }
pub fn ffmpeg_var() -> bool {
    static V: OnceLock<bool> = OnceLock::new();
    *V.get_or_init(|| std::env::var_os("VANTAGE_FFMPEGSIZ").is_none() && komut_var("ffmpeg") && komut_var("ffprobe"))
}
fn kodlayici() -> Option<&'static str> {
    static K: OnceLock<Option<&'static str>> = OnceLock::new();
    *K.get_or_init(|| {
        let c = Command::new("ffmpeg").args(["-hide_banner", "-encoders"]).stdin(Stdio::null()).output().ok()?;
        let c = String::from_utf8_lossy(&c.stdout).to_string();
        ["libx264", "libopenh264"].into_iter().find(|k| c.contains(&format!(" {k} ")))
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bilgi { pub genislik: u32, pub yukseklik: u32, pub sure: f64, pub kare: f64, pub sesli: bool, pub kodek: String, pub piksel: String }

pub fn bilgi(yol: &Path) -> Result<Bilgi, Hata> {
    let c = Command::new("ffprobe").args(["-v", "error", "-of", "json", "-show_streams", "-show_format"]).arg(yol).stdin(Stdio::null()).output().map_err(|e| Hata::Baska(e.to_string()))?;
    bilgi_coz(&serde_json::from_slice(&c.stdout).unwrap_or_default()).ok_or_else(|| Hata::Baska("Dosya bozuk ya da içinde görüntü yok.".into()))
}
pub fn bilgi_coz(v: &Value) -> Option<Bilgi> {
    let a = v["streams"].as_array()?;
    let g = a.iter().find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1)?;
    let sayi = |v: &Value| v.as_str().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    let oran = |v: &Value| v.as_str().and_then(|s| s.split_once('/')).and_then(|(a, b)| Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)).filter(|f| f.is_finite() && *f > 0.0);
    let (mut w, mut h) = (g["width"].as_u64()? as u32, g["height"].as_u64()? as u32);
    if w == 0 || h == 0 { return None; }
    // Telefon videoları döndürme bilgisiyle gelir.
    let d = g["side_data_list"].as_array().into_iter().flatten().find_map(|s| s["rotation"].as_f64()).unwrap_or(0.0);
    if (d.abs() - 90.0).abs() < 1.0 || (d.abs() - 270.0).abs() < 1.0 { std::mem::swap(&mut w, &mut h); }
    let sure = [sayi(&v["format"]["duration"]), sayi(&g["duration"])].into_iter().find(|s| *s > 0.0).unwrap_or(0.0);
    Some(Bilgi {
        genislik: w, yukseklik: h, sure,
        kare: oran(&g["avg_frame_rate"]).or_else(|| oran(&g["r_frame_rate"])).unwrap_or(0.0),
        sesli: a.iter().any(|s| s["codec_type"] == "audio"),
        kodek: g["codec_name"].as_str().unwrap_or("").into(),
        piksel: g["pix_fmt"].as_str().unwrap_or("").into(),
    })
}

/// Ekran kartlarının hemen hepsi bunları çözer; öbürleri işlemciye yüklenir, bir kez çevrilir.
pub fn cevrilmeli(b: &Bilgi) -> bool {
    let p8 = matches!(b.piksel.as_str(), "yuv420p" | "yuvj420p" | "nv12");
    let p10 = matches!(b.piksel.as_str(), "yuv420p10le" | "p010le");
    let uygun = match b.kodek.as_str() { "h264" | "vp8" => p8, "hevc" | "vp9" | "av1" => p8 || p10, _ => false };
    !uygun || b.genislik > 4096 || b.yukseklik > 4096 || b.kare > 61.0
}

/// ffmpeg'i düşük öncelikle çalıştırır; ilerleme 0..1. İptalde süreç durdurulur, yarım çıktı silinir.
fn calistir(girdi: &[&str], hedef: &Path, sure: f64, iptal: &AtomicBool, mut ilerleme: impl FnMut(f64)) -> Result<(), Hata> {
    let mut c = Command::new("nice");
    c.args(["-n", "15", "ffmpeg", "-hide_banner", "-nostdin", "-y", "-v", "error", "-progress", "pipe:1"]).args(girdi).arg(hedef);
    let mut s = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| Hata::Baska(format!("ffmpeg çalışmadı: {e}")))?;
    let mut hata = s.stderr.take().unwrap();
    let dinle = thread::spawn(move || { let mut m = String::new(); let _ = hata.read_to_string(&mut m); m });
    let mut durduruldu = false;
    for l in BufReader::new(s.stdout.take().unwrap()).lines().map_while(Result::ok) {
        if iptal.load(Ordering::Relaxed) { let _ = s.kill(); durduruldu = true; break; }
        if let Some(us) = l.strip_prefix("out_time_us=").and_then(|v| v.parse::<f64>().ok()) { if sure > 0.0 { ilerleme((us / 1e6 / sure).clamp(0.0, 1.0)); } }
    }
    let ok = s.wait().is_ok_and(|s| s.success());
    let mesaj = dinle.join().unwrap_or_default();
    if durduruldu || !ok || fs::metadata(hedef).map_or(true, |m| m.len() == 0) {
        let _ = fs::remove_file(hedef);
        if durduruldu { return Err(Hata::Iptal); }
        let son = mesaj.lines().last().unwrap_or("").chars().take(160).collect::<String>();
        return Err(Hata::Baska(format!("Dosya çevrilemedi. {son}")));
    }
    Ok(())
}

/// Kısa GIF'ler en az bu kadar sürsün diye art arda eklenir: oynatıcı daha seyrek başa sarar.
const EN_AZ: f64 = 12.0;

/// H.264 mp4'e çevirir. Kısa canlandırma, çevrildikten sonra yeniden kodlanmadan art arda eklenir.
pub fn cevir(kaynak: &Path, hedef: &Path, b: &Bilgi, dongu: bool, iptal: &AtomicBool, ilerleme: impl FnMut(f64)) -> Result<(), Hata> {
    let k = kodlayici().ok_or_else(|| Hata::Baska("ffmpeg'de H.264 kodlayıcı yok.".into()))?;
    let kay = kaynak.to_string_lossy().to_string();
    let mut a: Vec<&str> = vec![];
    // Kendi döngü sayısı olan GIF/WebP yalnız bir tur okunsun.
    if dongu && b.kodek == "gif" { a.extend(["-ignore_loop", "1"]); }
    a.extend(["-i", &kay, "-map", "0:v:0", "-map", "0:a:0?"]);
    let kare = if b.kare > 61.0 { "fps=60," } else { "" };
    let suz = format!("{kare}scale=w='min(iw,3840)':h='min(ih,2160)':force_original_aspect_ratio=decrease:force_divisible_by=2,format=yuv420p");
    a.extend(["-vf", &suz, "-c:v", k]);
    if k == "libx264" { a.extend(["-preset", "veryfast", "-crf", "18", "-g", "120"]); } else { a.extend(["-b:v", "10M"]); }
    a.extend(["-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", "-threads", "4", "-f", "mp4"]);
    calistir(&a, hedef, b.sure, iptal, ilerleme)?;
    // APNG ve WebP süresini söylemiyor; ölçü çevrilmiş dosyadan alınır.
    let sure = if dongu { bilgi(hedef)?.sure } else { 0.0 };
    if sure > 0.0 && sure < EN_AZ {
        let (tek, t) = (hedef.with_extension("tek"), ((EN_AZ / sure).ceil() as u32 - 1).to_string());
        fs::rename(hedef, &tek).map_err(disk)?;
        let s = calistir(&["-stream_loop", &t, "-i", &tek.to_string_lossy(), "-c", "copy", "-movflags", "+faststart", "-f", "mp4"], hedef, 0.0, iptal, |_| {});
        let _ = fs::remove_file(&tek);
        s?;
    }
    Ok(())
}

/// Kitaplık ızgarası için kapak (jpg) ve üzerine gelince oynayan kısa klip.
pub fn onizle(kaynak: &Path, kapak: &Path, klip: Option<&Path>, b: &Bilgi, iptal: &AtomicBool) -> Result<(), Hata> {
    let kay = kaynak.to_string_lossy().to_string();
    let an = format!("{:.2}", (b.sure / 3.0).min(4.0));
    let mut a: Vec<&str> = vec![];
    if klip.is_some() { a.extend(["-ss", &an]); }
    a.extend(["-i", &kay, "-map", "0:v:0", "-frames:v", "1", "-vf", "scale=w=640:h=-2:flags=area", "-q:v", "3", "-f", "image2", "-update", "1"]);
    calistir(&a, kapak, 0.0, iptal, |_| {})?;
    if let (Some(h), Some(k)) = (klip, kodlayici()) {
        let mut a = vec!["-i", kay.as_str(), "-map", "0:v:0", "-t", "8", "-an", "-vf", "fps=24,scale=w=480:h=-2,format=yuv420p", "-c:v", k];
        if k == "libx264" { a.extend(["-preset", "veryfast", "-crf", "27"]); }
        a.extend(["-movflags", "+faststart", "-threads", "2", "-f", "mp4"]);
        calistir(&a, h, 0.0, iptal, |_| {})?;
    }
    Ok(())
}
