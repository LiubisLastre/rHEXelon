//! Apariencia clara/oscura: borrador, persistencia y compatibilidad.

use rhex_app::storage::load_settings;
use rhex_app::{App, Appearance, LocalSettings, Message};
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

const LEGACY_SETTINGS: &str = "rhex-ajustes=1\nremember_angle=0\nremember_numeral=0\nremember_expression=0\nremember_memory=0\n";

#[test]
fn la_apariencia_clara_es_la_inicial_y_los_ajustes_anteriores_siguen_valiendo() {
    let app = App::new();
    assert_eq!(app.appearance(), Appearance::Light);
    assert!(!app.is_dark_mode());

    let legacy = LocalSettings::decode(LEGACY_SETTINGS).expect("formato anterior sin appearance");
    assert_eq!(legacy.appearance, Appearance::Light);

    let mut round_trip = legacy;
    round_trip.appearance = Appearance::Dark;
    let encoded = round_trip.encode();
    assert!(encoded.contains("\nappearance=dark\n"));
    assert_eq!(
        LocalSettings::decode(&encoded).unwrap().appearance,
        Appearance::Dark
    );

    assert!(LocalSettings::decode(&format!("{LEGACY_SETTINGS}appearance=sepia\n")).is_err());
    assert!(LocalSettings::decode(&format!(
        "{LEGACY_SETTINGS}appearance=dark\nappearance=light\n"
    ))
    .is_err());
}

#[test]
fn modo_oscuro_es_borrador_se_aplica_al_guardar_y_cancelar_lo_descarta() {
    let path = temporary_path("apariencia");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));

    send(&mut app, Message::OpenSettings);
    assert_eq!(app.settings_appearance_draft(), Some(Appearance::Light));
    send(&mut app, Message::SettingsToggleDarkMode);
    assert_eq!(app.settings_appearance_draft(), Some(Appearance::Dark));
    assert!(!app.is_dark_mode(), "la casilla no aplica antes de Guardar");
    send(&mut app, Message::SettingsCancel);
    assert!(!app.is_dark_mode());
    assert_eq!(app.appearance(), Appearance::Light);
    assert_eq!(
        load_settings(&path).unwrap().unwrap().appearance,
        Appearance::Light,
        "Cancelar no debe guardar el borrador oscuro"
    );

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleDarkMode);
    send(&mut app, Message::SettingsSave);
    assert!(app.is_dark_mode());
    assert!(app.settings_open(), "Guardar no cierra la configuración");
    assert_eq!(
        load_settings(&path).unwrap().unwrap().appearance,
        Appearance::Dark
    );

    send(&mut app, Message::SettingsToggleDarkMode);
    assert_eq!(app.settings_appearance_draft(), Some(Appearance::Light));
    assert!(app.is_dark_mode(), "cambiar el borrador no repinta todavía");
    send(&mut app, Message::SettingsOk);
    assert!(!app.settings_open());
    assert_eq!(app.appearance(), Appearance::Light);
    assert_eq!(
        load_settings(&path).unwrap().unwrap().appearance,
        Appearance::Light
    );

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleDarkMode);
    send(&mut app, Message::SettingsOk);
    assert!(!app.settings_open());
    assert!(app.is_dark_mode());
    assert_eq!(
        load_settings(&path).unwrap().unwrap().appearance,
        Appearance::Dark
    );

    // Un arranque simulado restaura la apariencia leída.
    let mut reopened = App::new();
    let saved = load_settings(&path).unwrap().unwrap();
    reopened.set_appearance(saved.appearance);
    assert!(reopened.is_dark_mode());

    send(&mut reopened, Message::OpenSettings);
    assert_eq!(reopened.settings_appearance_draft(), Some(Appearance::Dark));

    std::fs::remove_file(&path).unwrap();
}

#[test]
fn cambiar_la_apariencia_no_altera_la_expresion_ni_el_resultado() {
    let mut app = App::new();
    send(&mut app, Message::Insert("4+5"));
    let expression = app.expression().to_owned();
    let result = app.result_text().map(str::to_owned);

    app.set_appearance(Appearance::Dark);
    assert!(app.is_dark_mode());
    assert_eq!(app.expression(), expression);
    assert_eq!(app.result_text(), result.as_deref());

    app.set_appearance(Appearance::Light);
    assert!(!app.is_dark_mode());
    assert_eq!(app.expression(), expression);
    assert_eq!(app.result_text(), result.as_deref());
}
