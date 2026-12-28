//! Ventana principal: estado de la sesión y composición de las vistas.

mod actions;
pub mod alarm_edit;
mod anchor;
pub mod bank;
pub mod boot_log;
mod catalog_edit;
pub mod class_edit;
pub mod config_mode;
pub mod costs;
mod design;
mod dirty;
pub mod doc_edit;
pub mod dock;
pub mod documents;
mod drag;
pub mod experiment;
mod experiment_report;
mod export;
pub mod formulas;
pub mod guide;
pub mod history;
mod history_console;
mod history_ui;
pub mod home;
mod instrument_edit;
pub mod interlock_edit;
mod keys;
mod layout;
pub mod log_window;
pub mod maintenance;
mod operate;
pub mod packaging;
pub mod pages;
pub mod pid;
pub mod pid_form;
mod pipe_draw;
pub mod pipe_edit;
mod pipe_route;
pub mod preflight;
pub mod prefs;
pub mod prefs_ui;
pub mod resize;
pub mod right;
mod routes;
pub mod rules_form;
pub mod sensor_sim;
mod sequence_diagram;
mod sequence_edit;
pub mod sequence_window;
pub mod session;
pub mod setup;
pub mod sheets;
mod snap;
pub mod stage_edit;
pub mod store_form;
pub mod supply;
mod terminal;
mod terminal_store;
mod ui_state;
pub mod warehouse_edit;
pub mod workspace;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use brew_core::{ElementId, Measurement, Plant, PortRef, PositionMm, UserId};
use ely_gpui_component::canvas::Viewport;
use gpui::{Context, FocusHandle, Task, Window};

use session::SimSession;

/// Cada cuánto corre el temporizador de la simulación.
const TICK: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    /// Arrastrar mueve la vista también sobre los equipos.
    Hand,
    /// Muestra los puertos para unir una salida con una entrada.
    Connect,
    Measure,
    /// Área rectangular: dos clics en esquinas opuestas.
    Area,
    /// Área poligonal: un clic por vértice; doble clic o Enter la cierra.
    Polygon,
    /// Anotación: texto (un clic), llamada, cota o nube (dos clics).
    Annotate(brew_core::drawing::AnnotationKind),
    /// Línea de señal: clic en el origen (instrumento o equipo) y clic en el destino.
    Signal,
    /// Símbolo del banco elegido: cada clic en el plano lo coloca.
    Place(&'static str),
    /// Rutas de transporte: cada clic pone o elige un nodo y lo une con el anterior.
    Route,
}

/// Lo que hace el puntero ahora mismo sobre el plano.
#[derive(Debug, Clone, PartialEq)]
pub enum Gesture {
    Idle,
    /// Arrastre de un equipo; posiciones del puntero en píxeles de ventana.
    Dragging {
        id: ElementId,
        start: (f32, f32),
        now: (f32, f32),
    },
    /// Se eligió una salida; falta la entrada. `points`: quiebres puestos con clics, en mm.
    Wiring {
        from: PortRef,
        points: Vec<PositionMm>,
    },
    /// Arrastre del asa de la esquina inferior derecha: cambia el tamaño.
    Resizing {
        id: ElementId,
        start: (f32, f32),
        now: (f32, f32),
    },
    /// Arrastre de un quiebre de una tubería.
    Waypoint {
        connection: ElementId,
        index: usize,
        start: (f32, f32),
        now: (f32, f32),
    },
}

/// Sección visible del inspector; se conserva al cambiar de elemento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorTab {
    General,
    Design,
    Constraints,
    Connections,
    Sensors,
    Log,
    /// Solo en tuberías: recorrido, hidráulica en vivo, térmica y problemas.
    Route,
    Hydraulics,
    Thermal,
    Problems,
}

/// Lo que ocupa la ventana: el inicio, el editor o el asistente y la configuración.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    Welcome,
    #[default]
    Editor,
    Setup,
    /// «Configuración de la aplicación», con o sin proyecto abierto.
    Preferences,
}

/// Panel de la izquierda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Projects,
    Experiments,
    Statistics,
    History,
    Formulas,
    Sheets,
    Costs,
    Maintenance,
    Packaging,
    Supply,
    Transport,
    Catalog,
    Layers,
    Materials,
    Batches,
    Users,
    Requests,
    Help,
    /// Propiedades del dibujo P&ID: áreas, señales y anotaciones.
    Drawing,
    /// Banco de símbolos ISO 10628, ISA-5.1 e IEC 60617 para colocar en el plano.
    Bank,
}

pub struct PlantWindow {
    pub focus: FocusHandle,
    pub path: String,
    pub plant: Result<Plant, String>,
    pub sim: SimSession,
    pub viewport: Viewport,
    /// Tamaño del plano en píxeles, medido al pintar.
    pub canvas_size: Rc<Cell<(f32, f32)>>,
    fitted: bool,
    pub selected: Option<ElementId>,
    /// Selección múltiple (Mayús + clic o panel de capas); incluye `selected`.
    pub picked: Vec<ElementId>,
    /// Tubería elegida en el plano; el inspector la muestra si no hay equipo elegido.
    pub selected_pipe: Option<ElementId>,
    /// Equipos copiados con Ctrl+C.
    pub clipboard: Vec<ElementId>,
    pub side: Side,
    /// Paneles visibles: izquierdo, inspector y alertas con bitácora.
    pub show_side: bool,
    /// Tamaño de la ventana en px lógicos, del último cuadro; los paneles y la barra se
    /// adaptan a él.
    pub window_px: (f32, f32),
    pub show_inspector: bool,
    pub show_bottom: bool,
    pub show_map: bool,
    /// Capas del plano: burbujas ISA-5.1 de los instrumentos y símbolos ISO 10628 (si no,
    /// cajas).
    pub show_instruments: bool,
    pub show_symbols: bool,
    /// Banco de símbolos: categoría elegida.
    pub bank: bank::BankState,
    /// Capa «Designaciones»: la designación de cada línea sobre la tubería.
    pub show_pipe_labels: bool,
    /// Herramientas, capas y estado del dibujo P&ID.
    pub pid: pid::PidState,
    /// Experimentos: borrador y corrida en marcha.
    pub experiments: experiment::ExperimentUi,
    /// Variable en edición y hoja abierta (ADR 0010).
    pub formulas: formulas::FormulaUi,
    /// Qué se costea y el escenario A (ADR 0011).
    pub costs: costs::CostUi,
    /// Categoría elegida en la pestaña Estadísticas (`stats::Category::ALL`).
    pub stats_tab: usize,
    /// Primeros pasos del proyecto: oculto y pestañas vistas (`app/guide.rs`).
    pub steps: guide::StepsUi,
    /// Subpestaña y modo de las pestañas de módulo (P2).
    pub config_ui: config_mode::ConfigUi,
    /// Vista del panel derecho, elegida en su barra de iconos.
    pub right: right::RightView,
    /// Etapa a la que se pidió forzar en la vista Proceso; el segundo clic confirma.
    pub force_confirm: Option<brew_core::Stage>,
    /// «Forzar paso» de la secuencia en marcha pedido; el segundo clic confirma.
    pub step_confirm: bool,
    pub inspector_tab: InspectorTab,
    /// Medidas de los paneles en px, ajustables con su asa.
    pub panels: resize::PanelSizes,
    /// Panel inferior: grupos y pestañas (bitácora, alertas, sensores, consola).
    pub dock: dock::Dock,
    pub element_log: crate::views::LogView,
    /// Sensor de la gráfica en vivo.
    pub chart: Option<ElementId>,
    /// Secuencia elegida en el panel de secuencias.
    pub sequence: Option<ElementId>,
    pub tool: Tool,
    pub gesture: Gesture,
    pub measure_from: Option<ElementId>,
    /// Última medición: etiquetas de los dos equipos y el resultado.
    pub measurement: Option<(String, String, Measurement)>,
    pub status: Option<String>,
    /// Último error de arranque o de pintado (`boot_log`), hasta que se cierra el aviso.
    pub boot_notice: Option<String>,
    /// En la pantalla de entrada (antes del inicio); al abrir, si `show_splash`.
    pub splash: bool,
    /// Configuración de la aplicación (`prefs`), guardada en la base.
    pub prefs: prefs::Prefs,
    pub prefs_ui: prefs_ui::PrefsUi,
    /// Ya se avisó que, sin base, la bitácora pasó de su ventana y queda toda en memoria.
    pub log_warned: bool,
    /// Quien ejecuta las órdenes; se elige en la barra (sin contraseña).
    pub user: UserId,
    /// Recepción, ajustes y alta de usuarios.
    pub form: store_form::StoreForm,
    /// Cambios sin guardar de las pestañas de documento.
    pub dirty: dirty::Dirty,
    /// Ventana del editor de secuencias, si está abierta.
    pub editor: Option<gpui::WindowHandle<sequence_window::SequenceWindow>>,
    /// La consola pidió abrir el editor en esta secuencia (se abre con el contexto).
    pub open_editor: Option<ElementId>,
    /// Base del espacio de trabajo y proyecto abierto; `None` si se abrió un archivo suelto.
    pub db: Option<workspace::Db>,
    /// Graba la corrida interactiva en el historial (ADR 0009).
    pub history: history::Recorder,
    /// Pestaña Historial: filtros, corridas elegidas y tendencia.
    pub history_ui: history_ui::HistoryUi,
    pub screen: Screen,
    pub home: home::Home,
    pub setup: setup::Setup,
    _ticker: Task<()>,
}

impl PlantWindow {
    pub fn new(
        path: String,
        plant: Result<Plant, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        // El operador si existe; si no, el primer usuario del proyecto.
        let user = plant.as_ref().ok().and_then(|p| {
            let users = &p.project.users;
            users
                .iter()
                .find(|u| u.id.0 == "operador")
                .or(users.first())
                .map(|u| u.id.clone())
        });
        let user = user.unwrap_or_else(|| UserId("operador".into()));
        window.focus(&focus, cx);
        // Al cerrar la ventana, la corrida en curso se cierra con su reporte.
        let me = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| {
            let _ = me.update(cx, |w, _| w.close_run());
            true
        });
        let sim = SimSession::new(
            plant
                .as_ref()
                .map_or(&brew_core::Project::new(""), |p| &p.project),
        );
        let ticker = cx.spawn(async move |this, cx| {
            let mut n = 0u32;
            loop {
                cx.background_executor().timer(TICK).await;
                n = n.wrapping_add(1);
                let alive = this.update(cx, |w, cx| {
                    if w.advance(TICK.as_secs_f64()) {
                        cx.notify();
                    }
                    if w.show_boot_errors() {
                        cx.notify();
                    }
                    // Cada 2 s guarda el estado de la interfaz si cambió.
                    if n.is_multiple_of(10) {
                        w.persist_ui();
                        w.spill_log();
                    }
                });
                if alive.is_err() {
                    return;
                }
            }
        });
        Self {
            focus,
            path,
            plant,
            sim,
            viewport: Viewport::new(0.0, 0.0, 0.2),
            canvas_size: Rc::default(),
            fitted: false,
            selected: None,
            picked: Vec::new(),
            selected_pipe: None,
            clipboard: Vec::new(),
            side: Side::Layers,
            show_side: true,
            window_px: (0.0, 0.0),
            show_inspector: true,
            show_bottom: true,
            show_map: true,
            show_instruments: true,
            show_pipe_labels: true,
            pid: Default::default(),
            right: Default::default(),
            experiments: Default::default(),
            formulas: Default::default(),
            costs: Default::default(),
            stats_tab: 0,
            steps: Default::default(),
            config_ui: Default::default(),
            force_confirm: None,
            step_confirm: false,
            show_symbols: true,
            bank: Default::default(),
            inspector_tab: InspectorTab::General,
            panels: Default::default(),
            dock: Default::default(),
            element_log: Default::default(),
            chart: None,
            sequence: None,
            tool: Tool::Select,
            gesture: Gesture::Idle,
            measure_from: None,
            measurement: None,
            status: None,
            boot_notice: None,
            splash: true,
            prefs: Default::default(),
            prefs_ui: Default::default(),
            log_warned: false,
            user,
            form: Default::default(),
            dirty: Default::default(),
            editor: None,
            open_editor: None,
            db: None,
            history: Default::default(),
            history_ui: Default::default(),
            screen: Screen::Editor,
            home: Default::default(),
            setup: Default::default(),
            _ticker: ticker,
        }
    }
}
