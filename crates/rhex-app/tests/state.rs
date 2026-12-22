//! Pruebas de estado de la ventana principal, sin arrancar el bucle gráfico.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::widget::text_editor::{Action, Edit, Motion};
use rhex_app::{App, Message, Modal};
use rhex_core::AngleUnit;
use std::sync::Arc;

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn insert(app: &mut App, text: &'static str) {
    send(app, Message::Insert(text));
}

fn accept_modal(app: &mut App) {
    assert!(app.modal().is_some());
    send(app, Message::ModalAccept);
    assert!(app.modal().is_none());
}

#[test]
fn calculadoras_independientes_y_resultado_inicial() {
    let mut app = App::new();
    assert_eq!(app.expression(), "");
    assert_eq!(app.result_text(), None);
    assert_eq!(app.error_text(), Some("Falta una fórmula."));
    assert_eq!(app.active(), 0);

    insert(&mut app, "1+2");
    assert_eq!(app.result_text(), Some("3"));
    assert_eq!(app.error_text(), None);

    send(&mut app, Message::SelectCalculator(1));
    assert_eq!(app.expression(), "");
    insert(&mut app, "6*7");
    assert_eq!(app.result_text(), Some("42"));

    send(&mut app, Message::SelectCalculator(2));
    insert(&mut app, "8+9");
    assert_eq!(app.result_text(), Some("17"));

    send(&mut app, Message::SelectCalculator(0));
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
}

#[test]
fn deshacer_y_rehacer_es_una_pila_lineal() {
    let mut app = App::new();
    for piece in ["1", "+", "2", "+", "4"] {
        send(&mut app, Message::Insert(piece));
    }
    assert_eq!(app.expression(), "1+2+4");
    assert_eq!(app.result_text(), Some("7"));

    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2+");
    assert!(app.error_text().is_some());
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+");
    assert!(app.error_text().is_some());
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "");

    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1");
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+");
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+2+");
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+2+4");
    assert_eq!(app.result_text(), Some("7"));
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+2+4");

    send(&mut app, Message::Clear);
    assert_eq!(app.expression(), "");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2+4");
    assert_eq!(app.result_text(), Some("7"));
}

#[test]
fn acciones_del_editor_se_registran_por_cambio_de_texto() {
    let mut app = App::new();
    for character in ['1', '+', '2'] {
        send(
            &mut app,
            Message::Editor(Action::Edit(Edit::Insert(character))),
        );
    }
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
    send(&mut app, Message::Editor(Action::Move(Motion::Left)));
    assert_eq!(app.expression(), "1+2");
    send(&mut app, Message::Insert("9"));
    assert_eq!(app.expression(), "1+92");
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
}

#[test]
fn pegado_y_reemplazo_de_seleccion_son_un_solo_paso() {
    let mut app = App::new();
    insert(&mut app, "1+2");
    send(&mut app, Message::Editor(Action::SelectAll));
    send(
        &mut app,
        Message::Editor(Action::Edit(Edit::Paste(Arc::new("3*4".to_owned())))),
    );
    assert_eq!(app.expression(), "3*4");
    assert_eq!(app.result_text(), Some("12"));

    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "");
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "1+2");
    send(&mut app, Message::Redo);
    assert_eq!(app.expression(), "3*4");

    // Un pegado incompleto deja error en línea, sin modal, y se deshace de una vez.
    send(&mut app, Message::Editor(Action::SelectAll));
    send(
        &mut app,
        Message::Editor(Action::Edit(Edit::Paste(Arc::new("2*".to_owned())))),
    );
    assert_eq!(app.expression(), "2*");
    assert!(app.error_text().is_some());
    assert!(app.modal().is_none());
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "3*4");
    assert_eq!(app.result_text(), Some("12"));

    // Pegar nada no crea un paso adicional.
    send(
        &mut app,
        Message::Editor(Action::Edit(Edit::Paste(Arc::new(String::new())))),
    );
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2");
}

#[test]
fn angulos_y_bases_solo_afectan_a_la_calculadora_activa() {
    let mut app = App::new();
    insert(&mut app, "Sin(90)");
    assert_eq!(app.result_text(), Some("1"));
    send(&mut app, Message::SelectCalculator(1));
    insert(&mut app, "15");
    send(
        &mut app,
        Message::SetBase(rhex_core::OutputBase::Hexadecimal),
    );
    assert_eq!(app.result_text(), Some("hex: 0F"));
    send(&mut app, Message::SelectCalculator(0));
    assert_eq!(app.angle(), AngleUnit::Degrees);
    assert_eq!(app.base(), rhex_core::OutputBase::Decimal);
    assert_eq!(app.result_text(), Some("1"));

    send(&mut app, Message::SetAngle(AngleUnit::Radians));
    assert_eq!(app.result_text(), Some("0.89399666"));
    send(&mut app, Message::SetAngle(AngleUnit::Gradians));
    assert_eq!(app.result_text(), Some("0.98768834"));

    send(&mut app, Message::Clear);
    insert(&mut app, "1.5");
    send(
        &mut app,
        Message::SetBase(rhex_core::OutputBase::Hexadecimal),
    );
    assert_eq!(app.result_text(), None);
    assert_eq!(
        app.error_text(),
        Some("El resultado no se puede mostrar en esa base.")
    );
}

#[test]
fn memoria_suma_resta_recuerda_limpia_y_respeta_errores() {
    let mut app = App::new();
    insert(&mut app, "5");
    send(&mut app, Message::MemoryPlus);
    assert_eq!(app.memory_text(), "5");
    send(&mut app, Message::MemoryPlus);
    assert_eq!(app.memory_text(), "10");
    send(&mut app, Message::MemoryRecall);
    assert_eq!(app.expression(), "510");

    send(&mut app, Message::Clear);
    insert(&mut app, "3");
    send(&mut app, Message::MemoryMinus);
    assert_eq!(app.memory_text(), "7");
    send(&mut app, Message::MemoryClear);
    assert_eq!(app.memory_text(), "0");
    assert_eq!(app.expression(), "3");
    assert_eq!(app.result_text(), Some("3"));

    insert(&mut app, "+1/0");
    assert!(app.error_text().is_some());
    send(&mut app, Message::MemoryPlus);
    send(&mut app, Message::MemoryMinus);
    assert_eq!(app.memory_text(), "0");
    send(&mut app, Message::MemoryRecall);
    assert_eq!(app.expression(), "3+1/00");
}

#[test]
fn memoria_desborda_con_modal_y_conserva_el_valor_anterior() {
    let mut app = App::new();
    insert(&mut app, "1.1897314953572317e4932");
    assert_eq!(app.result_text(), Some("1.18973149535723E4932"));
    send(&mut app, Message::MemoryPlus);
    let maximum = app.memory_text();
    assert_eq!(maximum, "1.18973149535723E4932");
    send(&mut app, Message::MemoryPlus);
    assert!(matches!(app.modal(), Some(Modal::Message { title, .. }) if title == "Desbordamiento"));
    accept_modal(&mut app);
    assert_eq!(app.memory_text(), maximum);
    assert_eq!(app.expression(), "1.1897314953572317e4932");
    assert_eq!(app.result_text(), Some("1.18973149535723E4932"));
}

#[test]
fn modal_de_desbordamiento_de_expresion_se_cierra_sin_resultado() {
    let mut app = App::new();
    insert(&mut app, "Exp(11357)");
    assert!(
        matches!(app.modal(), Some(Modal::Message { body, .. }) if body == "Desbordamiento de punto flotante.")
    );
    assert_eq!(app.result_text(), None);
    assert_eq!(app.error_text(), None);
    accept_modal(&mut app);
    assert_eq!(app.expression(), "Exp(11357)");
    assert_eq!(app.result_text(), None);
}

#[test]
fn llevar_resultado_reemplaza_la_expresion_y_se_puede_deshacer() {
    let mut app = App::new();
    insert(&mut app, "1+2");
    send(&mut app, Message::Editor(Action::Move(Motion::Left)));
    send(&mut app, Message::CarryResult);
    assert_eq!(app.expression(), "3");
    assert_eq!(app.result_text(), Some("3"));

    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
}

#[test]
fn ctrl_enter_lleva_el_resultado_como_expresion() {
    let mut app = App::new();
    insert(&mut app, "6*7");
    send(
        &mut app,
        Message::KeyPressed {
            key: Key::Named(Named::Enter),
            modifiers: Modifiers::CTRL,
        },
    );
    assert_eq!(app.expression(), "42");
    assert_eq!(app.result_text(), Some("42"));

    send(&mut app, Message::Clear);
    insert(&mut app, "1+");
    let before = app.expression().to_owned();
    send(&mut app, Message::CarryResult);
    assert_eq!(app.expression(), before);
    assert!(app.error_text().is_some());
}

#[test]
fn historial_ordena_confirma_y_recupera() {
    let mut app = App::new();
    insert(&mut app, "OracleAddOne(41)");
    assert!(app.error_text().is_some());
    send(&mut app, Message::AddHistory);
    assert!(matches!(app.modal(), Some(Modal::Message { .. })));
    accept_modal(&mut app);
    assert_eq!(app.history().len(), 0);

    send(&mut app, Message::Clear);
    insert(&mut app, "2+3*4");
    send(&mut app, Message::AddHistory);
    accept_modal(&mut app);
    assert_eq!(app.history().len(), 1);
    assert_eq!(app.history()[0].expression, "2+3*4");
    assert_eq!(app.history()[0].result, "14");

    send(&mut app, Message::Clear);
    insert(&mut app, "8+9");
    send(&mut app, Message::AddHistory);
    accept_modal(&mut app);
    assert_eq!(app.history().len(), 2);
    assert_eq!(app.history()[0].expression, "8+9");
    assert_eq!(app.history()[1].expression, "2+3*4");

    send(&mut app, Message::OpenHistory);
    assert!(app.history_open());
    send(&mut app, Message::HistoryClick(1));
    assert!(app.modal().is_none());
    send(&mut app, Message::HistoryClick(1));
    assert_eq!(app.modal(), Some(&Modal::ConfirmHistory(1)));
    send(&mut app, Message::ModalCancel);
    assert_eq!(app.expression(), "8+9");
    send(&mut app, Message::HistoryClick(1));
    send(&mut app, Message::HistoryClick(1));
    send(&mut app, Message::ModalAccept);
    assert!(!app.history_open());
    assert_eq!(app.expression(), "2+3*4");
    assert_eq!(app.result_text(), Some("14"));
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "8+9");

    send(&mut app, Message::HistoryDelete(0));
    assert_eq!(app.history().len(), 1);
    assert_eq!(app.history()[0].expression, "2+3*4");
}

#[test]
fn prompter_preselecciona_cancela_y_confirma_con_undo() {
    let mut app = App::new();
    insert(&mut app, "2+Si");
    assert!(app.error_text().is_some());
    send(&mut app, Message::OpenPrompter);
    assert!(app.prompter_open());
    assert_eq!(app.expression(), "2+Sign");
    send(&mut app, Message::PrompterCancel);
    assert!(!app.prompter_open());
    assert_eq!(app.expression(), "2+Si");

    send(&mut app, Message::OpenPrompter);
    assert_eq!(app.expression(), "2+Sign");
    send(&mut app, Message::PrompterMove(-1));
    assert_eq!(app.expression(), "2+Root");
    send(&mut app, Message::PrompterConfirm);
    assert!(!app.prompter_open());
    assert_eq!(app.expression(), "2+Root");
    assert_eq!(app.error_text(), Some("Expresión incompleta."));
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "2+Si");
}

#[test]
fn prompter_ordena_alfabeticamente_y_requiere_doble_clic() {
    let mut app = App::new();
    send(&mut app, Message::OpenPrompter);
    assert!(app.prompter_open());
    assert_eq!(app.expression(), "");
    send(&mut app, Message::PrompterClick(0));
    assert_eq!(app.expression(), "");
    assert!(app.prompter_open());
    send(&mut app, Message::PrompterClick(0));
    assert_eq!(app.expression(), "Abs");
    assert!(!app.prompter_open());

    send(&mut app, Message::Clear);
    send(&mut app, Message::OpenPrompter);
    send(&mut app, Message::PrompterMove(1));
    send(&mut app, Message::PrompterConfirm);
    assert_eq!(app.expression(), "ACos");

    send(&mut app, Message::Clear);
    insert(&mut app, "PI");
    send(&mut app, Message::OpenPrompter);
    assert_eq!(app.expression(), "Pi");
    send(&mut app, Message::PrompterConfirm);
    assert_eq!(app.expression(), "Pi");
}

#[test]
fn conjuntos_de_teclado_1_a_5_cambian_la_botonera_y_respetan_huecos() {
    let mut app = App::new();
    assert_eq!(app.keyboard_set(), 0);
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), "+");

    send(&mut app, Message::Clear);
    send(&mut app, Message::SelectKeyboardSet(1));
    assert_eq!(app.keyboard_set(), 1);
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), "BitAnd(");
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(23));
    assert_eq!(app.expression(), ">=");

    send(&mut app, Message::Clear);
    send(&mut app, Message::SelectKeyboardSet(2));
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), "Ln(");
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(5));
    assert_eq!(app.expression(), "Abs(");
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(14));
    assert_eq!(app.expression(), "Combinations(");
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(22));
    assert_eq!(app.expression(), "Euler");

    for set in [3usize, 4] {
        send(&mut app, Message::Clear);
        send(&mut app, Message::SelectKeyboardSet(set));
        send(&mut app, Message::KeypadSlot(0));
        send(&mut app, Message::KeypadSlot(23));
        assert_eq!(app.expression(), "", "el conjunto {set} está vacío");
    }
    send(&mut app, Message::SelectKeyboardSet(99));
    assert_eq!(
        app.keyboard_set(),
        4,
        "un índice fuera de rango no cambia el conjunto"
    );

    send(&mut app, Message::SelectKeyboardSet(0));
    send(&mut app, Message::KeypadSlot(15));
    assert_eq!(app.expression(), "Exp(");
}

#[test]
fn ctrl_tab_recorre_las_tres_calculadoras() {
    let mut app = App::new();
    send(&mut app, Message::Insert("1+2"));
    send(&mut app, Message::CycleCalculator);
    assert_eq!(app.active(), 1);
    send(&mut app, Message::CycleCalculator);
    assert_eq!(app.active(), 2);
    send(&mut app, Message::CycleCalculator);
    assert_eq!(app.active(), 0);
    assert_eq!(app.expression(), "1+2");
    assert_eq!(app.result_text(), Some("3"));
}
