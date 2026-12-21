//! Rasteriza `app-icon.svg` a PNG de 16 a 256 px y arma `app-icon.ico` con esos PNG dentro
//! (formato ICO con PNG, válido desde Windows Vista).
//!
//! Uso: `cargo run --manifest-path tools/icono/Cargo.toml -- crates/brew-app/assets/icon`

use std::{env, fs, path::PathBuf};

use resvg::{tiny_skia, usvg};

const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(env::args().nth(1).ok_or("falta la carpeta del ícono")?);
    let svg = fs::read(dir.join("app-icon.svg"))?;
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default())?;
    let mut pngs = Vec::new();
    for px in SIZES {
        let mut pixmap = tiny_skia::Pixmap::new(px, px).ok_or("tamaño inválido")?;
        let scale = px as f32 / tree.size().width().max(tree.size().height());
        resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
        let png = pixmap.encode_png()?;
        fs::write(dir.join(format!("app-icon-{px}.png")), &png)?;
        pngs.push((px, png));
    }
    // Encabezado ICO, una entrada de 16 bytes por tamaño y luego los PNG.
    let mut ico = vec![0, 0, 1, 0];
    ico.extend((pngs.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * pngs.len() as u32;
    for (px, png) in &pngs {
        let side = if *px >= 256 { 0 } else { *px as u8 };
        ico.extend([side, side, 0, 0]);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in &pngs {
        ico.extend(png);
    }
    fs::write(dir.join("app-icon.ico"), ico)?;
    Ok(())
}
