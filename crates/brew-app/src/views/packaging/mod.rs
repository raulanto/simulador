//! Pestaña «Línea de envasado» (ADR 0013): lo que hace la línea ahora (máquinas,
//! transportadores, contadores, OEE y costo por botella) y su configuración.

mod live;
mod settings;
mod stations;

use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{form, result_tabs};

pub fn packaging_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let k = &plant.project.packaging;
    let run = plant.packaging();
    let can_run = plant.can(&w.user, Permission::ManageBatches);
    let can_edit = plant.can(&w.user, Permission::EditRules);
    let start = {
        let this = this.clone();
        Button::new("env-iniciar", "Envasar el lote")
            .icon(IconName::Play)
            .disabled(!can_run || k.is_empty() || run.running())
            .on_click(move |_, _, cx| {
                this.update(cx, |w, cx| {
                    w.packaging_start();
                    cx.notify();
                })
            })
            .into_any_element()
    };
    let stop = {
        let this = this.clone();
        Button::new("env-parar", "Terminar ya")
            .icon(IconName::X)
            .variant(ButtonVariant::Ghost)
            .disabled(!can_run || !run.running())
            .on_click(move |_, _, cx| {
                this.update(cx, |w, cx| {
                    w.packaging_stop();
                    cx.notify();
                })
            })
            .into_any_element()
    };
    let body = vec![
        live::tiles(plant, cx),
        form::section(
            "Máquinas y transportadores",
            "Cada máquina toma del transportador anterior y deja en el siguiente. Sin botellas \
             queda en hambruna; con el transportador lleno, bloqueada. Los paros de menos de 5 s \
             cuentan como pérdida de rendimiento.",
            cx,
        )
        .child(live::machines(plant, cx))
        .into_any_element(),
    ];
    let problems = brew_core::packaging::problems(&plant.project, k);
    let mut config = form::section(
        "Configuración",
        "Formato, insumos por botella y máquinas en orden. Envasar pide estar en E8 con un lote \
         abierto y aparta los insumos de todas las botellas; al terminar se consume lo usado, \
         se libera lo demás y las botellas buenas entran como un lote de producto terminado.",
        cx,
    );
    if !can_edit {
        config = config.child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Solo quien puede «Editar reglas» la cambia."),
        );
    }
    config = config
        .children(
            problems
                .into_iter()
                .map(|p| div().text_xs().text_color(colors.danger).child(p)),
        )
        .child(settings::settings(plant, can_edit, this, cx));
    result_tabs::page(
        w,
        plant,
        crate::app::store_form::Sheet::Packaging,
        this,
        result_tabs::Tabbed {
            id: "doc-envasado",
            title: "Línea de envasado".into(),
            detail: "Botellas, cajas y tarimas del lote en E8 · consola: envasado estado | iniciar [L] | parar",
            actions: vec![start, stop],
            results: body,
            configure: vec![config.into_any_element()],
            pending: false,
        },
        cx,
    )
}
