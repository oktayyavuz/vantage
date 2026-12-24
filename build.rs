use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let mut m = QmlModule::new("vantage");
    let mut l: Vec<_> = std::fs::read_dir("arayuz").unwrap().map(|d| d.unwrap().file_name().into_string().unwrap()).collect();
    l.sort();
    for d in l {
        println!("cargo::rerun-if-changed=arayuz/{d}");
        m = m.qml_file(QmlFile::from(format!("arayuz/{d}")).singleton(d == "Tema.qml" || d == "Depo.qml"));
    }
    CxxQtBuilder::new_qml_module(m).qt_module("Network").file("src/kopru.rs").build();
}
