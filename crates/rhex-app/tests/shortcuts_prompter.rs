//! Corrección de grafía, atajos de estado y prompter con usuarios.

use rhex_app::{App, Message, UserData, UserFunction, UserVariable};
use rhex_core::{AngleUnit, Extended, OutputBase};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn user_data() -> UserData {
    UserData {
        functions: vec![UserFunction {
            name: "ZzTest123".to_owned(),
            parameters: vec!["x".to_owned()],
            formula: "x+1".to_owned(),
            author: "unknown".to_owned(),
            description: String::new(),
        }],
        variables: vec![UserVariable {
            name: "zz_var_prueba".to_owned(),
            value: Extended::from_decimal("2.5").unwrap(),
            value_text: "2.5".to_owned(),
        }],
    }
}

#[test]
fn improve_expression_corrige_nombres_conocidos_y_se_puede_deshacer() {
    let mut app = App::new();
    app.restore_user_data(user_data());
    send(
        &mut app,
        Message::Insert("2+sin(30)+pi+ZZTEST123(1)+zz_var_prueba"),
    );
    let before = app
        .result_text()
        .expect("expresión válida antes de mejorar")
        .to_owned();
    assert_eq!(app.expression(), "2+sin(30)+pi+ZZTEST123(1)+zz_var_prueba");
    send(&mut app, Message::ImproveExpression);
    assert_eq!(app.expression(), "2+Sin(30)+Pi+ZzTest123(1)+zz_var_prueba");
    assert_eq!(app.result_text(), Some(before.as_str()));
    send(&mut app, Message::Undo);
    assert_eq!(app.expression(), "2+sin(30)+pi+ZZTEST123(1)+zz_var_prueba");

    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("sin(30)+FOO"));
    send(&mut app, Message::ImproveExpression);
    assert_eq!(app.expression(), "Sin(30)+FOO");
    assert_eq!(app.error_text(), Some("Nombre desconocido."));
    send(&mut app, Message::ImproveExpression);
    assert_eq!(app.expression(), "Sin(30)+FOO");
}

#[test]
fn atajos_de_base_angulo_y_calculadora_anterior() {
    let mut app = App::new();
    assert_eq!(app.base(), OutputBase::Decimal);
    send(&mut app, Message::CycleNumeralSystem);
    assert_eq!(app.base(), OutputBase::Hexadecimal);
    send(&mut app, Message::CycleNumeralSystem);
    assert_eq!(app.base(), OutputBase::Binary);
    send(&mut app, Message::CycleNumeralSystem);
    assert_eq!(app.base(), OutputBase::Octal);
    send(&mut app, Message::CycleNumeralSystem);
    assert_eq!(app.base(), OutputBase::Decimal);

    assert_eq!(app.angle(), AngleUnit::Degrees);
    send(&mut app, Message::CycleAngle);
    assert_eq!(app.angle(), AngleUnit::Radians);
    send(&mut app, Message::CycleAngle);
    assert_eq!(app.angle(), AngleUnit::Gradians);
    send(&mut app, Message::CycleAngle);
    assert_eq!(app.angle(), AngleUnit::Degrees);

    assert_eq!(app.active(), 0);
    send(&mut app, Message::CycleCalculatorBack);
    assert_eq!(app.active(), 2);
    send(&mut app, Message::CycleCalculatorBack);
    assert_eq!(app.active(), 1);
    send(&mut app, Message::CycleCalculator);
    assert_eq!(app.active(), 2);
    send(&mut app, Message::CycleCalculator);
    assert_eq!(app.active(), 0);
}

#[test]
fn prompter_incorpora_funcion_y_variable_de_usuario() {
    let mut app = App::new();
    app.restore_user_data(user_data());

    send(&mut app, Message::Insert("2+zztest"));
    send(&mut app, Message::OpenPrompter);
    assert_eq!(app.expression(), "2+ZzTest123");
    send(&mut app, Message::PrompterConfirm);
    assert_eq!(app.expression(), "2+ZzTest123");
    send(&mut app, Message::Insert("(41)"));
    assert_eq!(app.expression(), "2+ZzTest123(41)");
    assert_eq!(app.result_text(), Some("44"));

    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("zz_var"));
    send(&mut app, Message::OpenPrompter);
    assert_eq!(app.expression(), "zz_var_prueba");
    assert_eq!(app.result_text(), Some("2.5"));
    send(&mut app, Message::PrompterConfirm);
    assert_eq!(app.expression(), "zz_var_prueba");
    assert_eq!(app.result_text(), Some("2.5"));

    send(&mut app, Message::Clear);
    send(&mut app, Message::Insert("zztest"));
    send(&mut app, Message::OpenPrompter);
    send(&mut app, Message::PrompterCancel);
    assert_eq!(app.expression(), "zztest");
}
