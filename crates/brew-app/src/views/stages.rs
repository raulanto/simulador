//! Pestaña «Etapas del proceso»: la lista en orden (elegir, subir, bajar, agregar y quitar) y
//! la ficha de la elegida: código, nombre, descripción, color, si se puede forzar, la secuencia
//! que arranca al entrar y sus condiciones de entrada y salida.

use brew_core::{Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::stage_edit::{STAGE_CODE, STAGE_COLOR, STAGE_DESC, STAGE_NAME};
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};
use crate::views::rules::menu;

pub fn stages_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditRules);
    let s = &w.form.stages;
    let Some(d) = s.defs.get(s.at) else {
        return div().p_4().child("Sin etapas.").into_any_element();
    };
    let list = form::section(
        "Etapas en orden",
        "El orden de la lista es el del proceso. Elige una para editarla.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(s.defs.iter().enumerate().map(|(i, x)| {
                let now = if x.id == plant.stage { " (actual)" } else { "" };
                Button::new(
                    format!("etapa-{i}"),
                    format!("{} · {}{now}", x.code, x.name),
                )
                .variant(if i == s.at {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .on_click(act_cx(this, move |w, cx| w.pick_stage(i, cx)))
            })),
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("etapa-subir", "Subir")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can || s.at == 0)
                    .on_click(act_cx(this, |w, cx| w.move_stage(-1, cx))),
            )
            .child(
                Button::new("etapa-bajar", "Bajar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can || s.at + 1 >= s.defs.len())
                    .on_click(act_cx(this, |w, cx| w.move_stage(1, cx))),
            )
            .child(
                Button::new("etapa-nueva", "Agregar después")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.add_stage(cx))),
            )
            .child(
                Button::new("etapa-quitar", "Quitar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can || s.defs.len() <= 1 || d.id == plant.stage)
                    .on_click(act_cx(this, |w, cx| w.remove_stage(cx))),
            ),
    );
    let f = |key, label| Field::new(key, "", label);
    let ident = form::section("Etapa elegida", "", cx)
        .child(
            form::grid("etapa-campos").children(
                [
                    f(STAGE_CODE, "Código")
                        .required()
                        .help("Corto y único: E3, A1…"),
                    f(STAGE_NAME, "Nombre").required(),
                    f(STAGE_DESC, "Descripción"),
                    f(STAGE_COLOR, "Color").help("En la franja de proceso; #RRGGBB"),
                ]
                .iter()
                .map(|x| field(w, x, None, &[], cx)),
            ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(menu(
                    "etapa-forzar",
                    format!(
                        "Forzar: {}",
                        if d.can_force {
                            "se puede (permiso «Forzar etapa»)"
                        } else {
                            "no"
                        }
                    ),
                    [
                        (true, "Se puede forzar".to_string()),
                        (false, "No se puede forzar".into()),
                    ],
                    can,
                    this,
                    |w, v, _| w.change_stage_def(|d| d.can_force = v),
                ))
                .child(menu(
                    "etapa-secuencia",
                    format!(
                        "Secuencia al entrar: {}",
                        d.sequence
                            .as_ref()
                            .and_then(|id| p.sequence(id))
                            .map_or("ninguna".to_string(), |q| q.name.clone())
                    ),
                    std::iter::once((None, "Ninguna".to_string())).chain(
                        p.sequences
                            .iter()
                            .map(|q| (Some(q.id.clone()), q.name.clone())),
                    ),
                    can,
                    this,
                    |w, v, _| w.change_stage_def(|d| d.sequence = v),
                )),
        );
    let rule = s.rules.iter().find(|r| r.stage == d.id);
    let describe = |list: Option<&Vec<brew_core::condition::Condition>>| {
        list.filter(|c| !c.is_empty())
            .map_or("ninguna".to_string(), |c| {
                c.iter()
                    .map(|x| x.describe(p))
                    .collect::<Vec<_>>()
                    .join(" · ")
            })
    };
    let conditions = form::section(
        "Condiciones",
        "Avanza sola cuando se cumple la salida de esta y la entrada de la siguiente; sin salida, \
         solo forzada.",
        cx,
    )
    .child(form::fact("Entrada", describe(rule.map(|r| &r.entry)), cx))
    .child(form::fact("Salida", describe(rule.map(|r| &r.exit)), cx));
    let blocked = (!can).then(|| "Editar etapas pide el permiso «Editar reglas».".to_string());
    form::sheet(
        "pagina-etapas",
        "Etapas del proceso".into(),
        "Las etapas de este proyecto: la franja de proceso, los lotes, las recetas, los KPI y la \
         consola usan esta lista.",
        vec![
            list.into_any_element(),
            ident.into_any_element(),
            conditions.into_any_element(),
        ],
        Submit {
            label: "Guardar etapas",
            run: |w, cx| w.save_stages(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: vec![],
        },
        this,
        cx,
    )
}
