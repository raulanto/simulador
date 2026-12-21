//! La hoja normalizada sobre el plano: borde del papel, marco (20 mm a la izquierda, 10 en los
//! demás lados), zonas de referencia ISO 5457 con números arriba y abajo y letras a los lados,
//! cuadro de rotulación ISO 7200 abajo a la derecha, tabla de revisiones encima y notas
//! generales numeradas. Todo se mide en mm de papel y se lleva al plano con la escala.

use brew_core::drawing::{MARGIN, MARGIN_LEFT, Sheet, TITLE_W};
use brew_core::{Plant, PositionMm};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use super::stroke::Stroke;
use crate::app::PlantWindow;
use crate::scale;

/// Alto de las filas del cuadro, de la tabla de revisiones y de las notas, en mm de papel.
const ROWS: [f64; 5] = [10.0, 8.0, 8.0, 7.0, 7.0];
const REV_ROW: f64 = 6.0;
const NOTE_ROW: f64 = 5.0;
/// Por debajo de este tamaño (px) el texto de la hoja no se lee y se omite.
const MIN_TEXT: f32 = 6.0;

struct Paper<'a> {
    sheet: &'a Sheet,
    view: ely_gpui_component::canvas::Viewport,
}

impl Paper<'_> {
    fn at(&self, x: f64, y: f64) -> (f32, f32) {
        let s = self.sheet;
        self.view.to_view(scale::to_canvas(PositionMm {
            x: s.origin.x + s.to_plant(x),
            y: s.origin.y + s.to_plant(y),
        }))
    }

    /// Un largo en mm de papel, en px.
    fn len(&self, mm: f64) -> f32 {
        scale::len(self.sheet.to_plant(mm)) * self.view.zoom
    }
}

fn text(at: (f32, f32), size: f32, value: String, color: gpui::Hsla) -> AnyElement {
    div()
        .absolute()
        .left(px(at.0))
        .top(px(at.1))
        .text_size(px(size))
        .line_height(px(size * 1.2))
        .whitespace_nowrap()
        .text_color(color)
        .child(value)
        .into_any_element()
}

pub fn sheet(w: &PlantWindow, plant: &Plant, cx: &App) -> (Vec<Stroke>, Vec<AnyElement>) {
    let s = &plant.project.drawing.sheet;
    if !s.show || s.scale == 0 || !w.pid.show_sheet {
        return (vec![], vec![]);
    }
    let colors = &cx.theme().colors;
    let (ink, faint) = (colors.fg, colors.fg_muted);
    let p = Paper {
        sheet: s,
        view: w.viewport,
    };
    let (pw, ph) = s.paper_mm();
    let (fx0, fy0, fx1, fy1) = (MARGIN_LEFT, MARGIN, pw - MARGIN, ph - MARGIN);
    let thin = 1.0_f32;
    let thick = p.len(0.7).max(1.5);
    let mut lines = vec![
        Stroke::rect(p.at(0.0, 0.0), p.at(pw, ph), thin, faint),
        Stroke::rect(p.at(fx0, fy0), p.at(fx1, fy1), thick, ink),
    ];
    let mut texts = Vec::new();
    let small = p.len(3.5);
    let show_text = small >= MIN_TEXT;
    // Zonas: marcas desde el marco hacia el borde y su número o letra en el margen.
    let (cols, rows) = s.zones();
    for i in 0..=cols {
        let x = fx0 + (fx1 - fx0) * f64::from(i) / f64::from(cols);
        lines.push(Stroke::line(vec![p.at(x, 0.0), p.at(x, fy0)], thin, faint));
        lines.push(Stroke::line(vec![p.at(x, fy1), p.at(x, ph)], thin, faint));
        if show_text && i < cols {
            let mid = x + (fx1 - fx0) / f64::from(cols) / 2.0;
            for y in [fy0 / 2.0, fy1 + MARGIN / 2.0] {
                let (cx_, cy_) = p.at(mid, y);
                texts.push(text(
                    (cx_ - small / 3.0, cy_ - small / 2.0),
                    small,
                    (i + 1).to_string(),
                    faint,
                ));
            }
        }
    }
    for j in 0..=rows {
        let y = fy0 + (fy1 - fy0) * f64::from(j) / f64::from(rows);
        lines.push(Stroke::line(vec![p.at(0.0, y), p.at(fx0, y)], thin, faint));
        lines.push(Stroke::line(vec![p.at(fx1, y), p.at(pw, y)], thin, faint));
        if show_text && j < rows {
            let mid = y + (fy1 - fy0) / f64::from(rows) / 2.0;
            let letter = char::from(b'A' + (j.min(25) as u8)).to_string();
            for x in [fx0 / 2.0, fx1 + MARGIN / 2.0] {
                let (cx_, cy_) = p.at(x, mid);
                texts.push(text(
                    (cx_ - small / 3.0, cy_ - small / 2.0),
                    small,
                    letter.clone(),
                    faint,
                ));
            }
        }
    }
    title_block(
        &p,
        (fx1, fy1),
        &mut lines,
        &mut texts,
        show_text,
        (ink, faint),
    );
    (lines, texts)
}

/// Cuadro de rotulación con la esquina inferior derecha en `(x1, y1)`, revisiones y notas encima.
fn title_block(
    p: &Paper,
    (x1, y1): (f64, f64),
    lines: &mut Vec<Stroke>,
    texts: &mut Vec<AnyElement>,
    show_text: bool,
    (ink, faint): (gpui::Hsla, gpui::Hsla),
) {
    let s = p.sheet;
    let t = &s.title;
    let x0 = x1 - TITLE_W;
    let height: f64 = ROWS.iter().sum();
    let mut y = y1 - height;
    let thick = p.len(0.5).max(1.2);
    lines.push(Stroke::rect(p.at(x0, y), p.at(x1, y1), thick, ink));
    let sheet_text = format!("{} de {}", t.sheet, t.sheets);
    let cells: [Vec<(f64, &str, String)>; 5] = [
        vec![(TITLE_W, "Título", t.title.clone())],
        vec![(TITLE_W, "", t.subtitle.clone())],
        vec![
            (70.0, "Número de plano", t.number.clone()),
            (30.0, "Revisión", s.revision().to_string()),
            (40.0, "Escala", s.scale_text()),
            (40.0, "Hoja", sheet_text),
        ],
        vec![
            (45.0, "Dibujó", t.drawn_by.clone()),
            (45.0, "Revisó", t.checked_by.clone()),
            (45.0, "Aprobó", t.approved_by.clone()),
            (45.0, "Fecha", t.date.clone()),
        ],
        vec![(TITLE_W, "Propietario", t.owner.clone())],
    ];
    for (row, h) in cells.iter().zip(ROWS) {
        lines.push(Stroke::line(vec![p.at(x0, y), p.at(x1, y)], 1.0, ink));
        let mut x = x0;
        for (wid, caption, value) in row {
            lines.push(Stroke::line(vec![p.at(x, y), p.at(x, y + h)], 1.0, ink));
            if show_text {
                let cap = p.len(1.8);
                let big = p.len(if h >= 10.0 { 5.0 } else { 3.0 });
                if cap >= MIN_TEXT && !caption.is_empty() {
                    texts.push(text(
                        p.at(x + 1.0, y + 0.5),
                        cap,
                        caption.to_string(),
                        faint,
                    ));
                }
                texts.push(text(
                    p.at(x + 1.5, y + h - h * 0.62),
                    big,
                    value.clone(),
                    ink,
                ));
            }
            x += wid;
        }
        y += h;
    }
    // Revisiones encima del cuadro, la más nueva arriba.
    let revs = s.revisions.len();
    let top = y1 - height - REV_ROW * (revs as f64 + 1.0);
    if revs > 0 {
        lines.push(Stroke::rect(p.at(x0, top), p.at(x1, y1 - height), 1.0, ink));
        let widths = [15.0, 30.0, 105.0, 30.0];
        let header = ["Rev.", "Fecha", "Descripción", "Por"].map(String::from);
        let rows = std::iter::once(header).chain(s.revisions.iter().rev().map(|r| {
            [
                r.code.clone(),
                r.date.clone(),
                r.description.clone(),
                r.by.clone(),
            ]
        }));
        for (k, row) in rows.enumerate() {
            let ry = top + REV_ROW * k as f64;
            lines.push(Stroke::line(vec![p.at(x0, ry), p.at(x1, ry)], 1.0, ink));
            let mut x = x0;
            for (wid, value) in widths.iter().zip(row) {
                lines.push(Stroke::line(
                    vec![p.at(x, ry), p.at(x, ry + REV_ROW)],
                    1.0,
                    ink,
                ));
                if show_text {
                    texts.push(text(
                        p.at(x + 1.0, ry + 1.2),
                        p.len(2.5),
                        value,
                        if k == 0 { faint } else { ink },
                    ));
                }
                x += wid;
            }
        }
    }
    // Notas generales encima de las revisiones.
    if show_text && !s.notes.is_empty() {
        let base = top - NOTE_ROW * (s.notes.len() as f64 + 1.5);
        texts.push(text(
            p.at(x0, base),
            p.len(3.0),
            "NOTAS GENERALES".into(),
            ink,
        ));
        for (i, n) in s.notes.iter().enumerate() {
            let ny = base + NOTE_ROW * (i as f64 + 1.2);
            texts.push(text(
                p.at(x0, ny),
                p.len(2.5),
                format!("{}. {n}", i + 1),
                ink,
            ));
        }
    }
}
