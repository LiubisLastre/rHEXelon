//! Regresión contra el banco observado del oráculo.
//!
//! La fuente es `docs/oraculo/casos-verificados.tsv`, no los ejemplos de la
//! ayuda. La fila ORC-0650 no es una expresión: registra una acción de botón.

use rhex_core::{
    AngleUnit, DigitFormat, ErrorKind, ErrorPresentation, EvalSettings, Extended, OutputBase,
    Presentation, Session,
};

const CASOS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/oraculo/casos-verificados.tsv"
));

fn parse_angle(text: &str) -> AngleUnit {
    match text {
        "deg" => AngleUnit::Degrees,
        "rad" => AngleUnit::Radians,
        "grad" => AngleUnit::Gradians,
        other => panic!("modo angular inesperado: {other}"),
    }
}

fn parse_base(text: &str) -> OutputBase {
    match text {
        "dec" => OutputBase::Decimal,
        "hex" => OutputBase::Hexadecimal,
        "bin" => OutputBase::Binary,
        "oct" => OutputBase::Octal,
        other => panic!("base inesperada: {other}"),
    }
}

#[test]
fn casos_del_oraculo_coinciden() {
    let mut session = Session::new();
    session
        .define_function("OracleAddOne", &["x"], "x+1")
        .expect("función de usuario del banco");
    session
        .define_variable("oracle_x", Extended::from_decimal("2.5").unwrap())
        .expect("variable de usuario del banco");

    let mut executed = 0usize;
    let mut skipped = 0usize;
    let mut failures = Vec::new();
    for (line_number, line) in CASOS.lines().enumerate().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert!(
            fields.len() >= 8,
            "fila {} con {} campos: {line}",
            line_number + 1,
            fields.len()
        );
        let id = fields[0];
        let input = fields[1];
        let mode = fields[2];
        let base = fields[3];
        let digits = fields[4];
        let expected = fields[5];
        let dialog = fields[6];
        if input.starts_with("<insertar") {
            skipped += 1;
            continue;
        }
        executed += 1;
        let digit_format = if digits == "automática" {
            DigitFormat::Auto
        } else {
            DigitFormat::Fixed(digits.parse().expect("cifras fijas"))
        };
        let settings = EvalSettings {
            angle: parse_angle(mode),
            presentation: Presentation {
                base: parse_base(base),
                digits: digit_format,
            },
        };
        session.set_settings(settings);
        let actual = session.evaluate_text(input);
        let matches = if !expected.is_empty() {
            matches!(&actual, Ok(text) if text == expected)
        } else if !dialog.is_empty() {
            matches!(
                &actual,
                Err(error)
                    if error.presentation() == ErrorPresentation::Dialog
                        && error.kind() == ErrorKind::FloatingPointOverflow
            )
        } else {
            matches!(
                &actual,
                Err(error) if error.presentation() == ErrorPresentation::Inline
            )
        };
        if !matches {
            failures.push(format!(
                "{id} [{input}] modo={mode} base={base} cifras={digits}: esperado={expected:?} dialogo={dialog:?}; obtenido={actual:?}"
            ));
        }
    }

    assert_eq!(skipped, 1, "solo la fila de acción de botón debe omitirse");
    assert_eq!(executed, 657, "el banco debe ejecutar 657 expresiones");
    if !failures.is_empty() {
        let shown = failures
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        panic!(
            "{} de {} expresiones no coinciden (se muestran hasta 40):\n{shown}",
            failures.len(),
            executed
        );
    }
}
