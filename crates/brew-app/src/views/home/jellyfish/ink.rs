//! Tinta del campo: color por cercanía (lavanda lejos, cian cerca), acentos, tamaño de letra
//! que cabe justo en una celda y los tramos de color de cada fila.

use gpui::{Font, Hsla, Rgba, TextRun, rgb};

use super::SPARKLE;
use super::shape::CELL_X;

/// Lejana → cercana, en tema oscuro y en claro.
pub(super) const FAR: [u32; 2] = [0xA78BFA, 0x7C3AED];
pub(super) const NEAR: [u32; 2] = [0x5EEAD4, 0x0F766E];
/// Acentos ocasionales de los destellos: amarillo y rosa.
pub(super) const ACCENTS: [u32; 2] = [0xFDE68A, 0xF9A8D4];
pub(super) const FONT_SIZE: f32 = 13.0;

/// Color de una medusa según su cercanía: mezcla de lavanda (lejos) a cian (cerca).
pub(super) fn hue(near: f32, dark: bool) -> Rgba {
    let t = usize::from(!dark);
    let (a, b) = (rgb(FAR[t]), rgb(NEAR[t]));
    let mix = |x: f32, y: f32| x + (y - x) * near.clamp(0.0, 1.0);
    Rgba {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: 1.0,
    }
}

/// Tamaño de letra para que un carácter avance exactamente `CELL_X`.
pub(super) fn fitted(advance: f32) -> f32 {
    if advance > 0.0 {
        (FONT_SIZE * CELL_X / advance).clamp(8.0, 20.0)
    } else {
        FONT_SIZE
    }
}

/// Un tramo de texto por cada racha de celdas de la misma medusa y el mismo brillo.
pub(super) fn text_runs(
    keys: &[(usize, u8)],
    near: &[f32],
    dark: bool,
    mono: &Font,
    bg: Hsla,
) -> Vec<TextRun> {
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
            let depth = near.get(owner).copied().unwrap_or(1.0);
            let color: Hsla = if level == SPARKLE {
                bg
            } else {
                hue(depth, dark)
                    .opacity(alpha[level as usize] * (0.45 + 0.55 * depth))
                    .into()
            };
            TextRun {
                len,
                font: mono.clone(),
                color,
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
        let runs = text_runs(&keys, &[1.0, 0.2], true, &gpui::font("Mono"), gpui::black());
        assert_eq!(runs.iter().map(|r| r.len).collect::<Vec<_>>(), [2, 1, 2]);
    }

    #[test]
    fn text_fits_the_cell_and_depth_moves_from_lavender_to_cyan() {
        // Una fuente que avanza 7,8 px a 13 px se agranda hasta avanzar justo una celda.
        let size = fitted(7.8);
        assert!((7.8 * size / FONT_SIZE - CELL_X).abs() < 1e-3);
        assert_eq!(fitted(0.0), FONT_SIZE);
        let (far, near) = (hue(0.0, true), hue(1.0, true));
        assert!(far.r > near.r && near.g > far.g);
    }
}
