//! Formato fijo F9, agrupador Ctrl+~, siempre encima, minimizar y ayuda.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rhex_app::storage::load_from;
use rhex_app::{App, Message, RememberOptions};
use rhex_core::DigitFormat;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn temporary_path(label: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("reloj posterior a la época")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "rhex-app-{label}-{}-{unique}.txt",
        std::process::id()
    ))
}

fn remember_all() -> RememberOptions {
    RememberOptions {
        angle: true,
        numeral_system: true,
        expression: true,
        memory: true,
    }
}

#[test]
fn f9_cicla_automatico_0_a_6_y_respeta_cada_calculadora() {
    let mut app = App::new();
    send(&mut app, Message::Insert("Pi"));
    assert_eq!(app.digits(), DigitFormat::Auto);
    assert_eq!(app.result_text(), Some("3.14159265358979"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(0));
    assert_eq!(app.result_text(), Some("3"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(1));
    assert_eq!(app.result_text(), Some("3.1"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(2));
    assert_eq!(app.result_text(), Some("3.14"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(3));
    assert_eq!(app.result_text(), Some("3.142"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(4));
    assert_eq!(app.result_text(), Some("3.1416"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(5));
    assert_eq!(app.result_text(), Some("3.14159"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(6));
    assert_eq!(app.result_text(), Some("3.141593"));
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Auto);
    assert_eq!(app.result_text(), Some("3.14159265358979"));

    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    assert_eq!(app.digits(), DigitFormat::Fixed(6));
    send(&mut app, Message::SelectCalculator(1));
    assert_eq!(app.digits(), DigitFormat::Auto);
    send(&mut app, Message::SelectCalculator(0));
    assert_eq!(app.digits(), DigitFormat::Fixed(6));

    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("1/1000000"));
    assert_eq!(app.result_text(), Some("1.000000E-6"));
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::Insert("+0"));
    assert_eq!(app.result_text(), Some("1E-6"));
}

#[test]
fn ctrl_tilde_alterna_agrupador_decimal() {
    let mut app = App::new();
    send(&mut app, Message::Insert("123456789+1/3"));
    assert_eq!(app.result_text(), Some("123`456`789.333333"));
    assert!(app.group_digits());
    send(&mut app, Message::ToggleDigitGrouping);
    assert!(!app.group_digits());
    assert_eq!(app.result_text(), Some("123456789.333333"));
    send(&mut app, Message::SelectCalculator(1));
    assert!(app.group_digits());
    send(&mut app, Message::SelectCalculator(0));
    assert!(!app.group_digits());
    send(&mut app, Message::ToggleDigitGrouping);
    assert_eq!(app.result_text(), Some("123`456`789.333333"));
}

#[test]
fn formato_y_agrupacion_se_persisten_en_la_sesion() {
    let path = temporary_path("formato");
    let mut app = App::new();
    app.set_storage_path(Some(path.clone()));
    send(&mut app, Message::Insert("Pi"));
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::CycleDigitFormat);
    send(&mut app, Message::ToggleDigitGrouping);
    let loaded = load_from(&path).unwrap().unwrap();
    assert_eq!(loaded.calculators[0].digits, DigitFormat::Fixed(6));
    assert!(!loaded.calculators[0].group_digits);

    let mut restored = App::new();
    restored.set_remember(remember_all());
    restored.restore_persisted(&loaded);
    assert_eq!(restored.digits(), DigitFormat::Fixed(6));
    assert!(!restored.group_digits());
    assert_eq!(restored.expression(), "Pi");
    assert_eq!(restored.result_text(), Some("3.141593"));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn menu_de_decimales_selecciona_formato_y_se_cierra() {
    let mut app = App::new();
    send(&mut app, Message::Insert("Pi"));
    send(&mut app, Message::ToggleDigitsMenu);
    assert!(app.digits_menu_open());
    send(&mut app, Message::SetDigitFormat(DigitFormat::Fixed(3)));
    assert!(!app.digits_menu_open());
    assert_eq!(app.digits(), DigitFormat::Fixed(3));
    assert_eq!(app.result_text(), Some("3.142"));
    send(&mut app, Message::ToggleDigitsMenu);
    assert!(app.digits_menu_open());
    send(&mut app, Message::ToggleAlwaysOnTop);
    assert!(!app.digits_menu_open());
    assert!(app.always_on_top());
    send(&mut app, Message::ToggleDigitsMenu);
    send(&mut app, Message::SetDigitFormat(DigitFormat::Auto));
    assert!(!app.digits_menu_open());
    assert_eq!(app.digits(), DigitFormat::Auto);
    assert_eq!(app.result_text(), Some("3.14159265358979"));
}

#[test]
fn ventana_siempre_encima_minimizar_y_ayuda() {
    let mut app = App::new();
    assert!(!app.always_on_top());
    send(&mut app, Message::ToggleAlwaysOnTop);
    assert!(app.always_on_top());
    send(&mut app, Message::ToggleAlwaysOnTop);
    assert!(!app.always_on_top());
    let _ = app.update(Message::MinimizeWindow);

    assert!(!app.help_open());
    send(&mut app, Message::ToggleHelp);
    assert!(app.help_open());
    send(&mut app, Message::ToggleHelp);
    assert!(!app.help_open());

    send(&mut app, Message::OpenUnitsConverter);
    assert!(app.units_open());
    send(&mut app, Message::ToggleHelp);
    assert!(app.help_open());
    assert!(
        app.units_open(),
        "la ayuda de la ventana principal no debe cerrar una herramienta independiente"
    );
}

#[test]
fn las_teclas_globales_funcionan_sin_el_editor_y_respetan_capas() {
    let mut app = App::new();
    send(&mut app, Message::Insert("Pi"));
    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Named(Named::F9),
            modifiers: Modifiers::empty(),
        },
    );
    assert_eq!(app.digits(), DigitFormat::Fixed(0));
    assert_eq!(app.result_text(), Some("3"));

    send(&mut app, Message::ToggleHelp);
    assert!(app.help_open());
    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Named(Named::F9),
            modifiers: Modifiers::empty(),
        },
    );
    assert_eq!(app.digits(), DigitFormat::Fixed(0));
    send(&mut app, Message::ToggleHelp);
    assert!(!app.help_open());

    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Character("q".into()),
            modifiers: Modifiers::CTRL,
        },
    );
    assert_eq!(app.base(), rhex_core::OutputBase::Hexadecimal);
}
