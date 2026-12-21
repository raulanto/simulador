//! Campo ASCII de medusas que nadan a latidos, con brillo difuso y destellos.

mod shape;

use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Bounds, BoxShadow, Hsla, IntoElement, PathBuilder, Pixels, Rgba, SharedString, Styled,
    TextAlign, TextRun, Window, fill, font, point, px, rgb, size,
};
use shape::{CELL_X, CELL_Y, Jelly};

const HUES: [u32; 5] = [0xA8A29E, 0xD6D3D1, 0x78716C, 0xD6D3D1, 0xA8A29E];
const GLYPHS: &[u8] = b".':;+otx%XS8#@";
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const SPARKLE: u8 = 4;

struct Field {
    bounds: Bounds<Pixels>,
    width: f32,
    height: f32,
    time: f32,
    dark: bool,
    accent: Hsla,
}

pub fn background(cx: &App) -> impl IntoElement {
    let still = cx.theme().reduced_motion;
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            paint_field(bounds, window, cx, still);
            if !still {
                window.request_animation_frame();
            }
        },
    )
    .absolute()
    .inset_0()
}

fn paint_field(bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App, still: bool) {
    static START: OnceLock<Instant> = OnceLock::new();
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if width <= 0.0 || height <= 0.0 {
        return;
    }

    let dark = cx.theme().is_dark();
    let time = if still {
        0.0
    } else {
        START.get_or_init(Instant::now).elapsed().as_secs_f32()
    };
    let field = Field {
        bounds,
        width,
        height,
        time,
        dark,
        accent: cx.theme().colors.accent,
    };
    window.paint_quad(fill(bounds, cx.theme().colors.bg));
    paint_grid(&field, window);
    paint_dither(&field, window);

    let scale = (width / 1280.0).min(height / 800.0).clamp(0.65, 1.4);
    let jellies: Vec<Jelly> = (0..shape::count())
        .map(|i| shape::place(i, width, height, time, scale))
        .collect();
    paint_glow(&field, window, &jellies);
    paint_ascii(&field, window, cx, &jellies);
}

fn paint_grid(field: &Field, window: &mut Window) {
    const GRID: f32 = 14.0;
    let mut lines = PathBuilder::stroke(px(1.0));
    let mut x = field.bounds.origin.x;
    while f32::from(x - field.bounds.origin.x) <= field.width {
        lines.move_to(point(x, field.bounds.origin.y));
        lines.line_to(point(x, field.bounds.origin.y + px(field.height)));
        x += px(GRID);
    }
    let mut y = field.bounds.origin.y;
    while f32::from(y - field.bounds.origin.y) <= field.height {
        lines.move_to(point(field.bounds.origin.x, y));
        lines.line_to(point(field.bounds.origin.x + px(field.width), y));
        y += px(GRID);
    }
    if let Ok(path) = lines.build() {
        window.paint_path(
            path,
            field.accent.opacity(if field.dark { 0.045 } else { 0.055 }),
        );
    }
}

fn paint_dither(field: &Field, window: &mut Window) {
    let mut dots = PathBuilder::fill();
    let mut row = 0usize;
    let mut y = 12.0;
    while y < field.height {
        let mut col = 0usize;
        let mut x = 12.0;
        while x < field.width {
            let wave = 0.32 + ((x * 0.017 + y * 0.021 - field.time * 0.55).sin() + 1.0) * 0.22;
            let threshold = (f32::from(BAYER[(row % 4) * 4 + col % 4]) + 0.5) / 16.0;
            if wave > threshold {
                let at = point(field.bounds.origin.x + px(x), field.bounds.origin.y + px(y));
                dots.move_to(at);
                dots.line_to(point(at.x + px(2.0), at.y));
                dots.line_to(point(at.x + px(2.0), at.y + px(2.0)));
                dots.line_to(point(at.x, at.y + px(2.0)));
                dots.close();
            }
            col += 1;
            x += 25.0;
        }
        row += 1;
        y += 25.0;
    }
    if let Ok(path) = dots.build() {
        window.paint_path(path, field.accent.opacity(0.07));
    }
}

/// Halo difuso detrás de cada campana, más intenso cuando se contrae.
fn paint_glow(field: &Field, window: &mut Window, jellies: &[Jelly]) {
    for (i, jelly) in jellies.iter().enumerate() {
        let (cx, cy) = jelly.bell_center();
        let r = jelly.radius;
        let beat = shape::squeeze(jelly.cycle);
        let alpha = if field.dark { 0.10 } else { 0.06 } * (0.8 + beat * 0.4);
        let origin = field.bounds.origin + point(px(cx - r * 0.7), px(cy - r * 0.4));
        let bounds = Bounds::new(origin, size(px(r * 1.4), px(r * 0.8)));
        let shadow = BoxShadow {
            color: rgb(HUES[i]).opacity(alpha).into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(r * 0.7),
            spread_radius: px(0.0),
            inset: false,
        };
        window.paint_drop_shadows(bounds, px(r * 0.5).into(), &[shadow]);
    }
}

fn paint_ascii(field: &Field, window: &mut Window, cx: &mut App, jellies: &[Jelly]) {
    static REPORTED: AtomicBool = AtomicBool::new(false);
    const FONT_SIZE: f32 = 14.0;
    let rows = (field.height / CELL_Y).ceil() as usize;
    let cols = (field.width / CELL_X).ceil() as usize;
    let tick = (field.time * 1.5) as usize;

    for row in 0..rows {
        let y = row as f32 * CELL_Y + CELL_Y * 0.5;
        let mut characters = Vec::with_capacity(cols);
        // (medusa, nivel) por celda; las vacías heredan el de su vecina para no partir tramos.
        let mut keys: Vec<(usize, u8)> = Vec::with_capacity(cols);
        let mut sparkles = Vec::new();
        for col in 0..cols {
            let x = col as f32 * CELL_X + CELL_X * 0.5;
            let (mut strength, mut owner) = (0.0_f32, 0usize);
            for (i, jelly) in jellies.iter().enumerate() {
                let s = jelly.intensity(x, y);
                if s > strength {
                    (strength, owner) = (s, i);
                }
            }
            let bayer = f32::from(BAYER[(row % 4) * 4 + col % 4]) / 16.0;
            let threshold = 0.2 + bayer * 0.34;
            if field.time != 0.0 {
                strength *= 0.9 + ((x * 0.013 + y * 0.009 + field.time * 0.7).sin() + 1.0) * 0.05;
            }
            if strength < threshold {
                characters.push(b' ');
                keys.push(keys.last().copied().unwrap_or((owner, 0)));
                continue;
            }

            let noise = ((row * 19 + col * 37) % 17) as f32 / 17.0;
            let density = (strength * 0.78 + noise * 0.22).clamp(0.0, 1.0);
            let glyph = (density * (GLYPHS.len() - 1) as f32).round() as usize;
            characters.push(GLYPHS[glyph.min(GLYPHS.len() - 1)]);
            let level = match strength {
                s if s > 0.7 && (row * 31 + col * 17 + tick * 13).is_multiple_of(53) => SPARKLE,
                s if s > 0.78 => 3,
                s if s > 0.58 => 2,
                s if s > 0.4 => 1,
                _ => 0,
            };
            if level == SPARKLE {
                sparkles.push((col, owner));
            }
            keys.push((owner, level));
        }
        if !characters.iter().any(|c| *c != b' ') {
            continue;
        }

        let top = field.bounds.origin.y + px(row as f32 * CELL_Y);
        for (col, owner) in sparkles {
            let at = point(
                field.bounds.origin.x + px(col as f32 * CELL_X),
                top + px(1.0),
            );
            let hue = rgb(HUES[owner]);
            window.paint_quad(
                fill(
                    Bounds::new(at, size(px(CELL_X), px(CELL_Y - 2.0))),
                    hue.opacity(0.16),
                )
                .border_widths(px(1.0))
                .border_color(hue.opacity(0.45)),
            );
        }

        let text = SharedString::from(String::from_utf8_lossy(&characters).into_owned());
        let runs = text_runs(&keys, field.dark);
        let line = window
            .text_system()
            .shape_line(text, px(FONT_SIZE), &runs, None);
        let origin = point(field.bounds.origin.x, top);
        if let Err(error) = line.paint(origin, px(CELL_Y), TextAlign::Left, None, window, cx)
            && !REPORTED.swap(true, Ordering::Relaxed)
        {
            eprintln!("No se pudo pintar el campo ASCII: {error}");
        }
    }
}

/// Un tramo de texto por cada racha de celdas de la misma medusa y el mismo brillo.
fn text_runs(keys: &[(usize, u8)], dark: bool) -> Vec<TextRun> {
    let alpha = if dark {
        [0.16, 0.3, 0.5, 0.72, 0.95]
    } else {
        [0.14, 0.22, 0.36, 0.5, 0.7]
    };
    let mut runs: Vec<(usize, (usize, u8))> = Vec::new();
    for key in keys {
        match runs.last_mut() {
            Some((len, last)) if last == key => *len += 1,
            _ => runs.push((1, *key)),
        }
    }
    runs.into_iter()
        .map(|(len, (owner, level))| {
            let color: Rgba = rgb(HUES[owner]).opacity(alpha[level as usize]);
            TextRun {
                len,
                font: font("monospace"),
                color: color.into(),
                ..TextRun::default()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_cover_every_cell_and_split_on_owner_or_level() {
        let keys = [(0, 1), (0, 1), (1, 1), (1, 3), (1, 3)];
        let runs = text_runs(&keys, true);
        assert_eq!(runs.iter().map(|r| r.len).collect::<Vec<_>>(), [2, 1, 2]);
    }
}
