//! Estado y acciones de las tuberías: la pestaña de una línea (borrador de `PipeSpec`: lo que
//! no es texto se elige en menús), la de clases de tubería, la lista de líneas con su CSV, y
//! los problemas de modo prueba y partir una línea desde el inspector.

use brew_core::piping::{
    Fitting, InlineFitting, PipeClass, PipeCommand, PipeFault, PipeSpec, ScheduledFault, line_list,
    to_csv,
};
use brew_core::{Command, EditCommand, ElementId, PositionMm};
use gpui::{App, Context};

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const NUMBER: &str = "lin-numero";
pub const INSULATION_MM: &str = "lin-aislamiento";
pub const SLOPE: &str = "lin-pendiente";
pub const DESIGN_BAR: &str = "lin-p-diseno";
pub const DESIGN_C: &str = "lin-t-diseno";
pub const OPERATING_BAR: &str = "lin-p-operacion";
pub const OPERATING_C: &str = "lin-t-operacion";
pub const ELEVATION_FROM: &str = "lin-elevacion-de";
pub const ELEVATION_TO: &str = "lin-elevacion-a";
pub const WAYPOINTS: &str = "lin-quiebres";
pub const FITTING_KEYS: [&str; 8] = [
    "lin-acc-0",
    "lin-acc-1",
    "lin-acc-2",
    "lin-acc-3",
    "lin-acc-4",
    "lin-acc-5",
    "lin-acc-6",
    "lin-acc-7",
];
pub const CLASS_CODE: &str = "cls-codigo";
pub const CLASS_NAME: &str = "cls-nombre";
pub const CLASS_PN: &str = "cls-pn";
pub const CLASS_MIN_C: &str = "cls-tmin";
pub const CLASS_MAX_C: &str = "cls-tmax";
pub const FAULT_VALUE: &str = "fal-valor";
pub const FAULT_START: &str = "fal-inicio";
pub const FAULT_DURATION: &str = "fal-duracion";
pub const LINE_FILTER: &str = "lin-filtro";

pub fn pipe_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (NUMBER, "Número dentro del servicio, por ejemplo 3"),
        (INSULATION_MM, "Espesor del aislamiento en mm"),
        (SLOPE, "Pendiente de drenaje en %"),
        (DESIGN_BAR, "Presión de diseño en bar"),
        (DESIGN_C, "Temperatura de diseño en °C"),
        (OPERATING_BAR, "Presión de operación en bar"),
        (OPERATING_C, "Temperatura de operación en °C"),
        (ELEVATION_FROM, "Altura del origen sobre el piso en mm"),
        (ELEVATION_TO, "Altura del destino sobre el piso en mm"),
        (WAYPOINTS, "x,y; x,y en mm del plano (vacío: en codo)"),
        (CLASS_CODE, "Código para la designación, por ejemplo SS316L"),
        (CLASS_NAME, "Nombre, por ejemplo «Sanitaria 316L tri-clamp»"),
        (CLASS_PN, "PN en bar"),
        (CLASS_MIN_C, "Temperatura mínima en °C"),
        (CLASS_MAX_C, "Temperatura máxima en °C"),
        (FAULT_VALUE, "Valor del problema"),
        (FAULT_START, "Inicio en s de simulación (vacío: ahora)"),
        (FAULT_DURATION, "Duración en s (vacío: hasta restablecer)"),
        (LINE_FILTER, "Filtrar por designación, servicio o equipo"),
    ]
    .into_iter()
    .chain(FITTING_KEYS.iter().map(|k| (*k, "0")))
}

/// Problema que se elige para introducir en una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaultKind {
    #[default]
    Leak,
    Blockage,
    Fouling,
    AirLock,
    Rupture,
    Freeze,
    StuckValve,
}

impl FaultKind {
    pub const ALL: [Self; 7] = [
        Self::Leak,
        Self::Blockage,
        Self::Fouling,
        Self::AirLock,
        Self::Rupture,
        Self::Freeze,
        Self::StuckValve,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Leak => "Fuga",
            Self::Blockage => "Obstrucción",
            Self::Fouling => "Ensuciamiento",
            Self::AirLock => "Aire atrapado",
            Self::Rupture => "Ruptura",
            Self::Freeze => "Congelamiento",
            Self::StuckValve => "Válvula trabada",
        }
    }

    /// Unidad del valor, si lleva uno.
    pub fn unit(self) -> Option<&'static str> {
        match self {
            Self::Leak | Self::Blockage | Self::StuckValve => Some("%"),
            Self::Fouling => Some("mm"),
            _ => None,
        }
    }

    fn build(self, value: f64) -> PipeFault {
        match self {
            Self::Leak => PipeFault::Leak { pct: value },
            Self::Blockage => PipeFault::Blockage { pct: value },
            Self::Fouling => PipeFault::Fouling { mm: value },
            Self::AirLock => PipeFault::AirLock,
            Self::Rupture => PipeFault::Rupture,
            Self::Freeze => PipeFault::Freeze,
            Self::StuckValve => PipeFault::StuckValve { open_pct: value },
        }
    }
}

#[derive(Default)]
pub struct PipeForm {
    /// Línea de la pestaña «Línea …» y su borrador (lo que se elige en menús).
    pub line: Option<ElementId>,
    pub spec: Option<PipeSpec>,
    /// Clase en edición en «Especificaciones de tubería» (id vacío: una nueva).
    pub class: Option<PipeClass>,
    pub fault: FaultKind,
    /// Equipo libre que se inserta en la tubería del inspector.
    pub insert: Option<ElementId>,
    /// Orden de la lista de líneas: columna y si va de mayor a menor.
    pub sort: Option<(usize, bool)>,
}

fn waypoints_text(w: &[PositionMm]) -> String {
    w.iter()
        .map(|p| format!("{:.0},{:.0}", p.x, p.y))
        .collect::<Vec<_>>()
        .join("; ")
}

/// «x,y; x,y» en mm; `None` si un par no se entiende.
pub fn parse_waypoints(text: &str) -> Option<Vec<PositionMm>> {
    text.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|pair| {
            let (x, y) = pair.split_once(',')?;
            let (x, y) = (number(x.trim()), number(y.trim()));
            (x.is_finite() && y.is_finite()).then_some(PositionMm { x, y })
        })
        .collect()
}

impl PlantWindow {
    /// Abre la pestaña de la línea con su especificación (o una nueva según su servicio).
    pub fn open_line(&mut self, id: ElementId, cx: &mut Context<Self>) {
        let Some(spec) = self.plant.as_ref().ok().and_then(|p| {
            let c = p.project.connections.iter().find(|c| c.id == id)?;
            Some(c.spec.clone().unwrap_or_default())
        }) else {
            return;
        };
        let texts = [
            (NUMBER, spec.number.to_string()),
            (INSULATION_MM, spec.insulation_mm.to_string()),
            (SLOPE, spec.slope_pct.to_string()),
            (DESIGN_BAR, spec.design_bar.to_string()),
            (DESIGN_C, spec.design_temp_c.to_string()),
            (OPERATING_BAR, spec.operating_bar.to_string()),
            (OPERATING_C, spec.operating_temp_c.to_string()),
            (ELEVATION_FROM, spec.elevation_from_mm.to_string()),
            (ELEVATION_TO, spec.elevation_to_mm.to_string()),
            (WAYPOINTS, waypoints_text(&spec.waypoints)),
        ];
        for (k, v) in texts {
            self.set_text(k, v, cx);
        }
        for (key, f) in FITTING_KEYS.iter().zip(Fitting::ALL) {
            let n = spec
                .fittings
                .iter()
                .find(|x| x.fitting == f)
                .map_or(0, |x| x.count);
            self.set_text(key, n.to_string(), cx);
        }
        self.form.pipe.line = Some(id);
        self.form.pipe.spec = Some(spec);
        self.open_sheet(Sheet::Line);
    }

    pub fn change_line(&mut self, f: impl FnOnce(&mut PipeSpec)) {
        if let Some(s) = self.form.pipe.spec.as_mut() {
            f(s);
        }
    }

    /// El borrador con los campos de texto; los números que no se entienden quedan en NaN y el
    /// dominio los rechaza con su campo.
    pub fn line_draft(&self, cx: &App) -> Option<PipeSpec> {
        let mut s = self.form.pipe.spec.clone()?;
        let t = |k| self.form.text(k, cx);
        s.number = t(NUMBER).parse().unwrap_or(0);
        s.insulation_mm = number(&t(INSULATION_MM));
        s.slope_pct = number(&t(SLOPE));
        s.design_bar = number(&t(DESIGN_BAR));
        s.design_temp_c = number(&t(DESIGN_C));
        s.operating_bar = number(&t(OPERATING_BAR));
        s.operating_temp_c = number(&t(OPERATING_C));
        s.elevation_from_mm = number(&t(ELEVATION_FROM));
        s.elevation_to_mm = number(&t(ELEVATION_TO));
        s.waypoints = parse_waypoints(&t(WAYPOINTS)).unwrap_or_else(|| {
            vec![PositionMm {
                x: f64::NAN,
                y: f64::NAN,
            }]
        });
        s.fittings = FITTING_KEYS
            .iter()
            .zip(Fitting::ALL)
            .filter_map(|(k, fitting)| {
                let count = t(k).parse().unwrap_or(0);
                (count > 0).then_some(InlineFitting { fitting, count })
            })
            .collect();
        Some(s)
    }

    pub fn save_line(&mut self, cx: &mut Context<Self>) {
        let (Some(connection_id), Some(spec)) = (self.form.pipe.line.clone(), self.line_draft(cx))
        else {
            return;
        };
        self.edit(EditCommand::SetPipeSpec {
            connection_id,
            spec: Box::new(spec),
        });
        if self.status.is_none() {
            self.close_sheet(Sheet::Line);
        }
    }

    /// Abre las especificaciones de tubería con la clase `id`, o una nueva copiada de la primera.
    pub fn open_class(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let found = id
            .as_ref()
            .and_then(|id| plant.project.pipe_class(id))
            .cloned();
        let class = found.unwrap_or_else(|| PipeClass {
            id: ElementId::new(""),
            code: String::new(),
            name: String::new(),
            ..plant
                .project
                .pipe_classes
                .first()
                .cloned()
                .unwrap_or_default()
        });
        let texts = [
            (CLASS_CODE, class.code.clone()),
            (CLASS_NAME, class.name.clone()),
            (CLASS_PN, class.pn.to_string()),
            (CLASS_MIN_C, class.min_temp_c.to_string()),
            (CLASS_MAX_C, class.max_temp_c.to_string()),
        ];
        for (k, v) in texts {
            self.set_text(k, v, cx);
        }
        self.form.pipe.class = Some(class);
        self.open_sheet(Sheet::PipeClasses);
    }

    pub fn change_class(&mut self, f: impl FnOnce(&mut PipeClass)) {
        if let Some(c) = self.form.pipe.class.as_mut() {
            f(c);
        }
    }

    pub fn class_draft(&self, cx: &App) -> Option<PipeClass> {
        let mut c = self.form.pipe.class.clone()?;
        let t = |k| self.form.text(k, cx);
        c.code = t(CLASS_CODE).to_uppercase();
        c.name = t(CLASS_NAME);
        c.pn = number(&t(CLASS_PN));
        c.min_temp_c = number(&t(CLASS_MIN_C));
        c.max_temp_c = number(&t(CLASS_MAX_C));
        if c.id.0.is_empty() {
            c.id = ElementId::new(format!("pc-{}", c.code.to_lowercase()));
        }
        Some(c)
    }

    pub fn save_class(&mut self, cx: &mut Context<Self>) {
        let Some(class) = self.class_draft(cx) else {
            return;
        };
        let id = class.id.clone();
        self.edit(EditCommand::SetPipeClass {
            class: Box::new(class),
        });
        if self.status.is_none() {
            self.status = Some(format!("Clase {id} guardada"));
            self.open_class(Some(id), cx);
        }
    }

    pub fn remove_class(&mut self, cx: &mut Context<Self>) {
        let Some(class_id) = self.form.pipe.class.as_ref().map(|c| c.id.clone()) else {
            return;
        };
        self.edit(EditCommand::RemovePipeClass { class_id });
        if self.status.is_none() {
            self.open_class(None, cx);
        }
    }

    /// Programa el problema elegido en la línea (modo prueba).
    pub fn set_pipe_fault(&mut self, connection_id: ElementId, cx: &mut Context<Self>) {
        let kind = self.form.pipe.fault;
        let value = number(&self.form.text(FAULT_VALUE, cx));
        let start = self.form.text(FAULT_START, cx);
        let duration = self.form.text(FAULT_DURATION, cx);
        let now = self.plant.as_ref().map_or(0.0, |p| p.sim_time_s);
        let fault = ScheduledFault {
            fault: kind.build(value),
            start_s: if start.is_empty() {
                now
            } else {
                number(&start)
            },
            duration_s: (!duration.is_empty()).then(|| number(&duration)),
        };
        self.run(Command::Pipe(PipeCommand::SetFault {
            connection_id,
            fault,
        }));
    }

    pub fn clear_pipe_fault(&mut self, connection_id: ElementId) {
        self.run(Command::Pipe(PipeCommand::ClearFault { connection_id }));
    }

    /// Parte la línea para insertar el equipo elegido.
    pub fn insert_into_pipe(&mut self, connection_id: ElementId) {
        let Some(equipment_id) = self.form.pipe.insert.clone() else {
            self.status = Some("Elige qué equipo insertar.".into());
            return;
        };
        self.edit(EditCommand::SplitPipe {
            connection_id,
            equipment_id,
        });
        if self.status.is_none() {
            self.form.pipe.insert = None;
        }
    }

    /// Copia la lista de líneas en CSV al portapapeles y la guarda junto al proyecto.
    pub fn export_lines(&mut self, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let rows = line_list(&plant.project);
        let csv = to_csv(&rows);
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(csv.clone()));
        let name: String = plant
            .project
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let path = std::path::Path::new(&self.path).with_file_name(format!("{name}-lineas.csv"));
        // BOM para que la hoja de cálculo lea los acentos.
        self.status = Some(match std::fs::write(&path, format!("\u{feff}{csv}")) {
            Ok(()) => format!(
                "{} líneas copiadas al portapapeles y guardadas en {}",
                rows.len(),
                path.display()
            ),
            Err(e) => format!(
                "{} líneas copiadas al portapapeles; no se guardó el archivo: {e}",
                rows.len()
            ),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waypoints_parse_and_reject_garbage() {
        let w = parse_waypoints("100,200; 300,400").unwrap_or_default();
        assert_eq!(w.len(), 2);
        assert_eq!(w[1].y, 400.0);
        assert_eq!(parse_waypoints(""), Some(vec![]));
        assert!(parse_waypoints("100").is_none());
        assert_eq!(waypoints_text(&w), "100,200; 300,400");
    }
}
