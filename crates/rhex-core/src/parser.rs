//! Analizador sintáctico descendente recursivo.
//!
//! Precedencia observada, de mayor a menor:
//! signo menos ligado a su primario → postfijos `!`/`%` → `^` (izquierda) →
//! `*`/`/` (izquierda) → `+`/`-` (izquierda) → comparaciones (izquierda).

use crate::ast::{BinaryOp, Expr, PostfixOp};
use crate::error::{ErrorKind, EvalError};
use crate::extended::Extended;
use crate::lexer::{self, Token, TokenKind};

/// Límite defensivo de nodos del árbol sintáctico.
///
/// El evaluador y el `Drop` del árbol son recursivos; una expresión como
/// `1+1+…+1` construye un árbol izquierdo cuya profundidad crece con el número
/// de operadores. El límite evita desbordar la pila del proceso con entradas
/// patológicas. Las expresiones normales quedan muy por debajo.
const MAX_AST_NODES: usize = 512;

/// Límite defensivo de anidamiento de paréntesis y llamadas durante el parseo.
const MAX_NESTING_DEPTH: usize = 64;

pub(crate) fn parse(source: &str) -> Result<Expr, EvalError> {
    let normalized = lexer::normalize(source)?;
    if normalized.is_empty() {
        return Err(EvalError::inline(ErrorKind::EmptyExpression).at(0));
    }
    let tokens = lexer::lex(&normalized)?;
    let mut parser = Parser {
        tokens,
        index: 0,
        nodes: 0,
        nesting: 0,
    };
    let expression = parser.parse_comparison()?;
    let next = parser.peek();
    if next.kind != TokenKind::End {
        return Err(EvalError::inline(ErrorKind::Syntax)
            .at(next.start)
            .with_detail("sobran tokens tras la expresión"));
    }
    Ok(expression)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    nodes: usize,
    nesting: usize,
}

impl Parser {
    fn node(&mut self, expression: Expr, position: usize) -> Result<Expr, EvalError> {
        self.nodes += 1;
        if self.nodes > MAX_AST_NODES {
            return Err(EvalError::inline(ErrorKind::RecursionLimit)
                .at(position)
                .with_detail("demasiados nodos en la expresión"));
        }
        Ok(expression)
    }

    fn enter_nesting(&mut self, position: usize) -> Result<(), EvalError> {
        self.nesting += 1;
        if self.nesting > MAX_NESTING_DEPTH {
            return Err(EvalError::inline(ErrorKind::RecursionLimit)
                .at(position)
                .with_detail("anidamiento excesivo en la expresión"));
        }
        Ok(())
    }

    fn leave_nesting(&mut self) {
        self.nesting = self.nesting.saturating_sub(1);
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.index].clone();
        if token.kind != TokenKind::End {
            self.index += 1;
        }
        token
    }

    fn expect_right_paren(&mut self) -> Result<(), EvalError> {
        match self.peek().kind {
            TokenKind::RightParen => {
                self.advance();
                Ok(())
            }
            TokenKind::End => Err(EvalError::inline(ErrorKind::IncompleteExpression)
                .at(self.peek().start)
                .with_detail("falta el paréntesis de cierre")),
            _ => Err(EvalError::inline(ErrorKind::Syntax)
                .at(self.peek().start)
                .with_detail("se esperaba ')'")),
        }
    }

    fn parse_comparison(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_additive()?;
        loop {
            let operation = match self.peek().kind {
                TokenKind::Less => BinaryOp::Less,
                TokenKind::Greater => BinaryOp::Greater,
                TokenKind::Equal => BinaryOp::Equal,
                TokenKind::NotEqual => BinaryOp::NotEqual,
                TokenKind::LessEqual => BinaryOp::LessEqual,
                TokenKind::GreaterEqual => BinaryOp::GreaterEqual,
                _ => break,
            };
            let token = self.advance();
            let right = self.parse_additive()?;
            left = self.node(
                Expr::Binary {
                    operation,
                    left: Box::new(left),
                    right: Box::new(right),
                    position: token.start,
                },
                token.start,
            )?;
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let operation = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Subtract,
                _ => break,
            };
            let token = self.advance();
            let right = self.parse_multiplicative()?;
            left = self.node(
                Expr::Binary {
                    operation,
                    left: Box::new(left),
                    right: Box::new(right),
                    position: token.start,
                },
                token.start,
            )?;
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_power()?;
        loop {
            let operation = match self.peek().kind {
                TokenKind::Star => BinaryOp::Multiply,
                TokenKind::Slash => BinaryOp::Divide,
                _ => break,
            };
            let token = self.advance();
            let right = self.parse_power()?;
            left = self.node(
                Expr::Binary {
                    operation,
                    left: Box::new(left),
                    right: Box::new(right),
                    position: token.start,
                },
                token.start,
            )?;
        }
        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_postfix()?;
        while self.peek().kind == TokenKind::Caret {
            let token = self.advance();
            let right = self.parse_postfix()?;
            left = self.node(
                Expr::Binary {
                    operation: BinaryOp::Power,
                    left: Box::new(left),
                    right: Box::new(right),
                    position: token.start,
                },
                token.start,
            )?;
        }
        Ok(left)
    }

    fn parse_postfix(&mut self) -> Result<Expr, EvalError> {
        let mut operand = self.parse_signed_primary()?;
        let operation = match self.peek().kind {
            TokenKind::Bang => Some(PostfixOp::Factorial),
            TokenKind::Percent => Some(PostfixOp::Percent),
            _ => None,
        };
        if let Some(operation) = operation {
            let token = self.advance();
            operand = self.node(
                Expr::Postfix {
                    operation,
                    operand: Box::new(operand),
                    position: token.start,
                },
                token.start,
            )?;
            if matches!(self.peek().kind, TokenKind::Bang | TokenKind::Percent) {
                return Err(EvalError::inline(ErrorKind::Syntax)
                    .at(self.peek().start)
                    .with_detail("los postfijos directos no se encadenan"));
            }
        }
        Ok(operand)
    }

    fn parse_signed_primary(&mut self) -> Result<Expr, EvalError> {
        if self.peek().kind == TokenKind::Minus {
            let token = self.advance();
            let operand = self.parse_primary()?;
            self.node(
                Expr::Negate {
                    operand: Box::new(operand),
                    position: token.start,
                },
                token.start,
            )
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, EvalError> {
        let token = self.advance();
        match token.kind {
            TokenKind::Number(literal) => {
                let value =
                    Extended::from_decimal(&literal).map_err(|error| error.at(token.start))?;
                self.node(Expr::Number(value, token.start), token.start)
            }
            TokenKind::Ident(name) => {
                if self.peek().kind == TokenKind::LeftParen {
                    let lower = name.to_ascii_lowercase();
                    let radix = match lower.as_str() {
                        "bin" => Some(2),
                        "oct" => Some(8),
                        "hex" => Some(16),
                        _ => None,
                    };
                    self.advance();
                    if let Some(radix) = radix {
                        return self.parse_base_literal(radix, token.start);
                    }
                    self.enter_nesting(token.start)?;
                    let mut arguments = Vec::new();
                    if self.peek().kind == TokenKind::RightParen {
                        self.advance();
                    } else {
                        loop {
                            arguments.push(self.parse_comparison()?);
                            match self.peek().kind {
                                TokenKind::Semicolon => {
                                    self.advance();
                                }
                                TokenKind::RightParen => {
                                    self.advance();
                                    break;
                                }
                                TokenKind::End => {
                                    return Err(EvalError::inline(ErrorKind::IncompleteExpression)
                                        .at(token.start)
                                        .with_detail("falta cerrar la llamada"));
                                }
                                _ => {
                                    return Err(EvalError::inline(ErrorKind::Syntax)
                                        .at(self.peek().start)
                                        .with_detail("se esperaba ';' o ')'"));
                                }
                            }
                        }
                    }
                    self.leave_nesting();
                    self.node(
                        Expr::Call {
                            name,
                            arguments,
                            position: token.start,
                        },
                        token.start,
                    )
                } else {
                    self.node(Expr::Name(name, token.start), token.start)
                }
            }
            TokenKind::LeftParen => {
                if self.peek().kind == TokenKind::RightParen {
                    return Err(EvalError::inline(ErrorKind::Syntax)
                        .at(token.start)
                        .with_detail("paréntesis vacíos"));
                }
                self.enter_nesting(token.start)?;
                let inner = self.parse_comparison()?;
                self.expect_right_paren()?;
                self.leave_nesting();
                Ok(inner)
            }
            TokenKind::End => Err(EvalError::inline(ErrorKind::IncompleteExpression)
                .at(token.start)
                .with_detail("se esperaba un número, nombre o '('")),
            TokenKind::Plus => Err(EvalError::inline(ErrorKind::Syntax)
                .at(token.start)
                .with_detail("el prefijo '+' no se admite")),
            _ => Err(EvalError::inline(ErrorKind::Syntax)
                .at(token.start)
                .with_detail("se esperaba un número, nombre o '('")),
        }
    }

    fn parse_base_literal(&mut self, radix: u32, position: usize) -> Result<Expr, EvalError> {
        let mut text = String::new();
        let mut closed = false;
        while self.peek().kind != TokenKind::End {
            let next = self.advance();
            if next.kind == TokenKind::RightParen {
                closed = true;
                break;
            }
            text.push_str(&next.raw);
        }
        if !closed {
            return Err(EvalError::inline(ErrorKind::IncompleteExpression)
                .at(position)
                .with_detail("falta el paréntesis de Hex/Oct/Bin"));
        }
        self.node(
            Expr::BaseLiteral {
                radix,
                text,
                position,
            },
            position,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::ast::{BinaryOp, Expr, PostfixOp};

    fn is_power_of_one(expression: &Expr) -> bool {
        matches!(
            expression,
            Expr::Binary {
                operation: BinaryOp::Power,
                right,
                ..
            } if matches!(right.as_ref(), Expr::Number(_, _))
        )
    }

    #[test]
    fn sign_binds_before_postfix_and_power() {
        let factorial = parse("-3!").unwrap();
        assert!(matches!(
            factorial,
            Expr::Postfix {
                operation: PostfixOp::Factorial,
                ..
            }
        ));
        let power = parse("-2^2").unwrap();
        assert!(is_power_of_one(&power));
    }

    #[test]
    fn invalid_direct_forms_do_not_parse() {
        for input in ["+2", "2(3)", "2Pi", "1.", "1e3.5", "50%!", "2---3"] {
            assert!(parse(input).is_err(), "debía fallar: {input}");
        }
    }
}
