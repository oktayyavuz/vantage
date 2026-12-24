//! Arayüzün tek kapısı.
use crate::{Ayarlar, Cekirdek, cop, dosyalari_sil, isler::{Girdi, Sonra}, json_yaz, kaynaklar::{self, KAYNAKLAR, KONULAR, Sayfa, Sonuc}, kilitle, kitaplik::{Ayar, Liste, etiketler, simdi}, medya, ozet, plasma::Oynat, yollar::guvenli_yaz};
use serde_json::{Value, json};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::{Command, Stdio}, sync::Arc, thread, time::{Duration, SystemTime}};

fn m(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }
fn dizi(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect() }
fn sayilar(v: &Value) -> Vec<i64> { v.as_array().into_iter().flatten().filter_map(Value::as_i64).collect() }

impl Cekirdek {
    pub fn cagir(self: &Arc<Self>, i: Value) -> Value {
        match self.dagit(&i) { Ok(v) => v, Err(e) => json!({"hata": e}) }
    }
    fn arkada(self: &Arc<Self>, f: impl FnOnce(&Arc<Self>) + Send + 'static) { let c = self.clone(); thread::spawn(move || f(&c)); }

    fn dagit(self: &Arc<Self>, i: &Value) -> Result<Value, String> {
        let tamam = Ok(json!({}));
        match i["is"].as_str().unwrap_or("") {
            "acilis" => {
                let mut v = self.kitaplik_json();
                v["ayarlar"] = json!(*kilitle(&self.ayar));
                v["kaynaklar"] = self.kaynaklar_json();
                v["konular"] = json!(KONULAR.iter().map(|k| k.ad).collect::<Vec<_>>());
                v["ffmpeg"] = json!(medya::ffmpeg_var());
                v["uyari"] = json!(self.uyari);
                v["klasor"] = json!(self.y.medya());
                Ok(v)
            }
            "durum" => { self.arkada(|c| c.yay(c.durum_json())); tamam }

            // ---- kitaplık ----
            "oge_ayar" => {
                let a: Ayar = serde_json::from_value(i["ayar"].clone()).map_err(|e| e.to_string())?;
                { let mut k = kilitle(&self.kit); k.bul_mut(&m(&i["id"])).ok_or("Kayıt bulunamadı.")?.ayar = a.duzelt(); self.kaydet(&mut k)?; }
                self.kitaplik_olayi();
                self.arkada(|c| c.esitle());
                tamam
            }
            "oge_duzenle" => {
                let ekran = i["ad"].is_string();
                {
                    let mut k = kilitle(&self.kit);
                    for id in dizi(&i["ids"]) {
                        let Some(o) = k.bul_mut(&id) else { continue };
                        if let Some(a) = i["ad"].as_str().map(str::trim).filter(|a| !a.is_empty()) { o.ad = a.chars().take(120).collect(); }
                        if let Some(f) = i["favori"].as_bool() { o.favori = f; }
                        if i["etiketler"].is_array() { o.etiketler = etiketler(dizi(&i["etiketler"]).iter().map(String::as_str)); }
                        if i["etiket_ekle"].is_array() { let mut t = o.etiketler.clone(); t.extend(dizi(&i["etiket_ekle"])); o.etiketler = etiketler(t.iter().map(String::as_str)); }
                    }
                    self.kaydet(&mut k)?;
                }
                self.kitaplik_olayi();
                if ekran { self.arkada(|c| c.esitle()); }
                tamam
            }
            "sil" => {
                let mut hata = None;
                let mut n = 0;
                {
                    let mut k = kilitle(&self.kit);
                    for id in dizi(&i["ids"]) {
                        let Some(o) = k.bul(&id).cloned() else { continue };
                        let y = self.y.medya().join(&o.dosya);
                        if y.exists() { if let Err(e) = cop::tasi(&y, &self.y.cop, &o.ad) { hata = Some(format!("“{}” çöpe taşınamadı: {e}", o.ad)); continue; } }
                        dosyalari_sil(&self.y, &o);
                        k.cikar(&id);
                        n += 1;
                    }
                    self.kaydet(&mut k)?;
                }
                self.kitaplik_olayi();
                self.arkada(|c| c.esitle());
                match hata { Some(h) => Err(h), None => Ok(json!({"silinen": n})) }
            }
            "liste_kaydet" => {
                let mut l: Liste = serde_json::from_value(i["liste"].clone()).map_err(|e| e.to_string())?;
                l.ad = l.ad.trim().chars().take(80).collect();
                if l.ad.is_empty() { return Err("Listeye bir ad ver.".into()); }
                l.dakika = l.dakika.clamp(1, 1440);
                if !["dakika", "gun", "acilis"].contains(&l.degisim.as_str()) { l.degisim = "dakika".into(); }
                let id = {
                    let mut k = kilitle(&self.kit);
                    let mut gorulen = std::collections::HashSet::new();
                    l.ogeler.retain(|x| k.bul(x).is_some() && gorulen.insert(x.clone()));
                    if l.id.is_empty() { l.id = ozet(format!("{}{}", l.ad, simdi()).as_bytes()); }
                    let id = l.id.clone();
                    match k.liste_mut(&id) { Some(e) => *e = l, None => k.listeler.push(l) }
                    self.kaydet(&mut k)?;
                    id
                };
                self.kitaplik_olayi();
                self.arkada(|c| c.esitle());
                Ok(json!({"id": id}))
            }
            "liste_sil" => {
                { let mut k = kilitle(&self.kit); let id = m(&i["id"]); k.listeler.retain(|l| l.id != id); self.kaydet(&mut k)?; }
                self.kitaplik_olayi();
                tamam
            }

            // ---- ekleme ----
            "ekle" => Ok(self.yollar_ekle(dizi(&i["yollar"]).iter().map(|y| yol(y)).collect(), i["onay"] == true)),
            "baglanti" => {
                let a = m(&i["adres"]);
                let a = a.trim();
                if let Some(y) = a.strip_prefix("file://").map(|_| yol(a)).or_else(|| a.starts_with('/').then(|| PathBuf::from(a))) { return Ok(self.yollar_ekle(vec![y], false)); }
                let a = if a.contains("://") { a.to_string() } else { format!("https://{a}") };
                if a.contains(char::is_whitespace) || !url::Url::parse(&a).is_ok_and(|u| ["http", "https"].contains(&u.scheme()) && u.host_str().is_some_and(|h| h.contains('.'))) { return Err("Bu bir bağlantıya benzemiyor.".into()); }
                Ok(json!({"id": self.ekle(Girdi::Baglanti(a), vec![], sonra(i))}))
            }
            "indir" => {
                let s: Sonuc = serde_json::from_value(i["sonuc"].clone()).map_err(|e| e.to_string())?;
                Ok(json!({"id": self.ekle(Girdi::Sonuc(Box::new(s)), dizi(&i["etiketler"]), sonra(i))}))
            }
            "iptal" => { self.is_iptal(&m(&i["id"])); tamam }
            "isleri_temizle" => { self.is_temizle(); tamam }

            // ---- internet ----
            "ara" | "konu" => {
                let en = crate::sozluk::ingilizce(&m(&i["sorgu"]));
                let i = i.clone();
                self.arkada(move |c| {
                    let r = c.arama(&i);
                    let mut o = json!({"olay": "arama", "no": i["no"], "kaynak": i["kaynak"]});
                    match r {
                        Ok(s) => { o["sonuclar"] = json!(s.sonuclar); o["sonraki"] = json!(s.sonraki); }
                        Err(e) => { o["sonuclar"] = json!([]); o["hata"] = json!(e.to_string()); }
                    }
                    c.yay(o);
                });
                Ok(json!({"ingilizce": en}))
            }
            "ayrinti" => {
                let mut s: Sonuc = serde_json::from_value(i["sonuc"].clone()).map_err(|e| e.to_string())?;
                self.arkada(move |c| { let h = kaynaklar::ayrinti(&c.ag, &mut s).err().map(|e| e.to_string()); c.yay(json!({"olay": "ayrinti", "sonuc": s, "hata": h})); });
                tamam
            }
            // Küçük resim ya da kısa önizleme: önbellekteyse yolu hemen, değilse olayla gelir.
            "kucuk" | "onizle" => {
                let (a, video) = (m(&i["adres"]), i["is"] == "onizle");
                let y = self.y.kucuk().join(format!("{}{}", ozet(a.as_bytes()), if video { ".v" } else { "" }));
                if y.exists() { return Ok(json!({"yol": y})); }
                if kilitle(&self.suren).insert(a.clone()) {
                    self.arkada(move |c| {
                        let r = { let _yer = c.kucuk_sira.al(); c.ag.parca(&a, &y, if video { 6 << 20 } else { 4 << 20 }, video) };
                        kilitle(&c.suren).remove(&a);
                        c.yay(json!({"olay": "kucuk", "adres": a, "yol": if r.is_ok() { json!(y) } else { json!("") }}));
                    });
                }
                tamam
            }
            "ac" => {
                let a = m(&i["adres"]);
                if !crate::ag::https_mi(&a) { return Err("Bağlantı açılamadı.".into()); }
                calistir("xdg-open", &a)
            }
            "klasoru_ac" => calistir("xdg-open", &self.y.medya().to_string_lossy()),
            "indirilenler" => Ok(json!({"yeni": self.yeni_inenler()})),

            // ---- ekran ----
            "uygula" => {
                let o = {
                    let k = kilitle(&self.kit);
                    let medya = self.y.medya();
                    match i["liste"].as_str() {
                        Some(l) => Oynat::listeden(k.listeler.iter().find(|x| x.id == l).ok_or("Liste bulunamadı.")?, |x| k.bul(x), &medya, simdi()),
                        None => Oynat::tek(k.bul(&m(&i["oge"])).ok_or("Kayıt bulunamadı.")?, &medya, simdi()),
                    }
                };
                let (kim, kilit) = (sayilar(&i["ekranlar"]), i["kilit"] == true);
                self.arkada(move |c| c.uygula(&o, &kim, !kilit, kilit));
                tamam
            }

            // ---- ayarlar ----
            "ayar_kaydet" => {
                let a: Ayarlar = serde_json::from_value(i["ayarlar"].clone()).map_err(|e| e.to_string())?;
                json_yaz(&self.y.ayar.join("ayarlar.json"), &a, false)?;
                let kural = { let mut e = kilitle(&self.ayar); let d = (e.pencere, e.pil, e.hareket) != (a.pencere, a.pil, a.hareket); *e = a; d };
                if kural {
                    self.arkada(|c| {
                        let _sira = kilitle(&c.ekran);
                        if let Ok(l) = c.masaustleri() { let _ = (c.betik)(&crate::plasma::yaz_betigi(&l.iter().map(|d| d.id).collect::<Vec<_>>(), &c.kurallar(), false)); }
                    });
                }
                tamam
            }
            "anahtar_kaydet" => {
                let (k, d) = (m(&i["kaynak"]), m(&i["anahtar"]).trim().to_string());
                if !KAYNAKLAR.iter().any(|x| x.kimlik == k && x.anahtar) { return Err("Bilinmeyen kaynak".into()); }
                if d.len() > 200 || d.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("Anahtar boşluk içeremez.".into()); }
                { let mut a = kilitle(&self.anahtar); if d.is_empty() { a.remove(&k); } else { a.insert(k, d); } json_yaz(&self.y.ayar.join("anahtarlar.json"), &*a, true)?; }
                Ok(json!({"kaynaklar": self.kaynaklar_json()}))
            }
            b => Err(format!("Bilinmeyen istek: {b}")),
        }
    }

    fn kaynaklar_json(&self) -> Value {
        let a = kilitle(&self.anahtar);
        json!(KAYNAKLAR.iter().map(|k| json!({"kimlik": k.kimlik, "ad": k.ad, "turler": k.turler, "anahtar": k.anahtar, "adres": k.adres, "acik": !k.anahtar || a.contains_key(k.kimlik)})).collect::<Vec<_>>())
    }

    /// Aynı arama bir gün boyunca önbellekten yanıtlanır (Pixabay bunu şart koşuyor, öbürlerine de iyi gelir).
    fn arama(&self, i: &Value) -> Result<Sayfa, crate::ag::Hata> {
        let (konu, kaynak, tur, sorgu, sayfa) = (m(&i["ad"]), m(&i["kaynak"]), m(&i["tur"]), m(&i["sorgu"]).trim().to_string(), m(&i["sayfa"]));
        let y = self.y.kucuk().join(format!("{}.json", ozet(json!([konu, kaynak, tur, sorgu, sayfa]).to_string().as_bytes())));
        if fs::metadata(&y).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|g| g < Duration::from_secs(86_400))) {
            if let Some(v) = fs::read(&y).ok().and_then(|h| serde_json::from_slice::<Value>(&h).ok()) {
                if let Ok(s) = serde_json::from_value(v["sonuclar"].clone()) { return Ok(Sayfa { sonuclar: s, sonraki: v["sonraki"].as_str().map(String::from) }); }
            }
        }
        let s = if konu.is_empty() {
            let a = kilitle(&self.anahtar).get(&kaynak).cloned().unwrap_or_default();
            kaynaklar::ara(&self.ag, &kaynak, &tur, &sorgu, &sayfa, &a)?
        } else { kaynaklar::konu(&self.ag, &konu, &sayfa)? };
        if !s.sonuclar.is_empty() { let _ = guvenli_yaz(&y, json!({"sonuclar": s.sonuclar, "sonraki": s.sonraki}).to_string().as_bytes(), false); }
        Ok(s)
    }

    /// Son bakıştan beri İndirilenler'e düşmüş ve yazılması bitmiş video/GIF dosyaları. İlk çağrı yalnız durumu ezberler.
    fn yeni_inenler(&self) -> Vec<String> {
        if !kilitle(&self.ayar).indirilenler { *kilitle(&self.izlenen) = None; return vec![]; }
        let Some(k) = indirilenler() else { return vec![] };
        let simdiki: HashMap<PathBuf, (u64, SystemTime)> = fs::read_dir(k).into_iter().flatten().flatten().map(|d| d.path())
            .filter(|y| medya::uzanti_uygun(y) && !y.extension().is_some_and(|u| ["png", "jpg", "jpeg", "bmp", "ts", "heic", "jxl"].contains(&u.to_string_lossy().to_lowercase().as_str())))
            .filter_map(|y| { let m = fs::metadata(&y).ok()?; Some((y, (m.len(), m.modified().ok()?))) }).collect();
        let mut e = kilitle(&self.izlenen);
        let Some(eski) = e.as_mut() else { *e = Some(simdiki); return vec![] };
        let mut yeni = vec![];
        for (y, d) in simdiki {
            // İki bakışta da boyu aynıysa indirme bitmiştir. Boyu değişen dosya beklemede kalır.
            match eski.get(&y) {
                Some(x) if *x == (d.0, SystemTime::UNIX_EPOCH) => { eski.insert(y.clone(), d); if d.0 > 0 { yeni.push(y.to_string_lossy().to_string()); } }
                Some(x) if x.1 != SystemTime::UNIX_EPOCH => {}
                _ => { eski.insert(y, (d.0, SystemTime::UNIX_EPOCH)); }
            }
        }
        yeni
    }
}

fn sonra(i: &Value) -> Sonra { i["uygula"].is_array().then(|| sayilar(&i["uygula"])) }
fn yol(s: &str) -> PathBuf {
    if s.starts_with("file://") { if let Some(p) = url::Url::parse(s).ok().and_then(|u| u.to_file_path().ok()) { return p; } }
    PathBuf::from(s)
}
fn calistir(k: &str, a: &str) -> Result<Value, String> {
    let mut c = Command::new(k).arg(a).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|_| format!("{k} bulunamadı."))?;
    thread::spawn(move || c.wait());
    Ok(json!({}))
}
fn indirilenler() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("VANTAGE_INDIRILENLER") { return Some(d.into()); }
    let c = Command::new("xdg-user-dir").arg("DOWNLOAD").output().ok()?;
    let y = PathBuf::from(String::from_utf8_lossy(&c.stdout).trim());
    (y.is_dir() && Some(y.as_path()) != std::env::var_os("HOME").as_deref().map(Path::new)).then_some(y)
}
