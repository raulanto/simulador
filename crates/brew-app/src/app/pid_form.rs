//! Borradores de las pestañas del P&ID: el área elegida, la hoja con su cuadro de rotulación,
//! revisiones y notas, la anotación elegida, la línea de señal nueva y el asistente de tags.
//! Cada uno se guarda con un comando del dominio, con deshacer.

use brew_core::drawing::{Area, Revision, Sheet as Page, SignalKind, SignalLine};
use brew_core::{Color, EditCommand, ElementId, PositionMm};
use gpui::Context;

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const AREA_CODE: &str = "area-codigo";
pub const AREA_NAME: &str = "area-nombre";
pub const AREA_SERIES: &str = "area-serie";
pub const AREA_COLOR: &str = "area-color";
pub const AREA_POINTS: &str = "area-vertices";
pub const SHEET_SCALE: &str = "hoja-escala";
pub const SHEET_X: &str = "hoja-x";
pub const SHEET_Y: &str = "hoja-y";
pub const TITLE_FIELDS: [(&str, &str, &str); 10] = [
    ("rot-titulo", "Título", "Cervecería HERMS"),
    (
        "rot-subtitulo",
        "Subtítulo",
        "Diagrama de tuberías e instrumentación",
    ),
    ("rot-numero", "Número de plano", "PID-001"),
    ("rot-propietario", "Propietario", "Empresa o persona"),
    ("rot-dibujo", "Dibujó", "Iniciales"),
    ("rot-reviso", "Revisó", "Iniciales"),
    ("rot-aprobo", "Aprobó", "Iniciales"),
    ("rot-fecha", "Fecha de emisión", "AAAA-MM-DD"),
    ("rot-hoja", "Hoja", "1"),
    ("rot-hojas", "De", "1"),
];
pub const REV_FIELDS: [(&str, &str, &str); 4] = [
    ("rev-codigo", "Revisión", "A"),
    ("rev-fecha", "Fecha", "AAAA-MM-DD"),
    ("rev-descripcion", "Descripción", "Emisión inicial"),
    ("rev-por", "Por", "Iniciales"),
];
pub const NOTE_NEW: &str = "nota-general";
pub const MARK_TEXT: &str = "anotacion-texto";
pub const TAG_FUNCTIONS: &str = "tag-funciones";
pub const TAG_LOOP: &str = "tag-lazo";
pub const TAG_SUFFIX: &str = "tag-sufijo";

pub fn pid_form_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (AREA_CODE, "100"),
        (AREA_NAME, "Cocimiento"),
        (AREA_SERIES, "100"),
        (AREA_COLOR, "#2e8b57"),
        (AREA_POINTS, "0,0; 2000,0; 2000,1000; 0,1000"),
        (SHEET_SCALE, "20"),
        (SHEET_X, "0"),
        (SHEET_Y, "0"),
        (NOTE_NEW, "Dimensiones en mm."),
        (MARK_TEXT, "Texto de la anotación"),
        (TAG_FUNCTIONS, "IT"),
        (TAG_LOOP, "101"),
        (TAG_SUFFIX, "A"),
    ]
    .into_iter()
    .chain(TITLE_FIELDS.iter().map(|(k, _, h)| (*k, *h)))
    .chain(REV_FIELDS.iter().map(|(k, _, h)| (*k, *h)))
}

pub struct PidForm {
    pub area: Option<ElementId>,
    pub area_draft: Option<Area>,
    pub sheet: Option<Page>,
    pub note: Option<ElementId>,
    pub signal_from: Option<ElementId>,
    pub signal_to: Option<ElementId>,
    pub signal_kind: SignalKind,
    pub variable: char,
    pub modifier: Option<char>,
    /// Sensor al que se aplica el tag armado.
    pub tag_for: Option<ElementId>,
}

impl Default for PidForm {
    fn default() -> Self {
        Self {
            area: None,
            area_draft: None,
            sheet: None,
            note: None,
            signal_from: None,
            signal_to: None,
            signal_kind: SignalKind::Electric,
            variable: 'T',
            modifier: None,
            tag_for: None,
        }
    }
}

/// «0,0; 2000,0; 2000,1000» → puntos en mm; nada si algún par no se lee.
pub fn parse_points(text: &str) -> Option<Vec<PositionMm>> {
    text.split(';')
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let (x, y) = p.split_once(',')?;
            Some(PositionMm {
                x: x.trim().parse().ok()?,
                y: y.trim().parse().ok()?,
            })
        })
        .collect()
}

pub fn points_text(points: &[PositionMm]) -> String {
    points
        .iter()
        .map(|p| format!("{:.0},{:.0}", p.x, p.y))
        .collect::<Vec<_>>()
        .join("; ")
}

impl PlantWindow {
    fn pid_put_text(&self, key: &str, value: String, cx: &mut Context<Self>) {
        if let Some(f) = self.form.field(key) {
            f.update(cx, |f, cx| f.set_text(value, cx));
        }
    }

    pub fn open_areas(&mut self) {
        self.open_sheet(Sheet::Areas);
    }

    /// Elige un área para editarla en su pestaña.
    pub fn pick_area(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let draft = id
            .as_ref()
            .and_then(|id| plant.project.drawing.area(id))
            .cloned();
        self.form.pid.area = id;
        if let Some(a) = &draft {
            for (k, v) in [
                (AREA_CODE, a.code.clone()),
                (AREA_NAME, a.name.clone()),
                (AREA_SERIES, a.series.to_string()),
                (AREA_COLOR, a.color.map_or(String::new(), |c| c.to_string())),
                (AREA_POINTS, points_text(&a.points)),
            ] {
                self.pid_put_text(k, v, cx);
            }
        }
        self.form.pid.area_draft = draft;
    }

    pub fn change_area_draft(&mut self, f: impl FnOnce(&mut Area)) {
        if let Some(a) = self.form.pid.area_draft.as_mut() {
            f(a);
        }
    }

    pub fn save_area(&mut self, cx: &mut Context<Self>) {
        let f = &self.form;
        let (code, name) = (f.text(AREA_CODE, cx), f.text(AREA_NAME, cx));
        let (series, color, points) = (
            f.text(AREA_SERIES, cx),
            f.text(AREA_COLOR, cx),
            f.text(AREA_POINTS, cx),
        );
        let Some(mut a) = self.form.pid.area_draft.clone() else {
            return;
        };
        let Some(points) = parse_points(&points) else {
            self.status = Some("Vértices: pares «x,y» en mm separados por «;»".into());
            return;
        };
        a.code = code.trim().to_string();
        a.name = name.trim().to_string();
        a.series = series.trim().parse().unwrap_or(0);
        a.color = Color::parse(&color);
        a.points = points;
        self.edit(EditCommand::SetArea { area: Box::new(a) });
    }

    pub fn remove_area(&mut self, _cx: &mut Context<Self>) {
        if let Some(id) = self.form.pid.area.clone() {
            self.edit(EditCommand::RemoveArea { area_id: id });
            if self.status.is_none() {
                self.form.pid.area = None;
                self.form.pid.area_draft = None;
            }
        }
    }

    pub fn renumber_area(&mut self, _cx: &mut Context<Self>) {
        if let Some(id) = self.form.pid.area.clone() {
            self.edit(EditCommand::RenumberArea { area_id: id });
        }
    }

    pub fn open_page_setup(&mut self, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let s = plant.project.drawing.sheet.clone();
        let t = &s.title;
        let values = [
            t.title.clone(),
            t.subtitle.clone(),
            t.number.clone(),
            t.owner.clone(),
            t.drawn_by.clone(),
            t.checked_by.clone(),
            t.approved_by.clone(),
            t.date.clone(),
            t.sheet.to_string(),
            t.sheets.to_string(),
        ];
        for ((k, _, _), v) in TITLE_FIELDS.iter().zip(values) {
            self.pid_put_text(k, v, cx);
        }
        self.pid_put_text(SHEET_SCALE, s.scale.to_string(), cx);
        self.pid_put_text(SHEET_X, format!("{:.0}", s.origin.x), cx);
        self.pid_put_text(SHEET_Y, format!("{:.0}", s.origin.y), cx);
        self.form.pid.sheet = Some(s);
        self.open_sheet(Sheet::PageSetup);
    }

    pub fn change_page(&mut self, f: impl FnOnce(&mut Page)) {
        if let Some(s) = self.form.pid.sheet.as_mut() {
            f(s);
        }
    }

    fn commit_page(&mut self, cx: &mut Context<Self>) {
        let texts: Vec<String> = TITLE_FIELDS
            .iter()
            .map(|(k, _, _)| self.form.text(k, cx))
            .collect();
        let (scale, x, y) = (
            self.form.text(SHEET_SCALE, cx),
            self.form.text(SHEET_X, cx),
            self.form.text(SHEET_Y, cx),
        );
        let Some(s) = self.form.pid.sheet.as_mut() else {
            return;
        };
        let t = &mut s.title;
        let [a, b, c, d, e, f, g, h, i, j] = &texts[..] else {
            return;
        };
        (t.title, t.subtitle, t.number, t.owner) = (a.clone(), b.clone(), c.clone(), d.clone());
        (t.drawn_by, t.checked_by, t.approved_by, t.date) =
            (e.clone(), f.clone(), g.clone(), h.clone());
        t.sheet = i.trim().parse().unwrap_or(1);
        t.sheets = j.trim().parse().unwrap_or(1);
        s.scale = scale.trim().parse().unwrap_or(0);
        s.origin = PositionMm {
            x: number(&x),
            y: number(&y),
        };
    }

    pub fn save_page(&mut self, cx: &mut Context<Self>) {
        self.commit_page(cx);
        if let Some(s) = self.form.pid.sheet.clone() {
            self.edit(EditCommand::SetSheet { sheet: Box::new(s) });
        }
    }

    pub fn add_revision(&mut self, cx: &mut Context<Self>) {
        self.commit_page(cx);
        let v: Vec<String> = REV_FIELDS
            .iter()
            .map(|(k, _, _)| self.form.text(k, cx))
            .collect();
        self.change_page(|s| {
            s.revisions.push(Revision {
                code: v[0].clone(),
                date: v[1].clone(),
                description: v[2].clone(),
                by: v[3].clone(),
            })
        });
    }

    pub fn add_general_note(&mut self, cx: &mut Context<Self>) {
        self.commit_page(cx);
        let text = self.form.text(NOTE_NEW, cx);
        if !text.trim().is_empty() {
            self.change_page(|s| s.notes.push(text.trim().to_string()));
        }
    }

    pub fn pick_note(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let text = id
            .as_ref()
            .and_then(|id| {
                plant
                    .project
                    .drawing
                    .annotations
                    .iter()
                    .find(|a| &a.id == id)
            })
            .map(|a| a.text.clone());
        if let Some(t) = text {
            self.pid_put_text(MARK_TEXT, t, cx);
        }
        self.form.pid.note = id;
    }

    pub fn save_note(&mut self, cx: &mut Context<Self>) {
        let text = self.form.text(MARK_TEXT, cx);
        let Ok(plant) = &self.plant else { return };
        let Some(mut a) = self
            .form
            .pid
            .note
            .as_ref()
            .and_then(|id| {
                plant
                    .project
                    .drawing
                    .annotations
                    .iter()
                    .find(|a| &a.id == id)
            })
            .cloned()
        else {
            return;
        };
        a.text = text;
        self.edit(EditCommand::SetAnnotation {
            annotation: Box::new(a),
        });
    }

    pub fn add_signal(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let (Some(from), Some(to)) = (
            self.form.pid.signal_from.clone(),
            self.form.pid.signal_to.clone(),
        ) else {
            self.status = Some("Elige de dónde sale la señal y adónde llega".into());
            return;
        };
        let id = plant.project.drawing.next_id("senal");
        self.edit(EditCommand::SetSignal {
            signal: Box::new(SignalLine {
                id,
                from,
                to,
                kind: self.form.pid.signal_kind,
            }),
        });
    }

    /// El tag que arma el asistente con lo escrito.
    pub fn composed_tag(&self, cx: &gpui::App) -> String {
        let f = &self.form;
        let functions = f.text(TAG_FUNCTIONS, cx).trim().to_uppercase();
        let number = f.text(TAG_LOOP, cx).trim().parse().unwrap_or(0);
        let suffix = f.text(TAG_SUFFIX, cx).trim().to_uppercase();
        brew_core::catalog::isa_letters::compose(
            f.pid.variable,
            f.pid.modifier,
            &functions,
            number,
            &suffix,
        )
    }

    /// Pone el tag armado al sensor elegido (por `SetSensor`, con deshacer).
    pub fn apply_tag(&mut self, cx: &mut Context<Self>) {
        let tag = self.composed_tag(cx);
        let Ok(plant) = &self.plant else { return };
        let Some(mut s) = self
            .form
            .pid
            .tag_for
            .as_ref()
            .and_then(|id| plant.project.sensor(id))
            .cloned()
        else {
            self.status = Some("Elige el instrumento al que se le pone el tag".into());
            return;
        };
        s.tag = tag;
        self.edit(EditCommand::SetSensor {
            sensor: Box::new(s),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_read_and_write() {
        let p = parse_points("0,0; 2000,0; 2000,1000").unwrap_or_default();
        assert_eq!(p.len(), 3);
        assert_eq!(points_text(&p), "0,0; 2000,0; 2000,1000");
        assert!(parse_points("0,0; x").is_none());
    }
}
