//! Documentos del área central, como pestañas de un editor: el plano siempre está (fijado) y
//! cada alta o edición abre su pestaña (`Sheet`). Abrir otra vez la misma clase enfoca la que
//! ya está. Para agregar una vista nueva: una variante en `Sheet`, su id, icono y título aquí,
//! y su página en `views::form::open`.

use ely_gpui_component::primitives::IconName;

use super::PlantWindow;
use super::store_form::Sheet;

/// Id de la pestaña del plano.
pub const PLAN: &str = "doc-plano";

impl Sheet {
    pub const ALL: [Sheet; 34] = [
        Sheet::Component,
        Sheet::Instrument,
        Sheet::Receive,
        Sheet::Adjust,
        Sheet::NewUser,
        Sheet::Alarms,
        Sheet::Interlock,
        Sheet::Sensor,
        Sheet::Line,
        Sheet::PipeClasses,
        Sheet::LineList,
        Sheet::LoadList,
        Sheet::Experiments,
        Sheet::Statistics,
        Sheet::History,
        Sheet::Formulas,
        Sheet::Sheets,
        Sheet::Costs,
        Sheet::Maintenance,
        Sheet::Packaging,
        Sheet::Supply,
        Sheet::Transport,
        Sheet::Settings,
        Sheet::Stages,
        Sheet::Warehouses,
        Sheet::MaterialClasses,
        Sheet::MaterialsPage,
        Sheet::LotsPage,
        Sheet::UsersPage,
        Sheet::Areas,
        Sheet::PageSetup,
        Sheet::Marks,
        Sheet::Legend,
        Sheet::NamingGuide,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Sheet::Component => "doc-tipo",
            Sheet::Instrument => "doc-instrumento",
            Sheet::Receive => "doc-recepcion",
            Sheet::Adjust => "doc-ajuste",
            Sheet::NewUser => "doc-usuario",
            Sheet::Alarms => "doc-alarmas",
            Sheet::Interlock => "doc-interbloqueo",
            Sheet::Sensor => "doc-sensor",
            Sheet::Line => "doc-linea",
            Sheet::PipeClasses => "doc-clases-tuberia",
            Sheet::LineList => "doc-lista-lineas",
            Sheet::LoadList => "doc-lista-cargas",
            Sheet::Experiments => "doc-experimentos",
            Sheet::Statistics => "doc-estadisticas",
            Sheet::History => "doc-historial",
            Sheet::Formulas => "doc-formulas",
            Sheet::Sheets => "doc-hojas",
            Sheet::Costs => "doc-costos",
            Sheet::Maintenance => "doc-mantenimiento",
            Sheet::Packaging => "doc-envasado",
            Sheet::Supply => "doc-compras",
            Sheet::Transport => "doc-transporte",
            Sheet::Settings => "doc-configuracion",
            Sheet::Stages => "doc-etapas",
            Sheet::Warehouses => "doc-almacenes",
            Sheet::MaterialClasses => "doc-clases-material",
            Sheet::MaterialsPage => "doc-pag-materiales",
            Sheet::LotsPage => "doc-pag-lotes",
            Sheet::UsersPage => "doc-pag-usuarios",
            Sheet::Areas => "doc-areas",
            Sheet::PageSetup => "doc-hoja",
            Sheet::Marks => "doc-senales",
            Sheet::Legend => "doc-leyenda",
            Sheet::NamingGuide => "doc-nomenclatura",
        }
    }

    pub fn from_id(id: &str) -> Option<Sheet> {
        Sheet::ALL.into_iter().find(|s| s.id() == id)
    }

    pub fn icon(self) -> IconName {
        match self {
            Sheet::Component => IconName::Box,
            Sheet::Instrument => IconName::Gauge,
            Sheet::Receive | Sheet::Adjust => IconName::Package,
            Sheet::NewUser => IconName::Users,
            Sheet::Alarms => IconName::Bell,
            Sheet::Interlock => IconName::Shield,
            Sheet::Sensor => IconName::Gauge,
            Sheet::Line | Sheet::PipeClasses => IconName::Spline,
            Sheet::LineList => IconName::Table,
            Sheet::LoadList => IconName::Zap,
            Sheet::Experiments => IconName::Dices,
            Sheet::Statistics => IconName::ChartColumn,
            Sheet::History => IconName::History,
            Sheet::Formulas => IconName::SquareFunction,
            Sheet::Sheets => IconName::FileSpreadsheet,
            Sheet::Costs => IconName::DollarSign,
            Sheet::Maintenance => IconName::Wrench,
            Sheet::Packaging => IconName::Package,
            Sheet::Supply => IconName::Kanban,
            Sheet::Transport => IconName::Map,
            Sheet::Settings => IconName::Settings,
            Sheet::Stages => IconName::ListChecks,
            Sheet::Warehouses => IconName::Package,
            Sheet::MaterialClasses => IconName::Table,
            Sheet::MaterialsPage => IconName::Box,
            Sheet::LotsPage => IconName::ClipboardCheck,
            Sheet::UsersPage => IconName::Users,
            Sheet::Areas => IconName::LayoutGrid,
            Sheet::PageSetup => IconName::FileText,
            Sheet::Marks => IconName::Pencil,
            Sheet::Legend => IconName::ListChecks,
            Sheet::NamingGuide => IconName::Info,
        }
    }
}

impl PlantWindow {
    /// Título de la pestaña: lo que se edita, o «Nuevo …».
    pub fn sheet_title(&self, sheet: Sheet) -> String {
        let plant = self.plant.as_ref().ok();
        match sheet {
            Sheet::Component => self
                .form
                .component
                .as_ref()
                .and_then(|id| plant?.project.catalog.iter().find(|c| &c.id == id))
                .map_or("Nuevo tipo de equipo".into(), |c| c.name.clone()),
            Sheet::Instrument => self
                .form
                .instrument
                .as_ref()
                .and_then(|id| plant?.project.instruments.iter().find(|i| &i.id == id))
                .map_or("Nuevo instrumento".into(), |i| i.name.clone()),
            Sheet::Receive => "Recibir material".into(),
            Sheet::Adjust => "Ajuste, devolución o traspaso".into(),
            Sheet::NewUser => "Usuario nuevo".into(),
            Sheet::Alarms => self
                .form
                .rules
                .sensor
                .as_ref()
                .and_then(|id| plant?.project.sensor(id))
                .map_or("Alarmas".into(), |s| format!("Alarmas de {}", s.tag)),
            Sheet::Interlock => match &self.form.rules.interlock {
                Some(i) if !i.id.0.is_empty() => format!("Interbloqueo {}", i.id),
                _ => "Nuevo interbloqueo".into(),
            },
            Sheet::Sensor => self
                .form
                .rules
                .view
                .as_ref()
                .and_then(|id| plant?.project.sensor(id))
                .map_or("Sensor".into(), |s| format!("Sensor {}", s.tag)),
            Sheet::Line => self
                .form
                .pipe
                .line
                .as_ref()
                .and_then(|id| plant?.project.connections.iter().find(|c| &c.id == id))
                .and_then(|c| plant?.project.designation(c))
                .map_or("Línea".into(), |d| format!("Línea {d}")),
            Sheet::PipeClasses => "Especificaciones de tubería".into(),
            Sheet::LineList => "Lista de líneas".into(),
            Sheet::LoadList => "Lista de cargas eléctricas".into(),
            Sheet::Experiments => "Experimentos".into(),
            Sheet::Statistics => "Estadísticas".into(),
            Sheet::History => "Historial".into(),
            Sheet::Formulas => "Fórmulas".into(),
            Sheet::Sheets => "Hojas de cálculo".into(),
            Sheet::Costs => "Costos".into(),
            Sheet::Maintenance => "Mantenimiento y turnos".into(),
            Sheet::Packaging => "Línea de envasado".into(),
            Sheet::Supply => "Inventario y compras".into(),
            Sheet::Transport => "Logística y transporte".into(),
            Sheet::Settings => format!("Configuración del proyecto «{}»", self.setup.np.name),
            Sheet::Stages => "Etapas del proceso".into(),
            Sheet::Warehouses => "Almacenes y ubicaciones".into(),
            Sheet::MaterialClasses => "Clases de material".into(),
            Sheet::MaterialsPage => "Materiales".into(),
            Sheet::LotsPage => "Lotes".into(),
            Sheet::UsersPage => "Usuarios y roles".into(),
            Sheet::Areas => "Áreas del plano".into(),
            Sheet::PageSetup => "Hoja y rótulo".into(),
            Sheet::Marks => "Señales y anotaciones".into(),
            Sheet::Legend => "Leyenda".into(),
            Sheet::NamingGuide => "Guía de nomenclatura".into(),
        }
    }

    /// Abre la pestaña (o la enfoca si ya estaba) sin el aviso del intento anterior.
    pub fn open_sheet(&mut self, sheet: Sheet) {
        self.status = None;
        self.steps.mark(sheet);
        if !self.form.open.contains(&sheet) {
            self.form.open.push(sheet);
        }
        self.form.sheet = Some(sheet);
    }

    /// Cierra la pestaña; si era la activa, pasa a la anterior o al plano.
    pub fn close_sheet(&mut self, sheet: Sheet) {
        let at = self.form.open.iter().position(|s| *s == sheet);
        self.form.open.retain(|s| *s != sheet);
        if self.form.sheet == Some(sheet) {
            self.form.sheet = at
                .and_then(|i| self.form.open.get(i.saturating_sub(1)).copied())
                .or(self.form.open.last().copied());
        }
    }

    /// Cierra todas menos `keep` (`None`: todas).
    pub fn close_others(&mut self, keep: Option<Sheet>) {
        self.form.open.retain(|s| Some(*s) == keep);
        self.form.sheet = keep;
    }

    /// Cierra la activa (Ctrl+W); en el plano no hace nada.
    pub fn close_active(&mut self) {
        if let Some(s) = self.form.sheet {
            self.request_close(s);
        }
    }

    /// Pasa a la pestaña siguiente (Ctrl+Tab), con el plano en el ciclo.
    pub fn next_tab(&mut self) {
        let order: Vec<Option<Sheet>> = std::iter::once(None)
            .chain(self.form.open.iter().copied().map(Some))
            .collect();
        let at = order
            .iter()
            .position(|s| *s == self.form.sheet)
            .unwrap_or(0);
        self.form.sheet = order[(at + 1) % order.len()];
    }

    /// Mueve una pestaña de documento (`from`, `to` cuentan el plano en 0).
    pub fn move_tab(&mut self, from: usize, to: usize) {
        let (Some(from), Some(to)) = (from.checked_sub(1), to.checked_sub(1)) else {
            return;
        };
        if from < self.form.open.len() && to < self.form.open.len() {
            let s = self.form.open.remove(from);
            self.form.open.insert(to, s);
        }
    }
}
