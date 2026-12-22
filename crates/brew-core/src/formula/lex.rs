//! Lector de fórmulas en piezas. Sintaxis de hoja de cálculo en español:
//! - el separador de argumentos es «;»; la coma entre dígitos es decimal («1,5» = 1.5) y el
//!   punto también («1.5»); una coma que no está entre dígitos separa argumentos, así
//!   «SUMA(A1,B1)» y «SUMA(1, 2)» funcionan, pero «MAX(1,2)» es 1,2;
//! - texto entre comillas dobles, con "" para una comilla;
//! - nombres de hoja con espacios entre comillas simples: 'Hoja 1'!A1.
//!
//! `scan` nunca falla (la usa el resaltado mientras se escribe); `lex` rechaza lo que no se lee.

use super::error::{ErrorKind, FormulaError};

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Num(f64),
    Text(String),
    /// Nombre: función, variable, celda (A1, $B$2), hoja o booleano.
    Ident(String),
    /// Nombre de hoja entre comillas simples.
    Quoted(String),
    /// Error escrito: #REF!, #N/A…
    Error(ErrorKind),
    Op(&'static str),
    LParen,
    RParen,
    Sep,
    Colon,
    Bang,
    /// Algo que no se reconoce, con el motivo.
    Bad(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    /// Bytes que ocupa en el texto.
    pub start: usize,
    pub end: usize,
}

const OPS: [&str; 13] = [
    "<=", ">=", "<>", "+", "-", "*", "/", "^", "&", "=", "<", ">", "%",
];

fn ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '$'
}

fn ident_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '$')
}

/// Piezas del texto; lo que no se reconoce sale como `Tok::Bad`.
pub fn scan(src: &str) -> Vec<Token> {
    let chars: Vec<(usize, char)> = src.char_indices().collect();
    let end_of = |i: usize| chars.get(i).map_or(src.len(), |(b, _)| *b);
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (start, c) = chars[i];
        let next = chars.get(i + 1).map(|(_, c)| *c);
        let (tok, len) = if c.is_whitespace() {
            i += 1;
            continue;
        } else if c.is_ascii_digit() || (c == '.' && next.is_some_and(|n| n.is_ascii_digit())) {
            number(&chars, i)
        } else if c == '"' {
            text(&chars, i)
        } else if c == '\'' {
            match chars[i + 1..].iter().position(|(_, c)| *c == '\'') {
                Some(n) => (
                    Tok::Quoted(chars[i + 1..i + 1 + n].iter().map(|(_, c)| c).collect()),
                    n + 2,
                ),
                None => (Tok::Bad("falta cerrar la comilla simple"), chars.len() - i),
            }
        } else if c == '#' {
            let len = 1 + chars[i + 1..]
                .iter()
                .take_while(|(_, c)| c.is_alphanumeric() || matches!(c, '/' | '!' | '?'))
                .count();
            let word: String = chars[i..i + len].iter().map(|(_, c)| c).collect();
            match ErrorKind::from_code(&word) {
                Some(k) => (Tok::Error(k), len),
                None => (Tok::Bad("código de error desconocido"), len.max(1)),
            }
        } else if ident_start(c) {
            let n = chars[i..]
                .iter()
                .take_while(|(_, c)| ident_char(*c))
                .count();
            (
                Tok::Ident(chars[i..i + n].iter().map(|(_, c)| c).collect()),
                n,
            )
        } else {
            let rest = &src[start..];
            match c {
                '(' => (Tok::LParen, 1),
                ')' => (Tok::RParen, 1),
                ';' | ',' => (Tok::Sep, 1),
                ':' => (Tok::Colon, 1),
                '!' => (Tok::Bang, 1),
                _ => match OPS.iter().find(|op| rest.starts_with(**op)) {
                    Some(op) => (Tok::Op(op), op.chars().count()),
                    None => (Tok::Bad("carácter que no se reconoce"), 1),
                },
            }
        };
        out.push(Token {
            tok,
            start,
            end: end_of(i + len),
        });
        i += len;
    }
    out
}

fn number(chars: &[(usize, char)], i: usize) -> (Tok, usize) {
    let mut s = String::new();
    let mut j = i;
    let digit = |k: usize| chars.get(k).is_some_and(|(_, c)| c.is_ascii_digit());
    let mut dot = false;
    while let Some((_, c)) = chars.get(j) {
        match c {
            d if d.is_ascii_digit() => s.push(*d),
            '.' | ',' if !dot && digit(j + 1) && (j == i || digit(j - 1)) => {
                dot = true;
                s.push('.');
            }
            '.' if !dot && j == i => {
                dot = true;
                s.push('.');
            }
            'e' | 'E'
                if digit(j + 1)
                    || (chars
                        .get(j + 1)
                        .is_some_and(|(_, c)| matches!(c, '+' | '-'))
                        && digit(j + 2)) =>
            {
                s.push('e');
                j += 1;
                if let Some((_, sign @ ('+' | '-'))) = chars.get(j) {
                    s.push(*sign);
                    j += 1;
                }
                while digit(j) {
                    s.push(chars[j].1);
                    j += 1;
                }
                break;
            }
            _ => break,
        }
        j += 1;
    }
    match s.parse() {
        Ok(v) => (Tok::Num(v), j - i),
        Err(_) => (Tok::Bad("número mal escrito"), (j - i).max(1)),
    }
}

fn text(chars: &[(usize, char)], i: usize) -> (Tok, usize) {
    let mut s = String::new();
    let mut j = i + 1;
    while let Some((_, c)) = chars.get(j) {
        if *c == '"' {
            if chars.get(j + 1).is_some_and(|(_, c)| *c == '"') {
                s.push('"');
                j += 2;
                continue;
            }
            return (Tok::Text(s), j + 1 - i);
        }
        s.push(*c);
        j += 1;
    }
    (Tok::Bad("falta cerrar las comillas"), j - i)
}

/// Piezas, o el primer error con su posición.
pub fn lex(src: &str) -> Result<Vec<Token>, FormulaError> {
    let toks = scan(src);
    match toks.iter().find_map(|t| match t.tok {
        Tok::Bad(why) => Some((why, t.start)),
        _ => None,
    }) {
        Some((why, at)) => Err(FormulaError::syntax(why, at)),
        None => Ok(toks),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(s: &str) -> Vec<Tok> {
        scan(s).into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn a_comma_between_digits_is_decimal_and_otherwise_separates() {
        assert_eq!(kinds("1,5"), vec![Tok::Num(1.5)]);
        assert_eq!(kinds("1.25e2"), vec![Tok::Num(125.0)]);
        assert_eq!(
            kinds("SUMA(A1,B1;2)"),
            vec![
                Tok::Ident("SUMA".into()),
                Tok::LParen,
                Tok::Ident("A1".into()),
                Tok::Sep,
                Tok::Ident("B1".into()),
                Tok::Sep,
                Tok::Num(2.0),
                Tok::RParen
            ]
        );
        assert_eq!(kinds("1, 2").len(), 3);
    }

    #[test]
    fn texts_sheets_errors_and_operators() {
        assert_eq!(
            kinds(r#""di ""hola""""#),
            vec![Tok::Text("di \"hola\"".into())]
        );
        assert_eq!(
            kinds("'Hoja 1'!A1"),
            vec![
                Tok::Quoted("Hoja 1".into()),
                Tok::Bang,
                Tok::Ident("A1".into())
            ]
        );
        assert_eq!(kinds("#DIV/0!"), vec![Tok::Error(ErrorKind::Div0)]);
        assert_eq!(kinds("#N/A"), vec![Tok::Error(ErrorKind::NotAvailable)]);
        assert_eq!(kinds("#REF!+1")[0], Tok::Error(ErrorKind::Ref));
        assert_eq!(kinds("a<=b")[1], Tok::Op("<="));
        assert!(lex("\"abierta").is_err());
        assert_eq!(lex("1 @ 2").map_err(|e| e.at), Err(Some(2)));
    }
}
