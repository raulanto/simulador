//! Pestaña «Línea <designación>»: identificación y servicio, especificación (clase, DN y
//! uniones), aislamiento, condiciones de diseño y operación, recorrido (elevaciones, pendiente
//! y quiebres) y accesorios con su K, con los avisos de diseño del borrador en vivo.

use brew_core::piping::{Fitting, Insulation, Joint, PipeSpec, Service, check, route};
use brew_core::{Permission, Plant};
use ely_gpui_component::{forms::Switch, theme::ActiveTheme};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::pipe_edit::{
    DESIGN_BAR, DESIGN_C, ELEVATION_FROM, ELEVATION_TO, FITTING_KEYS, INSULATION_MM, NUMBER,
    OPERATING_BAR, OPERATING_C, SLOPE, WAYPOINTS,
};
use crate::views::form::{self, Field, Submit, field};
use crate::views::rules::menu;

fn switch(
    id: &'static str,
    on: bool,
    label: &'static str,
    can: bool,
    this: &Entity<PlantWindow>,
    set: fn(&mut PipeSpec, bool),
) -> Switch {
    let this = this.clone();
    Switch::new(id, on)
        .label(label)
        .disabled(!can)
        .on_change(move |v, _, cx| {
            this.update(cx, |w, cx| {
                w.change_line(|s| set(s, v));
                cx.notify();
            })
        })
}

fn joint_menu(
    id: &'static str,
    side: &'static str,
    value: Option<Joint>,
    can: bool,
    this: &Entity<PlantWindow>,
    set: fn(&mut PipeSpec, Option<Joint>),
) -> impl IntoElement {
    let label = value.map_or("la de la clase", Joint::label);
    let options = std::iter::once((None, "La de la clase".to_string()))
        .chain(Joint::ALL.iter().map(|j| (Some(*j), j.label().to_string())));
    menu(
        id,
        format!("Unión {side}: {label}"),
        options,
        can,
        this,
        move |w, j, _| w.change_line(|s| set(s, j)),
    )
}

pub fn line_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditPlan);
    let (Some(id), Some(draft)) = (w.form.pipe.line.clone(), w.line_draft(cx)) else {
        return div().p_4().child("Nada que editar.").into_any_element();
    };
    let Some(index) = p.connections.iter().position(|c| c.id == id) else {
        return div()
            .p_4()
            .child("La línea ya no existe.")
            .into_any_element();
    };
    let errors = check::spec_errors(p, &draft);
    let mut probe = p.clone();
    probe.connections[index].spec = Some(draft.clone());
    let line = &probe.connections[index];
    let class = p.pipe_class(&draft.class_id);
    let tag = |e: &brew_core::ElementId| p.equipment(e).map_or(e.0.clone(), |e| e.tag.clone());
    let f = |key, domain, label| Field::new(key, domain, label);
    let ident = form::section(
        "Identificación",
        "La designación sale de DN, servicio, número, clase y aislamiento (ISO 10628 / ISA-5.1).",
        cx,
    )
    .child(form::fact("Designación", draft.designation(class), cx))
    .child(form::fact(
        "Recorre",
        format!(
            "{}.{} → {}.{}",
            tag(&line.from.element_id),
            line.from.port_id,
            tag(&line.to.element_id),
            line.to.port_id
        ),
        cx,
    ))
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "lin-servicio",
                format!(
                    "Servicio: {} ({})",
                    draft.service.label(),
                    draft.service.code()
                ),
                Service::ALL
                    .iter()
                    .map(|s| (*s, format!("{} · {}", s.code(), s.label()))),
                can,
                this,
                |w, s, _| w.change_line(|l| l.service = s),
            ))
            .child(
                div()
                    .text_sm()
                    .text_color(super::service_color(draft.service, cx))
                    .child(format!("■ {}", draft.service.color().label())),
            ),
    )
    .child(form::grid("lin-ident").child(field(
        w,
        &f(NUMBER, "number", "Número").required(),
        None,
        &errors,
        cx,
    )));
    let dims = class.and_then(|c| c.standard.dims(draft.dn));
    let sizes: Vec<u16> = class
        .map(|c| c.standard.sizes().collect())
        .unwrap_or_default();
    let spec = form::section(
        "Especificación",
        "Clase de tubería, DN (ISO 6708) según la norma de dimensiones de la clase y uniones.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "lin-clase",
                format!(
                    "Clase: {}",
                    class.map_or("?".into(), |c| format!("{} · {}", c.code, c.name))
                ),
                p.pipe_classes
                    .iter()
                    .map(|c| (c.id.clone(), format!("{} · {}", c.code, c.name))),
                can,
                this,
                |w, id, _| w.change_line(|l| l.class_id = id),
            ))
            .child(menu(
                "lin-dn",
                format!("DN {}", draft.dn),
                sizes.into_iter().map(|d| (d, format!("DN {d}"))),
                can,
                this,
                |w, dn, _| w.change_line(|l| l.dn = dn),
            ))
            .child(joint_menu(
                "lin-union-de",
                "de origen",
                draft.joint_from,
                can,
                this,
                |s, j| s.joint_from = j,
            ))
            .child(joint_menu(
                "lin-union-a",
                "de destino",
                draft.joint_to,
                can,
                this,
                |s, j| s.joint_to = j,
            )),
    )
    .children(class.map(|c| {
        form::fact(
            "Norma y material",
            format!(
                "{} · {} · PN {}",
                c.standard.label(),
                c.material.label(),
                c.pn
            ),
            cx,
        )
    }))
    .children(dims.map(|(od, e)| {
        form::fact(
            "Diámetros",
            format!("DE {od} mm × {e} mm de pared · DI {:.1} mm", od - 2.0 * e),
            cx,
        )
    }))
    .children(
        errors
            .iter()
            .filter(|(k, _)| matches!(*k, "class_id" | "dn"))
            .map(|(_, t)| {
                div()
                    .text_sm()
                    .text_color(cx.theme().colors.danger)
                    .child(t.clone())
            }),
    );
    let insulation = form::section("Aislamiento y traceado", "", cx)
        .child(menu(
            "lin-aislamiento-tipo",
            format!("Aislamiento: {}", draft.insulation.label()),
            Insulation::ALL.iter().map(|i| (*i, i.label().to_string())),
            can,
            this,
            |w, i, _| w.change_line(|l| l.insulation = i),
        ))
        .child(form::grid("lin-aisl").child(field(
            w,
            &f(INSULATION_MM, "insulation_mm", "Espesor").unit("mm"),
            None,
            &errors,
            cx,
        )))
        .child(switch(
            "lin-traceado",
            draft.traced,
            "Traceado (eléctrico o con vapor)",
            can,
            this,
            |s, v| s.traced = v,
        ));
    let conditions = form::section(
        "Condiciones",
        "Presión manométrica y temperatura de diseño (la clase debe resistirlas) y de operación.",
        cx,
    )
    .child(
        form::grid("lin-condiciones").children(
            [
                f(DESIGN_BAR, "design_bar", "Presión de diseño").unit("bar"),
                f(DESIGN_C, "design_temp_c", "Temperatura de diseño").unit("°C"),
                f(OPERATING_BAR, "operating_bar", "Presión de operación").unit("bar"),
                f(OPERATING_C, "operating_temp_c", "Temperatura de operación").unit("°C"),
            ]
            .iter()
            .map(|x| field(w, x, None, &errors, cx)),
        ),
    );
    let info = route::info(&probe, line);
    let route_section = form::section(
        "Recorrido",
        "Sin quiebres va en codo. Los codos salen del recorrido; el desnivel suma al largo.",
        cx,
    )
    .child(form::grid("lin-recorrido").children(
        [
            f(ELEVATION_FROM, "elevation_from_mm", "Elevación del origen").unit("mm"),
            f(ELEVATION_TO, "elevation_to_mm", "Elevación del destino").unit("mm"),
            f(SLOPE, "slope_pct", "Pendiente").unit("%").help("ASME BPE: al menos 1 % en sanitario"),
            f(WAYPOINTS, "waypoints", "Quiebres").help("Pares x,y en mm separados por «;»"),
        ]
        .iter()
        .map(|x| field(w, x, None, &errors, cx)),
    ))
    .children(info.map(|r| {
        form::fact(
            "Largo",
            format!(
                "{:.0} mm en planta, {:.0} mm con el desnivel ({:+.0} mm) · {} codos de 90° y {} de 45°",
                r.plan_mm, r.length_mm, r.rise_mm, r.elbows_90, r.elbows_45
            ),
            cx,
        )
    }))
    .child(switch(
        "lin-cruce",
        draft.crossing_marked,
        "Cruces con otras líneas indicados con puente",
        can,
        this,
        |s, v| s.crossing_marked = v,
    ));
    let fittings =
        form::section(
            "Accesorios en línea",
            "Cantidad de cada uno, además de los codos del recorrido (K de Crane TP-410).",
            cx,
        )
        .child(form::grid("lin-accesorios").children(
            FITTING_KEYS.iter().zip(Fitting::ALL).map(|(k, fit)| {
                let x = Field {
                    key: k,
                    domain: "",
                    label: fit.label(),
                    help: "",
                    unit: "",
                    required: false,
                };
                field(w, &x, Some(format!("K {}", fit.k())), &[], cx)
            }),
        ));
    let warnings: Vec<String> = check::problems(&probe)
        .into_iter()
        .filter(|x| x.connection_id == id && x.level == check::Level::Warning)
        .map(|x| x.text)
        .collect();
    let notes = form::section(
        "Avisos de diseño",
        "Se puede guardar, pero conviene revisarlos.",
        cx,
    )
    .children(warnings.iter().map(|t| {
        div()
            .text_sm()
            .text_color(cx.theme().colors.warning)
            .child(format!("⚠ {t}"))
    }))
    .children(
        warnings
            .is_empty()
            .then(|| div().text_sm().child("Sin avisos.")),
    );
    let blocked = if can {
        errors.first().map(|(k, t)| format!("{k}: {t}"))
    } else {
        Some("Tu rol no puede editar el plano.".into())
    };
    form::sheet(
        "pagina-linea",
        format!("Línea {}", draft.designation(class)),
        "Especificación normalizada de la tubería. Guardar deja un evento y se puede deshacer.",
        vec![
            ident.into_any_element(),
            spec.into_any_element(),
            insulation.into_any_element(),
            conditions.into_any_element(),
            route_section.into_any_element(),
            fittings.into_any_element(),
            notes.into_any_element(),
        ],
        Submit {
            label: "Guardar",
            run: |w, cx| w.save_line(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: vec![],
        },
        this,
        cx,
    )
}
