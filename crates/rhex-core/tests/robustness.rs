//! Robustez del núcleo ante entradas arbitrarias o truncadas.
//!
//! No contrasta valores con el original: garantiza que el texto inválido no
//! provoca pánicos ni salidas no controladas en el evaluador y el conversor.

use rhex_core::{
    categories, evaluate_text, format_conversion_lines, parse_amount, ErrorKind, EvalSettings,
    Session,
};

#[test]
fn entradas_arbitrarias_no_producen_panico_en_el_evaluador() {
    let settings = EvalSettings::default();
    let alphabet: Vec<char> = "0123456789+-*/^%!<>=;(),.eExSinRootPiAbs \t\nñΩ"
        .chars()
        .collect();
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for iteration in 0..3000usize {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let length = usize::try_from(state % 32).expect("la longitud cabe en usize");
        let mut text = String::new();
        for _ in 0..length {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let index = usize::try_from(
                (state >> 32) % u64::try_from(alphabet.len()).expect("alfabeto no vacío"),
            )
            .expect("índice cabe en usize");
            text.push(alphabet[index]);
        }
        let result = evaluate_text(&text, &settings);
        if let Ok(value) = result {
            assert!(
                !value.is_empty(),
                "iteración {iteration}: un resultado válido no puede quedar vacío ({text:?})"
            );
        }
    }

    for truncated in [
        "(",
        "((((((((((((((((((((((((((((((((",
        "Sin(",
        "Sin(,)",
        "Root(;",
        "1+",
        "+1",
        "1..2",
        ".e",
        "1e",
        "1e999999",
        "1^",
        "!!",
        "%)",
        "If(1;2;)",
        "If(1;;3)",
    ] {
        let _ = evaluate_text(truncated, &settings);
    }
}

#[test]
fn conversor_y_magnitudes_arbitrarias_no_producen_panico() {
    let alphabet: Vec<char> = "0123456789+-.,eEñΩ \t\n".chars().collect();
    let mut state: u64 = 0xD1B5_4A32_D192_ED03;
    let last_category = categories().len().saturating_sub(1);
    for _ in 0..2000 {
        state = state
            .wrapping_mul(2_862_933_555_777_941_757)
            .wrapping_add(3_037_000_493);
        let length = usize::try_from(state % 24).expect("la longitud cabe en usize");
        let mut text = String::new();
        for _ in 0..length {
            state = state
                .wrapping_mul(2_862_933_555_777_941_757)
                .wrapping_add(3_037_000_493);
            let index = usize::try_from(
                (state >> 32) % u64::try_from(alphabet.len()).expect("alfabeto no vacío"),
            )
            .expect("índice cabe en usize");
            text.push(alphabet[index]);
        }
        let _ = parse_amount(&text);
        let category =
            usize::try_from(state % u64::try_from(last_category + 1).expect("categorías"))
                .expect("índice cabe en usize");
        let left = usize::try_from((state >> 16) % 170).expect("índice cabe en usize");
        let right = usize::try_from((state >> 24) % 170).expect("índice cabe en usize");
        let lines = format_conversion_lines(category, left, right, &text);
        assert!(
            !lines.top.is_empty() && !lines.bottom.is_empty(),
            "las líneas siempre tienen contenido o puntos suspensivos"
        );
        assert_eq!(
            lines.top.is_empty(),
            lines.bottom.is_empty(),
            "ambas líneas deben estar vacías o pobladas a la vez"
        );
    }
}

#[test]
fn anidamiento_profundo_y_cadenas_largas_devuelven_error_sin_caerse() {
    let settings = EvalSettings::default();
    let cases = [
        format!("{}1{}", "(".repeat(1000), ")".repeat(1000)),
        format!("{}1{}", "Abs(".repeat(1000), ")".repeat(1000)),
        std::iter::repeat_n("1", 5000).collect::<Vec<_>>().join("+"),
        std::iter::repeat_n("1", 5000).collect::<Vec<_>>().join("*"),
    ];
    for text in cases {
        let error = evaluate_text(&text, &settings).expect_err("debe rechazarse por complejidad");
        assert_eq!(error.kind(), ErrorKind::RecursionLimit);
    }
}

#[test]
fn las_expresiones_largas_pero_razonables_siguen_funcionando() {
    let settings = EvalSettings::default();
    let sum = std::iter::repeat_n("1", 120).collect::<Vec<_>>().join("+");
    assert_eq!(evaluate_text(&sum, &settings).unwrap(), "120");
    let nested = format!("{}1{}", "(".repeat(60), ")".repeat(60));
    assert_eq!(evaluate_text(&nested, &settings).unwrap(), "1");
}

#[test]
fn una_funcion_de_usuario_no_desborda_la_pila_al_anidarse() {
    let mut session = Session::new();
    // Cien sumandos dentro del cuerpo: cabe en el límite de nodos del parser,
    // pero el anidamiento de llamadas debe cortarse antes de agotar la pila.
    let body = format!("{}F(x)", "x+".repeat(100));
    session
        .define_function("F", &["x"], &body)
        .expect("la fórmula cabe en los límites del parser");
    let error = session
        .evaluate("F(1)")
        .expect_err("la recursión debe cortarse");
    assert_eq!(error.kind(), ErrorKind::RecursionLimit);
}
