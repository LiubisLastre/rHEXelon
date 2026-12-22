//! Ajustes locales y efecto real de las casillas de «recordar».

use rhex_app::storage::load_settings;
use rhex_app::{
    App, Appearance, Language, LocalSettings, Message, RememberOptions, RememberToggle,
};
use rhex_core::{AngleUnit, OutputBase};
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

fn all_remember() -> RememberOptions {
    RememberOptions {
        angle: true,
        numeral_system: true,
        expression: true,
        memory: true,
    }
}

#[test]
fn ajustes_por_omision_desmarcados_y_memoria_editada() {
    let mut app = App::new();
    assert_eq!(app.remember(), RememberOptions::default());
    assert!(!app.remember().angle);
    assert!(!app.remember().numeral_system);
    assert!(!app.remember().expression);
    assert!(!app.remember().memory);
    assert!(!app.settings_open());

    send(&mut app, Message::ToggleToolsMenu);
    assert!(app.tools_menu_open());
    send(&mut app, Message::ToggleOptionsMenu);
    assert!(app.options_menu_open());
    assert!(!app.tools_menu_open());
    send(&mut app, Message::OpenSettings);
    assert!(app.settings_open());
    assert!(!app.options_menu_open());
    assert_eq!(app.settings_draft(), Some(RememberOptions::default()));

    send(
        &mut app,
        Message::SettingsToggleRemember(RememberToggle::Angle),
    );
    let draft = app.settings_draft().unwrap();
    assert!(draft.angle);
    assert!(
        !app.remember().angle,
        "el borrador no se aplica hasta Guardar"
    );

    send(&mut app, Message::SettingsCancel);
    assert!(!app.settings_open());
    assert!(!app.remember().angle, "Cancelar descarta el borrador");

    send(&mut app, Message::OpenSettings);
    send(
        &mut app,
        Message::SettingsToggleRemember(RememberToggle::Expression),
    );
    send(&mut app, Message::SettingsSave);
    assert!(app.settings_open(), "Guardar no cierra la pantalla");
    assert!(app.remember().expression);
    assert!(!app.remember().angle);
    send(
        &mut app,
        Message::SettingsToggleRemember(RememberToggle::Memory),
    );
    send(&mut app, Message::SettingsCancel);
    assert!(!app.settings_open());
    assert!(app.remember().expression);
    assert!(!app.remember().memory);
}

#[test]
fn guardar_y_ok_escriben_el_archivo_propio_de_ajustes() {
    let path = temporary_path("ajustes");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    assert_eq!(load_settings(&path).unwrap(), None);

    send(&mut app, Message::OpenSettings);
    send(
        &mut app,
        Message::SettingsToggleRemember(RememberToggle::Angle),
    );
    send(
        &mut app,
        Message::SettingsToggleRemember(RememberToggle::Memory),
    );
    send(&mut app, Message::SettingsSave);
    let saved = load_settings(&path).unwrap().unwrap();
    assert_eq!(
        saved,
        LocalSettings {
            language: Language::Spanish,
            appearance: Appearance::Light,
            remember: RememberOptions {
                angle: true,
                numeral_system: false,
                expression: false,
                memory: true,
            },
            always_on_top: false,
            group_separator: '`',
            auto_start: false,
            show_hints: true,
            snap_to_borders: true,
            tray_active: true,
            minimize_to_tray: true,
        }
    );

    send(
        &mut app,
        Message::SettingsToggleRemember(RememberToggle::NumeralSystem),
    );
    send(&mut app, Message::SettingsOk);
    assert!(!app.settings_open());
    let saved = load_settings(&path).unwrap().unwrap();
    assert!(saved.remember.numeral_system);
    assert!(app.remember().numeral_system);
    assert!(saved.encode().starts_with("rhex-ajustes=1\n"));

    let mut reopened = App::new();
    let loaded = load_settings(&path).unwrap().unwrap();
    reopened.set_remember(loaded.remember);
    assert_eq!(reopened.remember(), app.remember());
    std::fs::remove_file(&path).unwrap();
}

fn populated_app() -> App {
    let mut app = App::new();
    send(&mut app, Message::Insert("4+5"));
    send(&mut app, Message::SetAngle(AngleUnit::Radians));
    send(&mut app, Message::SetBase(OutputBase::Hexadecimal));
    send(&mut app, Message::MemoryPlus);
    send(&mut app, Message::AddHistory);
    assert!(app.modal().is_some());
    send(&mut app, Message::ModalAccept);
    app
}

#[test]
fn las_casillas_gobiernan_la_restauracion_y_el_historial_sigue_siempre() {
    let snapshot = populated_app().snapshot();
    assert_eq!(snapshot.calculators[0].expression, "4+5");
    assert_eq!(snapshot.calculators[0].angle, AngleUnit::Radians);
    assert_eq!(snapshot.calculators[0].base, OutputBase::Hexadecimal);
    assert_eq!(on_memory(&snapshot), "9");

    let mut off = App::new();
    assert!(!off.remember().angle);
    off.restore_persisted(&snapshot);
    assert_eq!(off.expression(), "");
    assert_eq!(off.result_text(), None);
    assert_eq!(off.error_text(), Some("Falta una fórmula."));
    assert_eq!(off.memory_text(), "0");
    assert_eq!(off.angle(), AngleUnit::Degrees);
    assert_eq!(off.base(), OutputBase::Decimal);
    assert_eq!(off.history().len(), 1);

    let mut on = App::new();
    on.set_remember(all_remember());
    on.restore_persisted(&snapshot);
    assert_eq!(on.expression(), "4+5");
    assert_eq!(on.result_text(), Some("hex: 09"));
    assert_eq!(on.memory_text(), "9");
    assert_eq!(on.angle(), AngleUnit::Radians);
    assert_eq!(on.base(), OutputBase::Hexadecimal);
    assert_eq!(on.history()[0].expression, "4+5");

    let mut selective = App::new();
    selective.set_remember(RememberOptions {
        angle: true,
        numeral_system: false,
        expression: true,
        memory: false,
    });
    selective.restore_persisted(&snapshot);
    assert_eq!(selective.expression(), "4+5");
    assert_eq!(selective.angle(), AngleUnit::Radians);
    assert_eq!(selective.base(), OutputBase::Decimal);
    assert_eq!(selective.result_text(), Some("9"));
    assert_eq!(selective.memory_text(), "0");
}

#[test]
fn siempre_encima_se_persiste_en_ajustes() {
    let path = temporary_path("ajustes-top");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    send(&mut app, Message::ToggleAlwaysOnTop);
    assert!(app.always_on_top());
    send(&mut app, Message::SelectCalculator(1));
    let saved = load_settings(&path).unwrap().unwrap();
    assert!(saved.always_on_top);

    let mut reopened = App::new();
    assert!(!reopened.always_on_top());
    reopened.set_always_on_top(saved.always_on_top);
    assert!(reopened.always_on_top());
    send(&mut reopened, Message::ToggleAlwaysOnTop);
    assert!(!reopened.always_on_top());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn separador_de_agrupacion_borrador_persistencia_y_bases() {
    let path = temporary_path("ajustes-separador");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    send(&mut app, Message::Insert("123456789+1/3"));
    assert_eq!(app.group_separator(), '`');
    assert_eq!(app.result_text(), Some("123`456`789.333333"));

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsSelectGroupSeparator('·'));
    assert_eq!(app.group_separator(), '`');
    assert_eq!(app.result_text(), Some("123`456`789.333333"));
    send(&mut app, Message::SettingsCancel);
    assert_eq!(app.group_separator(), '`');

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsSelectGroupSeparator('·'));
    send(&mut app, Message::SettingsSelectGroupSeparator('@'));
    send(&mut app, Message::SettingsSave);
    assert_eq!(app.group_separator(), '·');
    assert_eq!(app.result_text(), Some("123·456·789.333333"));
    let loaded = load_settings(&path).unwrap().unwrap();
    assert_eq!(loaded.group_separator, '·');
    send(&mut app, Message::SettingsCancel);

    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("74565"));
    send(&mut app, Message::SetBase(OutputBase::Hexadecimal));
    assert_eq!(app.result_text(), Some("hex: 01·23·45"));
    send(&mut app, Message::SetBase(OutputBase::Decimal));

    let mut restored = App::new();
    restored.set_group_separator(loaded.group_separator);
    send(&mut restored, Message::Insert("1234567"));
    assert_eq!(restored.result_text(), Some("1·234·567"));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn inicio_con_windows_borrador_persistencia_sin_tocar_registro_en_pruebas() {
    let path = temporary_path("ajustes-inicio");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    assert!(!app.auto_start());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleAutoStart);
    assert!(!app.auto_start());
    send(&mut app, Message::SettingsCancel);
    assert!(!app.auto_start());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleAutoStart);
    send(&mut app, Message::SettingsSave);
    assert!(app.auto_start());
    assert!(load_settings(&path).unwrap().unwrap().auto_start);
    send(&mut app, Message::SettingsCancel);

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleAutoStart);
    send(&mut app, Message::SettingsOk);
    assert!(!app.auto_start());
    assert!(!app.settings_open());
    assert!(!load_settings(&path).unwrap().unwrap().auto_start);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn aceptar_sin_cambiar_el_inicio_automatico_no_intenta_escribir_el_registro() {
    let mut app = App::new();
    assert!(!app.auto_start());
    // Simula el arranque real: habilita el efecto de registro solo si la
    // casilla está o llega a estar activa.
    app.enable_auto_start_registry();
    assert!(!app.auto_start());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsOk);
    assert!(
        !app.settings_open(),
        "Aceptar debe cerrar si el autoarranque nunca se activó"
    );
}

#[test]
fn pistas_borrador_y_persistencia() {
    let path = temporary_path("ajustes-pistas");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    assert!(app.show_hints());
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleShowHints);
    assert!(app.show_hints());
    send(&mut app, Message::SettingsCancel);
    assert!(app.show_hints());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleShowHints);
    send(&mut app, Message::SettingsSave);
    assert!(!app.show_hints());
    assert!(!load_settings(&path).unwrap().unwrap().show_hints);
    send(&mut app, Message::SettingsCancel);

    let mut restored = App::new();
    restored.set_show_hints(false);
    assert!(!restored.show_hints());
    restored.set_show_hints(true);
    assert!(restored.show_hints());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn ajuste_a_bordes_borrador_y_persistencia() {
    let path = temporary_path("ajustes-bordes");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    assert!(app.snap_to_borders());
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleSnapToBorders);
    assert!(app.snap_to_borders());
    send(&mut app, Message::SettingsCancel);
    assert!(app.snap_to_borders());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleSnapToBorders);
    send(&mut app, Message::SettingsSave);
    assert!(!app.snap_to_borders());
    assert!(!load_settings(&path).unwrap().unwrap().snap_to_borders);
    send(&mut app, Message::SettingsCancel);

    let mut restored = App::new();
    restored.set_snap_to_borders(false);
    assert!(!restored.snap_to_borders());
    restored.set_snap_to_borders(true);
    assert!(restored.snap_to_borders());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn bandeja_borrador_y_persistencia() {
    let path = temporary_path("ajustes-bandeja");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    assert!(app.tray_active());
    assert!(app.minimize_to_tray());
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleTrayActive);
    assert!(app.tray_active());
    send(&mut app, Message::SettingsCancel);
    assert!(app.tray_active());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleTrayActive);
    send(&mut app, Message::SettingsSave);
    assert!(!app.tray_active());
    assert!(app.minimize_to_tray());
    let saved = load_settings(&path).unwrap().unwrap();
    assert!(!saved.tray_active);
    assert!(saved.minimize_to_tray);
    send(&mut app, Message::SettingsCancel);

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsToggleMinimizeToTray);
    send(&mut app, Message::SettingsSave);
    assert!(!app.minimize_to_tray());
    let saved = load_settings(&path).unwrap().unwrap();
    assert!(!saved.tray_active);
    assert!(!saved.minimize_to_tray);
    send(&mut app, Message::SettingsCancel);

    let mut restored = App::new();
    restored.set_tray_active(false);
    restored.set_minimize_to_tray(false);
    assert!(!restored.tray_active());
    assert!(!restored.minimize_to_tray());
    restored.set_tray_active(true);
    restored.set_minimize_to_tray(true);
    assert!(restored.tray_active());
    assert!(restored.minimize_to_tray());
    std::fs::remove_file(&path).unwrap();
}

fn on_memory(snapshot: &rhex_app::PersistedSession) -> String {
    let mut app = App::new();
    app.set_remember(all_remember());
    app.restore_persisted(snapshot);
    app.memory_text()
}
