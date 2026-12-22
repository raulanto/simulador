//! De piezas a árbol, con la precedencia de una hoja de cálculo (de menor a mayor):
//! comparación, «&», suma y resta, producto y división, «^» (asocia a la izquierda), signo
//! y «%». Como en las hojas de cálculo, el signo va antes que la potencia: -2^2 = 4.

use super::error::{ErrorKind, FormulaError};
use super::lex::{Tok, Token, lex};
use super::refs::{CellRef, parse_cell};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Text(String),
    Bool(bool),
    Error(ErrorKind),
    Cell(CellRef),
    Range(CellRef, CellRef),
    /// Variable con nombre del proyecto.
    Name(String),
    /// Función, con el nombre en mayúsculas como se escribió.
    Call(String, Vec<Expr>),
    Neg(Box<Expr>),
    Percent(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
}

impl Expr {
    /// Recorre el árbol en orden.
    pub fn walk(&self, f: &mut impl FnMut(&Expr)) {
        f(self);
        match self {
            Self::Call(_, args) => args.iter().for_each(|a| a.walk(f)),
            Self::Neg(e) | Self::Percent(e) => e.walk(f),
            Self::Bin(_, a, b) => {
                a.walk(f);
                b.walk(f);
            }
            _ => {}
        }
    }
}

fn binop(op: &str) -> Option<(u8, BinOp)> {
    Some(match op {
        "=" => (1, BinOp::Eq),
        "<>" => (1, BinOp::Ne),
        "<" => (1, BinOp::Lt),
        "<=" => (1, BinOp::Le),
        ">" => (1, BinOp::Gt),
        ">=" => (1, BinOp::Ge),
        "&" => (2, BinOp::Concat),
        "+" => (3, BinOp::Add),
        "-" => (3, BinOp::Sub),
        "*" => (4, BinOp::Mul),
        "/" => (4, BinOp::Div),
        "^" => (5, BinOp::Pow),
        _ => return None,
    })
}

const UNARY: u8 = 6;
const PERCENT: u8 = 7;

struct Parser {
    toks: Vec<Token>,
    i: usize,
    len: usize,
}

/// Lee una fórmula; el «=» del principio es opcional.
pub fn parse(src: &str) -> Result<Expr, FormulaError> {
    let body = src.trim_start();
    let skip = src.len() - body.len() + usize::from(body.starts_with('='));
    let mut toks = lex(&src[skip..])?;
    for t in &mut toks {
        t.start += skip;
        t.end += skip;
    }
    let mut p = Parser {
        toks,
        i: 0,
        len: src.len(),
    };
    if p.toks.is_empty() {
        return Err(FormulaError::syntax("la fórmula está vacía", src.len()));
    }
    let e = p.expr(0)?;
    match p.toks.get(p.i) {
        Some(t) => Err(FormulaError::syntax(
            format!("sobra «{}»", &src[t.start..t.end]),
            t.start,
        )),
        None => Ok(e),
    }
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i).map(|t| &t.tok)
    }

    fn at(&self) -> usize {
        self.toks.get(self.i).map_or(self.len, |t| t.start)
    }

    fn next(&mut self) -> Result<Tok, FormulaError> {
        let t = self
            .toks
            .get(self.i)
            .map(|t| t.tok.clone())
            .ok_or_else(|| FormulaError::syntax("falta un valor al final", self.len))?;
        self.i += 1;
        Ok(t)
    }

    fn expect(&mut self, want: &Tok, what: &str) -> Result<(), FormulaError> {
        let at = self.at();
        match self.next() {
            Ok(t) if &t == want => Ok(()),
            _ => Err(FormulaError::syntax(format!("falta {what}"), at)),
        }
    }

    fn expr(&mut self, min: u8) -> Result<Expr, FormulaError> {
        let mut lhs = self.prefix()?;
        while let Some(Tok::Op(op)) = self.peek() {
            let op = *op;
            if op == "%" {
                if PERCENT < min {
                    break;
                }
                self.i += 1;
                lhs = Expr::Percent(Box::new(lhs));
                continue;
            }
            let Some((bp, bop)) = binop(op) else {
                return Err(FormulaError::syntax(
                    format!("operador «{op}» fuera de lugar"),
                    self.at(),
                ));
            };
            if bp < min {
                break;
            }
            self.i += 1;
            let rhs = self.expr(bp + 1)?;
            lhs = Expr::Bin(bop, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn prefix(&mut self) -> Result<Expr, FormulaError> {
        let at = self.at();
        match self.next()? {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::Text(t) => Ok(Expr::Text(t)),
            Tok::Error(k) => Ok(Expr::Error(k)),
            Tok::Op("-") => Ok(Expr::Neg(Box::new(self.expr(UNARY)?))),
            Tok::Op("+") => self.expr(UNARY),
            Tok::LParen => {
                let e = self.expr(0)?;
                self.expect(&Tok::RParen, "cerrar el paréntesis")?;
                Ok(e)
            }
            Tok::Quoted(sheet) => {
                self.expect(&Tok::Bang, "«!» después del nombre de la hoja")?;
                self.reference(Some(sheet))
            }
            Tok::Ident(name) => match self.peek() {
                Some(Tok::LParen) => {
                    self.i += 1;
                    self.call(name.to_uppercase())
                }
                Some(Tok::Bang) => {
                    self.i += 1;
                    self.reference(Some(name))
                }
                _ => {
                    if parse_cell(&name).is_some() {
                        self.i -= 1;
                        return self.reference(None);
                    }
                    match name.to_uppercase().as_str() {
                        "VERDADERO" | "TRUE" => Ok(Expr::Bool(true)),
                        "FALSO" | "FALSE" => Ok(Expr::Bool(false)),
                        _ => Ok(Expr::Name(name)),
                    }
                }
            },
            Tok::RParen => Err(FormulaError::syntax("sobra «)» o falta un valor", at)),
            Tok::Sep => Err(FormulaError::syntax("falta un valor antes de «;»", at)),
            _ => Err(FormulaError::syntax("se esperaba un valor", at)),
        }
    }

    /// Celda o rango; la hoja ya se leyó.
    fn reference(&mut self, sheet: Option<String>) -> Result<Expr, FormulaError> {
        let cell = |p: &mut Self| -> Result<CellRef, FormulaError> {
            let at = p.at();
            match p.next() {
                Ok(Tok::Ident(s)) => parse_cell(&s).ok_or_else(|| {
                    FormulaError::new(ErrorKind::Ref, format!("«{s}» no es una celda"))
                }),
                _ => Err(FormulaError::syntax("se esperaba una celda como A1", at)),
            }
        };
        let mut a = cell(self)?;
        a.sheet = sheet;
        if self.peek() != Some(&Tok::Colon) {
            return Ok(Expr::Cell(a));
        }
        self.i += 1;
        let mut b = cell(self)?;
        b.sheet = a.sheet.clone();
        Ok(Expr::Range(a, b))
    }

    fn call(&mut self, name: String) -> Result<Expr, FormulaError> {
        let mut args = Vec::new();
        if self.peek() == Some(&Tok::RParen) {
            self.i += 1;
            return Ok(Expr::Call(name, args));
        }
        loop {
            args.push(self.expr(0)?);
            let at = self.at();
            match self.next() {
                Ok(Tok::Sep) => continue,
                Ok(Tok::RParen) => return Ok(Expr::Call(name, args)),
                _ => {
                    return Err(FormulaError::syntax(
                        format!("falta «;» o «)» en {name}"),
                        at,
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: f64) -> Box<Expr> {
        Box::new(Expr::Num(v))
    }

    #[test]
    fn precedence_follows_spreadsheets() {
        assert_eq!(
            parse("=1+2*3").ok(),
            Some(Expr::Bin(
                BinOp::Add,
                n(1.0),
                Box::new(Expr::Bin(BinOp::Mul, n(2.0), n(3.0)))
            ))
        );
        // El signo va antes que la potencia, y «^» asocia a la izquierda.
        assert_eq!(
            parse("-2^2").ok(),
            Some(Expr::Bin(BinOp::Pow, Box::new(Expr::Neg(n(2.0))), n(2.0)))
        );
        assert!(matches!(
            parse("2^3^2"),
            Ok(Expr::Bin(BinOp::Pow, a, _)) if matches!(*a, Expr::Bin(BinOp::Pow, ..))
        ));
        assert!(matches!(parse("1<2&\"a\""), Ok(Expr::Bin(BinOp::Lt, ..))));
        assert!(matches!(parse("50%"), Ok(Expr::Percent(_))));
    }

    #[test]
    fn references_names_and_calls() {
        assert!(matches!(parse("A1:B5"), Ok(Expr::Range(..))));
        let Ok(Expr::Cell(c)) = parse("'Hoja 2'!$C$3") else {
            panic!("celda con hoja")
        };
        assert_eq!(c.sheet.as_deref(), Some("Hoja 2"));
        assert!(matches!(parse("Costos!A1:A3"), Ok(Expr::Range(a, b)) if b.sheet == a.sheet));
        assert_eq!(
            parse("rendimiento").ok(),
            Some(Expr::Name("rendimiento".into()))
        );
        assert_eq!(parse("verdadero").ok(), Some(Expr::Bool(true)));
        let Ok(Expr::Call(f, args)) = parse("si.error(1/0; 2)") else {
            panic!("llamada")
        };
        assert_eq!((f.as_str(), args.len()), ("SI.ERROR", 2));
        assert_eq!(parse("PI()").ok(), Some(Expr::Call("PI".into(), vec![])));
    }

    #[test]
    fn syntax_errors_say_where() {
        for (src, at) in [("1+", 2), ("(1+2", 4), ("SUMA(1;", 7), ("1 2", 2), ("", 0)] {
            let e = parse(src).expect_err(src);
            assert_eq!((e.kind, e.at), (ErrorKind::Syntax, Some(at)), "{src}: {e}");
        }
        assert_eq!(parse("Hoja!ZZZZ1").map_err(|e| e.kind), Err(ErrorKind::Ref));
    }
}
