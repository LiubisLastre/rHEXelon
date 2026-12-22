//! Persistencia propia de la columna de números (decisión D‑048).

use rhex_app::storage::{load_column, save_column, PersistedColumn};
use rhex_app::{App, Message};
use rhex_core::{AngleUnit, ColumnOperator};
use std::time::{SystemTime, UNIX_EPOCH};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn temporary_path(label: &str) -> std::path::PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("reloj posterior a la época")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "rhex-app-{label}-{}-{unique}.txt",
        std::process::id()
    ))
}

#[test]
fn formato_propio_ida_y_vuelta_y_rechazo_de_invalidos() {
    let column = PersistedColumn {
        rows: vec![
            "+5".to_owned(),
            "/2".to_owned(),
            ";+100".to_owned(),
            "+ñ\n3".to_owned(),
        ],
        operator: ColumnOperator::Multiply,
        angle: AngleUnit::Gradians,
    };
    let encoded = column.encode();
    assert!(encoded.starts_with("rhex-columna=1\n"));
    assert_eq!(PersistedColumn::decode(&encoded).unwrap(), column);

    for invalid in [
        "",
        "rhex-columna=2\n",
        "rhex-columna=1\noperator=add\nangle=deg\n",
        "rhex-columna=1\nrows.count=1\nrow.0=2b35\noperator=nope\nangle=deg\n",
        "rhex-columna=1\nrows.count=1\nrow.0=2b35\noperator=add\nangle=nope\n",
        "rhex-columna=1\nrows.count=1\nrow.0=2b35\nrow.0=2b36\noperator=add\nangle=deg\n",
        "rhex-columna=1\nrows.count=1\nrow.1=2b35\noperator=add\nangle=deg\n",
        "rhex-columna=1\nrows.count=1\noperator=add\nangle=deg\n",
        "rhex-columna=1\nrows.count=10001\noperator=add\nangle=deg\n",
    ] {
        assert!(
            PersistedColumn::decode(invalid).is_err(),
            "debía rechazarse: {invalid:?}"
        );
    }
}

#[test]
fn archivo_inexistente_es_none_y_se_guarda_en_ruta_propia() {
    let path = temporary_path("columna");
    assert_eq!(load_column(&path).unwrap(), None);
    let column = PersistedColumn {
        rows: vec!["+1".to_owned(), "+2".to_owned()],
        operator: ColumnOperator::Add,
        angle: AngleUnit::Degrees,
    };
    save_column(&path, &column).unwrap();
    assert_eq!(load_column(&path).unwrap(), Some(column));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn la_columna_se_restaura_al_abrir_y_conserva_operador_y_angulo() {
    let path = temporary_path("columna-app");
    let mut app = App::new();
    app.set_column_path(Some(path.clone()));
    send(&mut app, Message::OpenColumnOfNumbers);
    send(&mut app, Message::ColumnEditText("+5".to_owned()));
    send(&mut app, Message::ColumnCommit);
    send(&mut app, Message::ColumnEditText("/2".to_owned()));
    send(&mut app, Message::ColumnCommit);
    send(
        &mut app,
        Message::ColumnSetOperator(ColumnOperator::Multiply),
    );
    send(&mut app, Message::ColumnSetAngle(AngleUnit::Radians));
    assert_eq!(
        app.column_rows(),
        Some(&["+5".to_owned(), "/2".to_owned()][..])
    );
    // Cerrar guarda la instantánea y libera la ventana.
    send(&mut app, Message::ColumnClose);
    assert_eq!(app.column_rows(), None);

    let saved = load_column(&path).unwrap().expect("columna guardada");
    assert_eq!(saved.rows, vec!["+5", "/2"]);
    assert_eq!(saved.operator, ColumnOperator::Multiply);
    assert_eq!(saved.angle, AngleUnit::Radians);

    let mut reopened = App::new();
    reopened.set_column_path(Some(path.clone()));
    reopened.restore_column(saved);
    send(&mut reopened, Message::OpenColumnOfNumbers);
    assert_eq!(
        reopened.column_rows(),
        Some(&["+5".to_owned(), "/2".to_owned()][..])
    );
    assert_eq!(reopened.column_operator(), Some(ColumnOperator::Multiply));
    assert_eq!(reopened.column_angle(), Some(AngleUnit::Radians));
    assert_eq!(
        reopened
            .column_computation()
            .map(|computation| computation.total),
        Some("2.5".to_owned())
    );

    // Vaciar y cerrar guarda la columna vacía sin perder operador ni ángulo.
    send(&mut reopened, Message::ColumnClear);
    send(&mut reopened, Message::ColumnClose);
    let cleared = load_column(&path).unwrap().expect("columna guardada");
    assert_eq!(cleared.rows, Vec::<String>::new());
    assert_eq!(cleared.operator, ColumnOperator::Multiply);
    assert_eq!(cleared.angle, AngleUnit::Radians);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn cerrar_la_ventana_nativa_de_la_columna_persiste_las_filas() {
    let path = temporary_path("columna-ventana");
    let mut app = App::new();
    app.set_column_path(Some(path.clone()));
    send(&mut app, Message::OpenColumnOfNumbers);
    send(&mut app, Message::ColumnEditText("+4".to_owned()));
    send(&mut app, Message::ColumnCommit);
    let window = app.column_window_id().expect("ventana de la columna");

    // La X nativa produce WindowClosed sin pasar por ColumnClose.
    send(&mut app, Message::WindowClosed(window));
    assert!(!app.column_open());
    assert!(app.column_window_id().is_none());
    let saved = load_column(&path).unwrap().expect("columna guardada");
    assert_eq!(saved.rows, vec!["+4"]);
    std::fs::remove_file(&path).unwrap();
}
