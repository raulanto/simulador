//! Campo ASCII de medusas que nadan a latidos, con brillo difuso y destellos. Las lejanas son
//! chicas y lavanda; las cercanas, grandes y cian. El texto se escala para que cada carácter
//! ocupe justo una celda, así la forma no se deforma con la fuente.

mod ink;
mod shape;

use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Bounds, BoxShadow, Hsla, IntoElement, PathBuilder, Pixels, SharedString, Styled,
    TextAlign, Window, fill, font, point, px, rgb, size,
};
use ink::{ACCENTS, fitted, hue, text_runs};
use shape::{CELL_X, CELL_Y, Jelly};

const GLYPHS: &[u8] = b".:'+totx%S8X#@";
use ink::FONT_SIZE;
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const SPARKLE: u8 = 4;
const FRAME: std::time::Duration = std::time::Duration::from_millis(33);
/// Ya hay un cuadro pedido: pintar por otra causa no apila más relojes.
static QUEUED: AtomicBool = AtomicBool::new(false);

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
            if !still && !QUEUED.swap(true, Ordering::Relaxed) {
                // A 30 cuadros por segundo: el fondo no necesita más y así gasta la mitad.
                let handle = window.window_handle();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(FRAME).await;
                    QUEUED.store(false, Ordering::Relaxed);
                    let _ = handle.update(cx, |_, window, _| window.refresh());
                })
                .detach();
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
    paint_vignette(&field, window, cx.theme().colors.bg);
}

/// Oscurece suave el centro para que el título y la lista se lean encima.
fn paint_vignette(field: &Field, window: &mut Window, bg: Hsla) {
    let (w, h) = (field.width * 0.5, field.height * 0.45);
    let origin =
        field.bounds.origin + point(px((field.width - w) / 2.0), px((field.height - h) / 2.0));
    let shadow = BoxShadow {
        color: bg.opacity(0.75),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(w.min(h) * 0.5),
        spread_radius: px(0.0),
        inset: false,
    };
    window.paint_drop_shadows(
        Bounds::new(origin, size(px(w), px(h))),
        px(h * 0.5).into(),
        &[shadow],
    );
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
    for jelly in jellies {
        let (cx, cy) = jelly.bell_center();
        let r = jelly.radius;
        let beat = shape::squeeze(jelly.cycle);
        let alpha = if field.dark { 0.12 } else { 0.06 } * (0.8 + beat * 0.4) * (0.4 + jelly.near);
        let origin = field.bounds.origin + point(px(cx - r * 0.7), px(cy - r * 0.4));
        let bounds = Bounds::new(origin, size(px(r * 1.4), px(r * 0.8)));
        let shadow = BoxShadow {
            color: hue(jelly.near, field.dark).opacity(alpha).into(),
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
    let mono = font(cx.theme().mono_family.clone());
    let id = window.text_system().resolve_font(&mono);
    let advance = window
        .text_system()
        .advance(id, px(FONT_SIZE), 'M')
        .map_or(0.0, |a| f32::from(a.width));
    let font_size = fitted(advance);
    let bg = cx.theme().colors.bg;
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
            // Celda invertida: cuadro claro con el carácter en el color del fondo.
            let accent = (col * 7 + row * 3 + tick).is_multiple_of(11);
            let color = if accent {
                rgb(ACCENTS[(col + row) % 2])
            } else {
                hue(jellies[owner].near, field.dark)
            };
            window.paint_quad(fill(
                Bounds::new(at, size(px(CELL_X), px(CELL_Y - 2.0))),
                color.opacity(0.35 + 0.5 * jellies[owner].near),
            ));
        }

        let text = SharedString::from(String::from_utf8_lossy(&characters).into_owned());
        let near: Vec<f32> = jellies.iter().map(|j| j.near).collect();
        let runs = text_runs(&keys, &near, field.dark, &mono, bg);
        let line = window
            .text_system()
            .shape_line(text, px(font_size), &runs, None);
        let origin = point(field.bounds.origin.x, top);
        if let Err(error) = line.paint(origin, px(CELL_Y), TextAlign::Left, None, window, cx)
            && !REPORTED.swap(true, Ordering::Relaxed)
        {
            crate::app::boot_log::report(&format!("No se pudo pintar el fondo animado: {error}"));
        }
    }
}
