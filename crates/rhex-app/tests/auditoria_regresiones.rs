//! Regresiones de la auditoría del 22‑12‑2026 (A‑01 a A‑04).
//!
//! Cada prueba reproduce el defecto comprobado con una sonda temporal fuera de
//! la suite: el máximo de filas de la columna, F1 para cerrar la ayuda,
//! deshacer un Intro final y C con una selección parcial.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::widget::text_editor::{Action, Edit, Motion};
use rhex_app::storage::MAX_COLUMN_ROWS;
use rhex_app::{App, HelpTopic, Language, Message};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn insert(app: &mut App, text: &'static str) {
    send(app, Message::Insert(text));
}

fn f1() -> Message {
    Message::KeyPressed {
        key: Key::Named(Named::F1),
        modifiers: Modifiers::empty(),
    }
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

#[test]
fn a01_la_columna_respeta_el_maximo_al_confirmar_e_insertar() {
    let mut app = App::new();
    send(&mut app, Message::OpenColumnOfNumbers);
    for _ in 0..MAX_COLUMN_ROWS {
        send(&mut app, Message::ColumnEditText("+1".to_owned()));
        send(&mut app, Message::ColumnCommit);
    }
    assert_eq!(app.column_rows().unwrap().len(), MAX_COLUMN_ROWS);
    assert_eq!(app.column_notice(), None);

    // Confirmar una fila nueva en el máximo no crece: conserva lo escrito para
    // que el usuario pueda corregirlo o borrar otra fila.
    send(&mut app, Message::ColumnEditText("+2".to_owned()));
    send(&mut app, Message::ColumnCommit);
    assert_eq!(app.column_rows().unwrap().len(), MAX_COLUMN_ROWS);
    assert_eq!(app.column_editing_text(), Some("+2"));
    assert_eq!(app.column_rows().unwrap()[0], "+1");
    let spanish_notice = app.column_notice().expect("aviso en el máximo").to_owned();
    assert!(spanish_notice.contains("10000"), "{spanish_notice}");

    // El aviso también está redactado en inglés.
    app.set_language(Language::English);
    assert!(app
        .column_notice()
        .is_some_and(|notice| notice.starts_with("The column already has")));
    app.set_language(Language::Spanish);

    // En el máximo el archivo propio se puede escribir; antes el escritor
    // rechazaba la instantánea que la interfaz dejaba crecer.
    let path = temporary_path("columna-maximo");
    app.set_column_path(Some(path.clone()));
    app.persist_column()
        .expect("una columna de 10000 filas debe poder guardarse");
    assert!(path.exists());

    // Insertar debajo en el máximo tampoco crece y conserva la selección.
    send(&mut app, Message::ColumnSelect(0));
    send(&mut app, Message::ColumnInsertBelow);
    assert_eq!(app.column_rows().unwrap().len(), MAX_COLUMN_ROWS);
    assert!(app.column_notice().is_some());
    assert_eq!(app.column_selected(), Some(0));

    // Editar una fila existente sí funciona en el máximo y retira el aviso.
    send(&mut app, Message::ColumnStartEdit);
    assert_eq!(app.column_editing_text(), Some("+1"));
    send(&mut app, Message::ColumnEditText("+3".to_owned()));
    send(&mut app, Message::ColumnCommit);
    assert_eq!(app.column_rows().unwrap().len(), MAX_COLUMN_ROWS);
    assert_eq!(app.column_rows().unwrap()[0], "+3");
    assert_eq!(app.column_notice(), None);

    // Borrar una fila deja sitio: ya se puede confirmar una nueva.
    send(&mut app, Message::ColumnSelect(0));
    send(&mut app, Message::ColumnDeleteSelected);
    assert_eq!(app.column_rows().unwrap().len(), MAX_COLUMN_ROWS - 1);
    send(&mut app, Message::ColumnEditText("+4".to_owned()));
    send(&mut app, Message::ColumnCommit);
    assert_eq!(app.column_rows().unwrap().len(), MAX_COLUMN_ROWS);
    assert_eq!(
        app.column_rows().unwrap().last().map(String::as_str),
        Some("+4")
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn a02_f1_cierra_la_ayuda_de_atajos_de_la_ventana_principal() {
    let mut app = App::new();
    send(&mut app, f1());
    assert_eq!(app.help_topic(), Some(HelpTopic::Shortcuts));
    send(&mut app, f1());
    assert_eq!(app.help_topic(), None);

    // Cerrar la ayuda con F1 no toca la expresión ni el resultado.
    insert(&mut app, "2+2");
    send(&mut app, f1());
    assert_eq!(app.help_topic(), Some(HelpTopic::Shortcuts));
    send(&mut app, f1());
    assert!(!app.help_open());
    assert_eq!(app.expression(), "2+2");
    assert_eq!(app.result_text(), Some("4"));

    // También la cierra si hay un menú desplegado encima de la ayuda.
    send(&mut app, f1());
    send(&mut app, Message::ToggleToolsMenu);
    assert!(app.tools_menu_open());
    send(&mut app, f1());
    assert!(!app.help_open());
    assert!(!app.tools_menu_open());
}

#[test]
fn a03_deshacer_y_rehacer_recorren_los_intros_finales() {
    let mut app = App::new();
    insert(&mut app, "1+2");
    assert_eq!(app.editor_lines(), 1);

    send(&mut app, Message::Editor(Action::Edit(Edit::Enter)));
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.editor_lines(), 2);
    send(&mut app, Message::Editor(Action::Edit(Edit::Enter)));
    assert_eq!(app.editor_lines(), 3);

    // Cada Intro final es un paso propio de la pila, y Deshacer los recorre
    // antes de deshacer la inserción anterior.
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.editor_lines(), 2);
    send(&mut app, Message::Undo);
    assert_eq!(app.editor_lines(), 1);
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "");
    assert_eq!(app.editor_lines(), 1);

    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.editor_lines(), 1);
    send(&mut app, Message::Redo);
    assert_eq!(app.editor_lines(), 2);
    send(&mut app, Message::Redo);
    assert_eq!(app.editor_lines(), 3);
    send(&mut app, Message::Redo);
    assert_eq!(app.editor_lines(), 3);

    // Pegar un salto de línea final también es un paso propio de la pila.
    send(&mut app, Message::Insert("\n"));
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.editor_lines(), 4);
    send(&mut app, Message::Undo);
    assert_eq!(app.editor_lines(), 3);
    send(&mut app, Message::Redo);
    assert_eq!(app.editor_lines(), 4);
}

#[test]
fn a04_c_borra_solo_la_seleccion_y_se_deshace_en_un_paso() {
    let mut app = App::new();
    insert(&mut app, "12345");
    send(
        &mut app,
        Message::Editor(Action::Move(Motion::DocumentStart)),
    );
    send(&mut app, Message::Editor(Action::Select(Motion::Right)));
    send(&mut app, Message::Editor(Action::Select(Motion::Right)));
    send(&mut app, Message::Clear);
    assert_eq!(app.expression(), "345");
    assert_eq!(app.result_text(), Some("345"));
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "12345");
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "345");

    // Una selección interior deja el resto de la expresión.
    send(
        &mut app,
        Message::Editor(Action::Move(Motion::DocumentStart)),
    );
    send(&mut app, Message::Editor(Action::Select(Motion::Right)));
    send(&mut app, Message::Clear);
    assert_eq!(app.expression(), "45");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "345");

    // Con toda la expresión seleccionada, C la vacía en un solo paso.
    send(&mut app, Message::Editor(Action::SelectAll));
    send(&mut app, Message::Clear);
    assert_eq!(app.expression(), "");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "345");

    // Sin selección, C sigue limpiando toda la expresión.
    send(&mut app, Message::Editor(Action::Move(Motion::DocumentEnd)));
    send(&mut app, Message::Clear);
    assert_eq!(app.expression(), "");
    assert_eq!(app.result_text(), None);
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "345");
}
