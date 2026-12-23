//! Pestaña «Historial» (ADR 0009): grabar o pausar, corridas guardadas con filtros por tipo,
//! días o rango de fechas y escenario, el detalle con su reporte, la comparación de dos o más
//! (diferencias y, entre escenarios de experimento, la diferencia con su IC 95 %), la tendencia
//! por corrida o por fecha entre corridas, y la exportación a CSV a una carpeta elegida.

mod compare;
mod filters;
mod runs;
mod trend;

use brew_core::Plant;
use brew_db::history::{RunRow, Trend};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    feedback::{Callout, EmptyState},
    primitives::{IconName, Severity},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act_cx, form, format};

/// Desde este tamaño la pestaña avisa que la base creció.
const BIG_MIB: f64 = 500.0;

fn loose_file(w: &PlantWindow, this: &Entity<PlantWindow>) -> AnyElement {
    Callout::new(Severity::Warning)
        .title("Este proyecto es un archivo suelto, sin base")
        .child(format!(
            "Lo grabado espera en memoria ({} lotes{}). Guárdalo en la base del espacio de \
             trabajo para conservar el historial.",
            w.history.pending.len(),
            if w.history.dropped > 0 {
                format!(", {} no cupieron", w.history.dropped)
            } else {
                String::new()
            }
        ))
        .child(
            Button::new("hist-a-base", "Guardar en la base")
                .icon(IconName::Save)
                .on_click(act_cx(this, |w, _| w.history_to_base())),
        )
        .into_any_element()
}

fn export_bar(w: &PlantWindow, this: &Entity<PlantWindow>, id: String, cx: &App) -> AnyElement {
    let dir = w.history_ui.export_dir.as_ref().map_or_else(
        || "la carpeta actual de la app".to_string(),
        |d| d.display().to_string(),
    );
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(
            Button::new("hist-exportar", "Exportar CSV")
                .icon(IconName::Download)
                .variant(ButtonVariant::Secondary)
                .on_click(act_cx(this, move |w, _| {
                    w.status = Some(w.history_export(&id))
                })),
        )
        .child(
            Button::new("hist-carpeta", "Carpeta…")
                .icon(IconName::FolderOpen)
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(this, |w, cx| w.history_pick_dir(cx))),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child(format!("Lecturas, eventos y estadísticas en {dir}.")),
        )
        .into_any_element()
}

/// Tendencia por corrida (de las elegidas) o por fecha entre corridas (del filtro de fechas).
fn trend_section(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    picked: &[&RunRow],
    cx: &App,
) -> AnyElement {
    let ui = &w.history_ui;
    let p = Some(&plant.project);
    let mode = filters::segmented(
        "hist-modo",
        if ui.by_date { "fecha" } else { "corrida" },
        &[("corrida", "Por corrida"), ("fecha", "Por fecha")],
        this,
        |w, v| w.history_ui.by_date = v == "fecha",
    );
    let (note, chart) = if ui.by_date {
        let series: Vec<(String, &Trend)> = ui
            .date_trends
            .iter()
            .map(|(tag, t)| (runs::tag_label(p, tag), t))
            .collect();
        let (a, b) = ui.date_span;
        (
            format!(
                "Lecturas de todas las corridas del {} al {}, en hora local. Elige el tramo con \
                 el filtro de fechas; arrastra sobre la gráfica para acercar y doble clic para \
                 ver todo.",
                format::moment(a as f64),
                format::moment(b as f64)
            ),
            trend::chart(
                "hist-tendencia-fecha",
                &series,
                Some((a as f64, b as f64)),
                format::moment,
                "Sin lecturas en ese tramo: elige otras fechas o un tag que se haya grabado.",
            ),
        )
    } else {
        let series: Vec<(String, &Trend)> = ui
            .trends
            .iter()
            .map(|(run, tag, t)| {
                let name = picked
                    .iter()
                    .find(|r| &r.info.id == run)
                    .map_or(run.clone(), |r| runs::run_label(r));
                let s = if ui.tags.len() > 1 {
                    format!("{tag} · {name}")
                } else {
                    name
                };
                (s, t)
            })
            .collect();
        (
            "Tiempo simulado desde el inicio de cada corrida (h:mm:ss). Arrastra sobre la \
             gráfica para acercar y doble clic para ver todo."
                .to_string(),
            if picked.is_empty() {
                div()
                    .text_sm()
                    .child("Elige una o más corridas en la lista para ver su tendencia.")
                    .into_any_element()
            } else {
                trend::chart(
                    "hist-tendencia",
                    &series,
                    None,
                    format::clock,
                    "Las corridas elegidas no guardaron lecturas (las réplicas de experimentos \
                     guardan solo sus valores).",
                )
            },
        )
    };
    let mut bar = div().flex().flex_wrap().items_center().gap_2().child(mode);
    if !ui.by_date {
        bar = bar.child(filters::zoom(w, this));
    }
    form::section("Tendencia", &note, cx)
        .child(bar)
        .child(runs::tag_chips(w, this, p))
        .child(chart)
        .into_any_element()
}

pub fn history_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let muted = cx.theme().colors.fg_muted;
    let ui = &w.history_ui;
    let mib = ui.size_bytes as f64 / 1_048_576.0;
    let mut body: Vec<AnyElement> = Vec::new();
    if w.db.is_none() {
        body.push(loose_file(w, this));
    }
    if mib >= BIG_MIB {
        body.push(
            Callout::new(Severity::Warning)
                .title("La base del historial ya es grande")
                .child(format!(
                    "Ocupa {} MiB. Baja los días de retención o sube la banda muerta en \
                     Configuración › Simulación › Historial, o pausa la grabación.",
                    format::number(mib)
                ))
                .into_any_element(),
        );
    }
    body.push(filters::recording(w, this).into_any_element());
    body.push(filters::filters(w, this).into_any_element());
    if ui.runs.is_empty() {
        body.push(
            EmptyState::new(
                "hist-vacio",
                IconName::History,
                "No hay corridas con estos filtros",
            )
            .body(
                "Corre la simulación o un experimento: cada corrida guarda sus lecturas \
                     reducidas, estados, eventos y alarmas, y su reporte de estadísticas al \
                     cerrar. Si ya hay corridas, prueba con «Todo» o con otras fechas.",
            )
            .into_any_element(),
        );
    } else {
        body.push(
            form::section(
                "Corridas",
                "Elige una para ver su detalle; dos o más para compararlas. Las réplicas de una \
                 corrida de experimento se eligen juntas.",
                cx,
            )
            .child(runs::table(w, this))
            .into_any_element(),
        );
    }
    let picked: Vec<&RunRow> = ui
        .picked
        .iter()
        .filter_map(|id| ui.runs.iter().find(|r| &r.info.id == id))
        .collect();
    if let Some(first) = picked.first() {
        let (title, note) = if picked.len() > 1 {
            (
                "Comparación",
                "Cada medida del reporte por corrida y su diferencia, con su unidad.",
            )
        } else {
            (
                "Detalle",
                "Reporte de estadísticas al cierre y valores de la réplica.",
            )
        };
        body.push(
            form::section(title, note, cx)
                .child(export_bar(w, this, first.info.id.clone(), cx))
                .child(compare::table(Some(&plant.project), &picked))
                .children(compare::scenarios(&picked))
                .into_any_element(),
        );
    }
    body.push(trend_section(w, plant, this, &picked, cx));
    body.push(
        div()
            .text_xs()
            .text_color(muted)
            .child(format!(
                "Base: {} MiB. La retención y la banda muerta están en Configuración › \
                 Simulación › Historial.",
                format::number(mib)
            ))
            .into_any_element(),
    );
    if let Some(n) =
        crate::views::guide::notice(w, plant, crate::app::store_form::Sheet::History, this)
    {
        body.insert(0, n);
    }
    form::page(
        "doc-historial",
        "Historial".into(),
        "Corridas guardadas, comparación y tendencias",
        Vec::new(),
        body,
        cx,
    )
}
