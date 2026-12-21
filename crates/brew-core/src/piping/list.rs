//! Lista de líneas («line list»): una fila por tubería de fluido con sus datos de diseño, y su
//! exportación a CSV (separador «;», como lo abre una hoja de cálculo en español).

use super::check::{self, Level};
use super::route;
use crate::connection::Connection;
use crate::id::ElementId;
use crate::project::Project;

#[derive(Debug, Clone, PartialEq)]
pub struct LineRow {
    pub id: ElementId,
    pub designation: String,
    pub from: String,
    pub to: String,
    pub service: String,
    pub class: String,
    pub dn: u16,
    pub od_mm: f64,
    pub id_mm: f64,
    pub length_mm: f64,
    pub elbows: u32,
    pub k_sum: f64,
    pub volume_l: f64,
    pub design: String,
    pub operating: String,
    pub insulation: String,
    pub errors: usize,
    pub warnings: usize,
}

fn tag(p: &Project, id: &ElementId) -> String {
    p.equipment(id).map_or(id.0.clone(), |e| e.tag.clone())
}

fn row(p: &Project, c: &Connection, problems: &[check::DesignProblem]) -> LineRow {
    let spec = c.spec.as_ref();
    let class = spec.and_then(|s| p.pipe_class(&s.class_id));
    let dims = spec.zip(class).and_then(|(s, k)| k.standard.dims(s.dn));
    let info = route::info(p, c);
    let data = p.line_data(c);
    let mine = problems.iter().filter(|x| x.connection_id == c.id);
    LineRow {
        id: c.id.clone(),
        designation: p.designation(c).unwrap_or_else(|| "—".into()),
        from: format!("{}.{}", tag(p, &c.from.element_id), c.from.port_id),
        to: format!("{}.{}", tag(p, &c.to.element_id), c.to.port_id),
        service: spec.map_or("—".into(), |s| s.service.label().into()),
        class: class.map_or("—".into(), |k| k.code.clone()),
        dn: spec.map_or(0, |s| s.dn),
        od_mm: dims.map_or(0.0, |d| d.0),
        id_mm: dims.map_or(0.0, |d| d.0 - 2.0 * d.1),
        length_mm: info.map_or(0.0, |r| r.length_mm),
        elbows: info.map_or(0, |r| r.elbows_90 + r.elbows_45),
        k_sum: data.map_or(0.0, |d| d.line.k_sum),
        volume_l: data.map_or(0.0, |d| d.volume_l),
        design: spec.map_or("—".into(), |s| {
            format!("{} bar / {} °C", s.design_bar, s.design_temp_c)
        }),
        operating: spec.map_or("—".into(), |s| {
            format!("{} bar / {} °C", s.operating_bar, s.operating_temp_c)
        }),
        insulation: spec.map_or("—".into(), |s| {
            if s.insulation_mm > 0.0 {
                format!("{} {} mm", s.insulation.code(), s.insulation_mm)
            } else {
                s.insulation.code().into()
            }
        }),
        errors: mine.clone().filter(|x| x.level == Level::Error).count(),
        warnings: mine.filter(|x| x.level == Level::Warning).count(),
    }
}

/// Las líneas de fluido del proyecto, en el orden del plano.
pub fn line_list(p: &Project) -> Vec<LineRow> {
    let problems = check::problems(p);
    p.connections
        .iter()
        .filter(|c| c.spec.is_some())
        .map(|c| row(p, c, &problems))
        .collect()
}

pub const CSV_HEADER: &str = "Línea;Designación;De;A;Servicio;Clase;DN;DE mm;DI mm;Largo mm;Codos;ΣK;Volumen L;Diseño;Operación;Aislamiento;Errores;Avisos";

fn cell(s: &str) -> String {
    if s.contains([';', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// CSV con encabezado; decimales con coma.
pub fn to_csv(rows: &[LineRow]) -> String {
    let n = |v: f64, d: usize| format!("{v:.d$}").replace('.', ",");
    let mut out = String::from(CSV_HEADER);
    for r in rows {
        let cells = [
            r.id.0.clone(),
            r.designation.clone(),
            r.from.clone(),
            r.to.clone(),
            r.service.clone(),
            r.class.clone(),
            r.dn.to_string(),
            n(r.od_mm, 1),
            n(r.id_mm, 1),
            n(r.length_mm, 0),
            r.elbows.to_string(),
            n(r.k_sum, 2),
            n(r.volume_l, 2),
            r.design.clone(),
            r.operating.clone(),
            r.insulation.clone(),
            r.errors.to_string(),
            r.warnings.to_string(),
        ];
        out.push('\n');
        out.push_str(&cells.iter().map(|c| cell(c)).collect::<Vec<_>>().join(";"));
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_and_csv_of_the_fixture() {
        let p = crate::test_support::project();
        let rows = line_list(&p);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].designation, "DN25-MOS-001-SS316L-N");
        assert!(rows[0].length_mm > 0.0 && rows[0].volume_l > 0.0);
        let csv = to_csv(&rows);
        assert!(csv.starts_with("Línea;Designación"));
        assert_eq!(csv.lines().count(), 2);
        assert_eq!(cell("a;b"), "\"a;b\"");
    }
}
