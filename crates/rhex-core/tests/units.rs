//! Regresión del conversor contra las mediciones del oráculo.

use rhex_core::{categories, format_conversion_lines, parse_amount};

const CATEGORIAS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/oraculo/unidades-categorias.json"
));
const MEDICIONES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/oraculo/unidades-mediciones-1.json"
));
const INTERACCION: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/oraculo/unidades-interaccion.json"
));

fn category_index(name: &str) -> usize {
    categories()
        .iter()
        .position(|category| category.name == name)
        .unwrap_or_else(|| panic!("categoría no encontrada: {name}"))
}

fn unit_index(category: usize, label: &str) -> usize {
    categories()[category]
        .units()
        .iter()
        .position(|unit| unit.label == label)
        .unwrap_or_else(|| panic!("unidad no encontrada: {label}"))
}

#[test]
fn catalogo_coincide_con_el_json_del_oraculo() {
    let expected: serde_json::Value = serde_json::from_str(CATEGORIAS).unwrap();
    let expected = expected.as_array().unwrap();
    assert_eq!(categories().len(), expected.len());
    let mut total = 0usize;
    for (actual, wanted) in categories().iter().zip(expected) {
        assert_eq!(actual.name, wanted["category"].as_str().unwrap());
        let labels: Vec<&str> = wanted["left"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        let actual_labels: Vec<&str> = actual.units().iter().map(|unit| unit.label).collect();
        assert_eq!(actual_labels, labels, "categoría {}", actual.name);
        total += actual.units().len();
    }
    assert_eq!(total, 169);
}

#[test]
fn las_310_cadenas_de_las_mediciones_coinciden() {
    let measurements: serde_json::Value = serde_json::from_str(MEDICIONES).unwrap();
    let measurements = measurements.as_array().unwrap();
    assert_eq!(measurements.len(), 155);
    let mut strings = 0usize;
    for measurement in measurements {
        let category = category_index(measurement["category"].as_str().unwrap());
        let left = unit_index(category, measurement["left"].as_str().unwrap());
        let right = unit_index(category, measurement["right"].as_str().unwrap());
        let amount = measurement["amount"].as_str().unwrap();
        let results = measurement["results"].as_array().unwrap();
        let lines = format_conversion_lines(category, left, right, amount);
        // results[0] es derecha→izquierda (línea inferior);
        // results[1] es izquierda→derecha (línea superior).
        assert_eq!(
            lines.top,
            results[1].as_str().unwrap(),
            "{} {} -> {}",
            measurement["category"],
            measurement["left"],
            measurement["right"]
        );
        assert_eq!(
            lines.bottom,
            results[0].as_str().unwrap(),
            "{} {} <- {}",
            measurement["category"],
            measurement["left"],
            measurement["right"]
        );
        strings += 2;
    }
    assert_eq!(strings, 310);
}

#[test]
fn magnitudes_y_temperaturas_interactivas_coinciden() {
    let interaction: serde_json::Value = serde_json::from_str(INTERACCION).unwrap();
    let length = category_index("length");
    let metre = unit_index(length, "metre [m]");
    let inch = unit_index(length, "inch [in.]");
    let amount_tests = interaction["amountTests"].as_array().unwrap();
    assert_eq!(amount_tests.len(), 8);
    for test in amount_tests {
        let typed = test["typed"].as_str().unwrap();
        let results = test["results"].as_array().unwrap();
        let lines = format_conversion_lines(length, metre, inch, typed);
        // La accesibilidad lista primero la línea inferior.
        assert_eq!(lines.top, results[1].as_str().unwrap(), "magnitud {typed}");
        assert_eq!(
            lines.bottom,
            results[0].as_str().unwrap(),
            "magnitud {typed}"
        );
    }

    let temperature = category_index("temperature");
    let celsius = unit_index(temperature, "Celsjusz [C]");
    let fahrenheit = unit_index(temperature, "Fahrenheit [F]");
    let temp_tests = interaction["tempTests"].as_array().unwrap();
    assert_eq!(temp_tests.len(), 5);
    for test in temp_tests {
        let typed = test["typed"].as_str().unwrap();
        let results = test["results"].as_array().unwrap();
        let lines = format_conversion_lines(temperature, celsius, fahrenheit, typed);
        assert_eq!(
            lines.top,
            results[1].as_str().unwrap(),
            "temperatura {typed}"
        );
        assert_eq!(
            lines.bottom,
            results[0].as_str().unwrap(),
            "temperatura {typed}"
        );
    }

    assert!(parse_amount("1,5").is_none());
    assert!(parse_amount("abc").is_none());
}
