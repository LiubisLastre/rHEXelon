//! Prompter consciente del cursor y filtrado por teclado.

use iced::keyboard::{Key, Modifiers};
use iced::widget::text_editor::{Action, Motion};
use rhex_app::{App, Message};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn open_after_two_left(app: &mut App, expression: &'static str) {
    send(app, Message::Insert(expression));
    send(app, Message::Editor(Action::Move(Motion::Left)));
    send(app, Message::Editor(Action::Move(Motion::Left)));
    send(app, Message::OpenPrompter);
}

#[test]
fn actua_sobre_el_token_del_cursor_y_conserva_el_resto() {
    let mut app = App::new();
    open_after_two_left(&mut app, "2+Si+3");
    assert!(app.prompter_open());
    assert_eq!(app.expression(), "2+Sign+3");

    send(&mut app, Message::PrompterMove(1));
    assert_eq!(app.expression(), "2+Sin+3");
    send(&mut app, Message::PrompterConfirm);
    assert!(!app.prompter_open());
    assert_eq!(app.expression(), "2+Sin+3");

    // El cursor queda justo después del nombre insertado, no al final.
    send(&mut app, Message::Insert("!"));
    assert_eq!(app.expression(), "2+Sin!+3");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "2+Sin+3");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "2+Si+3");
}

#[test]
fn cancelar_restaura_texto_y_posicion_del_cursor() {
    let mut app = App::new();
    open_after_two_left(&mut app, "2+Si+3");
    assert_eq!(app.expression(), "2+Sign+3");
    send(&mut app, Message::PrompterCancel);
    assert_eq!(app.expression(), "2+Si+3");
    assert!(!app.prompter_open());

    send(&mut app, Message::Insert("!"));
    assert_eq!(app.expression(), "2+Si!+3");
}

#[test]
fn escribe_en_el_filtro_sin_tocar_la_expresion_y_confirma_la_coincidencia() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2+Si"));
    send(&mut app, Message::OpenPrompter);
    assert_eq!(app.expression(), "2+Sign");

    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Character("s".into()),
            modifiers: Modifiers::empty(),
        },
    );
    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Character("i".into()),
            modifiers: Modifiers::empty(),
        },
    );
    assert_eq!(app.expression(), "2+Sign");
    send(&mut app, Message::PrompterInput("n".to_owned()));
    assert_eq!(app.expression(), "2+Sin");
    send(&mut app, Message::PrompterBackspace);
    assert_eq!(app.expression(), "2+Sign");
    send(&mut app, Message::PrompterInput("n".to_owned()));
    send(&mut app, Message::PrompterConfirm);
    assert_eq!(app.expression(), "2+Sin");
    assert!(!app.prompter_open());
    assert!(app.error_text().is_some());
}

#[test]
fn sin_coincidencias_restaura_lo_escrito_y_no_inserta_nada() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2+Si"));
    send(&mut app, Message::OpenPrompter);
    assert_eq!(app.expression(), "2+Sign");
    send(&mut app, Message::PrompterInput("zz".to_owned()));
    assert_eq!(app.expression(), "2+Si");
    assert!(app.prompter_open());
    send(&mut app, Message::PrompterConfirm);
    assert!(!app.prompter_open());
    assert_eq!(app.expression(), "2+Si");
}
