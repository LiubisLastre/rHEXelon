//! Contrato público del núcleo y bordes no incluidos en la matriz del oráculo.

use rhex_core::{
    builtin_constant_value, builtin_constants, builtin_functions, evaluate, evaluate_text,
    AngleUnit, DigitFormat, ErrorKind, ErrorPresentation, EvalSettings, Extended, OutputBase,
    Presentation, Session,
};

fn degrees() -> EvalSettings {
    EvalSettings::default()
}

#[test]
fn el_catalogo_expone_41_funciones_y_8_constantes_unicas() {
    let functions = builtin_functions();
    let constants = builtin_constants();
    assert_eq!(functions.len(), 41);
    assert_eq!(constants.len(), 8);
    for (index, function) in functions.iter().enumerate() {
        assert!(!function.name.is_empty(), "función sin nombre en {index}");
        assert!(
            functions[..index]
                .iter()
                .all(|other| !other.name.eq_ignore_ascii_case(function.name)),
            "función duplicada: {}",
            function.name
        );
        assert!(function.min_args >= 1);
        assert!(function.max_args.is_none_or(|max| max >= function.min_args));
    }
    for (index, constant) in constants.iter().enumerate() {
        assert!(
            constants[..index]
                .iter()
                .all(|other| !other.eq_ignore_ascii_case(constant)),
            "constante duplicada: {constant}"
        );
        assert!(builtin_constant_value(constant).is_some());
        assert!(builtin_constant_value(&constant.to_ascii_lowercase()).is_some());
    }
    assert!(builtin_constant_value("no_existe").is_none());
    assert_eq!(builtin_functions()[0].name, "Abs");
    assert_eq!(builtin_functions()[40].name, "BitRight");
}

#[test]
fn errores_distinguen_linea_y_dialogo_modal() {
    let settings = degrees();
    let modal = evaluate("Exp(11357)", &settings).unwrap_err();
    assert_eq!(modal.kind(), ErrorKind::FloatingPointOverflow);
    assert_eq!(modal.presentation(), ErrorPresentation::Dialog);

    let power = evaluate("10^4933", &settings).unwrap_err();
    assert_eq!(power.kind(), ErrorKind::ArithmeticOverflow);
    assert_eq!(power.presentation(), ErrorPresentation::Inline);

    let division = evaluate("2/0", &settings).unwrap_err();
    assert_eq!(division.kind(), ErrorKind::DivisionByZero);
    assert_eq!(division.presentation(), ErrorPresentation::Inline);

    let domain = evaluate("Root(-8;2)", &settings).unwrap_err();
    assert_eq!(domain.kind(), ErrorKind::Domain);
    assert_eq!(domain.presentation(), ErrorPresentation::Inline);

    let incomplete = evaluate("1+", &settings).unwrap_err();
    assert_eq!(incomplete.kind(), ErrorKind::IncompleteExpression);

    let empty = evaluate(" \t ", &settings).unwrap_err();
    assert_eq!(empty.kind(), ErrorKind::EmptyExpression);

    let missing_call = evaluate("Sin", &settings).unwrap_err();
    assert_eq!(missing_call.kind(), ErrorKind::IncompleteExpression);
    assert_eq!(
        evaluate("Sin()", &settings).unwrap_err().kind(),
        ErrorKind::WrongArity
    );
    assert_eq!(
        evaluate("foo", &settings).unwrap_err().kind(),
        ErrorKind::UnknownName
    );

    // Un cuadrado intermedio que desborda no puede dejar el resultado en 1.
    let intermediate_overflow = evaluate("1e3000^4", &settings).unwrap_err();
    assert_eq!(intermediate_overflow.kind(), ErrorKind::ArithmeticOverflow);
    assert_eq!(evaluate_text("1e3000^-4", &settings).unwrap(), "0");
}

#[test]
fn extended_conserva_el_residuo_y_los_limites_observados() {
    let settings = degrees();
    let residual = evaluate("Root(2)^2-2", &settings).unwrap();
    assert_eq!(residual.parts(), (true, -63, 1u64 << 63));
    assert_eq!(
        evaluate_text("Root(2)^2-2", &settings).unwrap(),
        "-1.0842021724855E-19"
    );
    assert_eq!(evaluate_text("Exp(Ln(2))-2", &settings).unwrap(), "0");
    assert_eq!(
        evaluate_text("Exp(11356)", &settings).unwrap(),
        "7.04914579998567E4931"
    );
    assert_eq!(evaluate_text("10^4932", &settings).unwrap(), "1E4932");

    let max = Extended::from_decimal("1.189731495357231765021263853030970205169e4932").unwrap();
    assert_eq!(max, Extended::MAX);
    assert_eq!(max.parts(), (false, 16_383, u64::MAX));
    assert!(Extended::from_decimal("1.1897314953572318e4932").is_err());

    let min_normal =
        Extended::from_decimal("3.362103143112093506262677817321752603e-4932").unwrap();
    assert_eq!(min_normal, Extended::MIN_POSITIVE_NORMAL);
    assert!(Extended::from_decimal("1e-4932").unwrap().is_subnormal());

    assert_eq!(Extended::from_i64(i64::MIN).to_i64_exact(), Some(i64::MIN));
    assert_eq!(Extended::from_u64(u64::MAX).to_i64_exact(), None);
    assert_eq!(Extended::from_u64(u64::MAX).to_u64_exact(), Some(u64::MAX));

    for malformed in ["", "+1", "-", ".", "1.", "1,", "1e", "abc", "1.2.3", "1e+"] {
        assert_eq!(
            Extended::from_decimal(malformed).unwrap_err().kind(),
            ErrorKind::Syntax,
            "{malformed:?}"
        );
    }
    assert_eq!(
        Extended::from_decimal(".5").unwrap(),
        Extended::ONE.div(Extended::from_i64(2))
    );
    assert_eq!(
        Extended::from_decimal(",5").unwrap(),
        Extended::ONE.div(Extended::from_i64(2))
    );
}

#[test]
fn decimales_y_presentacion_respetan_los_umbrales() {
    let auto = Presentation::default();
    let six = Presentation {
        base: OutputBase::Decimal,
        digits: DigitFormat::Fixed(6),
    };
    let settings = EvalSettings {
        angle: AngleUnit::Degrees,
        presentation: auto,
    };
    assert_eq!(
        evaluate_text("10^14", &settings).unwrap(),
        "100`000`000`000`000"
    );
    assert_eq!(evaluate_text("10^15", &settings).unwrap(), "1E15");
    assert_eq!(evaluate_text("0.0001", &settings).unwrap(), "0.0001");
    assert_eq!(evaluate_text("0.00001", &settings).unwrap(), "1E-5");
    assert_eq!(evaluate_text("-0", &settings).unwrap(), "0");

    let settings_six = EvalSettings {
        angle: AngleUnit::Degrees,
        presentation: six,
    };
    assert_eq!(evaluate_text("1/3", &settings_six).unwrap(), "0.333333");
    assert_eq!(
        evaluate_text("1/1000000", &settings_six).unwrap(),
        "1.000000E-6"
    );
    assert_eq!(
        evaluate_text("123456789", &settings_six).unwrap(),
        "123`456`789.000000"
    );

    let hex = Presentation {
        base: OutputBase::Hexadecimal,
        digits: DigitFormat::Auto,
    };
    let settings_hex = EvalSettings {
        angle: AngleUnit::Degrees,
        presentation: hex,
    };
    assert_eq!(evaluate_text("256", &settings_hex).unwrap(), "hex: 01`00");
    assert_eq!(evaluate_text("-255", &settings_hex).unwrap(), "hex: -FF");
    assert_eq!(
        evaluate_text("-2^32", &settings_hex).unwrap(),
        "hex: 01`00`00`00`00"
    );
    assert!(evaluate_text("2^50", &settings_hex).is_err());
    assert!(evaluate_text("1.5", &settings_hex).is_err());
}

#[test]
fn signo_negativo_y_comparaciones_no_confunden_ceros() {
    let settings = degrees();
    for (input, expected) in [
        ("-0==0", "1"),
        ("0==-0", "1"),
        ("-0<0", "0"),
        ("-0>0", "0"),
        ("Sign(-0)", "0"),
        ("-0!", "1"),
        ("(-0)^3", "0"),
        ("Mod(0;-4)", "0"),
    ] {
        assert_eq!(
            evaluate_text(input, &settings).unwrap(),
            expected,
            "{input}"
        );
    }
    assert_eq!(
        evaluate("1/-0", &settings).unwrap_err().kind(),
        ErrorKind::DivisionByZero
    );
}

#[test]
fn sesion_de_usuario_define_cambia_y_borra_simbolos() {
    let mut session = Session::new();
    session.define_function("ZzTest123", &["x"], "x+1").unwrap();
    assert_eq!(session.evaluate_text("zztest123(41)").unwrap(), "42");
    assert_eq!(session.evaluate_text("ZZTEST123(41)").unwrap(), "42");
    assert_eq!(
        session.evaluate("ZzTest123()").unwrap_err().kind(),
        ErrorKind::WrongArity
    );
    assert_eq!(
        session.evaluate("ZzTest123(1;2)").unwrap_err().kind(),
        ErrorKind::WrongArity
    );
    assert_eq!(
        session.evaluate("ZzTest123(1/0)").unwrap_err().kind(),
        ErrorKind::DivisionByZero
    );
    assert_eq!(
        session.evaluate("ZzTest123(x)").unwrap_err().kind(),
        ErrorKind::UnknownName
    );

    // Editar la definición afecta a la siguiente evaluación, sin caché.
    session.define_function("ZzTest123", &["x"], "x+2").unwrap();
    assert_eq!(session.evaluate_text("ZzTest123(41)").unwrap(), "43");

    session
        .define_variable("zz_var_prueba", Extended::from_decimal("2.5").unwrap())
        .unwrap();
    assert_eq!(session.evaluate_text("ZZ_VAR_PRUEBA+1").unwrap(), "3.5");
    assert_eq!(
        session.evaluate_text("ZzTest123(zz_var_prueba)").unwrap(),
        "4.5"
    );
    assert!(session.remove_variable("ZZ_VAR_PRUEBA"));
    assert!(!session.remove_variable("zz_var_prueba"));
    assert_eq!(
        session.evaluate("zz_var_prueba").unwrap_err().kind(),
        ErrorKind::UnknownName
    );
    assert!(session.remove_function("zztest123"));
    assert_eq!(
        session.evaluate("ZzTest123(41)").unwrap_err().kind(),
        ErrorKind::UnknownName
    );
}

#[test]
fn sesion_valida_nombres_formulas_y_recursion() {
    let mut session = Session::new();
    for invalid in ["", "1abc", "_abc", "con espacio", "a-b", "ábc"] {
        assert_eq!(
            session
                .define_variable(invalid, Extended::ONE)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidUserName,
            "{invalid}"
        );
    }
    assert_eq!(
        session
            .define_variable("Pi", Extended::ONE)
            .unwrap_err()
            .kind(),
        ErrorKind::DuplicateUserName
    );
    assert_eq!(
        session
            .define_function("Sin", &["x"], "x")
            .unwrap_err()
            .kind(),
        ErrorKind::DuplicateUserName
    );
    assert_eq!(
        session
            .define_function("Dup", &["x", "X"], "x")
            .unwrap_err()
            .kind(),
        ErrorKind::DuplicateUserName
    );
    assert_eq!(
        session
            .define_function("BadFormula", &["x"], "x+")
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidUserFormula
    );
    assert_eq!(
        session
            .define_function("BadParam", &["Pi"], "Pi")
            .unwrap_err()
            .kind(),
        ErrorKind::DuplicateUserName
    );
    assert!(session
        .define_function("a2345678901234567890123456789012", &[], "1")
        .is_ok());
    assert_eq!(
        session
            .define_function("a23456789012345678901234567890123", &[], "1")
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidUserName
    );
    let _ = &mut session;

    let mut recursive = Session::new();
    recursive
        .define_function("Loop", &["x"], "Loop(x)")
        .unwrap();
    assert_eq!(
        recursive.evaluate("Loop(1)").unwrap_err().kind(),
        ErrorKind::RecursionLimit
    );
}

#[test]
fn funciones_de_usuario_ven_parametros_y_globales() {
    let mut session = Session::new();
    session
        .define_variable("global_x", Extended::from_i64(10))
        .unwrap();
    session
        .define_function("AddGlobal", &["x"], "x+global_x")
        .unwrap();
    assert_eq!(session.evaluate_text("AddGlobal(5)").unwrap(), "15");

    session
        .define_function("Shadow", &["global_x"], "global_x+1")
        .unwrap();
    assert_eq!(session.evaluate_text("Shadow(5)").unwrap(), "6");
    assert_eq!(session.evaluate_text("global_x").unwrap(), "10");
}
