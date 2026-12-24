//! Hazır listeyi bir kitaplık köküne indirir: paket <liste.json> <kök>. Yarıda kesilirse kaldığı yerden sürer.
use serde_json::{Value, json};
use std::{path::Path, sync::mpsc, time::Duration};
use vantage_cekirdek::{Cekirdek, ag::Ag, yollar::Yollar};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l: Vec<Value> = serde_json::from_slice(&std::fs::read(&a[1]).unwrap()).unwrap();
    let (g, al) = mpsc::channel::<Value>();
    let c = Cekirdek::yeni(Yollar::kokte(Path::new(&a[2])), Ag::yeni(), Box::new(|_| Err("yok".into())), move |v| { let _ = g.send(v); }).unwrap();
    let (mut iyi, mut kotu) = (0, 0);
    for o in &l {
        let id = c.cagir(json!({"is": "indir", "sonuc": o["sonuc"], "etiketler": o["etiketler"]}))["id"].clone();
        while let Ok(v) = al.recv_timeout(Duration::from_secs(180)) {
            if v["olay"] != "is" || v["is"]["id"] != id { continue; }
            match v["is"]["durum"].as_str() { Some("bitti" | "zaten") => { iyi += 1; break } Some("hata") => { kotu += 1; println!("HATA {} {}", o["sonuc"]["ad"], v["is"]["hata"]); break } _ => {} }
        }
        if (iyi + kotu) % 10 == 0 { println!("{iyi} iyi, {kotu} hata / {}", l.len()); }
    }
    println!("BİTTİ {iyi} iyi, {kotu} hata");
}
