//! Yabancı kaynaklarda Türkçe arama işe yarasın diye küçük sözlük. Bilinmeyen sözcük olduğu gibi kalır.
use crate::kitaplik::kucult;

const S: &[(&str, &str)] = &[
    ("deniz", "sea"), ("okyanus", "ocean"), ("dalga", "waves"), ("dalgalar", "waves"), ("kumsal", "beach"), ("sahil", "beach"), ("plaj", "beach"),
    ("yağmur", "rain"), ("yağmurlu", "rainy"), ("kar", "snow"), ("karlı", "snowy"), ("fırtına", "storm"), ("şimşek", "lightning"), ("yıldırım", "lightning"),
    ("bulut", "clouds"), ("bulutlar", "clouds"), ("gökyüzü", "sky"), ("güneş", "sun"), ("ay", "moon"), ("yıldız", "stars"), ("yıldızlar", "stars"),
    ("gece", "night"), ("sabah", "morning"), ("sis", "fog"), ("sisli", "foggy"), ("rüzgar", "wind"), ("rüzgâr", "wind"), ("gökkuşağı", "rainbow"),
    ("orman", "forest"), ("ağaç", "tree"), ("ağaçlar", "trees"), ("dağ", "mountain"), ("dağlar", "mountains"), ("göl", "lake"), ("nehir", "river"), ("ırmak", "river"),
    ("dere", "stream"), ("şelale", "waterfall"), ("çöl", "desert"), ("çiçek", "flower"), ("çiçekler", "flowers"), ("yaprak", "leaves"), ("yapraklar", "leaves"),
    ("doğa", "nature"), ("manzara", "landscape"), ("bahar", "spring"), ("ilkbahar", "spring"), ("yaz", "summer"), ("sonbahar", "autumn"), ("güz", "autumn"), ("kış", "winter"),
    ("ateş", "fire"), ("şömine", "fireplace"), ("mum", "candle"), ("duman", "smoke"), ("su", "water"), ("sualtı", "underwater"), ("damla", "drops"),
    ("şehir", "city"), ("kent", "city"), ("sokak", "street"), ("cadde", "street"), ("köprü", "bridge"), ("trafik", "traffic"), ("tren", "train"), ("araba", "car"), ("otomobil", "car"),
    ("uçak", "airplane"), ("gemi", "ship"), ("vapur", "ferry"), ("tekne", "boat"), ("metro", "subway"), ("liman", "harbor"), ("neon", "neon"), ("ışık", "light"), ("ışıklar", "lights"),
    ("uzay", "space"), ("dünya", "earth"), ("gezegen", "planet"), ("galaksi", "galaxy"), ("roket", "rocket"), ("astronot", "astronaut"), ("istasyon", "station"),
    ("kedi", "cat"), ("köpek", "dog"), ("kuş", "bird"), ("kuşlar", "birds"), ("balık", "fish"), ("balıklar", "fish"), ("kelebek", "butterfly"), ("denizanası", "jellyfish"),
    ("akvaryum", "aquarium"), ("kurt", "wolf"), ("soyut", "abstract"), ("döngü", "loop"), ("piksel", "pixel"), ("parçacık", "particles"), ("fraktal", "fractal"), ("geometrik", "geometric"),
    ("mavi", "blue"), ("kırmızı", "red"), ("yeşil", "green"), ("siyah", "black"), ("mor", "purple"), ("karanlık", "dark"), ("hızlandırılmış", "time-lapse"), ("oyun", "game"),
];
const IKILI: &[(&str, &str)] = &[
    ("gün batımı", "sunset"), ("günbatımı", "sunset"), ("gün doğumu", "sunrise"), ("gündoğumu", "sunrise"), ("kuzey ışıkları", "aurora"), ("su altı", "underwater"),
    ("deniz anası", "jellyfish"), ("kar yağışı", "snowfall"), ("piksel sanat", "pixel art"), ("uzay istasyonu", "space station"), ("kiraz çiçeği", "cherry blossom"),
];

/// "yagmur" yazan da "yağmur" yazmış sayılır.
fn sade(s: &str) -> String {
    s.chars().map(|c| match c { 'ç' => 'c', 'ğ' => 'g', 'ı' => 'i', 'ö' => 'o', 'ş' => 's', 'ü' => 'u', 'â' => 'a', 'î' => 'i', 'û' => 'u', c => c }).collect()
}

/// Türkçe sözcük yoksa sorgu değişmeden döner.
pub fn ingilizce(sorgu: &str) -> String {
    let asil: Vec<String> = kucult(sorgu.trim()).split_whitespace().map(String::from).collect();
    let mut s = format!(" {} ", asil.iter().map(|k| sade(k)).collect::<Vec<_>>().join(" "));
    let once = s.clone();
    for (t, i) in IKILI { s = s.replace(&format!(" {} ", sade(t)), &format!(" {i} ")); }
    let s: Vec<String> = s.split_whitespace().map(|k| S.iter().find(|(t, _)| sade(t) == k).map_or_else(|| asil.iter().find(|a| sade(a) == k).cloned().unwrap_or_else(|| k.to_string()), |(_, i)| i.to_string())).collect();
    if s.iter().map(|k| sade(k)).eq(once.split_whitespace().map(String::from)) { sorgu.trim().to_string() } else { s.join(" ") }
}
