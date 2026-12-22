//! Integración del conversor de unidades con el estado de la ventana.

use rhex_app::{App, Message};
use rhex_core::categories;

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn category(name: &str) -> usize {
    categories()
        .iter()
        .position(|category| category.name == name)
        .unwrap()
}

fn unit(category_index: usize, starts_with: &str) -> usize {
    categories()[category_index]
        .units()
        .iter()
        .position(|unit| unit.label.starts_with(starts_with))
        .unwrap()
}

#[test]
fn abrir_conversor_y_seleccionar_categoria_y_magnitud() {
    let mut app = App::new();
    send(&mut app, Message::Insert("2+2"));
    send(&mut app, Message::ToggleToolsMenu);
    assert!(app.tools_menu_open());
    send(&mut app, Message::OpenUnitsConverter);
    assert!(app.units_open());
    assert!(!app.tools_menu_open());
    assert_eq!(app.units_state(), Some((0, 0, 0, "1")));
    assert_eq!(app.units_lines().unwrap().top, "1 radián = 1 radián");

    let length = category("length");
    send(&mut app, Message::UnitsCategory(length));
    assert_eq!(app.units_state(), Some((length, 0, 0, "1")));

    let metre = unit(length, "metre [m]");
    let inch = unit(length, "inch [in.]");
    send(&mut app, Message::UnitsSelectLeft(metre));
    send(&mut app, Message::UnitsSelectRight(inch));
    send(&mut app, Message::UnitsAmount("0.5".to_owned()));
    assert_eq!(app.units_state(), Some((length, metre, inch, "0.5")));
    let lines = app.units_lines().unwrap();
    assert_eq!(lines.top, "0.5 metro [m] = 19.6850393700787 pulgada [in.]");
    assert_eq!(lines.bottom, "0.5 pulgada [in.] = 0.0127 metro [m]");

    send(&mut app, Message::UnitsAmount("1,5".to_owned()));
    let lines = app.units_lines().unwrap();
    assert_eq!(lines.top, "...");
    assert_eq!(lines.bottom, "...");
    assert_eq!(app.expression(), "2+2");
    assert_eq!(app.result_text(), Some("4"));

    // Cambiar de categoría vuelve a las primeras unidades.
    let pressure = category("pressure");
    send(&mut app, Message::UnitsCategory(pressure));
    assert_eq!(app.units_state(), Some((pressure, 0, 0, "1,5")));
    send(&mut app, Message::UnitsCategory(99));
    assert_eq!(app.units_state(), Some((pressure, 0, 0, "1,5")));

    send(&mut app, Message::UnitsClose);
    assert!(!app.units_open());
    assert!(app.units_lines().is_none());
    assert_eq!(app.expression(), "2+2");
}

#[test]
fn temperatura_y_seleccion_directa_de_termometros() {
    let mut app = App::new();
    send(&mut app, Message::OpenUnitsConverter);
    let temperature = category("temperature");
    send(&mut app, Message::UnitsCategory(temperature));
    let celsius = unit(temperature, "Celsjusz [C]");
    let fahrenheit = unit(temperature, "Fahrenheit [F]");
    send(&mut app, Message::UnitsSelectLeft(celsius));
    send(&mut app, Message::UnitsSelectRight(fahrenheit));
    send(&mut app, Message::UnitsAmount("100".to_owned()));
    let lines = app.units_lines().unwrap();
    assert_eq!(lines.top, "100 Celsius [C] = 212 Fahrenheit [F]");
    assert_eq!(
        lines.bottom,
        "100 Fahrenheit [F] = 37.7777777777778 Celsius [C]"
    );
    send(&mut app, Message::UnitsAmount("-40".to_owned()));
    let lines = app.units_lines().unwrap();
    assert_eq!(lines.top, "-40 Celsius [C] = -40 Fahrenheit [F]");
    assert_eq!(lines.bottom, "-40 Fahrenheit [F] = -40 Celsius [C]");
}

#[test]
fn menu_herramientas_abre_y_cierra_sin_alterar_la_calculadora() {
    let mut app = App::new();
    send(&mut app, Message::ToggleToolsMenu);
    assert!(app.tools_menu_open());
    send(&mut app, Message::ToggleToolsMenu);
    assert!(!app.tools_menu_open());
    send(&mut app, Message::OpenUnitsConverter);
    assert!(app.units_open());
    // F2 abre el gestor en la ventana principal sin cerrar el conversor,
    // que ahora vive en su propia ventana independiente.
    send(&mut app, Message::OpenFunctionsManager);
    assert!(app.units_open());
    send(&mut app, Message::OpenUnitsConverter);
    assert!(app.units_open());
    assert_eq!(app.user_data().functions.len(), 0);
}
