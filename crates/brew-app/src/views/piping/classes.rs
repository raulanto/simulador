//! Pestaña «Especificaciones de tubería»: las clases del proyecto y el editor de la elegida
//! (código, nombre, material, norma de dimensiones, unión, PN, rango de temperatura y acabado),
//! con los DN que da su norma y las líneas que la usan.

use brew_core::piping::{DimStandard, Finish, Joint, Material};
use brew_core::{Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::pipe_edit::{CLASS_CODE, CLASS_MAX_C, CLASS_MIN_C, CLASS_NAME, CLASS_PN};
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};
use crate::views::rules::menu;

pub fn classes_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditPlan);
    let Some(draft) = w.class_draft(cx) else {
        return div().p_4().child("Nada que editar.").into_any_element();
    };
    let editing = w.form.pipe.class.as_ref().map(|c| c.id.clone());
    let list = form::section("Clases del proyecto", "Elige una para editarla.", cx).child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(p.pipe_classes.iter().map(|c| {
                let id = c.id.clone();
                let picked = editing.as_ref() == Some(&c.id);
                Button::new(
                    format!("clase-{}", c.id),
                    format!("{} · {}", c.code, c.name),
                )
                .variant(if picked {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .on_click(act_cx(this, move |w, cx| {
                    w.open_class(Some(id.clone()), cx)
                }))
            }))
            .child(
                Button::new("clase-nueva", "Nueva clase")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.open_class(None, cx))),
            ),
    );
    let problems = draft.problems();
    let f = |key, domain, label| Field::new(key, domain, label);
    let general = form::section("Identificación", "", cx).child(
        form::grid("cls-ident").children(
            [
                f(CLASS_CODE, "code", "Código")
                    .required()
                    .help("Va en la designación de la línea"),
                f(CLASS_NAME, "name", "Nombre").required(),
            ]
            .iter()
            .map(|x| field(w, x, None, &problems, cx)),
        ),
    );
    let material = form::section(
        "Material y dimensiones",
        "La norma de dimensiones fija el diámetro exterior y la pared de cada DN.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "cls-material",
                format!("Material: {}", draft.material.label()),
                Material::ALL.iter().map(|m| (*m, m.label().to_string())),
                can,
                this,
                |w, m, _| w.change_class(|c| c.material = m),
            ))
            .child(menu(
                "cls-norma",
                format!("Norma: {}", draft.standard.label()),
                DimStandard::ALL.iter().map(|s| (*s, s.label().to_string())),
                can,
                this,
                |w, s, _| w.change_class(|c| c.standard = s),
            ))
            .child(menu(
                "cls-union",
                format!("Unión: {}", draft.joint.label()),
                Joint::ALL.iter().map(|j| (*j, j.label().to_string())),
                can,
                this,
                |w, j, _| w.change_class(|c| c.joint = j),
            ))
            .child(menu(
                "cls-acabado",
                format!(
                    "Acabado: {}",
                    draft.finish.map_or("sin especificar", Finish::label)
                ),
                std::iter::once((None, "Sin especificar".to_string())).chain(
                    Finish::ALL
                        .iter()
                        .map(|f| (Some(*f), f.label().to_string())),
                ),
                can,
                this,
                |w, f, _| w.change_class(|c| c.finish = f),
            )),
    )
    .child(form::fact(
        "Rugosidad",
        format!("{} mm (absoluta)", draft.material.roughness_mm()),
        cx,
    ))
    .child(form::fact(
        "DN de la norma",
        draft
            .standard
            .sizes()
            .filter_map(|dn| Some(format!("DN {dn} (DI {:.1})", draft.standard.inner_mm(dn)?)))
            .collect::<Vec<_>>()
            .join(" · "),
        cx,
    ));
    let limits = form::section("Límites", "PN según EN 1333 / ISO 7268.", cx).child(
        form::grid("cls-limites").children(
            [
                f(CLASS_PN, "pn", "PN").unit("bar").required(),
                f(CLASS_MIN_C, "temp", "Temperatura mínima").unit("°C"),
                f(CLASS_MAX_C, "temp", "Temperatura máxima").unit("°C"),
            ]
            .iter()
            .map(|x| field(w, x, None, &problems, cx)),
        ),
    );
    let users: Vec<String> = p
        .connections
        .iter()
        .filter(|c| {
            c.spec
                .as_ref()
                .is_some_and(|s| Some(&s.class_id) == editing.as_ref())
        })
        .filter_map(|c| p.designation(c))
        .collect();
    let used = form::section(
        "Líneas que la usan",
        "Una clase en uso no se puede borrar.",
        cx,
    )
    .child(div().text_sm().child(if users.is_empty() {
        "Ninguna.".to_string()
    } else {
        users.join(" · ")
    }));
    let blocked = if can {
        problems.first().map(|(k, t)| format!("{k}: {t}"))
    } else {
        Some("Tu rol no puede editar el plano.".into())
    };
    let removable = can && editing.as_ref().is_some_and(|id| !id.0.is_empty()) && users.is_empty();
    form::sheet(
        "pagina-clases",
        "Especificaciones de tubería".into(),
        "Clases de tubería del proyecto: cada línea elige una y un DN de su norma.",
        vec![
            list.into_any_element(),
            general.into_any_element(),
            material.into_any_element(),
            limits.into_any_element(),
            used.into_any_element(),
        ],
        Submit {
            label: "Guardar clase",
            run: |w, cx| w.save_class(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: vec![("Borrar", ButtonVariant::Outline, removable, |w, cx| {
                w.remove_class(cx)
            })],
        },
        this,
        cx,
    )
}
