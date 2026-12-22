//! Gestión local de funciones y variables de usuario.

use rhex_app::storage::{load_user_data, save_user_data, UserData, UserFunction, UserVariable};
use rhex_app::{
    App, FunctionField, ManagerTarget, Message, UserData as ReexportedUserData, VariableField,
};
use rhex_core::Extended;
use std::time::{SystemTime, UNIX_EPOCH};

fn send(app: &mut App, message: Message) {
    let _ = app.update(message);
}

fn create_function(app: &mut App, name: &str, parameters: &str, formula: &str) {
    send(app, Message::OpenFunctionsManager);
    send(app, Message::ManagerNew);
    send(
        app,
        Message::FunctionFormField(FunctionField::Name, name.to_owned()),
    );
    send(
        app,
        Message::FunctionFormField(FunctionField::Parameters, parameters.to_owned()),
    );
    send(
        app,
        Message::FunctionFormField(FunctionField::Formula, formula.to_owned()),
    );
    send(app, Message::FunctionFormSave);
}

fn create_variable(app: &mut App, name: &str, value: &str) {
    send(app, Message::OpenVariablesManager);
    send(app, Message::ManagerNew);
    send(
        app,
        Message::VariableFormField(VariableField::Name, name.to_owned()),
    );
    send(
        app,
        Message::VariableFormField(VariableField::Value, value.to_owned()),
    );
    send(app, Message::VariableFormSave);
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
fn el_limite_de_usuarios_es_coherente_con_el_lector() {
    let mut data = UserData::default();
    for index in 0..1_000 {
        data.variables.push(UserVariable {
            name: format!("var_{index}"),
            value: Extended::ONE,
            value_text: "1".to_owned(),
        });
    }
    data.validate().expect("mil usuarios aún son válidos");
    assert!(UserData::decode(&data.encode()).is_ok());

    let mut excess = data.clone();
    excess.variables.push(UserVariable {
        name: "var_extra".to_owned(),
        value: Extended::ONE,
        value_text: "1".to_owned(),
    });
    assert!(excess.validate().is_err());
    assert!(UserData::decode(&excess.encode()).is_err());

    let mut app = App::new();
    app.restore_user_data(data);
    send(&mut app, Message::OpenVariablesManager);
    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Name, "var_extra".to_owned()),
    );
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "2".to_owned()),
    );
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 1_000);
    app.user_data()
        .validate()
        .expect("el estado sigue siendo válido");
}

#[test]
fn alta_insercion_edicion_y_borrado_de_funcion() {
    let mut app = App::new();
    create_function(&mut app, "ZzTest123", "x", "x+1");
    assert_eq!(app.user_data().functions.len(), 1);
    let function = &app.user_data().functions[0];
    assert_eq!(function.name, "ZzTest123");
    assert_eq!(function.parameters, vec!["x"]);
    assert_eq!(function.formula, "x+1");
    assert_eq!(function.author, "unknown");

    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "ZzTest123");
    assert_eq!(app.error_text(), Some("Expresión incompleta."));
    send(&mut app, Message::Insert("(41)"));
    assert_eq!(app.expression(), "ZzTest123(41)");
    assert_eq!(app.result_text(), Some("42"));
    send(&mut app, Message::Insert("+zztest123(1)"));
    assert_eq!(app.expression(), "ZzTest123(41)+zztest123(1)");
    assert_eq!(app.result_text(), Some("44"));

    send(&mut app, Message::OpenFunctionsManager);
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::UserFunction("zztest123".to_owned())),
    );
    send(&mut app, Message::ManagerEdit);
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Name, "NoDebeCambiar".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x+2".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Author, "Tester".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Description, "Suma dos".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    let function = &app.user_data().functions[0];
    assert_eq!(function.name, "ZzTest123");
    assert_eq!(function.formula, "x+2");
    assert_eq!(function.author, "Tester");
    assert_eq!(function.description, "Suma dos");
    // La expresión existente se reevalúa sin esperar a cerrar el gestor.
    assert_eq!(app.result_text(), Some("46"));

    send(&mut app, Message::ManagerDelete);
    assert_eq!(app.user_data().functions.len(), 0);
    assert_eq!(app.result_text(), None);
    assert_eq!(app.error_text(), Some("Nombre desconocido."));
    send(&mut app, Message::ManagerClose);
}

#[test]
fn variables_alta_renombrado_valor_e_insercion() {
    let mut app = App::new();
    create_variable(&mut app, "zz_var_prueba", "2.5");
    assert_eq!(app.user_data().variables.len(), 1);
    assert_eq!(app.user_data().variables[0].name, "zz_var_prueba");
    assert_eq!(app.result_text(), None);

    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "zz_var_prueba");
    assert_eq!(app.result_text(), Some("2.5"));
    send(&mut app, Message::Insert("+ZZ_VAR_PRUEBA"));
    assert_eq!(app.result_text(), Some("5"));
    send(&mut app, Message::Clear);

    send(&mut app, Message::OpenVariablesManager);
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::UserVariable("zz_var_prueba".to_owned())),
    );
    send(&mut app, Message::ManagerEdit);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Name, "zz_var_editada".to_owned()),
    );
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "7,25".to_owned()),
    );
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 1);
    let variable = &app.user_data().variables[0];
    assert_eq!(variable.name, "zz_var_editada");
    assert_eq!(variable.value_text, "7,25");
    assert_eq!(variable.value, Extended::from_decimal("7.25").unwrap());

    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "zz_var_editada");
    assert_eq!(app.result_text(), Some("7.25"));

    send(&mut app, Message::OpenVariablesManager);
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::UserVariable("zz_var_editada".to_owned())),
    );
    send(&mut app, Message::ManagerDelete);
    assert_eq!(app.user_data().variables.len(), 0);
    assert_eq!(app.result_text(), None);
    assert_eq!(app.error_text(), Some("Nombre desconocido."));
    send(&mut app, Message::ManagerClose);
}

#[test]
fn validaciones_mantienen_el_formulario_y_no_guardan_invalidos() {
    let mut app = App::new();
    send(&mut app, Message::OpenFunctionsManager);
    send(&mut app, Message::ManagerNew);
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 0);

    // El formulario sigue abierto tras el error; se completan los campos.
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Name, "Sin".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x+1".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 0);

    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Name, "Valida".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Parameters, "x,x".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 0);

    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Parameters, "x".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x+".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 0);

    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x+1".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 1);

    // Duplicado case-insensible.
    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Name, "VALIDA".to_owned()),
    );
    send(
        &mut app,
        Message::FunctionFormField(FunctionField::Formula, "x".to_owned()),
    );
    send(&mut app, Message::FunctionFormSave);
    assert_eq!(app.user_data().functions.len(), 1);
    send(&mut app, Message::FunctionFormCancel);
    send(&mut app, Message::ManagerClose);

    send(&mut app, Message::OpenVariablesManager);
    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Name, "v".to_owned()),
    );
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "no-numero".to_owned()),
    );
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 0);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "2.5".to_owned()),
    );
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 1);

    send(&mut app, Message::ManagerNew);
    send(
        &mut app,
        Message::VariableFormField(VariableField::Name, "V".to_owned()),
    );
    send(
        &mut app,
        Message::VariableFormField(VariableField::Value, "3".to_owned()),
    );
    send(&mut app, Message::VariableFormSave);
    assert_eq!(app.user_data().variables.len(), 1);
    send(&mut app, Message::VariableFormCancel);
    send(&mut app, Message::ManagerClose);
}

#[test]
fn insertar_con_limpiar_expresion_y_seleccion_de_integrados() {
    let mut app = App::new();
    send(&mut app, Message::Insert("1+2"));
    send(&mut app, Message::OpenFunctionsManager);
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::BuiltinFunction("Abs".to_owned())),
    );
    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "1+2Abs");
    assert_eq!(app.result_text(), None);

    send(&mut app, Message::Clear);
    send(&mut app, Message::OpenFunctionsManager);
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::BuiltinFunction("Abs".to_owned())),
    );
    send(&mut app, Message::ManagerToggleClear);
    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "Abs");

    send(&mut app, Message::OpenFunctionsManager);
    send(
        &mut app,
        Message::ManagerSelect(ManagerTarget::BuiltinConstant("Pi".to_owned())),
    );
    send(&mut app, Message::ManagerInsert);
    assert_eq!(app.expression(), "AbsPi");

    send(&mut app, Message::OpenVariablesManager);
    send(&mut app, Message::ManagerClose);
    assert_eq!(app.expression(), "AbsPi");
}

#[test]
fn persistencia_de_usuarios_en_archivo_propio_y_restauracion() {
    let path = temporary_path("usuarios");
    let data = UserData {
        variables: vec![UserVariable {
            name: "zz_var".to_owned(),
            value: Extended::from_decimal("2.5").unwrap(),
            value_text: "2.5".to_owned(),
        }],
        functions: vec![UserFunction {
            name: "Doble".to_owned(),
            parameters: vec!["x".to_owned()],
            formula: "x*2".to_owned(),
            author: "unknown".to_owned(),
            description: String::new(),
        }],
    };
    save_user_data(&path, &data).unwrap();
    assert_eq!(load_user_data(&path).unwrap(), Some(data.clone()));

    let mut app = App::new();
    app.set_user_data_path(Some(path.clone()));
    app.restore_user_data(data);
    send(&mut app, Message::Insert("Doble(zz_var)"));
    assert_eq!(app.result_text(), Some("5"));
    let reloaded = load_user_data(&path).unwrap().unwrap();
    assert_eq!(reloaded, app.user_data().clone());
    let reexported: ReexportedUserData = app.user_data().clone();
    assert_eq!(reexported.functions[0].name, "Doble");
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn archivo_de_usuarios_corrupto_es_error() {
    let path = temporary_path("usuarios-malos");
    std::fs::write(&path, "rhex-usuarios=1\nvariables.count=1\n").unwrap();
    assert!(load_user_data(&path).is_err());
    let invalid_data = UserData {
        variables: Vec::new(),
        functions: vec![UserFunction {
            name: "Sin".to_owned(),
            parameters: vec!["x".to_owned()],
            formula: "x".to_owned(),
            author: "unknown".to_owned(),
            description: String::new(),
        }],
    };
    assert!(save_user_data(&path, &invalid_data).is_err());
    std::fs::remove_file(&path).unwrap();
}
