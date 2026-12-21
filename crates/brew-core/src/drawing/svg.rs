//! El plano como SVG, a escala en mm (1 unidad = 1 mm del plano): áreas, tuberías con el color
//! de su servicio (ISO 20560-1) y su designación, equipos con su tag, instrumentos como
//! burbuja, señales punteadas y anotaciones. Es un dibujo para imprimir o compartir, no se
//! vuelve a leer.

use std::fmt::Write;

use crate::piping::route;
use crate::project::Project;
use crate::units::PositionMm;

/// Texto seguro dentro de XML.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn pts(points: &[PositionMm]) -> String {
    points
        .iter()
        .map(|p| format!("{:.1},{:.1}", p.x, p.y))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Rectángulo que encierra todo, con margen, en mm.
fn extent(p: &Project) -> (f64, f64, f64, f64) {
    let mut xs: Vec<f64> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    for e in &p.equipment {
        xs.extend([e.position.x, e.position.x + e.size.width]);
        ys.extend([e.position.y, e.position.y + e.size.height]);
    }
    for a in &p.drawing.areas {
        xs.extend(a.points.iter().map(|q| q.x));
        ys.extend(a.points.iter().map(|q| q.y));
    }
    let lo = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if xs.is_empty() {
        return (0.0, 0.0, 1000.0, 1000.0);
    }
    let m = 500.0;
    (lo(&xs) - m, lo(&ys) - m, hi(&xs) + m, hi(&ys) + m)
}

/// El documento SVG del plano.
pub fn to_svg(p: &Project) -> String {
    let (x0, y0, x1, y1) = extent(p);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x0:.0} {y0:.0} {:.0} {:.0}" width="{:.0}mm" height="{:.0}mm" font-family="sans-serif">"#,
        x1 - x0,
        y1 - y0,
        (x1 - x0) / 10.0,
        (y1 - y0) / 10.0
    );
    let _ = writeln!(s, "<title>{}</title>", esc(&p.name));
    let _ = writeln!(
        s,
        r#"<rect x="{x0:.0}" y="{y0:.0}" width="{:.0}" height="{:.0}" fill="white"/>"#,
        x1 - x0,
        y1 - y0
    );
    for a in p.drawing.areas.iter().filter(|a| !a.hidden) {
        let _ = writeln!(
            s,
            r##"<polygon points="{}" fill="none" stroke="#5B6B8C" stroke-width="8" stroke-dasharray="60 30"/>"##,
            pts(&a.points)
        );
        if let Some(q) = a.points.first() {
            let _ = writeln!(
                s,
                r##"<text x="{:.0}" y="{:.0}" font-size="90" fill="#5B6B8C">{}</text>"##,
                q.x + 40.0,
                q.y + 120.0,
                esc(&a.title())
            );
        }
    }
    for c in &p.connections {
        let Some(line) = route::points(p, c) else {
            continue;
        };
        let color = c
            .spec
            .as_ref()
            .map_or(0x3A3A3A, |sp| sp.service.color().rgb());
        let _ = writeln!(
            s,
            r##"<polyline points="{}" fill="none" stroke="#{color:06X}" stroke-width="20"/>"##,
            pts(&line)
        );
        if let (Some(name), Some(mid)) = (p.designation(c), line.get(line.len() / 2)) {
            let _ = writeln!(
                s,
                r#"<text x="{:.0}" y="{:.0}" font-size="70">{}</text>"#,
                mid.x + 30.0,
                mid.y - 30.0,
                esc(&name)
            );
        }
    }
    for e in p.equipment.iter().filter(|e| !e.style.hidden) {
        let (x, y, w, h) = (e.position.x, e.position.y, e.size.width, e.size.height);
        let _ = writeln!(
            s,
            r##"<rect x="{x:.0}" y="{y:.0}" width="{w:.0}" height="{h:.0}" rx="20" fill="#F4F6F8" stroke="#1F2933" stroke-width="10"/>"##
        );
        let _ = writeln!(
            s,
            r#"<text x="{x:.0}" y="{:.0}" font-size="110" font-weight="bold">{}</text>"#,
            y - 40.0,
            esc(&e.tag)
        );
    }
    for sensor in &p.sensors {
        let Some(e) = p.equipment(&sensor.equipment_id) else {
            continue;
        };
        let (cx, cy) = (e.position.x + e.size.width + 160.0, e.position.y + 160.0);
        let _ = writeln!(
            s,
            r##"<circle cx="{cx:.0}" cy="{cy:.0}" r="130" fill="white" stroke="#1F2933" stroke-width="8"/><text x="{cx:.0}" y="{:.0}" font-size="60" text-anchor="middle">{}</text>"##,
            cy + 20.0,
            esc(&sensor.tag)
        );
    }
    for n in &p.drawing.annotations {
        let Some(q) = n.points.first() else { continue };
        for (i, line) in n.text.lines().enumerate() {
            let _ = writeln!(
                s,
                r#"<text x="{:.0}" y="{:.0}" font-size="80">{}</text>"#,
                q.x,
                q.y + 100.0 * i as f64,
                esc(line)
            );
        }
    }
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_exports_every_equipment_and_escapes_text() {
        let mut p = crate::test_support::project();
        p.name = "Planta <prueba> & co".into();
        let svg = to_svg(&p);
        assert!(svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("Planta &lt;prueba&gt; &amp; co"));
        for e in &p.equipment {
            assert!(svg.contains(&format!(">{}</text>", e.tag)), "{}", e.tag);
        }
    }
}
