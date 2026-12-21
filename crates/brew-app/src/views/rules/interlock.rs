//! Pestaña de un interbloqueo: equipo protegido, condiciones con Y/O, acción al disparar, ruta
//! segura ante una señal no confiable (NE 107), retardo, enclavamiento, puenteo temporal con
//! motivo y duración, y la vista previa que evalúa el borrador con las lecturas de ahora.

use brew_core::{BadSignal, Combine, Interlock, InterlockStatus, Permission, Plant, TripAction};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::Switch,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::{conditions, menu};
use crate::app::PlantWindow;
use crate::app::interlock_edit::{BYPASS_MIN, BYPASS_REASON, DELAY, DESCRIPTION, MAX_CONDITIONS};
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};

pub fn status_tone(s: &InterlockStatus) -> Tone {
    match s {
        InterlockStatus::Ok => Tone::Success,
        InterlockStatus::Pending(_) | InterlockStatus::Bypassed => Tone::Warning,
        InterlockStatus::Tripped(_) | InterlockStatus::Latched { .. } => Tone::Danger,
    }
}

fn verdict(ok: &Result<(), String>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    match ok {
        Ok(()) => div().text_color(colors.success).child("✓ se cumple"),
        Err(r) => div().text_color(colors.danger).child(format!("✗ {r}")),
    }
}

fn preview(plant: &Plant, draft: &Interlock, saved: Option<&Interlock>, cx: &App) -> AnyElement {
    let (rows, all) = plant.interlock_preview(draft);
    let mut s = form::section(
        "Vista previa en vivo",
        "Evalúa el borrador con las lecturas y estados de ahora; no cambia nada.",
        cx,
    );
    if let Some(il) = saved {
        let state = plant.interlock_state(il);
        let why = match &state {
            InterlockStatus::Pending(r) | InterlockStatus::Tripped(r) => r.clone(),
            InterlockStatus::Latched { ready: true } => "listo para rearmar".into(),
            InterlockStatus::Latched { ready: false } => "la causa sigue presente".into(),
            _ => String::new(),
        };
        s = s.child(
            div()
                .flex()
                .gap_2()
                .items_center()
                .text_sm()
                .child(Badge::new(state.label()).tone(status_tone(&state)))
                .child(why),
        );
    }
    s.children(rows.iter().map(|(what, ok)| {
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .text_sm()
            .child(what.clone())
            .child(verdict(ok, cx))
    }))
    .child(
        div()
            .flex()
            .gap_2()
            .text_sm()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child("Permiso del equipo:")
            .child(verdict(&all, cx)),
    )
    .into_any_element()
}

fn bypass(
    w: &PlantWindow,
    plant: &Plant,
    il: &Interlock,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::BypassInterlocks);
    let s = form::section(
        "Puenteo temporal",
        "Deja el interbloqueo sin efecto un tiempo, con motivo y usuario; vence solo.",
        cx,
    );
    let s = match &il.bypass {
        Some(b) => s
            .child(form::fact("Motivo", b.reason.clone(), cx))
            .child(form::fact(
                "Quién",
                b.by.as_ref().map_or("—".into(), |u| u.0.clone()),
                cx,
            ))
            .child(form::fact(
                "Vence",
                format!("t = {}", crate::app::session::clock(b.until_s)),
                cx,
            ))
            .child(
                Button::new("il-terminar-puenteo", "Terminar el puenteo")
                    .variant(ButtonVariant::Outline)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.end_bypass(cx))),
            ),
        None => {
            let fields = [
                Field::new(BYPASS_REASON, "bypass", "Motivo").required(),
                Field::new(BYPASS_MIN, "", "Duración")
                    .unit("min")
                    .help("Hasta 480 min (8 h)"),
            ];
            s.child(
                form::grid("il-puenteo")
                    .children(fields.iter().map(|f| field(w, f, None, &[], cx))),
            )
            .child(
                div().child(
                    Button::new("il-puentear", "Puentear")
                        .variant(ButtonVariant::Outline)
                        .disabled(!can)
                        .on_click(act_cx(this, |w, cx| w.bypass_interlock(cx))),
                ),
            )
        }
    };
    s.into_any_element()
}

pub fn interlock_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditRules);
    let Some(draft) = w.interlock_draft(cx) else {
        return div().p_4().child("Nada que editar.").into_any_element();
    };
    let saved = p
        .interlocks
        .iter()
        .find(|i| i.id == draft.id && !draft.id.0.is_empty());
    let problems = draft.problems(p);
    let equipment = p
        .equipment(&draft.equipment_id)
        .map_or("Elige el equipo".to_string(), |e| e.tag.clone());
    let general = form::section("Equipo protegido", "", cx)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(menu(
                    "il-equipo",
                    format!("Equipo: {equipment}"),
                    p.equipment.iter().map(|e| (e.id.clone(), e.tag.clone())),
                    can,
                    this,
                    |w, id, cx| w.change_interlock(cx, |il| il.equipment_id = id),
                ))
                .child(menu(
                    "il-accion",
                    format!("Al disparar: {}", draft.action.label()),
                    TripAction::ALL.iter().map(|a| (*a, a.label().to_string())),
                    can,
                    this,
                    |w, a, cx| w.change_interlock(cx, |il| il.action = a),
                )),
        )
        .child(field(
            w,
            &Field::new(DESCRIPTION, "descripción", "Descripción").required(),
            None,
            &problems,
            cx,
        ));
    let conditions = form::section(
        "Condiciones",
        "Lo que el equipo necesita para encender y seguir encendido; si se incumple, dispara.",
        cx,
    )
    .child(menu(
        "il-combinar",
        format!("Se cumplen: {}", draft.combine.label()),
        Combine::ALL.iter().map(|c| (*c, c.label().to_string())),
        can,
        this,
        |w, c, cx| w.change_interlock(cx, |il| il.combine = c),
    ))
    .children(conditions::rows(w, plant, &draft.conditions, can, this))
    .children(
        problems
            .iter()
            .find(|(f, _)| *f == "condiciones")
            .map(|(_, t)| {
                div()
                    .text_sm()
                    .text_color(cx.theme().colors.danger)
                    .child(t.clone())
            }),
    )
    .child(
        div().child(
            Button::new("il-agregar", "Agregar condición")
                .variant(ButtonVariant::Outline)
                .disabled(!can || draft.conditions.len() >= MAX_CONDITIONS)
                .on_click(act_cx(this, |w, cx| w.add_condition(cx))),
        ),
    );
    let latch = {
        let this = this.clone();
        Switch::new("il-enclavar", draft.latch)
            .label("Enclavado: al disparar queda así hasta rearmarlo a mano")
            .disabled(!can)
            .on_change(move |v, _, cx| {
                this.update(cx, |w, cx| {
                    w.change_interlock(cx, |il| il.latch = v);
                    cx.notify();
                })
            })
    };
    let safety = form::section(
        "Ruta segura y tiempos",
        "Qué hacer si un sensor de las condiciones no es confiable (NAMUR NE 107 F o C).",
        cx,
    )
    .child(menu(
        "il-senal",
        format!("Señal no confiable: {}", draft.on_bad_signal.label()),
        BadSignal::ALL.iter().map(|b| (*b, b.label().to_string())),
        can,
        this,
        |w, b, cx| w.change_interlock(cx, |il| il.on_bad_signal = b),
    ))
    .child(
        form::grid("il-tiempos").child(field(
            w,
            &Field::new(DELAY, "retardo", "Retardo")
                .unit("s")
                .help("Tiempo incumplido antes de disparar; no retrasa el permiso de arranque"),
            None,
            &problems,
            cx,
        )),
    )
    .child(latch);
    let mut body = vec![
        general.into_any_element(),
        conditions.into_any_element(),
        safety.into_any_element(),
    ];
    if let Some(il) = saved {
        body.push(bypass(w, plant, il, this, cx));
    }
    body.push(preview(plant, &draft, saved, cx));
    let blocked = if can {
        problems
            .first()
            .map(|(f, t)| format!("Falta corregir {f}: {t}"))
    } else {
        Some("Tu rol no tiene el permiso «Editar reglas».".into())
    };
    let latched = saved.is_some_and(|il| {
        matches!(
            plant.interlock_state(il),
            InterlockStatus::Latched { ready: true }
        )
    });
    let operate = plant.can(&w.user, Permission::OperateEquipment);
    let title = if saved.is_some() {
        format!("Interbloqueo {}", draft.id)
    } else {
        "Nuevo interbloqueo".into()
    };
    form::sheet(
        "hoja-interbloqueo",
        title,
        "Protección del equipo: condiciones, acción, ruta segura, retardo, enclavamiento y puenteo",
        body,
        Submit {
            label: if saved.is_some() {
                "Guardar interbloqueo"
            } else {
                "Crear interbloqueo"
            },
            run: |w, cx| w.save_interlock(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: vec![
                (
                    "Rearmar",
                    ButtonVariant::Secondary,
                    latched && operate,
                    |w, cx| w.reset_interlock(cx),
                ),
                (
                    "Borrar",
                    ButtonVariant::Ghost,
                    can && saved.is_some(),
                    |w, cx| w.remove_interlock(cx),
                ),
            ],
        },
        this,
        cx,
    )
}
