//! Bitácora propia, en español: lo más nuevo arriba, cada línea con hora de reloj, tiempo de
//! simulación, severidad, origen y mensaje. Filtro por severidad y pausa en la cabecera; la
//! lista es virtual (`uniform_list`) para que no se trabe con miles de eventos.

use std::rc::Rc;

use brew_core::{ElementId, Event, Plant, Severity};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    data_display::Badge,
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    App, ClipboardItem, Entity, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, uniform_list,
};
use jiff::tz::TimeZone;

use crate::app::PlantWindow;
use crate::app::session::clock;
use crate::theme::severity_tone;

/// Alto de cada línea, igual para todas: lo exige la lista virtual.
const ROW_H: f32 = 26.0;

/// Qué bitácora es: la de un elemento o la de una pestaña del panel inferior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Element,
    Tab(u32),
}

/// Estado de una bitácora en la ventana: severidad mínima y, en pausa, el último evento mostrado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogView {
    pub min: Severity,
    pub frozen_at: Option<u64>,
}

impl Default for LogView {
    fn default() -> Self {
        Self {
            min: Severity::Info,
            frozen_at: None,
        }
    }
}

struct Line {
    wall: SharedString,
    sim: SharedString,
    severity: Severity,
    source: SharedString,
    text: SharedString,
}

fn source_tag(plant: &Plant, id: &ElementId) -> String {
    plant
        .project
        .equipment(id)
        .map(|e| e.tag.clone())
        .or_else(|| plant.project.sensor(id).map(|s| s.tag.clone()))
        .unwrap_or_else(|| id.0.clone())
}

fn view_mut(w: &mut PlantWindow, which: Which) -> Option<&mut LogView> {
    match which {
        Which::Element => Some(&mut w.element_log),
        Which::Tab(id) => w.dock.find(id).map(|t| &mut t.log),
    }
}

const FILTERS: [(Severity, &str); 3] = [
    (Severity::Info, "Todo"),
    (Severity::Warning, "Advertencias"),
    (Severity::Critical, "Críticas"),
];

pub fn console<'a>(
    which: Which,
    title: impl IntoElement,
    view: LogView,
    plant: &Plant,
    events: impl Iterator<Item = &'a Event>,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = cx.theme().colors.clone();
    let tz = TimeZone::system();
    let lines: Rc<Vec<Line>> = Rc::new(
        events
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .filter(|e| e.severity >= view.min && view.frozen_at.is_none_or(|seq| e.seq <= seq))
            .map(|e| Line {
                wall: e
                    .wall_time
                    .to_zoned(tz.clone())
                    .strftime("%H:%M:%S")
                    .to_string()
                    .into(),
                sim: clock(e.sim_time_s).into(),
                severity: e.severity,
                source: source_tag(plant, &e.source_id).into(),
                text: e.message().into(),
            })
            .collect(),
    );
    let last_seq = plant.log().all().last().map_or(0, |e| e.seq);
    let id = match which {
        Which::Element => "bitacora-elemento".to_string(),
        Which::Tab(n) => format!("bitacora-{n}"),
    };
    let set_min = this.clone();
    let filter = FILTERS
        .iter()
        .fold(ToggleGroup::new(format!("{id}-filtro")), |g, (_, label)| {
            g.item(ToggleItem::new(*label).label(*label))
        })
        .selected([FILTERS
            .iter()
            .find(|f| f.0 == view.min)
            .map_or("Todo", |f| f.1)])
        .on_change(move |values, _, cx| {
            let Some(min) = values
                .first()
                .and_then(|v| FILTERS.iter().find(|f| f.1 == v.as_ref()))
            else {
                return;
            };
            let min = min.0;
            set_min.update(cx, |w, cx| {
                if let Some(v) = view_mut(w, which) {
                    v.min = min;
                }
                cx.notify();
            })
        });
    let paused = view.frozen_at.is_some();
    let pause = IconButton::new(
        format!("{id}-pausa"),
        if paused {
            IconName::Play
        } else {
            IconName::Pause
        },
    )
    .variant(if paused {
        ButtonVariant::Subtle
    } else {
        ButtonVariant::Ghost
    })
    .tooltip(if paused {
        "Seguir mostrando lo nuevo"
    } else {
        "Pausar: congela la lista para leerla"
    })
    .on_click(move |_, _, cx| {
        this.update(cx, |w, cx| {
            if let Some(v) = view_mut(w, which) {
                v.frozen_at = if v.frozen_at.is_some() {
                    None
                } else {
                    Some(last_seq)
                };
            }
            cx.notify();
        })
    });
    let count = lines.len();
    let rows = lines.clone();
    let muted = colors.fg_muted;
    let list = uniform_list(format!("{id}-lista"), count, move |range, _, _| {
        range
            .filter_map(|i| rows.get(i).map(|l| (i, l)))
            .map(|(i, l)| {
                // Filas de alto fijo: el texto completo va en el tooltip.
                div()
                    .id(i)
                    .tooltip(Tooltip::text(format!(
                        "{} · {} (clic para copiar)",
                        l.source, l.text
                    )))
                    .on_click({
                        let copy =
                            format!("{} {} {} {}", l.wall, l.severity.label(), l.source, l.text);
                        move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()))
                        }
                    })
                    .h(px(ROW_H))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("{} · t {}", l.wall, l.sim)),
                    )
                    .child(
                        div()
                            .flex_none()
                            .child(Badge::new(l.severity.label()).tone(severity_tone(l.severity))),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(l.source.clone()),
                    )
                    .child(div().min_w_0().truncate().child(l.text.clone()))
            })
            .collect::<Vec<_>>()
    })
    .flex_1()
    .min_h_0();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_h_0()
        .child(
            // En un panel angosto el filtro y la pausa pasan a la línea de abajo.
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    // El título (o el buscador) se encoge hasta su mínimo antes de partir la fila.
                    div()
                        .flex_1()
                        .min_w(px(160.0))
                        .whitespace_nowrap()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(filter)
                .child(pause),
        )
        .child(if count == 0 {
            div()
                .text_sm()
                .text_color(colors.fg_muted)
                .child("Sin registros.")
                .into_any_element()
        } else {
            list.into_any_element()
        })
}
