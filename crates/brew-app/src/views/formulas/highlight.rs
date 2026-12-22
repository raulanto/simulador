//! Resaltado de fórmulas en los campos: funciones, referencias, números, textos, operadores
//! y errores, con los colores del tema; lo que no se lee va con fondo de error.

use std::ops::Range;

use brew_core::formula::docs::function;
use brew_core::formula::{Tok, parse, parse_cell, scan};
use ely_gpui_component::forms::Highlight;
use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, FontWeight};

/// Para el campo de una variable: siempre es fórmula.
pub fn formula(text: &str, cx: &App) -> Vec<(Range<usize>, Highlight)> {
    spans(text, cx)
}

/// Para la barra de una hoja: solo si empieza con «=».
pub fn cell(text: &str, cx: &App) -> Vec<(Range<usize>, Highlight)> {
    if text.trim_start().starts_with('=') {
        spans(text, cx)
    } else {
        Vec::new()
    }
}

fn spans(text: &str, cx: &App) -> Vec<(Range<usize>, Highlight)> {
    let c = &cx.theme().colors;
    let bold = |color| Highlight {
        weight: Some(FontWeight::SEMIBOLD),
        ..Highlight::new(color)
    };
    let bad = Highlight {
        background: Some(c.danger_subtle),
        ..Highlight::new(c.danger)
    };
    let toks = scan(text);
    let error_at = parse(text).err().and_then(|e| e.at);
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let next = toks.get(i + 1).map(|t| &t.tok);
        let h = match &t.tok {
            Tok::Num(_) => Highlight::new(c.info),
            Tok::Text(_) => Highlight::new(c.success),
            Tok::Ident(name) if next == Some(&Tok::LParen) => {
                if function(name).is_some() {
                    bold(c.link)
                } else {
                    bad
                }
            }
            Tok::Ident(_) | Tok::Quoted(_) if next == Some(&Tok::Bang) => Highlight::new(c.warning),
            Tok::Ident(name) if parse_cell(name).is_some() => Highlight::new(c.warning),
            Tok::Ident(_) => bold(c.fg),
            Tok::Quoted(_) => Highlight::new(c.warning),
            Tok::Error(_) | Tok::Bad(_) => bad,
            _ => Highlight::new(c.fg_muted),
        };
        let h = if error_at.is_some_and(|at| (t.start..t.end.max(t.start + 1)).contains(&at)) {
            bad
        } else {
            h
        };
        out.push((t.start..t.end, h));
    }
    out
}
