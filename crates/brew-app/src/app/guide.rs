//! Recorrido de primer uso (fase P1 de `docs/plan-pulido-interfaces.md`): los primeros pasos del
//! proyecto, que se marcan solos con el estado real, y el aviso de las pestañas de resultados
//! cuando falta correr la simulación o configurar algo. Aquí solo hay lógica; se pinta en
//! `views/guide.rs`.

use std::cell::Cell;

use brew_core::Plant;
use gpui::{Context, Global, ScrollHandle};

use super::right::RightView;
use super::store_form::Sheet;
use super::{PlantWindow, Side, Tool};

/// Lo que hace el botón de un paso o de un aviso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fix {
    /// Enfocar el plano.
    Plan,
    StartSim,
    Right(RightView),
    Open(Side),
    /// Plano con la herramienta de rutas de transporte.
    DrawRoutes,
    /// La subpestaña «Configurar» de la pestaña, con la sección que falta primero.
    Configure,
    RunExperiment,
}

/// Lo que se sabe del proyecto para marcar pasos y decidir avisos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facts {
    pub equipment: usize,
    pub sim_s: f64,
    /// Hay una secuencia en marcha o la etapa cambió desde que empezó la simulación.
    pub started: bool,
    /// Pestañas que se abrieron alguna vez en este proyecto (`Sheet::id`).
    pub seen: Vec<String>,
    pub experiments: usize,
    pub experiment_runs: usize,
    pub history_runs: usize,
    pub costs: bool,
    pub maintenance: bool,
    pub supply: bool,
    pub routes: bool,
    pub vehicles: bool,
    pub packaging: bool,
}

impl Facts {
    pub fn of(w: &PlantWindow, plant: &Plant) -> Self {
        let p = &plant.project;
        let c = &p.costs;
        let m = &p.manufacturing;
        let sim_s = w.sim.time_s();
        // Un módulo apagado no tiene pasos ni avisos (ADR 0016).
        let on = |id| p.module_on(id);
        use brew_core::modules::ModuleId as Mid;
        Self {
            equipment: p.equipment.len(),
            sim_s,
            started: plant.run().is_some() || plant.stage_elapsed_s() + 0.5 < sim_s,
            seen: w.steps.seen.clone(),
            experiments: p.experiments.list.len(),
            experiment_runs: p.experiments.runs.len(),
            history_runs: w.history_ui.runs.len(),
            costs: on(Mid::Costs)
                && !(c.resources.is_empty()
                    && c.labor.is_empty()
                    && c.services.is_empty()
                    && c.overheads.is_empty()
                    && c.materials.is_empty()),
            maintenance: on(Mid::Manufacturing)
                && !(m.failures.is_empty()
                    && m.plans.is_empty()
                    && m.calendars.is_empty()
                    && m.cycles.is_empty()),
            supply: on(Mid::Supply)
                && !(p.supply.policies.is_empty() && p.supply.demand.is_empty()),
            routes: on(Mid::Transport) && !p.transport.nodes.is_empty(),
            vehicles: !(p.transport.vehicles.is_empty() && p.transport.conveyors.is_empty()),
            packaging: on(Mid::Packaging) && !p.packaging.stations.is_empty(),
        }
    }

    fn saw(&self, sheet: Sheet) -> bool {
        self.seen.iter().any(|s| s == sheet.id())
    }
}

/// Un renglón de «Primeros pasos».
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub label: &'static str,
    pub hint: &'static str,
    pub done: bool,
    pub fix: Fix,
    pub action: &'static str,
}

/// Los pasos en orden; los de módulos solo si el proyecto los trae configurados.
pub fn first_steps(f: &Facts) -> Vec<Step> {
    let step = |label, hint, done, fix, action| Step {
        label,
        hint,
        done,
        fix,
        action,
    };
    let mut out = vec![
        step(
            "Revisa el plano",
            "Equipos, tuberías e instrumentos de la planta.",
            f.equipment > 0,
            Fix::Plan,
            "Ver el plano",
        ),
        step(
            "Inicia la simulación",
            "Todo lo que se mide sale de la simulación.",
            f.sim_s > 0.0,
            Fix::StartSim,
            "Iniciar simulación",
        ),
        step(
            "Arranca una secuencia o una etapa",
            "Sin proceso en marcha, la planta no produce nada.",
            f.started,
            Fix::Right(RightView::Process),
            "Abrir Proceso",
        ),
        step(
            "Mira las estadísticas",
            "Tiempos, colas, utilización e inventario de la corrida.",
            f.saw(Sheet::Statistics),
            Fix::Open(Side::Statistics),
            "Abrir Estadísticas",
        ),
        step(
            "Corre un experimento",
            "Repite la corrida con varias semillas y compara.",
            f.experiment_runs > 0,
            Fix::Open(Side::Experiments),
            "Abrir Experimentos",
        ),
    ];
    let modules = [
        (f.costs, "Revisa los costos", Sheet::Costs, Side::Costs),
        (
            f.maintenance,
            "Revisa mantenimiento y OEE",
            Sheet::Maintenance,
            Side::Maintenance,
        ),
        (
            f.supply,
            "Revisa inventario y compras",
            Sheet::Supply,
            Side::Supply,
        ),
        (
            f.routes,
            "Revisa la logística",
            Sheet::Transport,
            Side::Transport,
        ),
        (
            f.packaging,
            "Revisa el envasado",
            Sheet::Packaging,
            Side::Packaging,
        ),
    ];
    out.extend(
        modules
            .into_iter()
            .filter(|m| m.0)
            .map(|(_, label, sheet, side)| {
                step(
                    label,
                    "Este proyecto trae datos de ejemplo para este módulo.",
                    f.saw(sheet),
                    Fix::Open(side),
                    "Abrir",
                )
            }),
    );
    out
}

/// Aviso arriba de una pestaña de resultados: qué se verá, qué falta y cómo resolverlo.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub title: &'static str,
    pub body: &'static str,
    pub fix: Option<(Fix, &'static str)>,
}

const RUN_FIRST: (Fix, &str) = (Fix::StartSim, "Iniciar simulación");

/// Primero lo que falta configurar (sin eso la simulación no da nada aquí), luego correrla.
pub fn notice(sheet: Sheet, f: &Facts) -> Option<Notice> {
    let n = |title, body, fix| Some(Notice { title, body, fix });
    let idle = f.sim_s <= 0.0;
    match sheet {
        Sheet::Costs if !f.costs => n(
            "Faltan las tarifas",
            "Aquí verás cuánto cuesta la corrida y cada lote, por concepto. Escribe al menos una \
             tarifa de recurso, mano de obra o servicio en «Configurar».",
            Some((Fix::Configure, "Escribir tarifas")),
        ),
        Sheet::Maintenance if !f.maintenance => n(
            "Ningún equipo tiene fallas, turnos ni ciclo ideal",
            "Aquí verás el OEE por equipo, los paros por causa y las reparaciones. Agrega una \
             falla, un plan preventivo, un turno o un ciclo ideal en «Configurar».",
            Some((Fix::Configure, "Configurar fallas")),
        ),
        Sheet::Supply if !f.supply => n(
            "Ningún material tiene política ni demanda",
            "Aquí verás el nivel de cada material, las órdenes de compra y los pedidos servidos. \
             Agrega una política de reposición o la demanda de un cliente en «Configurar».",
            Some((Fix::Configure, "Agregar política")),
        ),
        Sheet::Transport if !f.routes => n(
            "Todavía no hay red de rutas",
            "Aquí verás la flota, los viajes, la espera y la congestión. Dibuja los puntos y \
             tramos de la red en el plano.",
            Some((Fix::DrawRoutes, "Dibujar rutas")),
        ),
        Sheet::Transport if !f.vehicles => n(
            "La red no tiene vehículos ni bandas",
            "Agrega un montacargas, un AGV o una banda en «Configurar» para mover cargas.",
            Some((Fix::Configure, "Agregar vehículos")),
        ),
        Sheet::Packaging if !f.packaging => n(
            "El proyecto no tiene línea de envasado",
            "Aquí verás botellas, cajas y tarimas del lote, con el cuello de botella. Agrega las \
             máquinas en «Configurar».",
            Some((Fix::Configure, "Agregar máquinas")),
        ),
        Sheet::Experiments if f.experiments > 0 && f.experiment_runs == 0 => n(
            "Aún no corres ningún experimento",
            "Aquí verás cada variable con su intervalo de confianza y la comparación entre \
             corridas. No hace falta iniciar la simulación: el experimento corre la suya.",
            Some((Fix::RunExperiment, "Correr el elegido")),
        ),
        Sheet::Statistics if idle => n(
            "Aún no hay nada medido",
            "Inicia la simulación o una secuencia: aquí aparecen el tiempo de las entidades, la \
             utilización de cada recurso, las colas, los pasos y el inventario. Los \
             experimentos usan estas mismas cifras como variables.",
            Some(RUN_FIRST),
        ),
        Sheet::History if idle && f.history_runs == 0 => n(
            "Todavía no hay corridas",
            "Aquí verás las corridas guardadas, su tendencia y la diferencia entre escenarios. \
             Una corrida se guarda al reiniciar la simulación, al cambiar de proyecto o al \
             cerrar la ventana.",
            Some(RUN_FIRST),
        ),
        Sheet::Costs | Sheet::Maintenance | Sheet::Supply | Sheet::Transport | Sheet::Packaging
            if idle =>
        {
            n(
                "La simulación no ha corrido",
                "Estos resultados salen de la simulación. Iníciala y arranca una secuencia o \
                 una etapa en «Proceso» para que aparezcan cifras.",
                Some(RUN_FIRST),
            )
        }
        _ => None,
    }
}

/// Estado de los primeros pasos guardado por proyecto.
#[derive(Debug, Clone, Default)]
pub struct StepsUi {
    pub hidden: bool,
    pub seen: Vec<String>,
}

impl StepsUi {
    pub fn mark(&mut self, sheet: Sheet) {
        let id = sheet.id();
        if !self.seen.iter().any(|s| s == id) {
            self.seen.push(id.to_string());
        }
    }
}

/// Desplazamiento de la pestaña de documento en curso, para volver arriba al pasar a
/// «Configurar» desde un aviso.
pub struct PageScroll {
    pub handle: ScrollHandle,
    pub to_top: Cell<bool>,
}

impl Global for PageScroll {}

pub fn install(cx: &mut gpui::App) {
    cx.set_global(PageScroll {
        handle: ScrollHandle::new(),
        to_top: Cell::new(false),
    });
}

impl PlantWindow {
    pub fn apply_fix(&mut self, fix: Fix, cx: &mut Context<Self>) {
        match fix {
            Fix::Plan => self.form.sheet = None,
            Fix::StartSim => {
                if !self.sim.running {
                    self.toggle_running();
                }
            }
            Fix::Right(view) => {
                self.right = view;
                self.show_inspector = true;
            }
            Fix::Open(side) => crate::views::side_panel::open_section(self, side, cx),
            Fix::DrawRoutes => {
                self.form.sheet = None;
                self.set_tool(Tool::Route);
            }
            // A la subpestaña «Configurar» de la pestaña abierta; la sección que falta va
            // primera y abierta (`config_mode::missing_*`).
            Fix::Configure => {
                if let Some(sheet) = self.form.sheet {
                    self.config_ui
                        .choose(sheet, super::config_mode::Sub::Configure);
                }
                if !cx.has_global::<PageScroll>() {
                    install(cx);
                }
                cx.global::<PageScroll>().to_top.set(true);
            }
            Fix::RunExperiment => self.run_draft(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_pasos_se_marcan_con_el_estado() {
        let mut f = Facts::default();
        let s = first_steps(&f);
        assert_eq!(s.len(), 5, "sin módulos configurados no salen sus pasos");
        assert!(s.iter().all(|x| !x.done));
        f.equipment = 3;
        f.sim_s = 10.0;
        f.started = true;
        f.seen.push(Sheet::Statistics.id().into());
        f.experiment_runs = 1;
        assert!(first_steps(&f).iter().all(|x| x.done));
        f.costs = true;
        f.routes = true;
        let s = first_steps(&f);
        assert_eq!(s.len(), 7);
        assert!(!s[5].done && s[5].fix == Fix::Open(Side::Costs));
        f.seen.push(Sheet::Costs.id().into());
        assert!(first_steps(&f)[5].done);
    }

    #[test]
    fn el_aviso_sale_sin_simulacion_y_se_va_al_correr() {
        let mut f = Facts {
            costs: true,
            maintenance: true,
            supply: true,
            routes: true,
            vehicles: true,
            packaging: true,
            ..Facts::default()
        };
        for sheet in [
            Sheet::Statistics,
            Sheet::Costs,
            Sheet::Maintenance,
            Sheet::Supply,
            Sheet::Transport,
            Sheet::Packaging,
            Sheet::History,
        ] {
            let n = notice(sheet, &f).expect("aviso sin simulación");
            assert_eq!(n.fix.map(|x| x.0), Some(Fix::StartSim), "{sheet:?}");
        }
        f.sim_s = 1.0;
        assert_eq!(notice(Sheet::Statistics, &f), None);
        assert_eq!(notice(Sheet::Costs, &f), None);
        assert_eq!(notice(Sheet::Formulas, &Facts::default()), None);
    }

    #[test]
    fn primero_lo_que_falta_configurar() {
        let f = Facts::default();
        let fix = |s| notice(s, &f).and_then(|n| n.fix).map(|x| x.0);
        assert_eq!(fix(Sheet::Costs), Some(Fix::Configure));
        assert_eq!(fix(Sheet::Supply), Some(Fix::Configure));
        assert_eq!(fix(Sheet::Transport), Some(Fix::DrawRoutes));
        let f = Facts {
            routes: true,
            ..Facts::default()
        };
        assert_eq!(
            notice(Sheet::Transport, &f)
                .and_then(|n| n.fix)
                .map(|x| x.0),
            Some(Fix::Configure)
        );
        let f = Facts {
            experiments: 1,
            ..Facts::default()
        };
        assert_eq!(
            notice(Sheet::Experiments, &f)
                .and_then(|n| n.fix)
                .map(|x| x.0),
            Some(Fix::RunExperiment)
        );
    }
}
