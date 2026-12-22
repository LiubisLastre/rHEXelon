//! Árbol de sintaxis abstracta de expresiones.

use crate::extended::Extended;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Less,
    Greater,
    Equal,
    NotEqual,
    LessEqual,
    GreaterEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PostfixOp {
    Factorial,
    Percent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Expr {
    Number(Extended, usize),
    Name(String, usize),
    Call {
        name: String,
        arguments: Vec<Expr>,
        position: usize,
    },
    /// Argumento textual crudo de `Bin`, `Oct` o `Hex`; nunca se evalúa como
    /// expresión numérica.
    BaseLiteral {
        radix: u32,
        text: String,
        position: usize,
    },
    Negate {
        operand: Box<Expr>,
        position: usize,
    },
    Postfix {
        operation: PostfixOp,
        operand: Box<Expr>,
        position: usize,
    },
    Binary {
        operation: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        position: usize,
    },
}
