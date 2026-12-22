//! Errores del motor y su forma de presentación.

use core::fmt;

/// Forma de presentación observada para un error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPresentation {
    /// Error en línea bajo la expresión; no bloquea la ventana.
    Inline,
    /// Aviso modal de desbordamiento de punto flotante.
    Dialog,
}

/// Clase semántica de un error del motor.
///
/// Los textos visibles definitivos pertenecen a la capa de presentación. Esta
/// enumeración distingue las condiciones que el oráculo separa y permite que
/// una interfaz futura redacte sus propios mensajes sin inferir la causa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// La expresión está vacía.
    EmptyExpression,
    /// Falta completar un número, paréntesis o argumento.
    IncompleteExpression,
    /// La forma de la expresión no pertenece a la gramática.
    Syntax,
    /// Literal fuera del rango finito de Extended.
    NumberOutOfRange,
    /// Se referenció un nombre que no existe en el contexto actual.
    UnknownName,
    /// Una variable de usuario se usó fuera de su ámbito o sin definir.
    UndefinedVariable,
    /// Número de argumentos distinto del exigido por la función.
    WrongArity,
    /// División o resto con divisor cero.
    DivisionByZero,
    /// Argumento fuera del dominio real de la operación.
    Domain,
    /// Base negativa con exponente no entero, o cero con exponente negativo.
    InvalidPower,
    /// Resultado aritmético fuera del rango de Extended.
    ArithmeticOverflow,
    /// Desbordamiento que el original presenta como diálogo modal.
    FloatingPointOverflow,
    /// Un argumento de una función lógica no es exactamente 0 o 1.
    NotBoolean,
    /// Una operación de bits recibió un valor no entero o fuera de `i64`.
    NotInteger,
    /// Desplazamiento de bits negativo o fuera del ancho admitido.
    InvalidShift,
    /// El resultado de una operación de bits no cabe en el entero con signo.
    BitResultOutOfRange,
    /// Argumento inválido para una función de combinatoria.
    InvalidCombinatorics,
    /// Texto de entrada no válido para `Bin`, `Oct` o `Hex`.
    InvalidBaseLiteral,
    /// El resultado no es un entero convertible a la base de salida pedida.
    UnconvertibleToBase,
    /// Un nombre de usuario no cumple la forma admitida.
    InvalidUserName,
    /// Un nombre de usuario entra en conflicto con otro símbolo.
    DuplicateUserName,
    /// La fórmula de una función de usuario no se pudo compilar.
    InvalidUserFormula,
    /// Recursión o anidamiento por encima de los límites del motor.
    RecursionLimit,
}

/// Error devuelto por el motor, con clase, presentación y posición opcional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalError {
    kind: ErrorKind,
    presentation: ErrorPresentation,
    position: Option<usize>,
    detail: Option<String>,
}

impl EvalError {
    pub(crate) const fn inline(kind: ErrorKind) -> Self {
        Self {
            kind,
            presentation: ErrorPresentation::Inline,
            position: None,
            detail: None,
        }
    }

    pub(crate) const fn dialog(kind: ErrorKind) -> Self {
        Self {
            kind,
            presentation: ErrorPresentation::Dialog,
            position: None,
            detail: None,
        }
    }

    pub(crate) fn at(mut self, position: usize) -> Self {
        self.position = Some(position);
        self
    }

    pub(crate) fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Clase semántica del error.
    #[must_use]
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Indica si el original lo mostraba en línea o como diálogo modal.
    #[must_use]
    pub const fn presentation(&self) -> ErrorPresentation {
        self.presentation
    }

    /// Posición en la expresión normalizada (sin espacios ni agrupadores), si
    /// el error está asociado a un punto concreto.
    #[must_use]
    pub const fn position(&self) -> Option<usize> {
        self.position
    }

    /// Detalle técnico opcional; no es un texto de interfaz.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.kind)?;
        if let Some(position) = self.position {
            write!(f, " en {position}")?;
        }
        if let Some(detail) = &self.detail {
            write!(f, ": {detail}")?;
        }
        Ok(())
    }
}

impl std::error::Error for EvalError {}
