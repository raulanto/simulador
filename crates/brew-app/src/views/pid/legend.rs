//! Pestaña «Leyenda»: la leyenda del plano generada de lo que el proyecto usa (letras de
//! instrumentos, formas de burbuja, líneas de señal, servicios ISO 20560, clases de tubería,
//! equipos y áreas), agrupada, y su copia en CSV.

use brew_core::Plant;
use brew_core::drawing::{legend, legend_csv};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, ClipboardItem, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::act_cx;
use crate::views::form;

pub fn legend_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let rows = legend(&plant.project);
    let mut groups: Vec<(&str, Vec<_>)> = Vec::new();
    for r in rows {
        match groups.iter_mut().find(|(g, _)| *g == r.group) {
            Some((_, v)) => v.push(r),
            None => groups.push((r.group, vec![r])),
        }
    }
    let export = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("leyenda-csv", "Copiar la leyenda en CSV")
                .variant(ButtonVariant::Outline)
                .on_click(act_cx(this, |w, cx| {
                    if let Ok(plant) = &w.plant {
                        cx.write_to_clipboard(ClipboardItem::new_string(legend_csv(
                            &plant.project,
                        )));
                        w.status =
                            Some("Leyenda copiada en CSV (Grupo, Símbolo, Significado)".into());
                    }
                })),
        )
        .child(div().text_sm().child(w.status.clone().unwrap_or_default()));
    let mut body = vec![export.into_any_element()];
    if groups.is_empty() {
        body.push(
            div()
                .text_sm()
                .child("El plano todavía no usa símbolos que explicar.")
                .into_any_element(),
        );
    }
    for (group, rows) in groups {
        body.push(
            form::section(group, "", cx)
                .children(rows.into_iter().map(|r| {
                    div()
                        .flex()
                        .gap_3()
                        .text_sm()
                        .child(
                            div()
                                .w(px(160.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(r.symbol),
                        )
                        .child(div().flex_1().child(r.meaning))
                }))
                .into_any_element(),
        );
    }
    form::page(
        "pagina-leyenda",
        "Leyenda".into(),
        "Se arma sola con lo que el plano usa; cambia cuando cambia el proyecto.",
        vec![],
        body,
        cx,
    )
}
