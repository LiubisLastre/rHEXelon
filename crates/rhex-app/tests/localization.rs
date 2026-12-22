//! Idioma de la interfaz: borrador, persistencia, errores y datos intactos.

use rhex_app::storage::load_settings;
use rhex_app::{App, Language, LocalSettings, Message, RememberOptions, SettingsTab};
use rhex_core::categories;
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

fn legacy_settings_without_language() -> &'static str {
    concat!(
        "rhex-ajustes=1\n",
        "remember_angle=0\n",
        "remember_numeral=0\n",
        "remember_expression=0\n",
        "remember_memory=0\n",
    )
}

#[test]
fn espanol_es_el_idioma_por_omision_y_el_formato_anterior_sigue_cargando() {
    let app = App::new();
    assert_eq!(app.language(), Language::Spanish);
    assert_eq!(app.error_text(), Some("Falta una fórmula."));

    let legacy = LocalSettings::decode(legacy_settings_without_language())
        .expect("los ajustes anteriores no tienen clave language y deben seguir siendo válidos");
    assert_eq!(legacy.language, Language::Spanish);
    assert_eq!(legacy.remember, RememberOptions::default());
    assert!(legacy.show_hints);
    assert!(legacy.encode().contains("\nlanguage=es\n"));

    let english = app_with_language(Language::English);
    let saved = english.persist_settings_value();
    let decoded = LocalSettings::decode(&saved).expect("ida y vuelta del idioma");
    assert_eq!(decoded.language, Language::English);
    assert!(saved.contains("\nlanguage=en\n"));

    assert!(LocalSettings::decode(&format!(
        "{}language=fr\n",
        legacy_settings_without_language()
    ))
    .is_err());
    assert!(LocalSettings::decode(&format!(
        "{}language=es\nlanguage=en\n",
        legacy_settings_without_language()
    ))
    .is_err());
}

fn app_with_language(language: Language) -> App {
    let mut app = App::new();
    app.set_language(language);
    app
}

trait PersistSettingsValue {
    fn persist_settings_value(&self) -> String;
}

impl PersistSettingsValue for App {
    fn persist_settings_value(&self) -> String {
        // La instantánea pública de la sesión no incluye ajustes; se usa el
        // formato de ajustes mediante una ruta temporal en la prueba siguiente.
        LocalSettings {
            language: self.language(),
            appearance: self.appearance(),
            remember: self.remember(),
            always_on_top: self.always_on_top(),
            group_separator: self.group_separator(),
            auto_start: self.auto_start(),
            show_hints: self.show_hints(),
            snap_to_borders: self.snap_to_borders(),
            tray_active: self.tray_active(),
            minimize_to_tray: self.minimize_to_tray(),
        }
        .encode()
    }
}

#[test]
fn el_idioma_es_borrador_se_aplica_al_guardar_se_persiste_y_cancelar_no_cambia() {
    let path = temporary_path("idioma");
    let mut app = App::new();
    app.set_settings_path(Some(path.clone()));
    send(&mut app, Message::Insert("1/0"));
    assert_eq!(app.error_text(), Some("División por cero."));

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Language));
    assert_eq!(app.settings_language_draft(), Some(Language::Spanish));
    send(&mut app, Message::SettingsSelectLanguage(Language::English));
    assert_eq!(app.settings_language_draft(), Some(Language::English));
    assert_eq!(
        app.language(),
        Language::Spanish,
        "elegir en el borrador no cambia la interfaz antes de guardar"
    );
    assert_eq!(app.error_text(), Some("División por cero."));

    send(&mut app, Message::SettingsSave);
    assert_eq!(app.language(), Language::English);
    assert!(app.settings_open(), "Guardar no cierra la configuración");
    assert_eq!(app.error_text(), Some("Division by zero."));
    assert_eq!(
        load_settings(&path).unwrap().unwrap().language,
        Language::English
    );

    // Cambiar otra vez sin guardar debe descartarse; el inglés guardado sigue.
    send(&mut app, Message::SettingsSelectLanguage(Language::Spanish));
    send(&mut app, Message::SettingsCancel);
    assert!(!app.settings_open());
    assert_eq!(app.language(), Language::English);
    assert_eq!(app.error_text(), Some("Division by zero."));
    assert_eq!(
        load_settings(&path).unwrap().unwrap().language,
        Language::English
    );

    send(&mut app, Message::OpenSettings);
    assert_eq!(app.settings_language_draft(), Some(Language::English));
    send(&mut app, Message::SettingsSelectLanguage(Language::Spanish));
    send(&mut app, Message::SettingsOk);
    assert!(!app.settings_open());
    assert_eq!(app.language(), Language::Spanish);
    assert_eq!(app.error_text(), Some("División por cero."));
    assert_eq!(
        load_settings(&path).unwrap().unwrap().language,
        Language::Spanish
    );
    std::fs::remove_file(&path).expect("retirar ajustes temporales");
}

#[test]
fn errores_y_avisos_se_redactan_en_el_idioma_activo() {
    let mut app = app_with_language(Language::English);
    assert_eq!(app.error_text(), Some("Missing expression."));
    send(&mut app, Message::Insert("1/0"));
    assert_eq!(app.error_text(), Some("Division by zero."));
    send(&mut app, Message::AddHistory);
    assert!(
        matches!(app.modal(), Some(rhex_app::Modal::Message { title, body }) if title == "History" && body.contains("valid result")),
        "el aviso de historial debe estar en inglés"
    );
    send(&mut app, Message::ModalAccept);
    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("1+2"));
    assert_eq!(app.result_text(), Some("3"));
}

#[test]
fn los_errores_de_archivo_se_traducen_en_los_avisos() {
    let bad_header = LocalSettings::decode("cabecera desconocida\n").unwrap_err();
    assert_eq!(
        bad_header.localized(Language::Spanish),
        "cabecera de ajustes desconocida"
    );
    assert_eq!(
        bad_header.localized(Language::English),
        "unknown settings header"
    );

    let bad_language = LocalSettings::decode(&format!(
        "{}language=fr\n",
        legacy_settings_without_language()
    ))
    .unwrap_err();
    assert_eq!(
        bad_language.localized(Language::English),
        "invalid saved language"
    );

    let directory = temporary_path("error-idioma");
    std::fs::create_dir_all(&directory).expect("directorio temporal");
    let mut app = app_with_language(Language::English);
    app.set_settings_path(Some(directory.clone()));
    send(&mut app, Message::Insert("1+1"));
    match app.modal() {
        Some(rhex_app::Modal::Message { title, body }) => {
            assert_eq!(title, "Could not save data");
            assert!(
                body.starts_with("Some changes could not be saved:\nSettings: could not "),
                "{body}"
            );
            assert!(
                !body.contains("no se pudo"),
                "no debe mezclarse español: {body}"
            );
        }
        other => panic!("se esperaba el aviso de guardado, hay {other:?}"),
    }
    std::fs::remove_dir_all(&directory).expect("limpiar directorio temporal");
}

#[test]
fn cambiar_el_idioma_no_altera_calculos_ni_la_instantanea() {
    let mut app = App::new();
    send(&mut app, Message::Insert("4+5"));
    send(&mut app, Message::SetAngle(rhex_core::AngleUnit::Radians));
    send(&mut app, Message::MemoryPlus);
    send(&mut app, Message::AddHistory);
    send(&mut app, Message::ModalAccept);
    let before = app.snapshot();
    let result_es = app.result_text().map(str::to_owned);

    app.set_language(Language::English);
    assert_eq!(app.language(), Language::English);
    assert_eq!(app.result_text(), result_es.as_deref());
    assert_eq!(app.snapshot(), before);
    assert_eq!(app.history().len(), 1);

    app.set_language(Language::Spanish);
    assert_eq!(app.language(), Language::Spanish);
    assert_eq!(app.result_text(), result_es.as_deref());
    assert_eq!(app.snapshot(), before);
}

fn category_index(name: &str) -> usize {
    categories()
        .iter()
        .position(|category| category.name == name)
        .expect("categoría del catálogo")
}

fn unit_index(category: usize, label: &str) -> usize {
    categories()[category]
        .units()
        .iter()
        .position(|unit| unit.label == label)
        .expect("unidad del catálogo")
}

#[test]
fn el_conversor_muestra_unidades_en_espanol_o_ingles_sin_cambiar_la_conversion() {
    let temperature = category_index("temperature");
    let celsius = unit_index(temperature, "Celsjusz [C]");
    let fahrenheit = unit_index(temperature, "Fahrenheit [F]");
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::UnitsCategory(temperature));
    send(&mut app, Message::UnitsSelectLeft(celsius));
    send(&mut app, Message::UnitsSelectRight(fahrenheit));
    send(&mut app, Message::UnitsAmount("100".to_owned()));
    let spanish = app.units_lines().expect("conversor abierto");
    assert_eq!(spanish.top, "100 Celsius [C] = 212 Fahrenheit [F]");
    assert_eq!(
        spanish.bottom,
        "100 Fahrenheit [F] = 37.7777777777778 Celsius [C]"
    );

    app.set_language(Language::English);
    let english = app.units_lines().expect("conversor abierto");
    assert_eq!(english.top, "100 Celsjusz [C] = 212 Fahrenheit [F]");
    assert_eq!(
        english.bottom,
        "100 Fahrenheit [F] = 37.7777777777778 Celsjusz [C]"
    );

    // Los nombres españoles del ángulo distinguen minutos y segundos de los
    // del tiempo, que comparten etiqueta canónica en el catálogo.
    let angle = category_index("angle");
    let minute = unit_index(angle, "minute");
    send(&mut app, Message::UnitsCategory(angle));
    send(&mut app, Message::UnitsSelectLeft(minute));
    send(&mut app, Message::UnitsSelectRight(minute));
    send(&mut app, Message::UnitsAmount("2".to_owned()));
    app.set_language(Language::Spanish);
    let lines = app.units_lines().expect("conversor abierto");
    assert!(lines.top.starts_with("2 minuto de arco = 2 minuto de arco"));
    app.set_language(Language::English);
    let lines = app.units_lines().expect("conversor abierto");
    assert!(lines.top.starts_with("2 minute = 2 minute"));
}
