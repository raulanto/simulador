//! Editor de una variable: nombre, fórmula con resaltado, autocompletado y ayuda del argumento,
//! unidad, descripción, KPI, vista previa del valor y quién la usa. La ayuda al escribir
//! (`assist`) también la usa la barra de fórmula de las hojas.

use brew_core::Plant;
use brew_core::formula::{self, Field as Part, call_at, suggestions, usage};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Switch,
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use super::{shown, why};
use crate::app::PlantWindow;
use crate::app::formulas::{FX_DESC, FX_EXPR, FX_NAME, FX_UNIT};
use crate::views::form::{self, Field, field};

const FIELDS: [Field; 4] = [
    Field::new(FX_NAME, "name", "Nombre")
        .required()
        .help("Se usa por su nombre en cualquier fórmula: letras, números y «_», empezando con letra."),
    Field::new(FX_EXPR, "expr", "Fórmula")
        .required()
        .help("Como en una hoja de cálculo: «;» separa argumentos y la coma entre dígitos es decimal (1,5). Los valores van en la unidad del SI de cada sensor."),
    Field::new(FX_UNIT, "", "Unidad").help("Con qué unidad se muestra el resultado."),
    Field::new(FX_DESC, "", "Descripción").help("Para qué sirve; sale en el catálogo y en la tarjeta del KPI."),
];

/// Lo que se completa en el cursor y la ayuda de la función en que está, bajo el campo `key`.
pub fn assist(
    w: &PlantWindow,
    plant: &Plant,
    key: &'static str,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let Some(input) = w.form.field(key) else {
        return div().into_any_element();
    };
    let (text, cursor) = {
        let i = input.read(cx);
        (i.text().to_string(), i.cursor())
    };
    let hints = suggestions(&plant.project, &text, cursor);
    let call = call_at(&text, cursor);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(call.map(|(f, arg)| {
            let args: Vec<&str> = f.args.split(';').map(str::trim).collect();
            let now = args.get(arg).copied().unwrap_or("…");
            div().text_xs().text_color(colors.fg_muted).child(format!(
                "{}({}) · argumento {}: {now} — {}",
                f.es,
                f.args,
                arg + 1,
                f.help
            ))
        }))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(hints.into_iter().enumerate().map(|(i, s)| {
                    let detail = s.detail.clone();
                    let label = s.label.clone();
                    div()
                        .id(format!("{key}-sug-{i}"))
                        .tooltip(Tooltip::text(detail))
                        .child(
                            Button::new(format!("{key}-sug-b-{i}"), label)
                                .variant(ButtonVariant::Ghost)
                                .on_click(crate::views::act_cx(this, move |w, cx| {
                                    w.formula_complete(key, &s, cx)
                                })),
                        )
                })),
        )
        .into_any_element()
}

pub fn editor(
    w: &PlantWindow,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let draft = w.formula_draft(cx);
    let probs: Vec<(&str, String)> = formula::problems(&plant.project.formulas, &draft)
        .into_iter()
        .map(|(f, m)| {
            (
                match f {
                    Part::Name => "name",
                    Part::Expr => "expr",
                },
                m,
            )
        })
        .collect();
    let old = w.formulas.editing.as_ref().and_then(|id| {
        plant
            .project
            .formulas
            .variables
            .iter()
            .find(|f| &f.id == id)
    });
    let title = match old {
        Some(f) => format!("Variable «{}»", f.name),
        None => "Nueva variable".into(),
    };
    let expr_ok = !draft.expr.is_empty() && probs.iter().all(|(d, _)| *d != "expr");
    let preview = expr_ok.then(|| {
        let v = plant.evaluate(&draft.expr);
        div()
            .id("fx-vista")
            .flex()
            .items_center()
            .gap_2()
            .tooltip(Tooltip::text(
                why(&v).unwrap_or_else(|| "Con la planta como está ahora".into()),
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child("Resultado"),
            )
            .child(
                div()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(if v.error().is_some() {
                        colors.danger
                    } else {
                        colors.fg
                    })
                    .child(match why(&v) {
                        Some(e) => e,
                        None => shown(&v, &draft.unit),
                    }),
            )
    });
    let users = old
        .map(|f| usage(&plant.project, &f.name))
        .unwrap_or_default();
    let kpi = {
        let this = this.clone();
        Switch::new("fx-kpi", w.formulas.kpi)
            .label("Mostrar como KPI del proyecto")
            .on_change(move |v, _, cx| {
                this.update(cx, |w, cx| {
                    w.formulas.kpi = v;
                    cx.notify();
                })
            })
    };
    let note = "Escribe la fórmula; abajo salen sugerencias y la ayuda de la función. \
                Guardar pasa por el dominio y se puede deshacer.";
    form::section("Editor", note, cx)
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(title))
        .child(
            form::grid("fx-rejilla")
                .child(field(w, &FIELDS[0], None, &probs, cx))
                .child(field(w, &FIELDS[2], None, &probs, cx)),
        )
        .child(field(w, &FIELDS[1], None, &probs, cx))
        .child(assist(w, plant, FX_EXPR, this, cx))
        .children(preview)
        .child(field(w, &FIELDS[3], None, &probs, cx))
        .child(kpi)
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(if users.is_empty() {
                    "Nadie la usa todavía.".to_string()
                } else {
                    format!("La usan: {}.", users.join(", "))
                }),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("fx-guardar", "Guardar")
                        .icon(IconName::Save)
                        .disabled(!can || !probs.is_empty())
                        .on_click(crate::views::act_cx(this, |w, cx| w.formula_save(cx))),
                )
                .children(old.map(|_| {
                    Button::new("fx-quitar", "Quitar")
                        .icon(IconName::Trash2)
                        .variant(ButtonVariant::Ghost)
                        .disabled(!can || !users.is_empty())
                        .on_click(crate::views::act_cx(this, |w, cx| w.formula_remove(cx)))
                }))
                .child(
                    Button::new("fx-cerrar", "Cerrar")
                        .variant(ButtonVariant::Ghost)
                        .on_click(crate::views::act(this, |w| w.formulas.open = false)),
                ),
        )
        .into_any_element()
}
