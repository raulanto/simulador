//! Consola de órdenes del panel inferior: interpreta la línea con `brew_core::console` y la
//! ejecuta por el mismo camino que los botones (`PlantWindow::run`).

use brew_core::console::{HELP, Request, SimRequest, parse};
use brew_sim::Speed;
use ely_gpui_component::forms::{InputEvent, TextInput};
use gpui::{AppContext, Context, Window};

use super::PlantWindow;
use super::dock::{Fields, Said, ViewKind};
use super::session::clock;
use crate::views::readout;

/// Líneas que guarda cada consola.
const SAID_MAX: usize = 2000;

impl PlantWindow {
    /// Ejecuta `line` en la consola de la pestaña `tab` y anota la respuesta.
    pub fn submit(&mut self, tab: u32, line: String) {
        let line = line.trim().to_string();
        if line.is_empty() {
            return;
        }
        let answer = self.answer(&line);
        let Some(t) = self.dock.find(tab) else { return };
        t.history.retain(|h| *h != line);
        t.history.push(line.clone());
        t.back = t.history.len();
        match answer {
            Some(said) => {
                t.said.push(Said::Typed(line));
                t.said.extend(said);
                // Lo más viejo se va: una consola abierta toda la sesión no crece sin tope.
                let extra = t.said.len().saturating_sub(SAID_MAX);
                t.said.drain(..extra);
            }
            None => t.said.clear(),
        }
    }

    /// Lo que responde la consola; `None` para «limpiar».
    fn answer(&mut self, line: &str) -> Option<Vec<Said>> {
        let Ok(plant) = &self.plant else {
            return Some(vec![Said::Error("No hay un proyecto cargado.".into())]);
        };
        let request = match parse(line, &plant.project) {
            Ok(r) => r,
            Err(e) => return Some(vec![Said::Error(e.to_string())]),
        };
        if let Some(said) = self.answer_store(&request) {
            return Some(said);
        }
        let Ok(plant) = &self.plant else { return None };
        let ok = |s: String| Some(vec![Said::Answer(s)]);
        let gone = || Some(vec![Said::Error("Ya no existe en el plano.".into())]);
        match request {
            Request::Run(command) => {
                let before = plant.log().all().last().map_or(0, |e| e.seq);
                self.run(command);
                if let Some(error) = self.status.clone() {
                    return Some(vec![Said::Error(error)]);
                }
                let Ok(plant) = &self.plant else { return None };
                let done: Vec<Said> = plant
                    .log()
                    .all()
                    .iter()
                    .filter(|e| e.seq > before)
                    .map(|e| Said::Answer(e.message()))
                    .collect();
                Some(if done.is_empty() {
                    vec![Said::Answer("Hecho.".into())]
                } else {
                    done
                })
            }
            Request::Status(id) => {
                let Some(e) = plant.project.equipment(&id) else {
                    return gone();
                };
                let lock = match plant.interlock_status(&id) {
                    Ok(()) => "sin bloqueo".to_string(),
                    Err(why) => format!("bloqueado: {why}"),
                };
                ok(format!(
                    "{} ({}): {} · {lock}",
                    e.tag,
                    e.kind.label(),
                    e.state.label()
                ))
            }
            Request::Read(id) => {
                let Some(s) = plant.project.sensor(&id) else {
                    return gone();
                };
                ok(format!("{} = {}", s.tag, readout::reading(plant, s)))
            }
            Request::Formula(expr) => ok(brew_core::console::formula_answer(plant, &expr)),
            Request::Variable(name) => Some(
                brew_core::console::variable_answer(plant, name.as_deref())
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Costs(batch) => Some(
                brew_core::console::cost_answer(plant, batch.as_deref())
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Oee(id) => Some(
                brew_core::console::oee_answer(plant, id.as_deref())
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Maintenance => Some(
                brew_core::console::maintenance_answer(plant)
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Packaging => Some(
                brew_core::console::packaging_answer(plant)
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Inventory(m) => Some(
                brew_core::console::inventory_answer(plant, m.as_deref())
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Fleet => Some(
                brew_core::console::fleet_answer(plant)
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Routes(between) => Some(
                brew_core::console::routes_answer(
                    plant,
                    between.as_ref().map(|(a, b)| (a.as_str(), b.as_str())),
                )
                .into_iter()
                .map(Said::Answer)
                .collect(),
            ),
            Request::Purchases => Some(
                brew_core::console::purchases_answer(plant)
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Stats(tag) => Some(
                brew_core::console::stats_answer(plant, tag.as_deref())
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::Stage => {
                let (met, all) = plant.stage_progress();
                let why = plant
                    .stage_blocker()
                    .map_or(String::new(), |b| format!(" · falta: {b}"));
                ok(format!(
                    "{} · {met} de {all} condiciones{why}",
                    plant.project.stage_text(plant.stage)
                ))
            }
            Request::Alerts => {
                let open: Vec<Said> = plant
                    .alerts()
                    .open()
                    .map(|a| {
                        let tag = plant
                            .project
                            .sensor(&a.sensor_id)
                            .map_or(a.sensor_id.0.as_str(), |s| s.tag.as_str());
                        Said::Answer(format!(
                            "{} · {tag}: {:.1} cruzó {} · t = {} · {}",
                            a.severity.label(),
                            a.value,
                            a.threshold,
                            clock(a.raised_at_s),
                            a.state.label()
                        ))
                    })
                    .collect();
                Some(if open.is_empty() {
                    vec![Said::Answer("Sin alertas abiertas.".into())]
                } else {
                    open
                })
            }
            Request::Sim(s) => {
                let text = match s {
                    SimRequest::Start => {
                        self.sim.running = true;
                        "Simulación en marcha.".to_string()
                    }
                    SimRequest::Pause => {
                        self.sim.running = false;
                        "Simulación en pausa.".to_string()
                    }
                    SimRequest::Speed(f) => {
                        if let Some(speed) = Speed::ALL.into_iter().find(|s| s.factor() == f) {
                            self.set_speed(speed);
                        }
                        format!("Velocidad ×{f}.")
                    }
                };
                ok(text)
            }
            Request::Help => Some(
                HELP.iter()
                    .map(|(order, what)| Said::Answer(format!("{order:<26} {what}")))
                    .collect(),
            ),
            Request::Clear => None,
            Request::RunExperiment(id) => Some(vec![match self.start_experiment(&id) {
                Ok(text) => Said::Answer(text),
                Err(e) => Said::Error(e),
            }]),
            Request::History(r) => Some(match self.history_answer(r) {
                Ok(lines) => lines.into_iter().map(Said::Answer).collect(),
                Err(e) => vec![Said::Error(e)],
            }),
            Request::ExperimentStatus => Some(
                self.experiment_status()
                    .into_iter()
                    .map(Said::Answer)
                    .collect(),
            ),
            Request::EditSequence(id) => {
                self.open_editor = Some(id);
                ok("Abriendo el editor de secuencias.".into())
            }
            // Las responde `answer_store`.
            Request::Stock(_)
            | Request::Batch
            | Request::Trace(_)
            | Request::User(_)
            | Request::Requests => None,
        }
    }

    /// Flecha arriba (`older`) o abajo en el historial de la consola: la línea a mostrar.
    pub fn recall(&mut self, tab: u32, older: bool) -> Option<String> {
        let t = self.dock.find(tab)?;
        t.back = if older {
            t.back.checked_sub(1)?
        } else {
            (t.back + 1).min(t.history.len())
        };
        Some(t.history.get(t.back).cloned().unwrap_or_default())
    }
}

impl PlantWindow {
    /// Crea el buscador o la entrada de las pestañas que aún no los tienen (necesitan la ventana).
    pub fn ensure_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tabs = self.dock.groups.iter_mut().flat_map(|g| g.tabs.iter_mut());
        for t in tabs.filter(|t| t.fields.is_none()) {
            let terminal = match t.kind {
                ViewKind::Terminal => true,
                ViewKind::Log | ViewKind::Movements | ViewKind::Instruments => false,
                _ => continue,
            };
            let hint = if terminal {
                "Orden, por ejemplo «estado TK-101»"
            } else {
                "Buscar texto o etiqueta"
            };
            let text = cx.new(|cx| TextInput::new(window, cx).placeholder(hint));
            let id = t.id;
            let events = cx.subscribe(&text, move |w, input, ev: &InputEvent, cx| match ev {
                InputEvent::Submit if terminal => {
                    let line = input.read(cx).text().to_string();
                    w.submit(id, line);
                    if let Some(seq) = w.open_editor.take() {
                        w.open_sequence_editor(Some(seq), cx);
                    }
                    input.update(cx, |i, cx| i.set_text("", cx));
                    cx.notify();
                }
                InputEvent::Changed if !terminal => cx.notify(),
                _ => {}
            });
            t.fields = Some(Fields {
                text,
                _events: events,
            });
        }
    }
}
