//! Normalización y análisis léxico de expresiones.

#![allow(clippy::too_many_lines)]

use crate::error::{ErrorKind, EvalError};

/// Quita espacios y agrupadores de miles, y unifica la coma decimal.
pub(crate) fn normalize(input: &str) -> Result<String, EvalError> {
    let mut normalized = String::with_capacity(input.len());
    for (index, character) in input.chars().enumerate() {
        if character.is_whitespace() || character == '`' {
            continue;
        }
        if !character.is_ascii() {
            return Err(EvalError::inline(ErrorKind::Syntax)
                .at(normalized.len())
                .with_detail(format!("carácter no ASCII en {index}: {character:?}")));
        }
        normalized.push(if character == ',' { '.' } else { character });
    }
    Ok(normalized)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Number(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Bang,
    Percent,
    LeftParen,
    RightParen,
    Semicolon,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) start: usize,
    /// Grafía normalizada del token, usada para los argumentos de Bin/Oct/Hex.
    pub(crate) raw: String,
}

pub(crate) fn lex(source: &str) -> Result<Vec<Token>, EvalError> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let start = index;
        let byte = bytes[index];
        if byte.is_ascii_digit() || byte == b'.' || byte == b',' {
            let mut literal = String::new();
            let mut separator_seen = false;
            let mut digits_after_separator = 0usize;
            while index < bytes.len() {
                let current = bytes[index];
                if current.is_ascii_digit() {
                    literal.push(char::from(current));
                    if separator_seen {
                        digits_after_separator += 1;
                    }
                    index += 1;
                } else if current == b'.' || current == b',' {
                    if separator_seen {
                        return Err(EvalError::inline(ErrorKind::Syntax)
                            .at(start)
                            .with_detail("más de un separador decimal en el número"));
                    }
                    if index + 1 >= bytes.len() || !bytes[index + 1].is_ascii_digit() {
                        return Err(EvalError::inline(ErrorKind::IncompleteExpression)
                            .at(start)
                            .with_detail("falta la parte fraccionaria"));
                    }
                    separator_seen = true;
                    literal.push('.');
                    index += 1;
                } else {
                    break;
                }
            }
            if separator_seen && digits_after_separator == 0 {
                return Err(EvalError::inline(ErrorKind::IncompleteExpression).at(start));
            }
            if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
                let exponent_start = index;
                index += 1;
                let mut exponent_digits = index;
                if exponent_digits < bytes.len()
                    && (bytes[exponent_digits] == b'+' || bytes[exponent_digits] == b'-')
                {
                    exponent_digits += 1;
                }
                if exponent_digits < bytes.len() && bytes[exponent_digits].is_ascii_digit() {
                    literal.push('e');
                    if bytes[index] == b'+' || bytes[index] == b'-' {
                        literal.push(char::from(bytes[index]));
                    }
                    index = exponent_digits;
                    while index < bytes.len() && bytes[index].is_ascii_digit() {
                        literal.push(char::from(bytes[index]));
                        index += 1;
                    }
                } else {
                    // La `e` no forma un exponente válido: el número termina
                    // antes y el identificador siguiente hará fallar el parser.
                    index = exponent_start;
                }
            }
            tokens.push(Token {
                kind: TokenKind::Number(literal.clone()),
                start,
                raw: literal,
            });
            continue;
        }
        if byte.is_ascii_alphabetic() || byte == b'_' {
            index += 1;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            let ident = &source[start..index];
            tokens.push(Token {
                kind: TokenKind::Ident(ident.to_owned()),
                start,
                raw: ident.to_owned(),
            });
            continue;
        }
        let (kind, raw, length) = match byte {
            b'+' => (TokenKind::Plus, "+", 1),
            b'-' => (TokenKind::Minus, "-", 1),
            b'*' => (TokenKind::Star, "*", 1),
            b'/' => (TokenKind::Slash, "/", 1),
            b'^' => (TokenKind::Caret, "^", 1),
            b'!' => (TokenKind::Bang, "!", 1),
            b'%' => (TokenKind::Percent, "%", 1),
            b'(' => (TokenKind::LeftParen, "(", 1),
            b')' => (TokenKind::RightParen, ")", 1),
            b';' => (TokenKind::Semicolon, ";", 1),
            b'=' if bytes.get(index + 1) == Some(&b'=') => (TokenKind::Equal, "==", 2),
            b'<' if bytes.get(index + 1) == Some(&b'>') => (TokenKind::NotEqual, "<>", 2),
            b'<' if bytes.get(index + 1) == Some(&b'=') => (TokenKind::LessEqual, "<=", 2),
            b'>' if bytes.get(index + 1) == Some(&b'=') => (TokenKind::GreaterEqual, ">=", 2),
            b'<' => (TokenKind::Less, "<", 1),
            b'>' => (TokenKind::Greater, ">", 1),
            _ => {
                return Err(EvalError::inline(ErrorKind::Syntax)
                    .at(index)
                    .with_detail(format!("carácter inesperado {:?}", char::from(byte))));
            }
        };
        tokens.push(Token {
            kind,
            start,
            raw: raw.to_owned(),
        });
        index += length;
    }
    tokens.push(Token {
        kind: TokenKind::End,
        start: bytes.len(),
        raw: String::new(),
    });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{lex, normalize, TokenKind};

    #[test]
    fn removes_spaces_and_grouping_and_normalizes_comma() {
        assert_eq!(normalize(" 12`345,5 + 1 ").unwrap(), "12345.5+1");
    }

    #[test]
    fn lexes_exponent_and_operators() {
        let tokens = lex("2.5e-3<>1").unwrap();
        let kinds: Vec<_> = tokens.into_iter().map(|token| token.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Number("2.5e-3".to_owned()),
                TokenKind::NotEqual,
                TokenKind::Number("1".to_owned()),
                TokenKind::End,
            ]
        );
    }

    #[test]
    fn rejects_trailing_separator() {
        assert!(lex("1.").is_err());
        assert!(lex("1,234.56").is_err());
    }
}
