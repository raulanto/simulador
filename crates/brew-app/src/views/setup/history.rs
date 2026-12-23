//! Historial en la pestaña Simulación de la configuración (ADR 0009): grabar o no, banda
//! muerta, latido y retención por nivel.

use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{Num, grid, number, switch};
use crate::app::PlantWindow;

pub fn history(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let h = &w.setup.np.settings.history;
    let days = |key, label, help| Num {
        key,
        label,
        help,
        range: (0.0, 36_500.0),
        step: 1.0,
        suffix: "días",
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().text_sm().child("Historial"))
        .child(grid(vec![
            div().pt_6().child(switch(this, "grabar", "Grabar las corridas interactivas", h.record, |np, v| np.settings.history.record = v)).into_any_element(),
            number(w, this, Num { key: "banda", label: "Banda muerta", help: "Se guarda una lectura si se mueve más que esto (% del rango; nunca menos que la resolución)", range: (0.0, 50.0), step: 0.1, suffix: "%" }, h.band_pct, |np, v| np.settings.history.band_pct = v).into_any_element(),
            number(w, this, Num { key: "latido", label: "Latido", help: "Aunque no cambie, se guarda una lectura cada tanto", range: (1.0, 86_400.0), step: 10.0, suffix: "s" }, h.heartbeat_s, |np, v| np.settings.history.heartbeat_s = v).into_any_element(),
            number(w, this, days("detalle", "Detalle", "Lecturas reducidas; 0 = sin límite"), f64::from(h.detail_days), |np, v| np.settings.history.detail_days = v.max(0.0) as u32).into_any_element(),
            number(w, this, days("minutos", "Agregados por minuto", "Mín, máx, promedio y último; 0 = sin límite"), f64::from(h.minute_days), |np, v| np.settings.history.minute_days = v.max(0.0) as u32).into_any_element(),
            number(w, this, days("horas", "Agregados por hora", "0 = sin límite (por defecto)"), f64::from(h.hour_days), |np, v| np.settings.history.hour_days = v.max(0.0) as u32).into_any_element(),
            number(w, this, Num { key: "ventana", label: "Bitácora en memoria", help: "Eventos que se quedan en memoria; los anteriores se guardan en la base y se cargan con «Anteriores» en la bitácora. 0 = todos (sin base nunca se olvida nada)", range: (0.0, 10_000_000.0), step: 1000.0, suffix: "eventos" }, f64::from(h.log_window), |np, v| np.settings.history.log_window = v.max(0.0) as u32).into_any_element(),
        ]))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child("Lo vencido se purga al cerrar cada corrida. Las corridas de experimentos no vencen."),
        )
}
