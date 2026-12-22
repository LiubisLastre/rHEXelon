//! Menús Archivo, Edición y Opciones: apertura, exclusión y acciones.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rhex_app::{App, HelpTopic, Message, SettingsTab};
use rhex_core::{AngleUnit, OutputBase};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn press(app: &mut App, key: Key, modifiers: Modifiers) {
    send(app, Message::KeyPressed { key, modifiers });
}

#[test]
fn menus_son_excluyentes_y_se_cierran_al_actuar() {
    let mut app = App::new();
    send(&mut app, Message::ToggleFileMenu);
    assert!(app.file_menu_open());
    send(&mut app, Message::ToggleEditMenu);
    assert!(app.edit_menu_open());
    assert!(!app.file_menu_open());
    send(&mut app, Message::ToggleToolsMenu);
    assert!(app.tools_menu_open());
    assert!(!app.edit_menu_open());
    send(&mut app, Message::ToggleOptionsMenu);
    assert!(app.options_menu_open());
    assert!(!app.tools_menu_open());
    send(&mut app, Message::ToggleOptionsMenu);
    assert!(!app.options_menu_open());

    send(&mut app, Message::Insert("1+2"));
    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::SetBase(OutputBase::Hexadecimal));
    assert_eq!(app.base(), OutputBase::Hexadecimal);
    assert!(!app.edit_menu_open());

    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::SetAngle(AngleUnit::Radians));
    assert_eq!(app.angle(), AngleUnit::Radians);
    assert!(!app.edit_menu_open());

    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::Clear);
    assert_eq!(app.expression(), "");
    assert!(!app.edit_menu_open());

    send(&mut app, Message::ToggleOptionsMenu);
    send(&mut app, Message::ToggleAlwaysOnTop);
    assert!(app.always_on_top());
    assert!(!app.options_menu_open());
}

#[test]
fn edicion_abre_prompter_e_historial_y_archivo_sale() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2+Si"));
    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::OpenPrompter);
    assert!(app.prompter_open());
    assert!(!app.edit_menu_open());
    send(&mut app, Message::PrompterCancel);
    assert_eq!(app.expression(), "2+Si");

    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("2+1"));
    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::AddHistory);
    assert!(app.modal().is_some());
    send(&mut app, Message::ModalAccept);
    assert_eq!(app.history().len(), 1);
    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::OpenHistory);
    assert!(app.history_open());
    assert!(!app.edit_menu_open());

    send(&mut app, Message::ToggleFileMenu);
    assert!(app.file_menu_open());
    let _ = app.update(Message::ExitApplication);
    assert!(!app.file_menu_open());
}

#[test]
fn mejorar_expresion_desde_el_menu_es_editable_y_cierra() {
    let mut app = App::new();
    send(&mut app, Message::Insert("sin(30)+pi"));
    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::ImproveExpression);
    assert_eq!(app.expression(), "Sin(30)+Pi");
    assert!(!app.edit_menu_open());
    send(&mut app, Message::ToggleEditMenu);
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "sin(30)+pi");
}

#[test]
fn menu_ayuda_indice_y_acerca_de() {
    let mut app = App::new();
    send(&mut app, Message::ToggleHelpMenu);
    assert!(app.help_menu_open());
    send(&mut app, Message::ToggleHelp);
    assert!(app.help_open());
    assert!(!app.help_menu_open());
    send(&mut app, Message::ToggleHelp);
    assert!(!app.help_open());

    send(&mut app, Message::ToggleHelpMenu);
    send(&mut app, Message::OpenAbout);
    assert!(app.about_open());
    assert!(!app.help_menu_open());
    send(&mut app, Message::CloseAbout);
    assert!(!app.about_open());
    assert!(!app.always_on_top());
}

#[test]
fn ayuda_contextual_conserva_la_herramienta_de_fondo() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    assert!(app.units_open());
    send(&mut app, Message::OpenHelp(HelpTopic::Units));
    assert!(app.help_open());
    assert_eq!(app.help_topic(), Some(HelpTopic::Units));
    assert!(app.units_open());
    send(&mut app, Message::CloseHelp);
    assert!(!app.help_open());
    assert!(app.units_open());
    send(&mut app, Message::UnitsClose);

    send(&mut app, Message::OpenColumnOfNumbers);
    send(&mut app, Message::OpenHelp(HelpTopic::Column));
    assert_eq!(app.help_topic(), Some(HelpTopic::Column));
    assert!(app.column_open());
    send(&mut app, Message::CloseHelp);
    assert!(app.column_open());
    send(&mut app, Message::ColumnClose);

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Language));
    assert_eq!(app.settings_tab(), Some(SettingsTab::Language));
    send(&mut app, Message::OpenHelp(HelpTopic::Settings));
    assert_eq!(app.help_topic(), Some(HelpTopic::Settings));
    assert!(app.settings_open());
    send(&mut app, Message::ToggleHelp);
    assert_eq!(
        app.help_topic(),
        Some(HelpTopic::Shortcuts),
        "F1 de la ventana principal abre su propia ayuda sin cerrar la de Configuración"
    );
    assert!(app.settings_open());
    send(&mut app, Message::SettingsCancel);
}

#[test]
fn eventos_de_ventana_no_cierran_los_menus() {
    let mut app = App::new();
    for (open, close, is_open) in [
        (
            Message::ToggleToolsMenu,
            Message::ToggleToolsMenu,
            App::tools_menu_open as fn(&App) -> bool,
        ),
        (
            Message::ToggleOptionsMenu,
            Message::ToggleOptionsMenu,
            App::options_menu_open as fn(&App) -> bool,
        ),
        (
            Message::ToggleFileMenu,
            Message::ToggleFileMenu,
            App::file_menu_open as fn(&App) -> bool,
        ),
        (
            Message::ToggleEditMenu,
            Message::ToggleEditMenu,
            App::edit_menu_open as fn(&App) -> bool,
        ),
        (
            Message::ToggleHelpMenu,
            Message::ToggleHelpMenu,
            App::help_menu_open as fn(&App) -> bool,
        ),
    ] {
        send(&mut app, open);
        assert!(is_open(&app));
        send(&mut app, Message::WindowReady);
        send(&mut app, Message::WindowHandleReady(1));
        send(&mut app, Message::EditorBarHover(true));
        send(&mut app, Message::EditorBarHover(false));
        assert!(
            is_open(&app),
            "un evento de sistema no debe cerrar el menú recién abierto"
        );
        send(&mut app, close);
        assert!(!is_open(&app));
    }

    send(&mut app, Message::ToggleDigitsMenu);
    send(&mut app, Message::WindowReady);
    assert!(app.digits_menu_open());
    send(&mut app, Message::ToggleDigitsMenu);
}

#[test]
fn abrir_un_menu_cierra_ayuda_y_decimales() {
    let mut app = App::new();
    send(&mut app, Message::Insert("Pi"));
    send(&mut app, Message::ToggleHelpMenu);
    assert!(app.help_menu_open());
    send(&mut app, Message::ToggleToolsMenu);
    assert!(app.tools_menu_open());
    assert!(!app.help_menu_open());

    send(&mut app, Message::ToggleDigitsMenu);
    assert!(app.digits_menu_open());
    assert!(!app.tools_menu_open());
    send(&mut app, Message::ToggleHelpMenu);
    assert!(app.help_menu_open());
    assert!(!app.digits_menu_open());

    send(&mut app, Message::ToggleFileMenu);
    assert!(app.file_menu_open());
    assert!(!app.help_menu_open());
    send(&mut app, Message::ToggleOptionsMenu);
    assert!(app.options_menu_open());
    assert!(!app.file_menu_open());
}

#[test]
fn menus_se_operan_con_flechas_enter_escape_y_alt() {
    let mut app = App::new();
    // Alt+letra abre el menú y deja resaltada su primera acción.
    press(&mut app, Key::Character("o".into()), Modifiers::ALT);
    assert!(app.options_menu_open());
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert!(app.always_on_top());
    assert!(!app.options_menu_open());

    press(&mut app, Key::Character("f".into()), Modifiers::ALT);
    assert!(app.file_menu_open());
    press(&mut app, Key::Character("t".into()), Modifiers::ALT);
    assert!(app.tools_menu_open());
    assert!(!app.file_menu_open());
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert!(app.column_open());
    assert!(!app.tools_menu_open());
    send(&mut app, Message::ColumnClose);

    send(&mut app, Message::ToggleEditMenu);
    for _ in 0..4 {
        press(&mut app, Key::Named(Named::ArrowUp), Modifiers::empty());
    }
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(app.base(), OutputBase::Hexadecimal);
    assert!(!app.edit_menu_open());

    send(&mut app, Message::ToggleDigitsMenu);
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert_eq!(app.digits(), rhex_core::DigitFormat::Fixed(0));
    assert!(!app.digits_menu_open());

    send(&mut app, Message::ToggleFileMenu);
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::Escape), Modifiers::empty());
    assert!(!app.file_menu_open());
}

#[test]
fn el_menu_superior_se_cambia_con_las_flechas_horizontales() {
    let mut app = App::new();
    press(&mut app, Key::Character("t".into()), Modifiers::ALT);
    assert!(app.tools_menu_open());
    press(&mut app, Key::Named(Named::ArrowRight), Modifiers::empty());
    assert!(app.options_menu_open());
    assert!(!app.tools_menu_open());
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Named(Named::Enter), Modifiers::empty());
    assert!(app.always_on_top());

    press(&mut app, Key::Character("h".into()), Modifiers::ALT);
    assert!(app.help_menu_open());
    press(&mut app, Key::Named(Named::ArrowRight), Modifiers::empty());
    assert!(app.file_menu_open());
    assert!(!app.help_menu_open());
    press(&mut app, Key::Named(Named::ArrowLeft), Modifiers::empty());
    assert!(app.help_menu_open());
    assert!(!app.file_menu_open());
    press(&mut app, Key::Named(Named::Escape), Modifiers::empty());
    assert!(!app.help_menu_open());
}

#[test]
fn el_puntero_y_el_teclado_comparten_la_accion_resaltada() {
    let mut app = App::new();
    send(&mut app, Message::ToggleOptionsMenu);
    // Sin resaltado inicial, Move(1) selecciona la primera acción.
    send(&mut app, Message::MenuMove(1));
    send(&mut app, Message::MenuHover(1));
    send(&mut app, Message::MenuConfirm);
    assert!(app.always_on_top());
    assert!(!app.options_menu_open());

    // Un índice fuera de rango no selecciona ni ejecuta nada.
    send(&mut app, Message::ToggleFileMenu);
    send(&mut app, Message::MenuHover(99));
    send(&mut app, Message::MenuConfirm);
    assert!(app.file_menu_open());
    send(&mut app, Message::MenuCancel);
    assert!(!app.file_menu_open());
}

#[test]
fn alt_repite_el_mismo_menu_para_cerrarlo_y_el_cambio_de_menu_no_ejecuta() {
    let mut app = App::new();
    press(&mut app, Key::Character("e".into()), Modifiers::ALT);
    assert!(app.edit_menu_open());
    // Al cambiar de menú se resalta la primera acción del destino, nunca se
    // confirma la del menú anterior.
    press(&mut app, Key::Named(Named::ArrowDown), Modifiers::empty());
    press(&mut app, Key::Character("t".into()), Modifiers::ALT);
    assert!(app.tools_menu_open());
    assert!(!app.edit_menu_open());
    assert!(!app.units_open());
    press(&mut app, Key::Character("t".into()), Modifiers::ALT);
    assert!(!app.tools_menu_open());

    // Las herramientas solo recorren sus dos acciones disponibles: el
    // conversor de divisas deshabilitado no es una estación de navegación.
    send(&mut app, Message::ToggleToolsMenu);
    send(&mut app, Message::MenuMove(1));
    send(&mut app, Message::MenuMove(1));
    send(&mut app, Message::MenuConfirm);
    assert!(app.column_open());
    assert!(!app.units_open());
    send(&mut app, Message::ColumnClose);
}

#[test]
fn menu_cancel_cierra_tambien_el_selector_de_decimales() {
    let mut app = App::new();
    send(&mut app, Message::ToggleDigitsMenu);
    send(&mut app, Message::MenuHover(3));
    send(&mut app, Message::MenuConfirm);
    assert_eq!(app.digits(), rhex_core::DigitFormat::Fixed(2));
    send(&mut app, Message::ToggleDigitsMenu);
    send(&mut app, Message::MenuCancel);
    assert!(!app.digits_menu_open());
}
