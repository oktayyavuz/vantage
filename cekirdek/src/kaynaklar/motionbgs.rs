//! MotionBGS: anime, oyun, araba, film canlı duvar kâğıtları. API'si yok; robots.txt'nin izin verdiği liste sayfaları okunur.
use super::{Sayfa, Sonuc, duz, sorgula};
use crate::ag::{Ag, Hata};

const KOK: &str = "https://motionbgs.com";

pub fn ara(ag: &Ag, sorgu: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    if sorgu.is_empty() { return etiket(ag, "anime", sayfa); }
    let n: u32 = sayfa.parse().unwrap_or(1);
    let no = n.to_string();
    let mut a = vec![("q", sorgu)];
    if n > 1 { a.push(("page", &no)); }
    let h = ag.html(&sorgula(&format!("{KOK}/search"), &a))?;
    Ok(sayfala(&h, n, &format!("page={}", n + 1)))
}
pub fn etiket(ag: &Ag, etiket: &str, sayfa: &str) -> Result<Sayfa, Hata> {
    let n: u32 = sayfa.parse().unwrap_or(1);
    let h = ag.html(&if n > 1 { format!("{KOK}/tag:{etiket}/{n}/") } else { format!("{KOK}/tag:{etiket}/") })?;
    Ok(sayfala(&h, n, &format!("/tag:{etiket}/{}/", n + 1)))
}
/// Videonun kendi sayfasından tek kayıt.
pub fn tek(ag: &Ag, slug: &str) -> Result<Sonuc, Hata> {
    let h = ag.html(&format!("{KOK}/{slug}"))?;
    let no = h.split("/dl/hd/").nth(1).map(rakam).filter(|n| !n.is_empty()).ok_or_else(|| Hata::Baska("Bu sayfada indirilebilir video yok.".into()))?;
    let ad = h.split("<title>").nth(1).and_then(|x| x.split("</title>").next()).unwrap_or(slug);
    let onizleme = h.split("src=/media/").nth(1).and_then(|x| x.split([' ', '>', '"']).next()).map(|x| format!("{KOK}/media/{x}")).unwrap_or_default();
    Ok(Sonuc { onizleme, ..kur(&no, slug, ad, String::new()) })
}

fn sayfala(h: &str, n: u32, sonraki: &str) -> Sayfa {
    let sonuclar = h.split("<a title=\"").skip(1).filter_map(oge).collect::<Vec<_>>();
    Sayfa { sonraki: (!sonuclar.is_empty() && h.contains(sonraki)).then(|| (n + 1).to_string()), sonuclar }
}
fn oge(p: &str) -> Option<Sonuc> {
    let p = p.split("</a>").next()?;
    let (ad, k) = p.split_once('"')?;
    let slug = k.split("href=").nth(1)?.trim_start_matches('"').trim_start_matches('/').split([' ', '>', '"']).next()?;
    let kucuk = k.split("src=").find(|x| x.trim_start_matches('"').starts_with("/i/c/"))?.trim_start_matches('"').split([' ', '>', '"']).next()?;
    let (no, dosya) = kucuk.split("/media/").nth(1)?.split_once('/')?;
    if slug.is_empty() || no.is_empty() || !no.bytes().all(|b| b.is_ascii_digit()) { return None; }
    // "ad.3840x2160.jpg" ya da "ad.jpg" → "ad.960x540.mp4"
    let govde = dosya.rsplit_once('.')?.0;
    let govde = govde.rsplit_once('.').filter(|(_, b)| b.split_once('x').is_some_and(|(g, y)| [g, y].iter().all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())))).map_or(govde, |(a, _)| a);
    Some(Sonuc { onizleme: format!("{KOK}/media/{no}/{govde}.960x540.mp4"), ..kur(no, slug, ad, format!("{KOK}{kucuk}")) })
}
fn kur(no: &str, slug: &str, ad: &str, kucuk: String) -> Sonuc {
    let ad = duz(ad);
    let ad = ["live wallpaper", "Live Wallpaper"].iter().find_map(|s| ad.strip_suffix(s)).unwrap_or(&ad).trim().to_string();
    Sonuc {
        id: format!("motionbgs:{no}"), kaynak: "motionbgs".into(), ad, sayfa: format!("{KOK}/{slug}"),
        lisans: "Hakları eser sahibinde, kişisel kullanım".into(), tur: "video".into(), genislik: 1920, yukseklik: 1080,
        kucuk, indir: format!("{KOK}/dl/hd/{no}/"), ..Default::default()
    }
}
fn rakam(s: &str) -> String { s.chars().take_while(char::is_ascii_digit).collect() }

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn liste_sayfasi() {
        let h = r#"<nav><a href=/tag:anime/>Anime</a></nav><a title="Elaina&#39;s Morning live wallpaper" href=/elaina-morning> <figure><source srcset=/i/c/546x308/media/10673/elaina.3840x2160.jpg.webp><img src=/i/c/364x205/media/10673/elaina.3840x2160.jpg width=364></figure></a>
<a title="Gojo live wallpaper" href=/gojo><img src=/i/c/364x205/media/414/gojo0.jpg width=364></a><a title="Boş" href=/x>yok</a><a href="/tag:anime/2/">2</a>"#;
        let s = sayfala(h, 1, "/tag:anime/2/");
        assert_eq!((s.sonuclar.len(), s.sonraki.as_deref()), (2, Some("2")));
        let a = &s.sonuclar[0];
        assert_eq!((a.id.as_str(), a.ad.as_str(), a.sayfa.as_str()), ("motionbgs:10673", "Elaina's Morning", "https://motionbgs.com/elaina-morning"));
        assert_eq!((a.kucuk.as_str(), a.onizleme.as_str(), a.indir.as_str()), ("https://motionbgs.com/i/c/364x205/media/10673/elaina.3840x2160.jpg", "https://motionbgs.com/media/10673/elaina.960x540.mp4", "https://motionbgs.com/dl/hd/10673/"));
        assert_eq!(s.sonuclar[1].onizleme, "https://motionbgs.com/media/414/gojo0.960x540.mp4");
        assert!(sayfala(h, 2, "/tag:anime/3/").sonraki.is_none());
    }
}
