//! Persistencia local de la sesión, siempre en rutas temporales de prueba.

use rhex_app::storage::{backup_unreadable, load_from, save_to, PersistedSession};
use rhex_app::{App, Message, Modal, RememberOptions};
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

fn accept_modal(app: &mut App) {
    assert!(app.modal().is_some());
    send(app, Message::ModalAccept);
}

fn remember_all() -> RememberOptions {
    RememberOptions {
        angle: true,
        numeral_system: true,
        expression: true,
        memory: true,
    }
}

fn populated_app() -> App {
    let mut app = App::new();
    send(&mut app, Message::Insert("1+2"));
    send(&mut app, Message::SetAngle(AngleUnit::Radians));
    send(&mut app, Message::MemoryPlus);
    send(&mut app, Message::AddHistory);
    accept_modal(&mut app);

    send(&mut app, Message::SelectCalculator(1));
    send(&mut app, Message::Insert("6*7"));
    send(&mut app, Message::SetBase(OutputBase::Hexadecimal));
    send(&mut app, Message::MemoryPlus);

    send(&mut app, Message::SelectCalculator(2));
    send(&mut app, Message::SetAngle(AngleUnit::Gradians));
    send(&mut app, Message::Insert("Sin(100)"));

    send(&mut app, Message::SelectCalculator(1));
    app
}

#[test]
fn instantanea_restaura_las_tres_calculadoras_memoria_e_historial() {
    let app = populated_app();
    assert_eq!(app.active(), 1);
    assert_eq!(app.expression(), "6*7");
    assert_eq!(app.result_text(), Some("hex: 2A"));
    assert_eq!(app.memory_text(), "45");
    assert_eq!(app.history().len(), 1);

    let snapshot = app.snapshot();
    let encoded = snapshot.encode();
    let decoded = PersistedSession::decode(&encoded).expect("formato propio válido");
    assert_eq!(decoded, snapshot);

    let mut restored = App::new();
    restored.set_remember(remember_all());
    restored.restore_persisted(&decoded);
    assert_eq!(restored.active(), 1);
    assert_eq!(restored.expression(), "6*7");
    assert_eq!(restored.result_text(), Some("hex: 2A"));
    assert_eq!(restored.memory_text(), "45");
    assert_eq!(restored.history(), app.history());

    send(&mut restored, Message::SelectCalculator(0));
    assert_eq!(restored.expression(), "1+2");
    assert_eq!(restored.result_text(), Some("3"));
    assert_eq!(restored.angle(), AngleUnit::Radians);
    assert_eq!(restored.base(), OutputBase::Decimal);

    send(&mut restored, Message::SelectCalculator(2));
    assert_eq!(restored.expression(), "Sin(100)");
    assert_eq!(restored.result_text(), Some("1"));
    assert_eq!(restored.angle(), AngleUnit::Gradians);
}

#[test]
fn las_casillas_de_recordar_controlan_la_restauracion() {
    let mut snapshot = populated_app().snapshot();
    snapshot.remember = RememberOptions {
        angle: false,
        numeral_system: false,
        expression: false,
        memory: false,
    };
    let mut restored = App::new();
    restored.set_remember(snapshot.remember);
    restored.restore_persisted(&snapshot);
    assert_eq!(restored.memory_text(), "0");
    assert_eq!(restored.history(), populated_app().history());
    for index in 0..3 {
        send(&mut restored, Message::SelectCalculator(index));
        assert_eq!(restored.expression(), "");
        assert_eq!(restored.result_text(), None);
        assert_eq!(restored.error_text(), Some("Falta una fórmula."));
        assert_eq!(restored.angle(), AngleUnit::Degrees);
        assert_eq!(restored.base(), OutputBase::Decimal);
    }
}

#[test]
fn guarda_y_recupera_de_un_archivo_propio_temporal() {
    let path = temporary_path("sesion");
    assert_eq!(
        load_from(&path).expect("archivo inexistente no es error"),
        None
    );

    let mut app = populated_app();
    app.set_storage_path(Some(path.clone()));
    assert_eq!(app.storage_path(), Some(path.as_path()));
    // Cualquier actualización guarda la instantánea.
    send(&mut app, Message::SelectCalculator(0));
    assert!(path.exists(), "la sesión debe haberse escrito");

    let loaded = load_from(&path)
        .expect("lectura correcta")
        .expect("sesión presente");
    assert_eq!(loaded, app.snapshot());

    let mut reopened = App::new();
    reopened.set_remember(remember_all());
    reopened.restore_persisted(&loaded);
    assert_eq!(reopened.expression(), "1+2");
    assert_eq!(reopened.result_text(), Some("3"));
    assert_eq!(reopened.memory_text(), "45");
    assert_eq!(reopened.history().len(), 1);
    send(&mut reopened, Message::SelectCalculator(2));
    assert_eq!(reopened.expression(), "Sin(100)");
    assert_eq!(reopened.result_text(), Some("1"));

    // Un segundo guardado debe reemplazar el archivo existente.
    send(&mut app, Message::Insert("+1"));
    let replaced = load_from(&path).unwrap().unwrap();
    assert_eq!(replaced.calculators[0].expression, "1+2+1");

    app.set_storage_path(None);
    send(&mut app, Message::SelectCalculator(2));
    let still_loaded = load_from(&path).unwrap().unwrap();
    assert_eq!(still_loaded.active, 0);

    std::fs::remove_file(&path).expect("limpiar archivo temporal");
}

#[test]
fn archivo_corrupto_es_error_y_no_se_interpreta_como_sesion() {
    let path = temporary_path("corrupto");
    std::fs::write(&path, "no-es-una-sesion\n").unwrap();
    assert!(load_from(&path).is_err());

    let session = PersistedSession {
        active: 99,
        ..PersistedSession::default()
    };
    assert!(PersistedSession::decode(&session.encode()).is_err());
    std::fs::remove_file(&path).expect("limpiar archivo temporal");
}

#[test]
fn un_archivo_ilegible_se_aparta_sin_sobrescribir_copias_anteriores() {
    let path = temporary_path("ilegible");
    std::fs::write(&path, "contenido que no debe perderse").unwrap();
    let first = backup_unreadable(&path)
        .expect("se puede apartar")
        .expect("el archivo existía");
    assert!(!path.exists());
    assert_eq!(
        std::fs::read_to_string(&first).unwrap(),
        "contenido que no debe perderse"
    );

    std::fs::write(&path, "segunda copia").unwrap();
    let second = backup_unreadable(&path).unwrap().unwrap();
    assert_ne!(first, second);
    assert!(second.exists());
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "segunda copia");
    assert_eq!(
        std::fs::read_to_string(&first).unwrap(),
        "contenido que no debe perderse"
    );
    assert_eq!(backup_unreadable(&path).unwrap(), None);

    std::fs::remove_file(first).unwrap();
    std::fs::remove_file(second).unwrap();
}

#[test]
fn guardar_sin_ruta_configurada_no_toca_disco() {
    let mut app = App::new();
    assert_eq!(app.storage_path(), None);
    send(&mut app, Message::Insert("2+2"));
    app.persist().expect("sin ruta es una operación nula");
    assert_eq!(app.result_text(), Some("4"));

    let path = temporary_path("directo");
    save_to(&path, &app.snapshot()).expect("guardado directo");
    assert_eq!(load_from(&path).unwrap(), Some(app.snapshot()));
    std::fs::remove_file(&path).expect("limpiar archivo temporal");
}

#[test]
fn texto_con_saltos_y_unicode_sobrevive_al_archivo() {
    let path = temporary_path("unicode");
    let mut app = App::new();
    send(&mut app, Message::Insert("1+\n2"));
    assert_eq!(app.result_text(), Some("3"));
    send(&mut app, Message::AddHistory);
    accept_modal(&mut app);
    app.set_storage_path(Some(path.clone()));
    send(&mut app, Message::Insert("+"));
    let loaded = load_from(&path).unwrap().unwrap();
    let mut restored = App::new();
    restored.set_remember(remember_all());
    restored.restore_persisted(&loaded);
    assert_eq!(restored.expression(), "1+\n2+");
    assert_eq!(restored.history()[0].expression, "1+\n2");
    std::fs::remove_file(&path).expect("limpiar archivo temporal");
}

#[test]
fn el_historial_se_recorta_al_maximo_que_el_lector_admite() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2"));
    send(&mut app, Message::AddHistory);
    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("1"));
    for _ in 0..10_000 {
        send(&mut app, Message::AddHistory);
    }

    assert_eq!(app.history().len(), 10_000);
    assert!(
        app.history().iter().all(|entry| entry.expression == "1"),
        "se descartan las entradas más antiguas"
    );
    let encoded = app.snapshot().encode();
    let decoded =
        PersistedSession::decode(&encoded).expect("el archivo guardado sigue siendo legible");
    assert_eq!(decoded.history.len(), 10_000);
}

#[test]
fn un_error_de_guardado_se_muestra_y_no_se_repite_tras_aceptarlo() {
    let directory = temporary_path("directorio-en-lugar-de-archivo");
    std::fs::create_dir_all(&directory).unwrap();
    let mut app = App::new();
    app.set_storage_path(Some(directory.clone()));

    send(&mut app, Message::WindowReady);
    assert!(
        app.modal().is_none(),
        "un evento de ventana sin cambios no debe intentar guardar"
    );
    send(&mut app, Message::Insert("1+1"));
    match app.modal() {
        Some(Modal::Message { title, body }) => {
            assert_eq!(title, "No se pudieron guardar los datos");
            assert!(body.contains("Sesión:"), "{body}");
        }
        other => panic!("se esperaba el aviso de guardado, hay {other:?}"),
    }

    send(&mut app, Message::ModalAccept);
    assert!(
        app.modal().is_none(),
        "el mismo fallo no debe reabrir el aviso tras cada pulsación"
    );
    send(&mut app, Message::Insert("+1"));
    assert!(app.modal().is_none());
    assert_eq!(app.result_text(), Some("3"));

    std::fs::remove_dir_all(&directory).expect("limpiar directorio temporal");
    send(&mut app, Message::Insert("+1"));
    assert!(
        directory.is_file(),
        "al desaparecer el obstáculo se guarda de nuevo"
    );

    std::fs::remove_file(&directory).expect("retirar archivo temporal");
    std::fs::create_dir_all(&directory).expect("volver a crear el obstáculo");
    send(&mut app, Message::Insert("+1"));
    assert!(
        matches!(app.modal(), Some(Modal::Message { title, .. }) if title == "No se pudieron guardar los datos"),
        "un fallo nuevo tras un guardado correcto vuelve a avisar"
    );
    std::fs::remove_dir_all(&directory).expect("limpiar directorio temporal");
}
