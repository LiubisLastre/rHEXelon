//! Las herramientas viven en ventanas nativas independientes.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rhex_app::{App, Message};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

#[test]
fn unidades_y_columna_conviven_en_ventanas_distintas() {
    let mut app = App::new();
    assert!(app.main_window_id().is_none());
    assert!(app.units_window_id().is_none());
    assert!(app.column_window_id().is_none());

    send(&mut app, Message::OpenUnitsConverter);
    let units = app.units_window_id().expect("ventana de unidades");
    assert!(app.window_title(units).to_lowercase().contains("unidades"));
    send(&mut app, Message::OpenColumnOfNumbers);
    let column = app.column_window_id().expect("ventana de columna");
    assert_ne!(units, column);
    assert!(app.units_open());
    assert!(app.column_open());

    // Mientras ambas están abiertas, la calculadora principal sigue recibiendo
    // entrada: las herramientas ya no son capas opacas sobre ella.
    send(&mut app, Message::Insert("6*7"));
    assert_eq!(app.expression(), "6*7");
    assert_eq!(app.result_text(), Some("42"));

    // Volver a abrir una herramienta reutiliza su ventana y no reinicia su
    // estado; el foco se gestiona en la tarea de ventana.
    send(&mut app, Message::UnitsAmount("2.5".to_owned()));
    send(&mut app, Message::OpenUnitsConverter);
    assert_eq!(app.units_window_id(), Some(units));
    assert_eq!(app.units_state(), Some((0, 0, 0, "2.5")));

    // Cerrar solo una ventana deja viva a la otra.
    send(&mut app, Message::WindowClosed(column));
    assert!(!app.column_open());
    assert!(app.column_window_id().is_none());
    assert!(app.units_open());
    assert_eq!(app.expression(), "6*7");

    send(&mut app, Message::WindowClosed(units));
    assert!(!app.units_open());
    assert!(app.units_window_id().is_none());
}

#[test]
fn cerrar_desde_los_botones_limpia_la_ventana_registrada() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenColumnOfNumbers);
    let units = app.units_window_id().unwrap();
    let column = app.column_window_id().unwrap();

    send(&mut app, Message::UnitsClose);
    assert!(app.units_window_id().is_none());
    assert_eq!(app.column_window_id(), Some(column));
    // El evento nativo tardío de la ventana ya cerrada no toca a la otra.
    send(&mut app, Message::WindowClosed(units));
    assert!(app.column_open());

    send(&mut app, Message::ColumnClose);
    assert!(app.column_window_id().is_none());
    assert!(!app.column_open());
}

#[test]
fn las_teclas_de_cada_ventana_no_se_mezclan_con_la_principal() {
    let mut app = App::new();
    send(&mut app, Message::OpenColumnOfNumbers);
    let column = app.column_window_id().unwrap();
    send(&mut app, Message::ColumnEditText("+5".to_owned()));
    send(&mut app, Message::ColumnCommit);
    send(&mut app, Message::ColumnSelect(0));

    // F2 sobre la ventana de la columna edita su fila seleccionada.
    send(
        &mut app,
        Message::WindowKeyPressed {
            window: column,
            key: Key::Named(Named::F2),
            modifiers: Modifiers::empty(),
        },
    );
    assert_eq!(app.column_editing_text(), Some("+5"));
    send(&mut app, Message::ColumnSelect(0));

    // La misma tecla en la ventana principal abre el gestor de funciones, no
    // la edición de la fila de la columna.
    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Named(Named::F2),
            modifiers: Modifiers::empty(),
        },
    );
    assert_eq!(app.column_editing_text(), None);
    send(&mut app, Message::ManagerClose);
    send(&mut app, Message::ColumnSelect(0));

    // F8 en la ventana del conversor cierra esa ventana; no afecta a la
    // columna ni a la calculadora principal.
    send(&mut app, Message::OpenUnitsConverter);
    let units = app.units_window_id().unwrap();
    send(
        &mut app,
        Message::WindowKeyPressed {
            window: units,
            key: Key::Named(Named::F8),
            modifiers: Modifiers::empty(),
        },
    );
    assert!(!app.units_open());
    assert!(app.units_window_id().is_none());
    assert!(app.column_open());
    assert_eq!(app.column_editing_text(), None);
}

#[test]
fn la_ayuda_contextual_pertenece_a_la_ventana_de_su_herramienta() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenHelp(rhex_app::HelpTopic::Units));
    assert!(app.help_open());
    assert!(app.units_open());
    send(&mut app, Message::UnitsClose);
    assert!(!app.help_open());

    send(&mut app, Message::OpenColumnOfNumbers);
    send(&mut app, Message::OpenHelp(rhex_app::HelpTopic::Column));
    assert!(app.help_open());
    assert!(app.column_open());
    send(&mut app, Message::CloseHelp);
    assert!(app.column_open());
    assert!(!app.help_open());
}
