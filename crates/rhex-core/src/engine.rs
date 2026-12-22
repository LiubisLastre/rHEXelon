//! Evaluador, catálogo integrado y sesión lógica del núcleo.

#![allow(clippy::too_many_lines)]

use crate::ast::{BinaryOp, Expr, PostfixOp};
use crate::error::{ErrorKind, EvalError};
use crate::extended::Extended;
use crate::format::{format_value, AngleUnit, DigitFormat, OutputBase, Presentation};
use crate::math;
use crate::parser;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Opciones que no forman parte del estado de usuario: ángulo y presentación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvalSettings {
    /// Unidad angular activa.
    pub angle: AngleUnit,
    /// Base y política de cifras del resultado.
    pub presentation: Presentation,
}

/// Metadatos públicos de una función integrada para catálogos y ayudas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinFunctionInfo {
    /// Nombre canónico con el que se documenta la función.
    pub name: &'static str,
    /// Número mínimo de argumentos.
    pub min_args: usize,
    /// Número máximo de argumentos, o `None` si es variádica.
    pub max_args: Option<usize>,
}

const fn function(name: &'static str, min_args: usize, max_args: usize) -> BuiltinFunctionInfo {
    BuiltinFunctionInfo {
        name,
        min_args,
        max_args: Some(max_args),
    }
}

const fn variadic(name: &'static str, min_args: usize) -> BuiltinFunctionInfo {
    BuiltinFunctionInfo {
        name,
        min_args,
        max_args: None,
    }
}

/// Las 41 funciones nombradas del catálogo observado (incluye Bin, Oct y Hex).
pub const BUILTIN_FUNCTIONS: [BuiltinFunctionInfo; 41] = [
    function("Abs", 1, 1),
    function("Sign", 1, 1),
    function("Int", 1, 1),
    function("Exp", 1, 1),
    function("Ln", 1, 1),
    function("Log10", 1, 1),
    function("Log2", 1, 1),
    function("LogN", 2, 2),
    function("Sin", 1, 1),
    function("Cos", 1, 1),
    function("Tan", 1, 1),
    function("ASin", 1, 1),
    function("ACos", 1, 1),
    function("ATan", 1, 1),
    function("SinH", 1, 1),
    function("CosH", 1, 1),
    function("TanH", 1, 1),
    function("Root", 1, 2),
    function("Mod", 2, 2),
    function("Div", 2, 2),
    variadic("AverageA", 2),
    function("If", 3, 3),
    variadic("And", 2),
    variadic("Or", 2),
    function("Not", 1, 1),
    function("Combinations", 2, 2),
    function("CombinationsA", 2, 2),
    function("Permutations", 1, 1),
    variadic("PermutationsA", 1),
    function("Variations", 2, 2),
    function("VariationsA", 2, 2),
    function("LinesAngle", 8, 8),
    function("Bin", 1, 1),
    function("Oct", 1, 1),
    function("Hex", 1, 1),
    function("BitAnd", 2, 2),
    function("BitOr", 2, 2),
    function("BitXor", 2, 2),
    function("BitNot", 1, 1),
    function("BitLeft", 2, 2),
    function("BitRight", 2, 2),
];

/// Las 8 constantes integradas del catálogo observado.
pub const BUILTIN_CONSTANTS: [&str; 8] = [
    "Pi",
    "Euler",
    "LightSpeed",
    "gAccel",
    "ConstPlanck",
    "ElectronMassKg",
    "NeutronMassKg",
    "ProtonMassKg",
];

/// Catálogo de funciones integradas y sus aridades.
#[must_use]
pub const fn builtin_functions() -> &'static [BuiltinFunctionInfo] {
    &BUILTIN_FUNCTIONS
}

/// Nombres canónicos de las constantes integradas.
#[must_use]
pub const fn builtin_constants() -> &'static [&'static str] {
    &BUILTIN_CONSTANTS
}

/// Valor de una constante integrada, sin distinguir mayúsculas.
#[must_use]
pub fn builtin_constant_value(name: &str) -> Option<Extended> {
    builtin_constant(&name.to_ascii_lowercase())
}

/// Función de usuario compilada. El nombre se conserva para presentación; la
/// búsqueda es insensible a mayúsculas.
#[derive(Debug, Clone, PartialEq, Eq)]
struct UserFunction {
    name: String,
    parameters: Vec<String>,
    body: Expr,
}

/// Sesión lógica del motor: configuración, variables y funciones de usuario.
///
/// No contiene ventanas, archivos ni red. Las capas futuras pueden guardar y
/// restaurar esta información con su propia infraestructura.
#[derive(Debug, Clone)]
pub struct Session {
    settings: EvalSettings,
    variables: BTreeMap<String, Extended>,
    functions: BTreeMap<String, UserFunction>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// Crea una sesión en grados, decimal, cifras automáticas y sin símbolos
    /// de usuario.
    #[must_use]
    pub fn new() -> Self {
        Self {
            settings: EvalSettings::default(),
            variables: BTreeMap::new(),
            functions: BTreeMap::new(),
        }
    }

    /// Configuración activa.
    #[must_use]
    pub const fn settings(&self) -> EvalSettings {
        self.settings
    }

    /// Cambia la unidad angular.
    pub fn set_angle_unit(&mut self, angle: AngleUnit) {
        self.settings.angle = angle;
    }

    /// Cambia la base y el formato de cifras.
    pub fn set_presentation(&mut self, presentation: Presentation) {
        self.settings.presentation = presentation;
    }

    /// Cambia la base de salida.
    pub fn set_output_base(&mut self, base: OutputBase) {
        self.settings.presentation.base = base;
    }

    /// Cambia la política de cifras decimales.
    pub fn set_digit_format(&mut self, digits: DigitFormat) {
        self.settings.presentation.digits = digits;
    }

    /// Reemplaza las opciones de evaluación y presentación.
    pub fn set_settings(&mut self, settings: EvalSettings) {
        self.settings = settings;
    }

    /// Crea o reemplaza una variable de usuario (sin distinguir mayúsculas).
    ///
    /// # Errors
    ///
    /// Devuelve un error si el nombre no cumple la forma admitida, colisiona
    /// con un nombre integrado o el valor no es finito.
    pub fn define_variable(&mut self, name: &str, value: Extended) -> Result<(), EvalError> {
        validate_user_name(name)?;
        let lower = name.to_ascii_lowercase();
        if is_builtin_name(&lower) {
            return Err(EvalError::inline(ErrorKind::DuplicateUserName).with_detail(name));
        }
        if !value.is_finite() {
            return Err(EvalError::inline(ErrorKind::NumberOutOfRange));
        }
        self.variables.insert(lower, value);
        Ok(())
    }

    /// Elimina una variable de usuario; devuelve si existía.
    pub fn remove_variable(&mut self, name: &str) -> bool {
        self.variables.remove(&name.to_ascii_lowercase()).is_some()
    }

    /// Valor de una variable de usuario, si existe.
    #[must_use]
    pub fn variable(&self, name: &str) -> Option<Extended> {
        self.variables.get(&name.to_ascii_lowercase()).copied()
    }

    /// Crea o reemplaza una función de usuario compilando su fórmula.
    ///
    /// `parameters` son los nombres formales; la llamada exigirá exactamente
    /// esa cantidad de argumentos. La fórmula debe ser sintácticamente válida.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el nombre o un parámetro no son válidos, si hay
    /// colisión con un integrado o parámetro duplicado, o si la fórmula no
    /// compila.
    pub fn define_function(
        &mut self,
        name: &str,
        parameters: &[&str],
        formula: &str,
    ) -> Result<(), EvalError> {
        validate_user_name(name)?;
        let lower = name.to_ascii_lowercase();
        if is_builtin_name(&lower) {
            return Err(EvalError::inline(ErrorKind::DuplicateUserName).with_detail(name));
        }
        let mut seen = Vec::with_capacity(parameters.len());
        for parameter in parameters {
            validate_user_name(parameter)?;
            let parameter_lower = parameter.to_ascii_lowercase();
            if is_builtin_name(&parameter_lower) || seen.contains(&parameter_lower) {
                return Err(EvalError::inline(ErrorKind::DuplicateUserName)
                    .with_detail((*parameter).to_owned()));
            }
            seen.push(parameter_lower);
        }
        let body = parser::parse(formula).map_err(|error| {
            EvalError::inline(ErrorKind::InvalidUserFormula).with_detail(error.to_string())
        })?;
        self.functions.insert(
            lower,
            UserFunction {
                name: name.to_owned(),
                parameters: parameters.iter().map(|name| (*name).to_owned()).collect(),
                body,
            },
        );
        Ok(())
    }

    /// Elimina una función de usuario; devuelve si existía.
    pub fn remove_function(&mut self, name: &str) -> bool {
        self.functions.remove(&name.to_ascii_lowercase()).is_some()
    }

    /// Evalúa una expresión en esta sesión y devuelve el número Extended.
    ///
    /// # Errors
    ///
    /// Devuelve el error semántico o de sintaxis que impide obtener un valor.
    pub fn evaluate(&self, input: &str) -> Result<Extended, EvalError> {
        let expression = parser::parse(input)?;
        eval_expr(&expression, self, &[], 0, 0)
    }

    /// Evalúa y presenta una expresión con la configuración de la sesión.
    ///
    /// # Errors
    ///
    /// Propaga los errores de evaluación y los de presentación en bases no
    /// decimales.
    pub fn evaluate_text(&self, input: &str) -> Result<String, EvalError> {
        let value = self.evaluate(input)?;
        format_value(value, self.settings.presentation)
    }
}

/// Evalúa una expresión sin símbolos de usuario con las opciones indicadas.
///
/// # Errors
///
/// Devuelve el error semántico o de sintaxis que impide obtener un valor.
pub fn evaluate(input: &str, settings: &EvalSettings) -> Result<Extended, EvalError> {
    let mut session = Session::new();
    session.set_settings(*settings);
    session.evaluate(input)
}

/// Evalúa y presenta una expresión sin símbolos de usuario.
///
/// # Errors
///
/// Propaga los errores de evaluación y los de presentación.
pub fn evaluate_text(input: &str, settings: &EvalSettings) -> Result<String, EvalError> {
    let value = evaluate(input, settings)?;
    format_value(value, settings.presentation)
}

fn validate_user_name(name: &str) -> Result<(), EvalError> {
    let mut bytes = name.bytes();
    let valid_start = bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic());
    let valid_rest = name.len() <= 32
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && name.bytes().all(|byte| byte.is_ascii());
    if valid_start && valid_rest {
        Ok(())
    } else {
        Err(EvalError::inline(ErrorKind::InvalidUserName).with_detail(name))
    }
}

fn eval_expr(
    expression: &Expr,
    session: &Session,
    locals: &[(String, Extended)],
    depth: usize,
    stack_depth: usize,
) -> Result<Extended, EvalError> {
    if stack_depth > MAX_EVAL_DEPTH {
        return Err(EvalError::inline(ErrorKind::RecursionLimit));
    }
    match expression {
        Expr::Number(value, _) => Ok(*value),
        Expr::Name(name, position) => {
            let lower = name.to_ascii_lowercase();
            if let Some((_, value)) = locals
                .iter()
                .rev()
                .find(|(local_name, _)| *local_name == lower)
            {
                return Ok(*value);
            }
            if let Some(value) = session.variables.get(&lower) {
                return Ok(*value);
            }
            if let Some(value) = builtin_constant(&lower) {
                return Ok(value);
            }
            if is_builtin_function_name(&lower) || session.functions.contains_key(&lower) {
                return Err(EvalError::inline(ErrorKind::IncompleteExpression)
                    .at(*position)
                    .with_detail(format!("falta '(' tras {name}")));
            }
            Err(EvalError::inline(ErrorKind::UnknownName)
                .at(*position)
                .with_detail(name.clone()))
        }
        Expr::Negate { operand, .. } => {
            let value = eval_expr(operand, session, locals, depth, stack_depth + 1)?;
            Ok(value.neg())
        }
        Expr::Postfix {
            operation,
            operand,
            position,
        } => {
            let value = eval_expr(operand, session, locals, depth, stack_depth + 1)?;
            match operation {
                PostfixOp::Percent => finite_arithmetic(value.div(Extended::from_i64(100))),
                PostfixOp::Factorial => {
                    factorial_operand(value).map_err(|error| error.at(*position))
                }
            }
        }
        Expr::Binary {
            operation,
            left,
            right,
            ..
        } => {
            let left = eval_expr(left, session, locals, depth, stack_depth + 1)?;
            let right = eval_expr(right, session, locals, depth, stack_depth + 1)?;
            eval_binary(*operation, left, right)
        }
        Expr::BaseLiteral {
            radix,
            text,
            position,
        } => parse_base_literal(*radix, text).map_err(|error| error.at(*position)),
        Expr::Call {
            name,
            arguments,
            position,
        } => eval_call(
            name,
            arguments,
            *position,
            session,
            locals,
            depth,
            stack_depth,
        ),
    }
}

/// Límite defensivo de llamadas recursivas anidadas durante la evaluación.
///
/// El parser ya acota el árbol de una fórmula; este límite cubre además el
/// anidamiento que puede producirse al evaluar funciones de usuario que llaman
/// a otras funciones de usuario.
const MAX_EVAL_DEPTH: usize = 512;

fn eval_binary(
    operation: BinaryOp,
    left: Extended,
    right: Extended,
) -> Result<Extended, EvalError> {
    match operation {
        BinaryOp::Add => finite_arithmetic(left.add(right)),
        BinaryOp::Subtract => finite_arithmetic(left.sub(right)),
        BinaryOp::Multiply => finite_arithmetic(left.mul(right)),
        BinaryOp::Divide => {
            if right.is_zero() {
                return Err(EvalError::inline(ErrorKind::DivisionByZero));
            }
            finite_arithmetic(left.div(right))
        }
        BinaryOp::Power => {
            if right.is_zero() {
                return Ok(Extended::ONE);
            }
            if left.is_zero() {
                return if right.total_cmp(Extended::ZERO).is_lt() {
                    Err(EvalError::inline(ErrorKind::InvalidPower))
                } else {
                    Ok(Extended::ZERO)
                };
            }
            if left.total_cmp(Extended::ZERO).is_lt() && !right.is_integer() {
                return Err(EvalError::inline(ErrorKind::InvalidPower));
            }
            let result = math::power(left, right);
            if result.is_nan() {
                Err(EvalError::inline(ErrorKind::InvalidPower))
            } else {
                finite_arithmetic(result)
            }
        }
        BinaryOp::Less => Ok(boolean(left.total_cmp(right).is_lt())),
        BinaryOp::Greater => Ok(boolean(left.total_cmp(right).is_gt())),
        BinaryOp::Equal => Ok(boolean(left.total_cmp(right).is_eq())),
        BinaryOp::NotEqual => Ok(boolean(!left.total_cmp(right).is_eq())),
        BinaryOp::LessEqual => Ok(boolean(!left.total_cmp(right).is_gt())),
        BinaryOp::GreaterEqual => Ok(boolean(!left.total_cmp(right).is_lt())),
    }
}

fn boolean(value: bool) -> Extended {
    if value {
        Extended::ONE
    } else {
        Extended::ZERO
    }
}

fn finite_arithmetic(value: Extended) -> Result<Extended, EvalError> {
    if value.is_finite() {
        Ok(value)
    } else if value.is_nan() {
        Err(EvalError::inline(ErrorKind::Domain))
    } else {
        Err(EvalError::inline(ErrorKind::ArithmeticOverflow))
    }
}

fn factorial_operand(value: Extended) -> Result<Extended, EvalError> {
    if value.total_cmp(Extended::ZERO).is_lt() {
        return Err(EvalError::inline(ErrorKind::Domain));
    }
    let truncated = value.trunc_integer();
    let integer = truncated
        .to_i64_exact()
        .ok_or_else(|| EvalError::inline(ErrorKind::ArithmeticOverflow))?;
    factorial_i64(integer)
}

fn factorial_i64(value: i64) -> Result<Extended, EvalError> {
    if value < 0 {
        return Err(EvalError::inline(ErrorKind::Domain));
    }
    let mut result = Extended::ONE;
    let mut factor = 2i64;
    while factor <= value {
        result = result.mul(Extended::from_i64(factor));
        if !result.is_finite() {
            return Err(EvalError::inline(ErrorKind::ArithmeticOverflow));
        }
        if factor == i64::MAX {
            break;
        }
        factor += 1;
    }
    Ok(result)
}

fn eval_call(
    name: &str,
    arguments: &[Expr],
    position: usize,
    session: &Session,
    locals: &[(String, Extended)],
    depth: usize,
    stack_depth: usize,
) -> Result<Extended, EvalError> {
    let lower = name.to_ascii_lowercase();
    if let Some(function) = session.functions.get(&lower) {
        if arguments.len() != function.parameters.len() {
            return Err(EvalError::inline(ErrorKind::WrongArity)
                .at(position)
                .with_detail(name.to_owned()));
        }
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            values.push(eval_expr(
                argument,
                session,
                locals,
                depth,
                stack_depth + 1,
            )?);
        }
        if depth >= 64 {
            return Err(EvalError::inline(ErrorKind::RecursionLimit).at(position));
        }
        let new_locals: Vec<(String, Extended)> = function
            .parameters
            .iter()
            .map(|parameter| parameter.to_ascii_lowercase())
            .zip(values)
            .collect();
        return eval_expr(
            &function.body,
            session,
            &new_locals,
            depth + 1,
            stack_depth + 1,
        );
    }
    let Some(builtin) = Builtin::from_name(&lower) else {
        return Err(EvalError::inline(ErrorKind::UnknownName)
            .at(position)
            .with_detail(name.to_owned()));
    };
    // El oráculo evalúa todos los argumentos, también las ramas no elegidas
    // de If y los argumentos posteriores de And/Or.
    let mut values = Vec::with_capacity(arguments.len());
    for argument in arguments {
        values.push(eval_expr(
            argument,
            session,
            locals,
            depth,
            stack_depth + 1,
        )?);
    }
    eval_builtin(builtin, &values, session.settings.angle)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Builtin {
    Abs,
    Sign,
    Int,
    Exp,
    Ln,
    Log10,
    Log2,
    LogN,
    Sin,
    Cos,
    Tan,
    ASin,
    ACos,
    ATan,
    SinH,
    CosH,
    TanH,
    Root,
    Mod,
    Div,
    AverageA,
    If,
    And,
    Or,
    Not,
    Combinations,
    CombinationsA,
    Permutations,
    PermutationsA,
    Variations,
    VariationsA,
    LinesAngle,
    BitAnd,
    BitOr,
    BitXor,
    BitNot,
    BitLeft,
    BitRight,
}

impl Builtin {
    fn from_name(lower: &str) -> Option<Self> {
        Some(match lower {
            "abs" => Self::Abs,
            "sign" => Self::Sign,
            "int" => Self::Int,
            "exp" => Self::Exp,
            "ln" => Self::Ln,
            "log10" => Self::Log10,
            "log2" => Self::Log2,
            "logn" => Self::LogN,
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "tan" => Self::Tan,
            "asin" => Self::ASin,
            "acos" => Self::ACos,
            "atan" => Self::ATan,
            "sinh" => Self::SinH,
            "cosh" => Self::CosH,
            "tanh" => Self::TanH,
            "root" => Self::Root,
            "mod" => Self::Mod,
            "div" => Self::Div,
            "averagea" => Self::AverageA,
            "if" => Self::If,
            "and" => Self::And,
            "or" => Self::Or,
            "not" => Self::Not,
            "combinations" => Self::Combinations,
            "combinationsa" => Self::CombinationsA,
            "permutations" => Self::Permutations,
            "permutationsa" => Self::PermutationsA,
            "variations" => Self::Variations,
            "variationsa" => Self::VariationsA,
            "linesangle" => Self::LinesAngle,
            "bitand" => Self::BitAnd,
            "bitor" => Self::BitOr,
            "bitxor" => Self::BitXor,
            "bitnot" => Self::BitNot,
            "bitleft" => Self::BitLeft,
            "bitright" => Self::BitRight,
            _ => return None,
        })
    }
}

fn is_builtin_name(lower: &str) -> bool {
    is_builtin_function_name(lower)
        || BUILTIN_CONSTANTS
            .iter()
            .any(|name| name.eq_ignore_ascii_case(lower))
}

fn is_builtin_function_name(lower: &str) -> bool {
    BUILTIN_FUNCTIONS
        .iter()
        .any(|info| info.name.eq_ignore_ascii_case(lower))
}

static CONSTANT_PI: LazyLock<Extended> = LazyLock::new(math::pi);
static CONSTANT_EULER: LazyLock<Extended> = LazyLock::new(|| {
    Extended::from_decimal("2.7182818284590452353602874713526624977572470937").unwrap()
});
static CONSTANT_LIGHT_SPEED: LazyLock<Extended> = LazyLock::new(|| Extended::from_i64(299_792_458));
static CONSTANT_G_ACCEL: LazyLock<Extended> =
    LazyLock::new(|| Extended::from_decimal("9.80665").unwrap());
static CONSTANT_PLANCK: LazyLock<Extended> =
    LazyLock::new(|| Extended::from_decimal("6.626075540404e-34").unwrap());
static CONSTANT_ELECTRON_MASS: LazyLock<Extended> =
    LazyLock::new(|| Extended::from_decimal("9.10938188727273e-31").unwrap());
static CONSTANT_NEUTRON_MASS: LazyLock<Extended> =
    LazyLock::new(|| Extended::from_decimal("1.67492716131313e-27").unwrap());
static CONSTANT_PROTON_MASS: LazyLock<Extended> =
    LazyLock::new(|| Extended::from_decimal("1.67262158131313e-27").unwrap());

fn builtin_constant(lower: &str) -> Option<Extended> {
    Some(match lower {
        "pi" => *CONSTANT_PI,
        "euler" => *CONSTANT_EULER,
        "lightspeed" => *CONSTANT_LIGHT_SPEED,
        "gaccel" => *CONSTANT_G_ACCEL,
        "constplanck" => *CONSTANT_PLANCK,
        "electronmasskg" => *CONSTANT_ELECTRON_MASS,
        "neutronmasskg" => *CONSTANT_NEUTRON_MASS,
        "protonmasskg" => *CONSTANT_PROTON_MASS,
        _ => return None,
    })
}

fn exact_arity(arguments: &[Extended], expected: usize) -> Result<(), EvalError> {
    if arguments.len() == expected {
        Ok(())
    } else {
        Err(EvalError::inline(ErrorKind::WrongArity))
    }
}

fn range_arity(
    arguments: &[Extended],
    minimum: usize,
    maximum: Option<usize>,
) -> Result<(), EvalError> {
    if arguments.len() >= minimum && maximum.is_none_or(|limit| arguments.len() <= limit) {
        Ok(())
    } else {
        Err(EvalError::inline(ErrorKind::WrongArity))
    }
}

fn is_boolean(value: Extended) -> Option<bool> {
    if value.total_cmp(Extended::ZERO).is_eq() {
        Some(false)
    } else if value.total_cmp(Extended::ONE).is_eq() {
        Some(true)
    } else {
        None
    }
}

fn eval_builtin(
    builtin: Builtin,
    arguments: &[Extended],
    angle: AngleUnit,
) -> Result<Extended, EvalError> {
    use Builtin::{
        ACos, ASin, ATan, Abs, And, AverageA, BitAnd, BitLeft, BitNot, BitOr, BitRight, BitXor,
        Combinations, CombinationsA, Cos, CosH, Div, Exp, If, Int, LinesAngle, Ln, Log10, Log2,
        LogN, Mod, Not, Or, Permutations, PermutationsA, Root, Sign, Sin, SinH, Tan, TanH,
        Variations, VariationsA,
    };
    match builtin {
        Abs => {
            exact_arity(arguments, 1)?;
            Ok(arguments[0].abs())
        }
        Sign => {
            exact_arity(arguments, 1)?;
            Ok(match arguments[0].total_cmp(Extended::ZERO) {
                core::cmp::Ordering::Less => Extended::from_i64(-1),
                core::cmp::Ordering::Equal => Extended::ZERO,
                core::cmp::Ordering::Greater => Extended::ONE,
            })
        }
        Int => {
            exact_arity(arguments, 1)?;
            Ok(arguments[0].trunc_integer())
        }
        Exp => {
            exact_arity(arguments, 1)?;
            let result = math::exp(arguments[0]);
            if result.is_finite() {
                Ok(result)
            } else {
                Err(EvalError::dialog(ErrorKind::FloatingPointOverflow))
            }
        }
        Ln | Log10 | Log2 | LogN => {
            let value = if builtin == LogN {
                exact_arity(arguments, 2)?;
                if arguments[0].total_cmp(Extended::ZERO).is_le()
                    || arguments[1].total_cmp(Extended::ONE).is_le()
                {
                    return Err(EvalError::inline(ErrorKind::Domain));
                }
                let numerator = math::ln(arguments[0]);
                let denominator = math::ln(arguments[1]);
                finite_arithmetic(numerator.div(denominator))?
            } else {
                exact_arity(arguments, 1)?;
                if arguments[0].total_cmp(Extended::ZERO).is_le() {
                    return Err(EvalError::inline(ErrorKind::Domain));
                }
                match builtin {
                    Ln => math::ln(arguments[0]),
                    Log10 => math::log10(arguments[0]),
                    Log2 => math::log2(arguments[0]),
                    _ => unreachable!(),
                }
            };
            if value.is_nan() {
                Err(EvalError::inline(ErrorKind::Domain))
            } else {
                finite_arithmetic(value)
            }
        }
        Sin | Cos | Tan => {
            exact_arity(arguments, 1)?;
            let value = match builtin {
                Sin => math::sin(arguments[0], angle),
                Cos => math::cos(arguments[0], angle),
                Tan => math::tan(arguments[0], angle),
                _ => unreachable!(),
            };
            if value.is_nan() {
                Err(EvalError::inline(ErrorKind::Domain))
            } else {
                finite_arithmetic(value)
            }
        }
        ASin | ACos | ATan => {
            exact_arity(arguments, 1)?;
            let argument = arguments[0];
            if matches!(builtin, ASin | ACos)
                && (argument.total_cmp(Extended::from_i64(-1)).is_lt()
                    || argument.total_cmp(Extended::ONE).is_gt())
            {
                return Err(EvalError::inline(ErrorKind::Domain));
            }
            let value = match builtin {
                ASin => math::asin(argument, angle),
                ACos => math::acos(argument, angle),
                ATan => math::atan(argument, angle),
                _ => unreachable!(),
            };
            finite_arithmetic(value)
        }
        SinH | CosH | TanH => {
            exact_arity(arguments, 1)?;
            let argument = arguments[0];
            if builtin == TanH {
                if argument.total_cmp(Extended::from_i64(20)).is_gt() {
                    return Ok(Extended::ONE);
                }
                if argument.total_cmp(Extended::from_i64(-20)).is_lt() {
                    return Ok(Extended::from_i64(-1));
                }
            }
            let value = match builtin {
                SinH => math::sinh(argument),
                CosH => math::cosh(argument),
                TanH => math::tanh(argument),
                _ => unreachable!(),
            };
            if value.is_nan() {
                Err(EvalError::inline(ErrorKind::Domain))
            } else {
                finite_arithmetic(value)
            }
        }
        Root => eval_root(arguments),
        Mod => {
            exact_arity(arguments, 2)?;
            if arguments[1].is_zero() {
                return Err(EvalError::inline(ErrorKind::DivisionByZero));
            }
            finite_arithmetic(arguments[0].remainder(arguments[1]))
        }
        Div => {
            exact_arity(arguments, 2)?;
            if arguments[1].is_zero() {
                return Err(EvalError::inline(ErrorKind::DivisionByZero));
            }
            let quotient = finite_arithmetic(arguments[0].div(arguments[1]))?;
            Ok(quotient.trunc_integer())
        }
        AverageA => {
            range_arity(arguments, 2, None)?;
            let mut sum = Extended::ZERO;
            for argument in arguments {
                sum = finite_arithmetic(sum.add(*argument))?;
            }
            let count = Extended::from_u64(arguments.len() as u64);
            finite_arithmetic(sum.div(count))
        }
        If => {
            exact_arity(arguments, 3)?;
            let Some(condition) = is_boolean(arguments[0]) else {
                return Err(EvalError::inline(ErrorKind::NotBoolean));
            };
            Ok(if condition {
                arguments[1]
            } else {
                arguments[2]
            })
        }
        And => {
            range_arity(arguments, 2, None)?;
            let mut result = true;
            for argument in arguments {
                let Some(value) = is_boolean(*argument) else {
                    return Err(EvalError::inline(ErrorKind::NotBoolean));
                };
                result &= value;
            }
            Ok(boolean(result))
        }
        Or => {
            range_arity(arguments, 2, None)?;
            let mut result = false;
            for argument in arguments {
                let Some(value) = is_boolean(*argument) else {
                    return Err(EvalError::inline(ErrorKind::NotBoolean));
                };
                result |= value;
            }
            Ok(boolean(result))
        }
        Not => {
            exact_arity(arguments, 1)?;
            let Some(value) = is_boolean(arguments[0]) else {
                return Err(EvalError::inline(ErrorKind::NotBoolean));
            };
            Ok(boolean(!value))
        }
        Combinations | CombinationsA | Variations | VariationsA | Permutations | PermutationsA => {
            eval_combinatorics(builtin, arguments)
        }
        LinesAngle => eval_lines_angle(arguments, angle),
        BitAnd | BitOr | BitXor | BitNot | BitLeft | BitRight => eval_bits(builtin, arguments),
    }
}

fn eval_root(arguments: &[Extended]) -> Result<Extended, EvalError> {
    range_arity(arguments, 1, Some(2))?;
    let base = arguments[0];
    let index = if arguments.len() == 2 {
        arguments[1]
    } else {
        Extended::from_i64(2)
    };
    if index.total_cmp(Extended::ZERO).is_eq() {
        return Ok(Extended::ONE);
    }
    if index.total_cmp(Extended::ONE).is_eq() || index.total_cmp(Extended::from_i64(-1)).is_eq() {
        return Err(EvalError::inline(ErrorKind::Domain));
    }
    if base.total_cmp(Extended::ZERO).is_eq() {
        return if index.total_cmp(Extended::ZERO).is_lt() {
            Err(EvalError::inline(ErrorKind::Domain))
        } else {
            Ok(Extended::ZERO)
        };
    }
    if base.total_cmp(Extended::ZERO).is_lt() {
        if !index.is_integer() {
            return Err(EvalError::inline(ErrorKind::Domain));
        }
        let Some(integer_index) = index.to_i64_exact() else {
            return Err(EvalError::inline(ErrorKind::Domain));
        };
        if integer_index & 1 == 0 {
            return Err(EvalError::inline(ErrorKind::Domain));
        }
        let magnitude = math::power(base.abs(), Extended::ONE.div(index));
        if !magnitude.is_finite() {
            return if magnitude.is_nan() {
                Err(EvalError::inline(ErrorKind::Domain))
            } else {
                Err(EvalError::inline(ErrorKind::ArithmeticOverflow))
            };
        }
        return Ok(magnitude.neg());
    }
    if index.total_cmp(Extended::from_i64(2)).is_eq() {
        return finite_arithmetic(base.sqrt());
    }
    let result = math::power(base, Extended::ONE.div(index));
    if result.is_nan() {
        Err(EvalError::inline(ErrorKind::Domain))
    } else {
        finite_arithmetic(result)
    }
}

fn truncated_integer(value: Extended) -> Result<i64, EvalError> {
    value
        .trunc_integer()
        .to_i64_exact()
        .ok_or_else(|| EvalError::inline(ErrorKind::InvalidCombinatorics))
}

fn combinations_integer(n: i64, k: i64) -> Result<Extended, EvalError> {
    if n < 0 || k < 0 || k > n {
        return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
    }
    let k = k.min(n - k);
    let mut result = Extended::ONE;
    let mut i = 1i64;
    while i <= k {
        let numerator = Extended::from_i64(n - k + i);
        let denominator = Extended::from_i64(i);
        result = result.mul(numerator).div(denominator);
        if !result.is_finite() {
            return Err(EvalError::inline(ErrorKind::ArithmeticOverflow));
        }
        i += 1;
    }
    Ok(result)
}

fn eval_combinatorics(builtin: Builtin, arguments: &[Extended]) -> Result<Extended, EvalError> {
    match builtin {
        Builtin::Combinations => {
            exact_arity(arguments, 2)?;
            combinations_integer(
                truncated_integer(arguments[0])?,
                truncated_integer(arguments[1])?,
            )
        }
        Builtin::CombinationsA => {
            exact_arity(arguments, 2)?;
            let n = truncated_integer(arguments[0])?;
            let k = truncated_integer(arguments[1])?;
            if n < 0 || k < 0 {
                return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
            }
            // Rareza observada: CombinationsA(0;0)=0, no 1.
            if n == 0 {
                return if k == 0 {
                    Ok(Extended::ZERO)
                } else {
                    Err(EvalError::inline(ErrorKind::InvalidCombinatorics))
                };
            }
            if k == 0 {
                return Ok(Extended::ONE);
            }
            let total = i128::from(n) + i128::from(k) - 1;
            let total = i64::try_from(total)
                .map_err(|_| EvalError::inline(ErrorKind::ArithmeticOverflow))?;
            combinations_integer(total, k)
        }
        Builtin::Permutations => {
            exact_arity(arguments, 1)?;
            let n = truncated_integer(arguments[0])?;
            if n <= 0 {
                return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
            }
            factorial_i64(n)
        }
        Builtin::PermutationsA => {
            range_arity(arguments, 1, None)?;
            let n = truncated_integer(arguments[0])?;
            if n < 0 {
                return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
            }
            let mut repetitions = Vec::with_capacity(arguments.len() - 1);
            let mut sum = 0i128;
            for argument in &arguments[1..] {
                let repetition = truncated_integer(*argument)?;
                if repetition < 0 || repetition > n {
                    return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
                }
                sum += i128::from(repetition);
                repetitions.push(repetition);
            }
            if sum > i128::from(n) {
                return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
            }
            let mut result = factorial_i64(n)?;
            for repetition in repetitions {
                if repetition > 1 {
                    result = finite_arithmetic(result.div(factorial_i64(repetition)?))?;
                }
            }
            Ok(result)
        }
        Builtin::Variations => {
            exact_arity(arguments, 2)?;
            let n = truncated_integer(arguments[0])?;
            let k = truncated_integer(arguments[1])?;
            if n < 0 || k < 0 || k > n {
                return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
            }
            let mut result = Extended::ONE;
            for offset in 0..k {
                result = finite_arithmetic(result.mul(Extended::from_i64(n - offset)))?;
            }
            Ok(result)
        }
        Builtin::VariationsA => {
            exact_arity(arguments, 2)?;
            let n = truncated_integer(arguments[0])?;
            let k = truncated_integer(arguments[1])?;
            if n < 0 || k < 0 {
                return Err(EvalError::inline(ErrorKind::InvalidCombinatorics));
            }
            if k == 0 {
                return Ok(Extended::ONE);
            }
            let result = math::power(Extended::from_i64(n), Extended::from_i64(k));
            if result.is_nan() {
                Err(EvalError::inline(ErrorKind::InvalidCombinatorics))
            } else {
                finite_arithmetic(result)
            }
        }
        _ => unreachable!("solo se llama para funciones de combinatoria"),
    }
}

fn exact_i64(value: Extended) -> Result<i64, EvalError> {
    if !value.is_finite() || !value.is_integer() {
        return Err(EvalError::inline(ErrorKind::NotInteger));
    }
    value
        .to_i64_exact()
        .ok_or_else(|| EvalError::inline(ErrorKind::NotInteger))
}

fn eval_bits(builtin: Builtin, arguments: &[Extended]) -> Result<Extended, EvalError> {
    use Builtin::{BitAnd, BitLeft, BitNot, BitOr, BitRight, BitXor};
    let result = match builtin {
        BitAnd => {
            exact_arity(arguments, 2)?;
            exact_i64(arguments[0])? & exact_i64(arguments[1])?
        }
        BitOr => {
            exact_arity(arguments, 2)?;
            exact_i64(arguments[0])? | exact_i64(arguments[1])?
        }
        BitXor => {
            exact_arity(arguments, 2)?;
            exact_i64(arguments[0])? ^ exact_i64(arguments[1])?
        }
        BitNot => {
            exact_arity(arguments, 1)?;
            !exact_i64(arguments[0])?
        }
        BitLeft => {
            exact_arity(arguments, 2)?;
            let value = exact_i64(arguments[0])?;
            let shift = exact_i64(arguments[1])?;
            if !(0..=62).contains(&shift) {
                return Err(EvalError::inline(ErrorKind::InvalidShift));
            }
            value
                .checked_mul(1i64 << shift)
                .ok_or_else(|| EvalError::inline(ErrorKind::BitResultOutOfRange))?
        }
        BitRight => {
            exact_arity(arguments, 2)?;
            let value = exact_i64(arguments[0])?;
            let shift = exact_i64(arguments[1])?;
            if !(0..=63).contains(&shift) {
                return Err(EvalError::inline(ErrorKind::InvalidShift));
            }
            // El original trunca hacia cero: BitRight(-1;1)=0, BitRight(-8;1)=-4.
            let quotient = i128::from(value) / (1i128 << shift);
            i64::try_from(quotient)
                .map_err(|_| EvalError::inline(ErrorKind::BitResultOutOfRange))?
        }
        _ => unreachable!("solo se llama para operaciones de bits"),
    };
    Ok(Extended::from_i64(result))
}

fn eval_lines_angle(arguments: &[Extended], angle: AngleUnit) -> Result<Extended, EvalError> {
    exact_arity(arguments, 8)?;
    let ax = arguments[0];
    let ay = arguments[1];
    let bx = arguments[2];
    let by = arguments[3];
    let cx = arguments[4];
    let cy = arguments[5];
    let dx = arguments[6];
    let dy = arguments[7];
    let first_x = finite_arithmetic(bx.sub(ax))?;
    let first_y = finite_arithmetic(by.sub(ay))?;
    let second_x = finite_arithmetic(dx.sub(cx))?;
    let second_y = finite_arithmetic(dy.sub(cy))?;
    if (first_x.is_zero() && first_y.is_zero()) || (second_x.is_zero() && second_y.is_zero()) {
        return Ok(Extended::ZERO);
    }
    let dot = finite_arithmetic(
        finite_arithmetic(first_x.mul(second_x))?.add(finite_arithmetic(first_y.mul(second_y))?),
    )?;
    let cross = finite_arithmetic(
        finite_arithmetic(first_x.mul(second_y))?.sub(finite_arithmetic(first_y.mul(second_x))?),
    )?;
    let radians = math::atan2(cross.abs(), dot.abs());
    finite_arithmetic(math::from_radians(radians, angle))
}

fn parse_base_literal(radix: u32, text: &str) -> Result<Extended, EvalError> {
    if text.is_empty() || text.len() > 128 {
        return Err(EvalError::inline(ErrorKind::InvalidBaseLiteral));
    }
    let mut result = Extended::ZERO;
    let radix_value = Extended::from_i64(i64::from(radix));
    for byte in text.bytes() {
        let digit = match byte {
            b'0'..=b'9' => u32::from(byte - b'0'),
            b'a'..=b'f' => u32::from(byte - b'a') + 10,
            b'A'..=b'F' => u32::from(byte - b'A') + 10,
            _ => return Err(EvalError::inline(ErrorKind::InvalidBaseLiteral)),
        };
        if digit >= radix {
            return Err(EvalError::inline(ErrorKind::InvalidBaseLiteral));
        }
        result = result
            .mul(radix_value)
            .add(Extended::from_i64(i64::from(digit)));
        if !result.is_finite() {
            return Err(EvalError::inline(ErrorKind::ArithmeticOverflow));
        }
    }
    Ok(result)
}
