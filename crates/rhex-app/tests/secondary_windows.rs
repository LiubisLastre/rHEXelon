//! Historial, Configuración y gestores como ventanas nativas independientes.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rhex_app::{App, HelpTopic, ManagerTarget, Message, SettingsTab};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

#[test]
fn historial_configuracion_y_gestor_conviven_con_la_principal() {
    let mut app = App::new();

    send(&mut app, Message::OpenHistory);
    let history = app.history_window_id().expect("ventana del historial");
    assert!(app.history_open());
    assert!(app.window_title(history).contains("Historial"));

    send(&mut app, Message::OpenSettings);
    let settings = app.settings_window_id().expect("ventana de ajustes");
    assert!(app.settings_open());
    assert!(app.window_title(settings).contains("Configuración"));

    send(&mut app, Message::OpenFunctionsManager);
    let functions = app.manager_window_id().expect("ventana de funciones");
    send(&mut app, Message::OpenUnitsConverter);
    let units = app.units_window_id().expect("ventana de unidades");
    send(&mut app, Message::OpenColumnOfNumbers);
    let column = app.column_window_id().expect("ventana de columna");
    assert_ne!(history, settings);
    assert_ne!(history, functions);
    assert_ne!(settings, functions);
    assert_eq!(
        [history, settings, functions, units, column]
            .into_iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        5,
        "las cinco ventanas secundarias deben tener identificadores distintos"
    );
    assert!(app.window_title(functions).contains("Funciones"));

    // La calculadora principal sigue recibiendo entrada mientras las tres
    // ventanas secundarias están abiertas.
    send(&mut app, Message::Insert("8*8"));
    assert_eq!(app.expression(), "8*8");
    assert_eq!(app.result_text(), Some("64"));

    // Reabrir ajustes reutiliza su ventana y conserva el borrador (pestaña).
    send(&mut app, Message::SettingsTab(SettingsTab::Language));
    send(&mut app, Message::OpenSettings);
    assert_eq!(app.settings_window_id(), Some(settings));
    assert_eq!(app.settings_tab(), Some(SettingsTab::Language));

    send(&mut app, Message::CloseHistory);
    assert!(app.history_window_id().is_none());
    assert!(!app.history_open());
    assert!(app.settings_open());
    assert_eq!(app.manager_window_id(), Some(functions));

    send(&mut app, Message::SettingsCancel);
    assert!(app.settings_window_id().is_none());
    assert!(!app.settings_open());
    assert_eq!(app.manager_window_id(), Some(functions));

    send(&mut app, Message::ManagerClose);
    assert!(app.manager_window_id().is_none());
    send(&mut app, Message::UnitsClose);
    send(&mut app, Message::ColumnClose);
}

#[test]
fn los_gestores_comparten_una_ventana_y_reabrir_conserva_el_estado() {
    let mut app = App::new();
    send(&mut app, Message::OpenFunctionsManager);
    let functions = app.manager_window_id().expect("ventana de funciones");
    send(&mut app, Message::OpenFunctionsManager);
    assert_eq!(app.manager_window_id(), Some(functions));

    // Abrir el otro gestor cierra la ventana anterior y abre una nueva con
    // el título y el estado correspondientes.
    send(&mut app, Message::OpenVariablesManager);
    let variables = app.manager_window_id().expect("ventana de variables");
    assert_ne!(functions, variables);
    assert!(app.window_title(variables).contains("Variables"));

    send(&mut app, Message::OpenVariablesManager);
    assert_eq!(app.manager_window_id(), Some(variables));
}

#[test]
fn cerrar_cada_ventana_limpia_solo_su_estado_y_su_ayuda() {
    let mut app = App::new();
    send(&mut app, Message::OpenHistory);
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::OpenFunctionsManager);
    send(&mut app, Message::OpenHelp(HelpTopic::Functions));
    let history = app.history_window_id().unwrap();
    let settings = app.settings_window_id().unwrap();
    let functions = app.manager_window_id().unwrap();

    // La ayuda de Funciones pertenece a la ventana del gestor: cerrar otra
    // ventana no debe cerrarla.
    send(&mut app, Message::WindowClosed(history));
    assert!(!app.history_open());
    assert!(app.help_open());
    assert!(app.settings_open());
    assert!(app.manager_window_id().is_some());

    send(&mut app, Message::WindowClosed(settings));
    assert!(!app.settings_open());
    assert!(app.help_open());
    assert_eq!(app.manager_window_id(), Some(functions));

    send(&mut app, Message::WindowClosed(functions));
    assert!(!app.help_open());
    assert!(app.manager_window_id().is_none());
}

#[test]
fn aceptar_ajustes_e_insertar_nombres_cierran_su_ventana() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    assert!(app.settings_window_id().is_some());
    send(&mut app, Message::SettingsOk);
    assert!(app.settings_window_id().is_none());
    assert!(!app.settings_open());

    send(&mut app, Message::OpenFunctionsManager);
    assert!(app.manager_window_id().is_some());
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::BuiltinFunction("Abs".to_owned())),
    );
    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "Abs");
    assert!(app.manager_window_id().is_none());
}

#[test]
fn el_teclado_de_esas_ventanas_no_ejecuta_atajos_de_la_principal() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    let settings = app.settings_window_id().unwrap();
    send(&mut app, Message::OpenFunctionsManager);
    let manager = app.manager_window_id().unwrap();

    for window in [settings, manager] {
        send(
            &mut app,
            Message::WindowKeyPressed {
                window,
                key: Key::Named(Named::F8),
                modifiers: Modifiers::empty(),
            },
        );
        assert!(!app.units_open());
        send(
            &mut app,
            Message::WindowKeyPressed {
                window,
                key: Key::Named(Named::F2),
                modifiers: Modifiers::empty(),
            },
        );
        assert_eq!(app.manager_window_id(), Some(manager));
    }
}

#[test]
fn arrastrar_o_minimizar_la_barra_propia_no_cierra_ni_reinicia_la_ventana() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    let settings = app.settings_window_id().unwrap();
    send(&mut app, Message::SettingsTab(SettingsTab::Language));
    let draft = app.settings_language_draft();

    let _ = app.update(Message::BeginSecondaryWindowDrag(settings));
    let _ = app.update(Message::MinimizeSecondaryWindow(settings));

    assert_eq!(app.settings_window_id(), Some(settings));
    assert_eq!(app.settings_tab(), Some(SettingsTab::Language));
    assert_eq!(app.settings_language_draft(), draft);

    // El botón propio de cerrar reutiliza la limpieza de Cancelar.
    send(&mut app, Message::SettingsCancel);
    assert!(!app.settings_open());
    assert!(app.settings_window_id().is_none());
}
