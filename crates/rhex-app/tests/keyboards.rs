//! Personalización local de los cinco conjuntos de teclado.

use rhex_app::keyboard::{default_keyboards, load_keyboards, load_keyboards_with_active, KeySlot};
use rhex_app::{App, Message, SettingsTab};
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
fn borrador_cancelar_guardar_y_tecla_funcional() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    assert_eq!(app.settings_tab(), Some(SettingsTab::General));
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    assert_eq!(app.settings_tab(), Some(SettingsTab::Keyboard));
    assert_eq!(app.settings_keyboard_set(), Some(0));

    send(&mut app, Message::KeyboardSelectInventory(KeySlot::Abs));
    send(&mut app, Message::KeyboardClickSlot(15));
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[15],
        Some(KeySlot::Abs)
    );
    assert_eq!(app.keyboards()[0].slots[15], Some(KeySlot::Exp));
    send(&mut app, Message::SettingsCancel);
    assert_eq!(app.keyboards()[0].slots[15], Some(KeySlot::Exp));

    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    send(&mut app, Message::KeyboardSelectInventory(KeySlot::Abs));
    send(&mut app, Message::KeyboardClickSlot(15));
    send(&mut app, Message::SettingsSave);
    assert!(app.settings_open());
    assert_eq!(app.keyboards()[0].slots[15], Some(KeySlot::Abs));
    send(&mut app, Message::SettingsCancel);
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(15));
    assert_eq!(app.expression(), "Abs(");

    send(&mut app, Message::Clear);
    assert_eq!(app.keyboards()[0].slots[16], Some(KeySlot::LogN));
    send(&mut app, Message::KeypadSlot(16));
    assert_eq!(app.expression(), "LogN(");

    // El resto de conjuntos sigue accesible y el conjunto 4 vacío no inserta.
    send(&mut app, Message::Clear);
    send(&mut app, Message::SelectKeyboardSet(3));
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), "");
}

#[test]
fn cambiar_conjunto_vaciar_y_restablecer_todos() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    send(&mut app, Message::KeyboardConfigureSet(3));
    assert_eq!(app.settings_keyboard_set(), Some(3));
    send(&mut app, Message::KeyboardSelectInventory(KeySlot::Euler));
    send(&mut app, Message::KeyboardClickSlot(0));
    assert_eq!(
        app.settings_keyboards().unwrap()[3].slots[0],
        Some(KeySlot::Euler)
    );
    send(&mut app, Message::SettingsOk);
    assert_eq!(app.keyboards()[3].slots[0], Some(KeySlot::Euler));
    send(&mut app, Message::SelectKeyboardSet(3));
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), "Euler");

    // Vaciar una posición seleccionada.
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    send(&mut app, Message::KeyboardConfigureSet(0));
    send(&mut app, Message::KeyboardClickSlot(0));
    send(&mut app, Message::KeyboardClearSlot);
    assert_eq!(app.settings_keyboards().unwrap()[0].slots[0], None);
    send(&mut app, Message::KeyboardResetAll);
    assert_eq!(app.settings_keyboards().unwrap(), &default_keyboards());
    assert_eq!(app.settings_keyboard_set(), Some(0));
    send(&mut app, Message::SettingsSave);
    assert_eq!(app.keyboards(), &default_keyboards());
}

#[test]
fn persistencia_propia_y_restauracion() {
    let path = temporary_path("teclados");
    let mut app = App::new();
    app.set_keyboards_path(Some(path.clone()));
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    send(&mut app, Message::KeyboardSelectInventory(KeySlot::Abs));
    send(&mut app, Message::KeyboardClickSlot(15));
    send(&mut app, Message::SettingsSave);

    let loaded = load_keyboards(&path).unwrap().unwrap();
    assert_eq!(loaded, *app.keyboards());
    assert_eq!(loaded[0].slots[15], Some(KeySlot::Abs));

    let mut reopened = App::new();
    reopened.restore_keyboards(loaded);
    assert_eq!(reopened.keyboards()[0].slots[15], Some(KeySlot::Abs));
    send(&mut reopened, Message::KeypadSlot(15));
    assert_eq!(reopened.expression(), "Abs(");
    send(&mut reopened, Message::Clear);
    send(&mut reopened, Message::Insert("Abs(2)+Exp(0)"));
    assert_eq!(reopened.result_text(), Some("3"));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn arrastrar_asigna_y_cancelar_no_cambia_la_asignacion() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));

    send(&mut app, Message::KeyboardDragStart(KeySlot::ACos));
    send(&mut app, Message::KeyboardDropSlot(15));
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[15],
        Some(KeySlot::ACos)
    );

    send(&mut app, Message::KeyboardDragStart(KeySlot::Euler));
    send(&mut app, Message::KeyboardDragCancel);
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[15],
        Some(KeySlot::ACos)
    );

    // El flujo de seleccionar y pulsar sigue funcionando tras el arrastre.
    send(&mut app, Message::KeyboardSelectInventory(KeySlot::Abs));
    send(&mut app, Message::KeyboardClickSlot(16));
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[16],
        Some(KeySlot::Abs)
    );
    assert_eq!(app.keyboards()[0].slots[15], Some(KeySlot::Exp));
}

#[test]
fn arrastrar_una_tecla_asignada_a_otra_posicion_las_intercambia() {
    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    let original = app.settings_keyboards().unwrap()[0].slots;

    // Pulsar una tecla asignada arma su arrastre; soltar en otra la intercambia.
    send(&mut app, Message::KeyboardClickSlot(0));
    send(&mut app, Message::KeyboardDropSlot(1));
    let swapped = app.settings_keyboards().unwrap()[0].slots;
    assert_eq!(swapped[0], original[1]);
    assert_eq!(swapped[1], original[0]);
    assert_ne!(swapped[0], swapped[1]);

    // Soltar sobre la misma posición no es un intercambio ni un cambio.
    send(&mut app, Message::KeyboardClickSlot(1));
    send(&mut app, Message::KeyboardDropSlot(1));
    assert_eq!(app.settings_keyboards().unwrap()[0].slots, swapped);

    // Tras guardar, la botonera real usa el intercambio.
    send(&mut app, Message::SettingsSave);
    assert_eq!(app.keyboards()[0].slots[0], original[1]);
    send(&mut app, Message::SettingsCancel);
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), original[1].unwrap().insertion());
}

#[test]
fn el_arrastre_sigue_al_puntero_y_se_limpia_al_cancelar() {
    use iced::Point;

    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));

    // Movimiento sin arrastre: solo recuerda dónde está el puntero.
    send(&mut app, Message::KeyboardDragMove(Point::new(120.0, 80.0)));
    assert_eq!(app.settings_keyboard_dragging(), None);
    assert_eq!(
        app.settings_keyboard_drag_pointer(),
        Some(Point::new(120.0, 80.0))
    );

    // Pulsar un elemento arranca el arrastre sin perder el punto de partida.
    send(&mut app, Message::KeyboardDragStart(KeySlot::Abs));
    assert_eq!(app.settings_keyboard_dragging(), Some(KeySlot::Abs));
    assert_eq!(
        app.settings_keyboard_drag_pointer(),
        Some(Point::new(120.0, 80.0))
    );

    // Cada movimiento durante el arrastre actualiza la tecla flotante y no
    // interrumpe el arrastre (antes cualquier mensaje lo cancelaba).
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(250.0, 130.0)),
    );
    assert_eq!(app.settings_keyboard_dragging(), Some(KeySlot::Abs));
    assert_eq!(
        app.settings_keyboard_drag_pointer(),
        Some(Point::new(250.0, 130.0))
    );
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(300.0, 150.0)),
    );
    assert_eq!(app.settings_keyboard_dragging(), Some(KeySlot::Abs));

    // Cancelar (soltar fuera o salir del panel) apaga el arrastre y su indicador.
    send(&mut app, Message::KeyboardDragCancel);
    assert_eq!(app.settings_keyboard_dragging(), None);
    assert_eq!(app.settings_keyboard_drag_pointer(), None);

    // Soltar sobre una posición tras varios movimientos sigue asignando.
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(280.0, 140.0)),
    );
    send(&mut app, Message::KeyboardDragStart(KeySlot::ACos));
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(320.0, 160.0)),
    );
    send(&mut app, Message::KeyboardDropSlot(15));
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[15],
        Some(KeySlot::ACos)
    );
    assert_eq!(app.settings_keyboard_dragging(), None);
}

#[test]
fn arrastrar_una_tecla_asignada_conserva_el_indicador_hasta_soltar() {
    use iced::Point;

    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(240.0, 200.0)),
    );

    send(&mut app, Message::KeyboardClickSlot(0));
    assert_eq!(app.settings_keyboard_dragging(), Some(KeySlot::Add));
    assert_eq!(
        app.settings_keyboard_drag_pointer(),
        Some(Point::new(240.0, 200.0))
    );
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(260.0, 220.0)),
    );
    assert_eq!(app.settings_keyboard_dragging(), Some(KeySlot::Add));
    send(&mut app, Message::KeyboardDropSlot(1));
    assert_eq!(app.settings_keyboard_dragging(), None);
}

#[test]
fn los_avisos_de_ciclo_de_vida_de_la_ventana_no_cancelan_el_arrastre() {
    use iced::Point;

    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(200.0, 120.0)),
    );
    send(&mut app, Message::KeyboardDragStart(KeySlot::Abs));

    // La ventana puede recibir eventos de foco, tamaño o identificador
    // nativo mientras se arrastra: no son acciones del usuario.
    send(&mut app, Message::WindowReady);
    send(&mut app, Message::WindowHandleReady(1));
    assert_eq!(app.settings_keyboard_dragging(), Some(KeySlot::Abs));
    assert_eq!(
        app.settings_keyboard_drag_pointer(),
        Some(Point::new(200.0, 120.0))
    );

    send(&mut app, Message::KeyboardDropSlot(15));
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[15],
        Some(KeySlot::Abs)
    );
}

#[test]
fn mover_el_puntero_durante_el_arrastre_no_escribe_archivos() {
    use iced::Point;

    let path = temporary_path("teclados-movimiento");
    let mut app = App::new();
    app.set_keyboards_path(Some(path.clone()));
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    // Cambiar de pestaña persiste; se parte de un archivo ya existente.
    assert!(path.exists());
    std::fs::remove_file(&path).unwrap();

    send(&mut app, Message::KeyboardDragMove(Point::new(100.0, 90.0)));
    assert!(
        !path.exists(),
        "el movimiento sobre el panel no debe guardar"
    );
    // El comienzo del arrastre sí persiste (comportamiento anterior); a
    // partir de ahí solo los movimientos no deben tocar el archivo.
    send(&mut app, Message::KeyboardDragStart(KeySlot::Abs));
    std::fs::remove_file(&path).unwrap();
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(220.0, 140.0)),
    );
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(240.0, 150.0)),
    );
    assert!(!path.exists(), "el movimiento del arrastre no debe guardar");

    // Soltar sí confirma la asignación y la persiste como antes.
    send(&mut app, Message::KeyboardDropSlot(15));
    assert!(path.exists());
    assert_eq!(
        app.settings_keyboards().unwrap()[0].slots[15],
        Some(KeySlot::Abs)
    );
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn la_vista_del_arrastre_se_construye_incluso_en_los_bordes() {
    use iced::Point;

    let mut app = App::new();
    send(&mut app, Message::OpenSettings);
    send(&mut app, Message::SettingsTab(SettingsTab::Keyboard));
    let window = app.settings_window_id().expect("ventana de configuración");
    let _ = rhex_app::view(&app, window);

    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(200.0, 160.0)),
    );
    send(&mut app, Message::KeyboardDragStart(KeySlot::CombinationsA));
    let _ = rhex_app::view(&app, window);

    // Cerca del borde inferior derecho la ficha flotante se recoloca dentro.
    send(
        &mut app,
        Message::KeyboardDragMove(Point::new(491.0, 425.0)),
    );
    let _ = rhex_app::view(&app, window);

    send(&mut app, Message::KeyboardDragCancel);
    let _ = rhex_app::view(&app, window);
}

#[test]
fn el_conjunto_activo_se_persiste_y_restaura() {
    let path = temporary_path("teclados-activo");
    let mut app = App::new();
    app.set_keyboards_path(Some(path.clone()));
    send(&mut app, Message::SelectKeyboardSet(2));
    assert_eq!(app.keyboard_set(), 2);
    send(&mut app, Message::Clear);
    send(&mut app, Message::KeypadSlot(0));
    assert_eq!(app.expression(), "Ln(");

    let config = load_keyboards_with_active(&path).unwrap().unwrap();
    assert_eq!(config.active, 2);

    let mut reopened = App::new();
    reopened.restore_keyboard_config(config);
    assert_eq!(reopened.keyboard_set(), 2);
    send(&mut reopened, Message::KeypadSlot(0));
    assert_eq!(reopened.expression(), "Ln(");
    std::fs::remove_file(&path).unwrap();
}
