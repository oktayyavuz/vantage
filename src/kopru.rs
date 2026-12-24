//! Rust ile QML arasındaki tek nesne. Bütün mantık `vantage-cekirdek` içinde.
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, OnceLock};
use vantage_cekirdek::{Cekirdek, ag::Ag, plasma::dbus_betik, yollar::Yollar};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        /// Arka plandaki işlerden gelen haber (JSON).
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, veri: QString);
        #[qinvokable]
        fn cagir(self: Pin<&mut Arka>, istek: &QString) -> QString;
        /// Komut satırında verilen dosya ve bağlantılar (JSON dizi).
        #[qinvokable]
        fn acilis(self: &Arka) -> QString;
    }
    impl cxx_qt::Threading for Arka {}
}

#[derive(Default)]
pub struct ArkaRust;

static CEKIRDEK: OnceLock<Result<Arc<Cekirdek>, String>> = OnceLock::new();
type Yayici = Box<dyn Fn(String) + Send>;
static YAYICI: Mutex<Option<Yayici>> = Mutex::new(None);
pub static ADRESLER: OnceLock<Vec<String>> = OnceLock::new();

pub fn yay(v: Value) { if let Ok(y) = YAYICI.lock() { if let Some(f) = y.as_ref() { f(v.to_string()); } } }

/// İkinci açılışın getirdiği etkinleştirme izni: Qt pencereyi öne alırken bu değişkene bakar.
fn jeton_al(s: &str) {
    if !s.contains(r#""olay":"ac""#) { return; }
    let v: Value = serde_json::from_str(s).unwrap_or_default();
    if let Some(j) = v["jeton"].as_str().filter(|j| !j.is_empty()) {
        // SAFETY: yalnız Qt'nin ana iş parçacığında çalışır; Rust tarafında ortamı aynı anda değiştiren yok.
        unsafe { std::env::set_var("XDG_ACTIVATION_TOKEN", j) };
    }
}

impl ffi::Arka {
    fn cagir(self: Pin<&mut Self>, istek: &QString) -> QString {
        let c = CEKIRDEK.get_or_init(|| {
            let t = self.qt_thread();
            *YAYICI.lock().unwrap() = Some(Box::new(move |s| { let _ = t.queue(move |a| { jeton_al(&s); a.olay(QString::from(&s)); }); }));
            Cekirdek::yeni(Yollar::sistem(), Ag::yeni(), dbus_betik(), yay).map_err(|e| format!("Kitaplık klasörü açılamadı: {e}"))
        });
        let y = match (c, serde_json::from_str(&istek.to_string())) {
            (Ok(c), Ok(i)) => c.cagir(i),
            (Err(e), _) => json!({"hata": e}),
            _ => json!({"hata": "istek anlaşılamadı"}),
        };
        QString::from(&y.to_string())
    }
    fn acilis(&self) -> QString { QString::from(&json!(ADRESLER.get()).to_string()) }
}
