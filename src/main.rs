use cxx_kde_frameworks::ki18n::{KLocalizedContext, KLocalizedString};
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QByteArray, QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};
use std::env;

const DESKTOP_FILE_NAME: &'static str = "space.chronal.klarity";
const QML_PATH: &'static str = "qrc:/qt/qml/space/chronal/klarity/src/qml/Main.qml";
const APP_DOMAIN: &'static str = "Klarity";

#[cxx_qt::bridge]
mod ffi {
    extern "RustQt" {
        #[qobject]
        type DummyQObject = super::DummyRustStruct;
    }
}

#[derive(Default)]
pub struct DummyRustStruct;

fn main() {
    let mut app = QGuiApplication::new();

    KLocalizedString::set_application_domain(&QByteArray::from(APP_DOMAIN));

    // To ensure the style is set correctly
    if env::var("QT_QUICK_CONTROLS_STYLE").is_err() {
        QQuickStyle::set_style(&QString::from("org.kde.desktop"));
    }
    QGuiApplication::set_desktop_file_name(&QString::from(DESKTOP_FILE_NAME));

    let mut engine = QQmlApplicationEngine::new();

    if let Some(mut engine) = engine.as_mut() {
        KLocalizedContext::initialize_engine(engine.as_mut().upcast_pin());
        engine.load(&QUrl::from(QML_PATH));
    }

    // Start the app
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
