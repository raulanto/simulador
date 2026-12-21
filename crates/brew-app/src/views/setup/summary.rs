//! Paso Resumen: todo lo elegido antes de crear.

use ely_gpui_component::{tables::Table, theme::ActiveTheme};
use gpui::{App, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;

pub fn summary(w: &PlantWindow, cx: &App) -> impl IntoElement {
    let np = &w.setup.np;
    let s = &np.settings;
    let yes = |b: bool| if b { "sí" } else { "no" };
    let parts: Vec<&str> = np
        .parts
        .labeled()
        .iter()
        .filter(|p| p.2)
        .map(|p| p.1)
        .collect();
    let rows = [
        ("Nombre", np.name.clone()),
        ("Código", s.general.code.clone()),
        ("Tipo de proceso", s.general.industry.clone()),
        (
            "Responsable y ubicación",
            format!("{} · {}", s.general.owner, s.general.location),
        ),
        (
            "Zona, idioma y fecha",
            format!(
                "{} · {} · {}",
                s.general.timezone, s.general.language, s.general.date_format
            ),
        ),
        ("Plantilla", np.template.clone()),
        ("Se copia", parts.join(", ")),
        ("Tipos fuera del catálogo", np.skip_types.len().to_string()),
        (
            "Simulación",
            format!(
                "modo prueba · paso {} s · semilla {} · ×{} · {} °C",
                s.simulation.dt_s, s.simulation.seed, s.simulation.speed, s.simulation.ambient_c
            ),
        ),
        (
            "Plano",
            format!(
                "{} × {} mm · cuadrícula {} mm · ajuste {}",
                s.plan.width_mm,
                s.plan.height_mm,
                s.plan.grid_mm,
                yes(s.plan.snap)
            ),
        ),
        (
            "Almacén",
            format!(
                "{} · lote {} · {} · aviso {} días · inspección {}",
                s.store.warehouse,
                s.lot_code(1, jiff::civil::date(2026, 12, 18), "MAL", "AP"),
                s.store.policy.label(),
                s.store.expiry_alert_days,
                yes(s.store.inspection_required)
            ),
        ),
        (
            "Roles",
            np.roles
                .iter()
                .map(|r| r.name.clone())
                .collect::<Vec<_>>()
                .join(", "),
        ),
        (
            "Usuarios",
            np.users
                .iter()
                .map(|u| u.name.clone())
                .collect::<Vec<_>>()
                .join(", "),
        ),
        (
            "Alertas",
            format!(
                "retardo {} s · histéresis {}",
                s.alerts.delay_s, s.alerts.hysteresis
            ),
        ),
    ];
    let table = rows
        .into_iter()
        .fold(Table::new(["Qué", "Elegido"]), |t, (k, v)| {
            t.row([
                div().child(k),
                div().child(if v.trim().is_empty() {
                    "—".to_string()
                } else {
                    v
                }),
            ])
        });
    div().flex().flex_col().gap_2().child(table).child(
        div()
            .text_xs()
            .text_color(cx.theme().colors.fg_muted)
            .child("«Terminar» crea el proyecto en la base y lo abre en el editor."),
    )
}
