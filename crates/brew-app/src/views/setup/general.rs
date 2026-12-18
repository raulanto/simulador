//! Pasos General, Simulación y Plano.

use ely_gpui_component::{forms::Choice, theme::ActiveTheme};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{Num, choose, grid, number, switch, text};
use crate::app::PlantWindow;

pub fn general(w: &PlantWindow, this: &Entity<PlantWindow>, _cx: &App) -> impl IntoElement {
    let g = &w.setup.np.settings.general;
    let languages = vec![
        Choice::new("es-ES", "Español (España)"),
        Choice::new("es-MX", "Español (México)"),
        Choice::new("en-US", "Inglés (EE. UU.)"),
    ];
    let decimals = (0..=4)
        .map(|n| Choice::new(n.to_string(), format!("{n} decimales")))
        .collect();
    grid(vec![
        text(w, "np-nombre", "nombre", "Nombre", "Cómo aparece en el inicio y en la barra").into_any_element(),
        text(w, "np-codigo", "codigo", "Código", "Corto y sin espacios, por ejemplo CERV-01").into_any_element(),
        text(w, "np-descripcion", "descripcion", "Descripción", "Para qué es la planta").into_any_element(),
        text(w, "np-industria", "industria", "Tipo de industria o proceso", "Agrupa y filtra los proyectos en el inicio").into_any_element(),
        text(w, "np-responsable", "responsable", "Responsable", "Quién responde por la planta").into_any_element(),
        text(w, "np-ubicacion", "ubicacion", "Ubicación", "Dónde está").into_any_element(),
        text(w, "np-zona", "zona", "Zona horaria", "Formato IANA: America/Mexico_City, Europe/Madrid o UTC").into_any_element(),
        text(w, "np-fecha", "fecha", "Formato de fecha", "Cómo se muestran las fechas, por ejemplo AAAA-MM-DD").into_any_element(),
        choose(w, this, ("idioma", "Idioma", "Idioma de la interfaz del proyecto"), languages, g.language.clone(), |np, v| np.settings.general.language = v).into_any_element(),
        choose(w, this, ("decimales", "Decimales", "Al mostrar lecturas"), decimals, g.decimals.to_string(), |np, v| np.settings.general.decimals = v.parse().unwrap_or(1)).into_any_element(),
        div().text_sm().child("Unidades: Sistema Internacional (°C, L, kg, Pa, mm, s). El dominio trabaja siempre en SI.").into_any_element(),
    ])
}

pub fn simulation(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let s = &w.setup.np.settings.simulation;
    let speeds = [1, 10, 60, 600]
        .iter()
        .map(|n| Choice::new(n.to_string(), format!("×{n}")))
        .collect();
    let modes = vec![
        Choice::new("prueba", "Prueba (simulación)"),
        Choice::new("real", "Real").note("sin hardware").disabled(),
    ];
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(grid(vec![
            choose(
                w,
                this,
                (
                    "modo",
                    "Modo",
                    "El modo real existe solo como interfaz: no hay hardware ni drivers",
                ),
                modes,
                "prueba".into(),
                |_, _| {},
            )
            .into_any_element(),
            choose(
                w,
                this,
                (
                    "velocidad",
                    "Velocidad al abrir",
                    "Segundos simulados por segundo de reloj",
                ),
                speeds,
                s.speed.to_string(),
                |np, v| np.settings.simulation.speed = v.parse().unwrap_or(1),
            )
            .into_any_element(),
            number(
                w,
                this,
                Num {
                    key: "paso",
                    label: "Paso de tiempo",
                    help: "Paso fijo del motor",
                    range: (0.1, 60.0),
                    step: 0.5,
                    suffix: "s",
                },
                s.dt_s,
                |np, v| np.settings.simulation.dt_s = v,
            )
            .into_any_element(),
            number(
                w,
                this,
                Num {
                    key: "semilla",
                    label: "Semilla",
                    help: "La misma semilla repite la misma corrida",
                    range: (0.0, 1e9),
                    step: 1.0,
                    suffix: "",
                },
                s.seed as f64,
                |np, v| np.settings.simulation.seed = v.max(0.0) as u64,
            )
            .into_any_element(),
            number(
                w,
                this,
                Num {
                    key: "ambiente",
                    label: "Temperatura ambiente",
                    help: "Se guarda; el motor todavía usa 18 °C fijos",
                    range: (-40.0, 60.0),
                    step: 0.5,
                    suffix: "°C",
                },
                s.ambient_c,
                |np, v| np.settings.simulation.ambient_c = v,
            )
            .into_any_element(),
        ]))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child("La simulación es determinista: paso fijo y semilla explícita."),
        )
}

pub fn plan(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let p = &w.setup.np.settings.plan;
    div().flex().flex_col().gap_3().child(grid(vec![
        number(w, this, Num { key: "area", label: "Ancho del área", help: "Área de trabajo del plano", range: (500.0, 100000.0), step: 500.0, suffix: "mm" }, p.width_mm, |np, v| np.settings.plan.width_mm = v).into_any_element(),
        number(w, this, Num { key: "alto", label: "Alto del área", help: "Área de trabajo del plano", range: (500.0, 100000.0), step: 500.0, suffix: "mm" }, p.height_mm, |np, v| np.settings.plan.height_mm = v).into_any_element(),
        number(w, this, Num { key: "cuadricula", label: "Paso de cuadrícula", help: "Al mover y cambiar tamaño", range: (1.0, 1000.0), step: 5.0, suffix: "mm" }, p.grid_mm, |np, v| np.settings.plan.grid_mm = v).into_any_element(),
        div().pt_6().child(switch(this, "ajuste", "Ajustar a la cuadrícula", p.snap, |np, v| np.settings.plan.snap = v)).into_any_element(),
        div().text_sm().child("Medidas en milímetros. Los colores siguen el tema claro u oscuro de Ely; el color de estado tiene significado fijo y no se configura.").into_any_element(),
    ]))
}
