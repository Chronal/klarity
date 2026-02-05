use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("space.chronal.klarity").qml_file("src/qml/Main.qml"),
    )
    .files(["src/main.rs"])
    .build();
}
