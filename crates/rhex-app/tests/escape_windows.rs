//! Escape sale de las ventanas secundarias y de las capas de la principal.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rhex_app::{
    App, FunctionField, HelpTopic, Language, ManagerTarget, Message, Modal, VariableField,
};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn escape(app: &mut App, window: iced::window::Id) {
    send(
        app,
        Message::WindowKeyPressed {
            window,
            key: Key::Named(Named::Escape),
            modifiers: Modifiers::empty(),
        },
    );
    // Cada pulsación termina con su suelta: Escape exige una pulsación nueva
    // para volver a actuar (las repeticiones de una tecla mantenida no cuentan).
    send(app, Message::EscapeReleased);
}

fn press_escape_in_main(app: &mut App) {
    send(
        app,
        Message::KeyPressed {
            key: Key::Named(Named::Escape),
            modifiers: Modifiers::empty(),
        },
    );
    send(app, Message::EscapeReleased);
}

#[test]
fn escape_cierra_solo_la_ventana_que_lo_recibe() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2+3"));
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenColumnOfNumbers);
    send(&mut app, Message::OpenHistory);
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::OpenFunctionsManager);
    let units = app.units_window_id().expect("ventana de unidades");
    let column = app.column_window_id().expect("ventana de columna");
    let history = app.history_window_id().expect("ventana del historial");
    let settings = app.settings_window_id().expect("ventana de configuración");
    let manager = app.manager_window_id().expect("ventana del gestor");

    escape(&mut app, units);
    assert!(!app.units_open());
    assert!(app.units_window_id().is_none());
    assert!(app.column_open());
    assert!(app.history_open());
    assert!(app.settings_open());
    assert_eq!(app.manager_window_id(), Some(manager));
    assert_eq!(app.expression(), "2+3");

    // Escape guarda las filas confirmadas de la columna igual que su botón
    // Cerrar: al reabrirla siguen ahí.
    send(&mut app, Message::ColumnEditText("+5".to_owned()));
    send(&mut app, Message::ColumnCommit);
    assert_eq!(app.column_rows(), Some(&["+5".to_owned()][..]));
    escape(&mut app, column);
    assert!(!app.column_open());
    assert!(app.history_open());
    assert!(app.settings_open());
    assert_eq!(app.manager_window_id(), Some(manager));
    send(&mut app, Message::OpenColumnOfNumbers);
    let column = app.column_window_id().expect("columna reabierta");
    assert_eq!(app.column_rows(), Some(&["+5".to_owned()][..]));

    escape(&mut app, history);
    assert!(!app.history_open());
    assert!(app.settings_open());
    assert_eq!(app.manager_window_id(), Some(manager));

    escape(&mut app, settings);
    assert!(!app.settings_open());
    assert_eq!(app.manager_window_id(), Some(manager));

    escape(&mut app, manager);
    assert!(app.manager_window_id().is_none());
    assert!(app.column_open());

    escape(&mut app, column);
    assert!(!app.column_open());
    assert_eq!(app.expression(), "2+3");
    assert_eq!(app.result_text(), Some("5"));

    // El WindowClosed nativo que llega después de cada cierre no debe tocar
    // otras ventanas ni la calculadora.
    send(&mut app, Message::WindowClosed(units));
    send(&mut app, Message::WindowClosed(column));
    send(&mut app, Message::WindowClosed(history));
    send(&mut app, Message::WindowClosed(settings));
    send(&mut app, Message::WindowClosed(manager));
    assert_eq!(app.expression(), "2+3");
    assert_eq!(app.result_text(), Some("5"));
}

#[test]
fn escape_cierra_primero_la_ayuda_contextual_de_cada_ventana() {
    let mut app = App::new();

    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenHelp(HelpTopic::Units));
    let units = app.units_window_id().unwrap();
    escape(&mut app, units);
    assert!(app.units_open(), "primero solo se cierra la ayuda");
    assert!(!app.help_open());
    escape(&mut app, units);
    assert!(!app.units_open());

    send(&mut app, Message::OpenColumnOfNumbers);
    send(&mut app, Message::OpenHelp(HelpTopic::Column));
    let column = app.column_window_id().unwrap();
    escape(&mut app, column);
    assert!(app.column_open());
    assert!(!app.help_open());
    escape(&mut app, column);
    assert!(!app.column_open());

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::OpenHelp(HelpTopic::Settings));
    let settings = app.settings_window_id().unwrap();
    escape(&mut app, settings);
    assert!(app.settings_open());
    assert!(!app.help_open());
    escape(&mut app, settings);
    assert!(!app.settings_open());

    send(&mut app, Message::OpenFunctionsManager);
    send(&mut app, Message::OpenHelp(HelpTopic::Functions));
    let manager = app.manager_window_id().unwrap();
    escape(&mut app, manager);
    assert_eq!(app.manager_window_id(), Some(manager));
    assert!(!app.help_open());
    escape(&mut app, manager);
    assert!(app.manager_window_id().is_none());

    send(&mut app, Message::OpenVariablesManager);
    send(&mut app, Message::OpenHelp(HelpTopic::Variables));
    let manager = app.manager_window_id().unwrap();
    escape(&mut app, manager);
    assert_eq!(app.manager_window_id(), Some(manager));
    assert!(!app.help_open());
    escape(&mut app, manager);
    assert!(app.manager_window_id().is_none());
}

#[test]
fn la_ayuda_de_otra_ventana_no_intercepta_el_escape() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenHelp(HelpTopic::Units));
    send(&mut app, Message::OpenSettings);
    let settings = app.settings_window_id().unwrap();

    // La ayuda abierta es la de Unidades: Escape en Configuración descarta su
    // borrador y cierra Configuración, sin cerrar la ayuda de Unidades.
    escape(&mut app, settings);
    assert!(!app.settings_open());
    assert!(app.units_open());
    assert_eq!(app.help_topic(), Some(HelpTopic::Units));
    assert!(app.help_open());
}

#[test]
fn escape_cancela_la_confirmacion_del_historial_antes_de_cerrarlo() {
    let mut app = App::new();
    send(&mut app, Message::Insert("1+1"));
    send(&mut app, Message::AddHistory);
    send(&mut app, Message::ModalAccept);
    assert_eq!(app.history().len(), 1);
    send(&mut app, Message::OpenHistory);
    let history = app.history_window_id().unwrap();

    send(&mut app, Message::HistoryClick(0));
    send(&mut app, Message::HistoryClick(0));
    assert_eq!(app.modal(), Some(&Modal::ConfirmHistory(0)));

    escape(&mut app, history);
    assert!(app.modal().is_none(), "primero se cancela la confirmación");
    assert!(app.history_open());
    assert_eq!(app.expression(), "1+1");

    escape(&mut app, history);
    assert!(!app.history_open());
    assert!(app.history_window_id().is_none());
}

#[test]
fn escape_cancela_los_formularios_de_los_gestores_antes_de_cerrarlos() {
    let mut app = App::new();
    send(&mut app, Message::OpenFunctionsManager);
    let manager = app.manager_window_id().unwrap();
    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Name, "DobleEscape".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x*2".to_owned()),
    );
    escape(&mut app, manager);
    assert_eq!(
        app.manager_window_id(),
        Some(manager),
        "con el formulario abierto, Escape solo lo cancela"
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(
        app.user_data().functions.len(),
        0,
        "el formulario ya estaba cancelado"
    );
    escape(&mut app, manager);
    assert!(app.manager_window_id().is_none());
    assert_eq!(app.user_data().functions.len(), 0);

    send(&mut app, Message::OpenVariablesManager);
    let manager = app.manager_window_id().unwrap();
    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Name, "zz_escape".to_owned()),
    );
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "7".to_owned()),
    );
    escape(&mut app, manager);
    assert_eq!(app.manager_window_id(), Some(manager));
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 0);
    escape(&mut app, manager);
    assert!(app.manager_window_id().is_none());
}

#[test]
fn escape_descarta_el_borrador_de_configuracion_como_cancelar() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    let settings = app.settings_window_id().unwrap();
    // Un cambio pendiente sin guardar no debe aplicarse al salir con Escape.
    send(&mut app, Message::SettingsSelectLanguage(Language::English));
    assert_eq!(app.settings_language_draft(), Some(Language::English));
    assert_eq!(app.language(), Language::Spanish);
    escape(&mut app, settings);
    assert!(!app.settings_open());
    assert!(app.settings_window_id().is_none());
    assert_eq!(app.language(), Language::Spanish);
}

#[test]
fn escape_cierra_las_capas_de_la_ventana_principal_antes_de_minimizarla() {
    let mut app = App::new();
    send(&mut app, Message::Insert("1+1"));

    send(&mut app, Message::OpenPrompter);
    assert!(app.prompter_open());
    press_escape_in_main(&mut app);
    assert!(!app.prompter_open());
    assert_eq!(app.expression(), "1+1");

    send(&mut app, Message::ToggleFileMenu);
    assert!(app.file_menu_open());
    press_escape_in_main(&mut app);
    assert!(!app.file_menu_open());
    assert!(!app.prompter_open());
    assert_eq!(app.expression(), "1+1");

    send(&mut app, Message::ToggleHelp);
    assert!(app.help_open());
    press_escape_in_main(&mut app);
    assert!(!app.help_open());

    send(&mut app, Message::OpenAbout);
    assert!(app.about_open());
    press_escape_in_main(&mut app);
    assert!(!app.about_open());

    send(&mut app, Message::AddHistory);
    assert!(app.modal().is_some());
    press_escape_in_main(&mut app);
    assert!(app.modal().is_none());
    // La expresión y las ventanas abiertas no cambian al salir de las capas.
    assert_eq!(app.expression(), "1+1");
    assert_eq!(app.result_text(), Some("2"));
}

#[test]
fn escape_en_la_principal_no_cierra_las_ventanas_secundarias() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenHistory);
    let units = app.units_window_id().unwrap();
    let history = app.history_window_id().unwrap();

    press_escape_in_main(&mut app);
    assert!(app.units_open());
    assert_eq!(app.units_window_id(), Some(units));
    assert!(app.history_open());
    assert_eq!(app.history_window_id(), Some(history));
}

#[test]
fn un_gestor_sin_formulario_ni_ayuda_se_cierra_con_escape_aunque_haya_seleccion() {
    let mut app = App::new();
    send(&mut app, Message::OpenFunctionsManager);
    let manager = app.manager_window_id().unwrap();
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::BuiltinFunction("Abs".to_owned())),
    );
    escape(&mut app, manager);
    assert!(app.manager_window_id().is_none());
    assert_eq!(app.expression(), "");
}

#[test]
fn una_pulsacion_mantenida_no_encadena_dos_salidas() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenHelp(HelpTopic::Units));
    let units = app.units_window_id().unwrap();
    let down = Message::WindowKeyPressed {
        window: units,
        key: Key::Named(Named::Escape),
        modifiers: Modifiers::empty(),
    };

    // Primer keydown: cierra la ayuda. La tecla sigue mantenida y Windows
    // repite el keydown sin que haya suelta.
    send(&mut app, down.clone());
    assert!(!app.help_open());
    assert!(app.units_open());
    send(&mut app, down);
    assert!(
        app.units_open(),
        "la repetición de la misma pulsación no debe cerrar también la ventana"
    );

    // Con la suelta, una pulsación nueva sí sale de la ventana.
    send(&mut app, Message::EscapeReleased);
    escape(&mut app, units);
    assert!(!app.units_open());
    assert!(app.units_window_id().is_none());
}

#[test]
fn la_repeticion_de_escape_no_cierra_otra_ventana_secundaria() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    send(&mut app, Message::OpenColumnOfNumbers);
    let units = app.units_window_id().unwrap();
    let column = app.column_window_id().unwrap();
    let down_for = |window| Message::WindowKeyPressed {
        window,
        key: Key::Named(Named::Escape),
        modifiers: Modifiers::empty(),
    };

    // El keydown cierra Unidades; la repetición que ya llega a la ventana
    // recién enfocada (la Columna) no debe cerrarla sin una suelta.
    send(&mut app, down_for(units));
    assert!(!app.units_open());
    assert!(app.column_open());
    send(&mut app, down_for(column));
    assert!(
        app.column_open(),
        "la repetición no debe cerrar la siguiente ventana"
    );

    send(&mut app, Message::EscapeReleased);
    escape(&mut app, column);
    assert!(!app.column_open());
}
