//! Vantage: canlı duvar kâğıdı yöneticisi.
mod kopru;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use serde_json::{Value, json};
use std::{env, fs, io::{BufRead, BufReader, Write}, os::unix::net::{UnixListener, UnixStream}, path::{Path, PathBuf}, thread, time::Duration};

const KIMLIK: &str = "io.github.oktayyavuz.vantage";

fn soket() -> Option<PathBuf> { env::var_os("XDG_RUNTIME_DIR").map(|d| Path::new(&d).join("vantage.sock")) }

/// Açık bir Vantage varsa adresleri ona verir.
fn acik_olana_ver(y: &Path, adresler: &[String]) -> bool {
    let Ok(mut s) = UnixStream::connect(y) else { return false };
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    let jeton = env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default();
    writeln!(s, "{}", json!({"adresler": adresler, "jeton": jeton})).is_ok()
}

fn dinle(y: PathBuf) {
    let _ = fs::remove_file(&y);
    let Ok(d) = UnixListener::bind(&y) else { return };
    thread::spawn(move || for s in d.incoming().flatten() {
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        let mut l = String::new();
        if BufReader::new(s).read_line(&mut l).is_ok() {
            if let Ok(v) = serde_json::from_str::<Value>(&l) { kopru::yay(json!({"olay": "ac", "adresler": v["adresler"], "jeton": v["jeton"]})); }
        }
    });
}

fn main() {
    let mut adresler = vec![];
    for a in env::args().skip(1) {
        match a.as_str() {
            "--surum" | "--version" => { println!("vantage {}", env!("CARGO_PKG_VERSION")); return; }
            "-h" | "--yardim" | "--help" => { println!("Kullanım: vantage [dosya | klasör | https bağlantısı]…"); return; }
            a if a.contains(':') && !Path::new(a).exists() => adresler.push(a.to_string()),
            a => adresler.push(fs::canonicalize(a).map_or_else(|_| a.to_string(), |y| y.to_string_lossy().into())),
        }
    }
    if let Some(y) = soket() {
        if acik_olana_ver(&y, &adresler) { return; }
        dinle(y);
    }
    let _ = kopru::ADRESLER.set(adresler);
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from(KIMLIK));
    if let Some(a) = app.as_mut() { a.set_application_name(&QString::from("vantage")); }
    if let Some(a) = app.as_mut() { a.set_application_version(&QString::from(env!("CARGO_PKG_VERSION"))); }
    let mut m = QQmlApplicationEngine::new();
    if let Some(m) = m.as_mut() { m.load(&QUrl::from("qrc:/qt/qml/vantage/arayuz/Ana.qml")); }
    let kod = app.as_mut().map_or(1, |a| a.exec());
    if let Some(y) = soket() { let _ = fs::remove_file(y); }
    std::process::exit(kod);
}
