//! Columna de números: integración con la ventana y los mensajes de estado.

use rhex_app::{App, Message};
use rhex_core::{AngleUnit, ColumnOperator, ColumnRowKind};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn enter(app: &mut App, text: &str) {
    send(app, Message::ColumnEditText(text.to_owned()));
    send(app, Message::ColumnCommit);
}

fn shown(app: &App) -> Vec<Option<String>> {
    app.column_computation()
        .unwrap()
        .rows
        .into_iter()
        .map(|row| row.shown)
        .collect()
}

#[test]
fn caso_obligatorio_suma_division_y_trigonometrica() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2+2"));
    send(&mut app, Message::OpenColumnOfNumbers);
    assert!(app.column_open());
    assert_eq!(app.column_rows(), Some(&[][..]));
    assert_eq!(app.column_editing_text(), Some(""));
    let computation = app.column_computation().unwrap();
    assert_eq!(computation.total, "0");
    assert!(!computation.failed);

    enter(&mut app, "5");
    assert_eq!(app.column_rows(), Some(&["+5".to_owned()][..]));
    let computation = app.column_computation().unwrap();
    assert_eq!(computation.total, "5");
    assert_eq!(computation.rows[0].shown.as_deref(), Some("=5"));

    enter(&mut app, "/2");
    assert_eq!(app.column_computation().unwrap().total, "2.5");
    assert_eq!(
        app.column_computation().unwrap().rows[1].shown.as_deref(),
        Some("=2")
    );

    enter(&mut app, "+sin(45)*100");
    let computation = app.column_computation().unwrap();
    assert_eq!(computation.total, "73.210678");
    assert_eq!(
        shown(&app),
        vec![
            Some("=5".to_owned()),
            Some("=2".to_owned()),
            Some("=70.710678".to_owned()),
        ]
    );
    assert_eq!(app.column_selected(), Some(2));
    assert_eq!(app.expression(), "2+2");
    assert_eq!(app.result_text(), Some("4"));

    send(&mut app, Message::ColumnClose);
    assert!(!app.column_open());
    assert_eq!(app.expression(), "2+2");
    assert_eq!(app.result_text(), Some("4"));
}

#[test]
fn editar_intermedia_insertar_eliminar_y_limpiar() {
    let mut app = App::new();
    send(&mut app, Message::OpenColumnOfNumbers);
    enter(&mut app, "+10");
    enter(&mut app, "/2");
    enter(&mut app, "+7");
    assert_eq!(app.column_computation().unwrap().total, "12");
    assert_eq!(app.column_rows().unwrap().len(), 3);

    send(&mut app, Message::ColumnSelect(1));
    assert_eq!(app.column_selected(), Some(1));
    send(&mut app, Message::ColumnStartEdit);
    assert_eq!(app.column_editing_text(), Some("/2"));
    send(&mut app, Message::ColumnEditText("*3".to_owned()));
    send(&mut app, Message::ColumnCommit);
    assert_eq!(
        app.column_rows(),
        Some(&["+10".to_owned(), "*3".to_owned(), "+7".to_owned()][..])
    );
    assert_eq!(app.column_computation().unwrap().total, "37");

    send(&mut app, Message::ColumnSelect(1));
    send(&mut app, Message::ColumnInsertBelow);
    assert_eq!(app.column_rows().unwrap().len(), 4);
    assert_eq!(app.column_rows().unwrap()[2], "");
    assert_eq!(app.column_selected(), Some(2));
    enter(&mut app, "+5");
    assert_eq!(
        app.column_rows(),
        Some(
            &[
                "+10".to_owned(),
                "*3".to_owned(),
                "+5".to_owned(),
                "+7".to_owned()
            ][..]
        )
    );
    assert_eq!(app.column_computation().unwrap().total, "42");

    send(&mut app, Message::ColumnSelect(2));
    send(&mut app, Message::ColumnDeleteSelected);
    assert_eq!(app.column_rows().unwrap().len(), 3);
    assert_eq!(app.column_computation().unwrap().total, "37");

    send(&mut app, Message::ColumnClear);
    assert_eq!(app.column_rows(), Some(&[][..]));
    assert_eq!(app.column_computation().unwrap().total, "0");
    assert_eq!(app.column_selected(), None);
    assert_eq!(app.column_editing_text(), Some(""));
}

#[test]
fn operador_por_omision_y_angulo_reevaluan_en_vivo() {
    let mut app = App::new();
    send(&mut app, Message::OpenColumnOfNumbers);
    send(
        &mut app,
        Message::ColumnSetOperator(ColumnOperator::Multiply),
    );
    assert_eq!(app.column_operator(), Some(ColumnOperator::Multiply));
    enter(&mut app, "+10");
    enter(&mut app, "5");
    assert_eq!(
        app.column_rows(),
        Some(&["+10".to_owned(), "*5".to_owned()][..])
    );
    assert_eq!(app.column_computation().unwrap().total, "50");
    assert_eq!(
        app.column_computation().unwrap().rows[1].shown.as_deref(),
        Some("=5")
    );

    send(&mut app, Message::ColumnSetOperator(ColumnOperator::Add));
    enter(&mut app, ";+100");
    enter(&mut app, "+sin(90)");
    let degrees = app.column_computation().unwrap();
    assert_eq!(degrees.total, "51");
    assert_eq!(degrees.rows[2].kind, ColumnRowKind::Disabled);
    assert_eq!(degrees.rows[2].shown, None);
    assert_eq!(degrees.rows[3].shown.as_deref(), Some("=1"));

    send(&mut app, Message::ColumnSetAngle(AngleUnit::Radians));
    assert_eq!(app.column_angle(), Some(AngleUnit::Radians));
    let radians = app.column_computation().unwrap();
    assert_eq!(radians.total, "50.89399666");
    assert_eq!(radians.rows[3].shown.as_deref(), Some("=0.89399666"));

    send(&mut app, Message::ColumnSetAngle(AngleUnit::Degrees));
    assert_eq!(app.column_computation().unwrap().total, "51");
}

#[test]
fn error_de_fila_sin_modal_y_apertura_desde_herramientas() {
    let mut app = App::new();
    send(&mut app, Message::ToggleToolsMenu);
    send(&mut app, Message::OpenColumnOfNumbers);
    assert!(app.column_open());
    assert!(!app.tools_menu_open());
    enter(&mut app, "+1/0");
    let computation = app.column_computation().unwrap();
    assert!(computation.failed);
    assert_eq!(computation.total, "error");
    assert_eq!(computation.rows[0].kind, ColumnRowKind::Error);
    assert_eq!(computation.rows[0].shown, None);
    assert!(app.modal().is_none());
    send(&mut app, Message::ColumnToggleSettings);
    assert!(app.column_open());
    send(&mut app, Message::ColumnClose);
    assert!(!app.column_open());
}

#[test]
fn eliminar_primera_y_ultima_fila_mantiene_la_seleccion_valida() {
    let mut app = App::new();
    send(&mut app, Message::OpenColumnOfNumbers);
    enter(&mut app, "+10");
    enter(&mut app, "+20");
    enter(&mut app, "+30");
    assert_eq!(app.column_computation().unwrap().total, "60");

    send(&mut app, Message::ColumnSelect(0));
    send(&mut app, Message::ColumnDeleteSelected);
    assert_eq!(
        app.column_rows(),
        Some(&["+20".to_owned(), "+30".to_owned()][..])
    );
    assert_eq!(app.column_selected(), Some(0));
    assert_eq!(app.column_computation().unwrap().total, "50");

    send(&mut app, Message::ColumnSelect(1));
    send(&mut app, Message::ColumnDeleteSelected);
    assert_eq!(app.column_rows(), Some(&["+20".to_owned()][..]));
    assert_eq!(app.column_selected(), Some(0));
    assert_eq!(app.column_computation().unwrap().total, "20");

    send(&mut app, Message::ColumnDeleteSelected);
    assert_eq!(app.column_rows(), Some(&[][..]));
    assert_eq!(app.column_selected(), None);
    assert_eq!(app.column_editing_text(), Some(""));
    assert_eq!(app.column_computation().unwrap().total, "0");

    enter(&mut app, "+2*");
    let failed = app.column_computation().unwrap();
    assert!(failed.failed);
    assert_eq!(failed.total, "error");
    assert_eq!(failed.rows[0].kind, ColumnRowKind::Error);
    assert_eq!(failed.rows[0].shown, None);
    assert!(app.modal().is_none());
}
