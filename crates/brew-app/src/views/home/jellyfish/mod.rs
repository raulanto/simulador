//! Campo ASCII de medusas: campanas festoneadas y tentáculos ondulantes.

use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Bounds, IntoElement, PathBuilder, Pixels, SharedString, Styled, TextAlign, TextRun,
    Window, fill, font, point, px, rgb,
};

const ACCENT: u32 = 0x73B6FF;
const GLYPHS: &[u8] = b".,:;+=*#%@X$";
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const X: [f32; 5] = [0.08, 0.29, 0.51, 0.73, 0.92];
const Y: [f32; 5] = [0.18, 0.73, 0.35, 0.85, 0.13];
const WIDTH: [f32; 5] = [130.0, 170.0, 220.0, 145.0, 185.0];
const SPEED: [f32; 5] = [0.14, 0.11, 0.13, 0.10, 0.15];
const CELL_X: f32 = 9.0;
const CELL_Y: f32 = 14.0;
const STRAND_LENGTHS: [f32; 8] = [0.82, 1.12, 0.92, 1.28, 0.86, 1.18, 0.76, 1.0];

#[derive(Clone, Copy)]
struct Jelly {
    x: f32,
    top: f32,
    half_width: f32,
    cap_height: f32,
    tentacle_length: f32,
    phase: f32,
}

struct Field {
    bounds: Bounds<Pixels>,
    width: f32,
    height: f32,
    time: f32,
    dark: bool,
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
    };
    if dark {
        window.paint_quad(fill(bounds, rgb(0x05090F)));
    }
    paint_grid(&field, window);
    paint_dither(&field, window);

    let scale = (width / 1280.0).min(height / 800.0).clamp(0.65, 1.4);
    let jellies = std::array::from_fn(|i| {
        let seed = i as f32 * 1.73;
        let drift_x = if still {
            0.0
        } else {
            (time * SPEED[i] + seed).sin() * width * 0.022
        };
        let drift_y = if still {
            0.0
        } else {
            (time * (SPEED[i] + 0.07) + seed).sin() * height * 0.06
        };
        let half_width = WIDTH[i] * scale * 0.5;
        Jelly {
            x: width * X[i] + drift_x,
            top: height * Y[i] + drift_y,
            half_width,
            cap_height: half_width * 0.64,
            tentacle_length: half_width * 1.75,
            phase: seed + time * 0.82,
        }
    });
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
            rgb(ACCENT).opacity(if field.dark { 0.045 } else { 0.055 }),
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
        window.paint_path(path, rgb(ACCENT).opacity(0.07));
    }
}

fn paint_ascii(field: &Field, window: &mut Window, cx: &mut App, jellies: &[Jelly; 5]) {
    static REPORTED: AtomicBool = AtomicBool::new(false);
    const FONT_SIZE: f32 = 14.0;
    let rows = (field.height / CELL_Y).ceil() as usize;
    let cols = (field.width / CELL_X).ceil() as usize;

    for row in 0..rows {
        let y = row as f32 * CELL_Y + CELL_Y * 0.5;
        let mut characters = Vec::with_capacity(cols);
        let mut levels = Vec::with_capacity(cols);
        for col in 0..cols {
            let x = col as f32 * CELL_X + CELL_X * 0.5;
            let mut strength: f32 = 0.0;
            for jelly in jellies {
                strength = strength.max(jelly_intensity(x, y, *jelly));
            }
            let bayer = BAYER[(row % 4) * 4 + col % 4] as f32 / 16.0;
            let threshold = 0.2 + bayer * 0.34;
            let pulse = if field.time == 0.0 {
                1.0
            } else {
                0.9 + ((x * 0.013 + y * 0.009 + field.time * 0.7).sin() + 1.0) * 0.05
            };
            strength *= pulse;
            if strength < threshold {
                characters.push(b' ');
                levels.push(0);
                continue;
            }

            let noise = ((row * 19 + col * 37) % 17) as f32 / 17.0;
            let density = (strength * 0.82 + noise * 0.18).clamp(0.0, 1.0);
            let glyph = (density * (GLYPHS.len() - 1) as f32).round() as usize;
            characters.push(GLYPHS[glyph.min(GLYPHS.len() - 1)]);
            levels.push(if strength > 0.78 {
                2
            } else if strength > 0.48 {
                1
            } else {
                0
            });
        }
        if !characters.iter().any(|c| *c != b' ') {
            continue;
        }

        let text = SharedString::from(String::from_utf8_lossy(&characters).into_owned());
        let runs = text_runs(&levels, field.dark);
        let line = window
            .text_system()
            .shape_line(text, px(FONT_SIZE), &runs, None);
        let origin = point(
            field.bounds.origin.x,
            field.bounds.origin.y + px(row as f32 * CELL_Y),
        );
        if let Err(error) = line.paint(origin, px(CELL_Y), TextAlign::Left, None, window, cx)
            && !REPORTED.swap(true, Ordering::Relaxed)
        {
            eprintln!("No se pudo pintar el campo ASCII: {error}");
        }
    }
}

fn text_runs(levels: &[u8], dark: bool) -> Vec<TextRun> {
    let alpha = if dark {
        [0.14, 0.32, 0.58]
    } else {
        [0.12, 0.22, 0.43]
    };
    vec![TextRun {
        len: levels.len(),
        font: font("monospace"),
        color: rgb(ACCENT)
            .opacity(alpha[levels.iter().copied().max().unwrap_or(0) as usize])
            .into(),
        ..TextRun::default()
    }]
}

fn jelly_intensity(x: f32, y: f32, jelly: Jelly) -> f32 {
    let dx = x - jelly.x;
    let base = jelly.top + jelly.cap_height;
    let rim_wave = (dx / jelly.half_width * 4.5 + jelly.phase).sin();
    let rim_y = base + rim_wave * 3.5;

    if (jelly.top..=rim_y).contains(&y) {
        let depth = ((y - jelly.top) / (rim_y - jelly.top)).clamp(0.0, 1.0);
        let dome = (1.0 - (1.0 - depth).powi(2)).sqrt();
        let rib = (dx * 0.055 + jelly.phase * 0.65).sin();
        let half_at_depth = jelly.half_width * dome * (1.0 + rib * 0.035);
        let edge = (1.0 - dx.abs() / half_at_depth.max(1.0)).clamp(0.0, 1.0);
        if edge > 0.0 {
            let radial_light = (1.0 - (dx / jelly.half_width).powi(2)).max(0.0).sqrt();
            let rim_light = ((y - (rim_y - CELL_Y * 1.4)) / (CELL_Y * 1.4)).clamp(0.0, 1.0);
            return (0.36 + edge * 0.3 + radial_light * 0.14 + rim_light * 0.16).clamp(0.0, 1.0);
        }
    }

    let tail = y - base;
    if tail >= 0.0 {
        let mut intensity: f32 = 0.0;
        for (strand, length_factor) in STRAND_LENGTHS.iter().enumerate() {
            let length = jelly.tentacle_length * length_factor;
            if tail > length {
                continue;
            }
            let progress = tail / length;
            let center = strand_center(jelly, progress, strand);
            let twist = (progress * 8.0 + jelly.phase + strand as f32).sin();
            let radius = 3.2 + twist.abs() * 2.2;
            let filament = (1.0 - (x - center).abs() / (radius + CELL_X * 0.55)).clamp(0.0, 1.0);
            if filament > 0.0 {
                intensity = intensity.max((0.3 + filament * 0.62) * (1.0 - progress * 0.3));
            }
        }
        return intensity;
    }

    0.0
}

fn strand_center(jelly: Jelly, progress: f32, strand: usize) -> f32 {
    let offset =
        (strand as f32 / (STRAND_LENGTHS.len() - 1) as f32 - 0.5) * jelly.half_width * 1.38;
    let phase = jelly.phase + strand as f32 * 1.21;
    let broad_sway = (progress * 5.2 + phase).sin() * (5.0 + progress * 24.0);
    let fine_sway = (progress * 9.0 - phase * 0.7).sin() * 5.5;
    jelly.x + offset + broad_sway + fine_sway
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jelly() -> Jelly {
        Jelly {
            x: 200.0,
            top: 100.0,
            half_width: 60.0,
            cap_height: 42.0,
            tentacle_length: 105.0,
            phase: 0.0,
        }
    }

    #[test]
    fn bell_has_a_rounded_dome_that_widens_to_its_rim() {
        let jelly = jelly();
        let high = jelly.top + jelly.cap_height * 0.2;
        let low = jelly.top + jelly.cap_height * 0.9;

        assert_eq!(
            jelly_intensity(jelly.x + jelly.half_width * 0.8, high, jelly),
            0.0
        );
        assert!(jelly_intensity(jelly.x + jelly.half_width * 0.8, low, jelly) > 0.0);
    }

    #[test]
    fn tentacles_only_draw_near_their_strands_and_sway_with_phase() {
        let mut jelly = jelly();
        let progress = 0.5;
        let strand = 3;
        let y = jelly.top
            + jelly.cap_height
            + jelly.tentacle_length * STRAND_LENGTHS[strand] * progress;
        let first = strand_center(jelly, progress, strand);

        assert!(jelly_intensity(first, y, jelly) > 0.6);
        assert_eq!(jelly_intensity(jelly.x + 150.0, y, jelly), 0.0);

        jelly.phase += 1.0;
        assert!((strand_center(jelly, progress, strand) - first).abs() > 1.0);
    }
}
