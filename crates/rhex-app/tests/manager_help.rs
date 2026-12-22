//! La ayuda de los gestores de usuario se abre sin cerrar el gestor.

use rhex_app::{App, FunctionField, HelpTopic, Message, VariableField};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

#[test]
fn ayuda_de_funciones_conserva_el_gestor_abierto() {
    let mut app = App::new();
    send(&mut app, Message::OpenFunctionsManager);
    send(&mut app, Message::OpenHelp(HelpTopic::Functions));
    assert_eq!(app.help_topic(), Some(HelpTopic::Functions));
    send(&mut app, Message::CloseHelp);
    assert_eq!(app.help_topic(), None);

    // Si la ayuda hubiera cerrado el gestor, estos mensajes no guardarían nada.
    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Name, "AyudaFuncion".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x+1".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 1);
    assert_eq!(app.user_data().functions[0].name, "AyudaFuncion");
}

#[test]
fn ayuda_de_variables_conserva_el_gestor_abierto() {
    let mut app = App::new();
    send(&mut app, Message::OpenVariablesManager);
    send(&mut app, Message::OpenHelp(HelpTopic::Variables));
    assert_eq!(app.help_topic(), Some(HelpTopic::Variables));
    send(&mut app, Message::CloseHelp);
    assert_eq!(app.help_topic(), None);

    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Name, "ayuda_var".to_owned()),
    );
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "2".to_owned()),
    );
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 1);
    assert_eq!(app.user_data().variables[0].name, "ayuda_var");
}
