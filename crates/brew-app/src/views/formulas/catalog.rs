//! Catálogo buscable: funciones por grupo, variables del proyecto, tags, KPI, parámetros y
//! códigos de error, con su ayuda y un ejemplo. «Insertar» escribe en la fórmula abierta (la
//! de la variable si el editor está abierto; si no, la barra de la hoja).

use brew_core::Plant;
use brew_core::formula::docs::fold;
use brew_core::formula::{ErrorKind, FUNCTIONS, Group};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Input,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::app::formulas::{FX_EXPR, FX_SEARCH, SHEET_BAR};
use crate::views::{act_cx, form};

/// Una entrada: grupo, nombre, lo que se inserta, ayuda y ejemplo.
struct Entry {
    group: String,
    name: String,
    insert: String,
    help: String,
    example: String,
}

fn entries(plant: &Plant) -> Vec<Entry> {
    let p = &plant.project;
    let mut out: Vec<Entry> = FUNCTIONS
        .iter()
        .map(|f| Entry {
            group: f.group.label().into(),
            name: if f.es == f.name {
                format!("{}({})", f.es, f.args)
            } else {
                format!("{}({}) · {}", f.es, f.args, f.name)
            },
            insert: format!("{}(", f.es),
            help: f.help.into(),
            example: f.example.into(),
        })
        .collect();
    out.extend(p.formulas.variables.iter().map(|v| Entry {
        group: "Variables del proyecto".into(),
        name: v.name.clone(),
        insert: v.name.clone(),
        help: if v.description.is_empty() {
            format!(
                "Variable{}",
                if v.unit.is_empty() {
                    String::new()
                } else {
                    format!(" en {}", v.unit)
                }
            )
        } else {
            v.description.clone()
        },
        example: v.expr.clone(),
    }));
    out.extend(p.sensors.iter().map(|s| Entry {
        group: "Tags de sensores".into(),
        name: s.tag.clone(),
        insert: format!("TAG(\"{}\")", s.tag),
        help: format!("{} en {}", s.kind.label(), s.unit.symbol()),
        example: format!("=TAG(\"{}\"; \"promedio\")", s.tag),
    }));
    for (k, help) in [
        (
            "rendimiento",
            "Litros obtenidos contra esperados del lote, %",
        ),
        ("eficiencia", "Eficiencia aproximada del macerado, %"),
        ("energia", "Energía de resistencias y bombas del lote, kWh"),
        ("litros", "Litros obtenidos del lote"),
        ("esperados", "Litros esperados por la receta"),
        ("alertas", "Alertas del lote"),
    ] {
        out.push(Entry {
            group: "KPI del lote".into(),
            name: k.into(),
            insert: format!("KPI(\"{k}\")"),
            help: help.into(),
            example: format!("=KPI(\"{k}\")"),
        });
    }
    for (k, help) in [
        ("ambiente", "Temperatura ambiente de la configuración, °C"),
        ("paso", "Paso de simulación, s"),
        ("semilla", "Semilla de la simulación"),
        ("velocidad", "Velocidad al abrir (1, 10, 60 o 600)"),
        ("tiempo", "Tiempo simulado de la corrida, s"),
        ("etapa", "Número de la etapa actual"),
        ("tiempo_etapa", "Tiempo en la etapa actual, s"),
    ] {
        out.push(Entry {
            group: "Parámetros".into(),
            name: k.into(),
            insert: format!("PARAM(\"{k}\")"),
            help: help.into(),
            example: format!("=PARAM(\"{k}\")"),
        });
    }
    out.extend(ErrorKind::ALL.iter().map(|k| Entry {
        group: "Errores".into(),
        name: k.code().into(),
        insert: String::new(),
        help: k.meaning().into(),
        example: String::new(),
    }));
    out
}

pub(super) fn catalog(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let q = fold(&w.form.text(FX_SEARCH, cx));
    let target = if w.formulas.open { FX_EXPR } else { SHEET_BAR };
    let all = entries(plant);
    let hits: Vec<&Entry> = all
        .iter()
        .filter(|e| {
            q.is_empty()
                || fold(&e.name).contains(&q)
                || fold(&e.help).contains(&q)
                || fold(&e.group).contains(&q)
        })
        .collect();
    let mut groups: Vec<String> = Group::ALL.iter().map(|g| g.label().to_string()).collect();
    for e in &hits {
        if !groups.contains(&e.group) {
            groups.push(e.group.clone());
        }
    }
    let mut body = form::section(
        "Catálogo",
        "Funciones del motor y datos del proyecto. Busca en español o en inglés.",
        cx,
    )
    .child(
        div()
            .max_w(px(420.0))
            .children(w.form.field(FX_SEARCH).map(Input::new)),
    );
    if hits.is_empty() {
        body = body.child(div().text_sm().child("Nada coincide con la búsqueda."));
    }
    for g in groups {
        let rows: Vec<&&Entry> = hits.iter().filter(|e| e.group == g).collect();
        if rows.is_empty() {
            continue;
        }
        body = body.child(
            div()
                .pt_2()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(colors.fg_muted)
                .child(format!("{g} ({})", rows.len())),
        );
        for (i, e) in rows.into_iter().enumerate() {
            let insert = e.insert.clone();
            body = body.child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .py_1()
                    .border_b_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(e.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(colors.fg_muted)
                                    .child(e.help.clone()),
                            )
                            .children((!e.example.is_empty()).then(|| {
                                div()
                                    .text_xs()
                                    .text_color(colors.link)
                                    .child(e.example.clone())
                            })),
                    )
                    .children((!insert.is_empty()).then(|| {
                        Button::new(format!("fx-cat-{}-{i}", fold(&g)), "Insertar")
                            .variant(ButtonVariant::Ghost)
                            .on_click(act_cx(this, move |w, cx| {
                                w.formula_insert(target, &insert, cx)
                            }))
                    })),
            );
        }
    }
    body.into_any_element()
}
