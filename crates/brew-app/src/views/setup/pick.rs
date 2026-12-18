//! Pasos Plantilla (con vista previa y qué partes copiar) y Catálogo (qué tipos incluir).

use brew_core::ElementId;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::Checkbox,
    layout::{Card, CardHeader},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::fields::switch;
use crate::app::PlantWindow;
use crate::views::act;

pub fn template(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let Some(db) = &w.db else { return div() };
    let rows = db.ws.borrow().templates().unwrap_or_default();
    let np = &w.setup.np;
    let cards = rows.into_iter().map(|t| {
        let chosen = np.template == t.id;
        let s = &t.summary;
        let id = t.id.clone();
        div().w(px(290.0)).child(
            Card::new()
                .header(
                    CardHeader::new(if chosen {
                        format!("✓ {}", t.name)
                    } else {
                        t.name.clone()
                    })
                    .description(t.kind.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(div().text_sm().child(t.description.clone()))
                        .child(
                            div().flex().flex_wrap().gap_1().children(
                                [
                                    (s.equipment, "equipos"),
                                    (s.sensors, "sensores"),
                                    (s.catalog, "tipos"),
                                    (s.materials, "materiales"),
                                    (s.sequences, "secuencias"),
                                ]
                                .map(|(n, what)| {
                                    Badge::new(format!("{n} {what}")).tone(if n > 0 {
                                        Tone::Info
                                    } else {
                                        Tone::Neutral
                                    })
                                }),
                            ),
                        ),
                )
                .footer(
                    Button::new(
                        format!("elegir-{}", t.id),
                        if chosen { "Elegida" } else { "Elegir" },
                    )
                    .variant(if chosen {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .on_click(act(this, move |w| w.choose_template(&id))),
                ),
        )
    });
    let parts = np.parts.labeled().map(|(key, label, on)| {
        let set: fn(&mut brew_core::setup::NewProject, bool) = match key {
            "plano" => |np, v| np.parts.set("plano", v),
            "catalogo" => |np, v| np.parts.set("catalogo", v),
            "materiales" => |np, v| np.parts.set("materiales", v),
            "proveedores" => |np, v| np.parts.set("proveedores", v),
            "recetas" => |np, v| np.parts.set("recetas", v),
            "secuencias" => |np, v| np.parts.set("secuencias", v),
            _ => |np, v| np.parts.set("interbloqueos", v),
        };
        switch(this, key, label, on, set)
    });
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(div().flex().flex_wrap().gap_3().children(cards))
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child("Qué copiar de la plantilla"))
        .child(div().flex().flex_col().gap_2().children(parts))
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Sin el plano no quedan sensores, tuberías, interbloqueos, secuencias ni reglas de etapa. Sin materiales no quedan recetas. Roles y usuarios se eligen en su paso."),
        )
}

pub fn catalog(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let Some(db) = &w.db else { return div() };
    let np = &w.setup.np;
    let Ok((_, t)) = db.ws.borrow().template(&np.template) else {
        return div().child("Elige una plantilla primero.");
    };
    let used: Vec<ElementId> = if np.parts.plan {
        t.equipment
            .iter()
            .filter_map(|e| t.component_of(e).map(|c| c.id.clone()))
            .collect()
    } else {
        Vec::new()
    };
    let mut categories: Vec<String> = t.catalog.iter().map(|c| c.category.clone()).collect();
    categories.sort();
    categories.dedup();
    let groups = categories.into_iter().map(|cat| {
        let items = t.catalog.iter().filter(|c| c.category == cat).map(|c| {
            let in_use = used.contains(&c.id);
            let on = in_use || !np.skip_types.contains(&c.id);
            let (this, id) = (this.clone(), c.id.clone());
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    Checkbox::new(format!("tipo-{}", c.id), on)
                        .label(format!("{} ({}) · {}", c.name, c.prefix, c.model.label()))
                        .disabled(in_use)
                        .on_change(move |v, _, cx| {
                            let id = id.clone();
                            this.update(cx, |w, cx| {
                                let skip = &mut w.setup.np.skip_types;
                                skip.retain(|s| *s != id);
                                if !v {
                                    skip.push(id);
                                }
                                cx.notify();
                            })
                        }),
                )
                .children(in_use.then(|| Badge::new("en el plano").tone(Tone::Neutral)))
        });
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child(if cat.is_empty() {
                        "Sin categoría".to_string()
                    } else {
                        cat.clone()
                    }),
            )
            .children(items)
    });
    div()
        .flex()
        .flex_col()
        .gap_3()
        .children(groups)
        .child(div().text_sm().child("Sensores: temperatura (°C), nivel (L), presión (Pa), flujo y densidad. Son los tipos que entiende el motor."))
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Un tipo en uso por el plano no se puede quitar. Nombre, prefijo, tamaño, puertos y modelo de cada tipo se editan después en el panel «Catálogo» del editor, con deshacer."),
        )
}
