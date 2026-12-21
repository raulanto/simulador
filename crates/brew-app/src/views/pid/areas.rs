//! Pestaña «Áreas del plano»: la jerarquía ISA-88 (sitio › área › celda › unidad), el área
//! elegida con código, nombre, nivel, área madre, color, serie y vértices, lo que contiene, su
//! superficie, y la vista previa de la renumeración por área antes de aplicarla.

use brew_core::drawing::{AreaLevel, renumber};
use brew_core::{ElementId, Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::pick;
use crate::app::pid_form::{AREA_CODE, AREA_COLOR, AREA_NAME, AREA_POINTS, AREA_SERIES};
use crate::app::{PlantWindow, Tool};
use crate::views::form::{self, Field, field};
use crate::views::rules::menu;
use crate::views::{act, act_cx};

fn depth(plant: &Plant, id: &ElementId) -> usize {
    let d = &plant.project.drawing;
    let mut n = 0;
    let mut at = d.area(id).and_then(|a| a.parent.as_ref());
    while let Some(p) = at {
        n += 1;
        if n > d.areas.len() {
            break;
        }
        at = d.area(p).and_then(|a| a.parent.as_ref());
    }
    n
}

/// Las áreas en orden de árbol: cada una seguida de las que contiene.
pub(crate) fn tree(plant: &Plant) -> Vec<(usize, ElementId)> {
    let d = &plant.project.drawing;
    let mut out = Vec::new();
    fn walk(
        d: &brew_core::drawing::Drawing,
        parent: Option<&ElementId>,
        level: usize,
        out: &mut Vec<(usize, ElementId)>,
    ) {
        for a in d.areas.iter().filter(|a| a.parent.as_ref() == parent) {
            if out.iter().any(|(_, id)| id == &a.id) || level > d.areas.len() {
                continue;
            }
            out.push((level, a.id.clone()));
            walk(d, Some(&a.id), level + 1, out);
        }
    }
    walk(d, None, 0, &mut out);
    // Las que cuelgan de un área que no existe, al final.
    for a in &d.areas {
        if !out.iter().any(|(_, id)| id == &a.id) {
            out.push((depth(plant, &a.id), a.id.clone()));
        }
    }
    out
}

pub fn areas_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    form::page(
        "pagina-areas",
        "Áreas del plano".into(),
        "Secciones del plano con su numeración.",
        vec![],
        area_sections(w, plant, this, cx),
        cx,
    )
}

/// Lo que se ve y edita de las áreas, en la pestaña o en el panel lateral.
pub(crate) fn area_sections(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let p = &plant.project;
    let d = &p.drawing;
    let can = plant.can(&w.user, Permission::EditPlan);
    let s = &w.form.pid;
    let list = form::section(
        "Áreas",
        "Sitio › área › celda de proceso › unidad (ISA-88). Un equipo pertenece al área más chica que contiene su centro.",
        cx,
    )
    .child(div().flex().flex_col().gap_1().children(tree(plant).into_iter().filter_map(|(level, id)| {
        let a = d.area(&id)?;
        let n = p.area_members(&id).len();
        let on = s.area.as_ref() == Some(&id);
        let flags = format!(
            "{}{}",
            if a.hidden { " · oculta" } else { "" },
            if a.locked { " · bloqueada" } else { "" }
        );
        Some(
            div().pl(px(level as f32 * 18.0)).child(
                pick(
                    format!("area-{}", a.id),
                    format!("{} · {} · {n} equipos{flags}", a.title(), a.level.label()),
                    on,
                )
                .on_click(act_cx(this, move |w, cx| w.pick_area(Some(id.clone()), cx))),
            ),
        )
    })))
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("area-dibujar", "Dibujar un área (rectángulo)")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, |w| {
                        w.set_tool(Tool::Area);
                        w.form.sheet = None;
                    })),
            )
            .child(
                Button::new("area-poligono", "Dibujar un área (polígono)")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, |w| {
                        w.set_tool(Tool::Polygon);
                        w.form.sheet = None;
                    })),
            ),
    );
    let Some(a) = s.area_draft.as_ref() else {
        return vec![
            list.into_any_element(),
            div()
                .text_sm()
                .child("Elige un área (clic en su etiqueta) o dibuja una nueva en el plano.")
                .into_any_element(),
        ];
    };
    let id = a.id.clone();
    let f = |key, label| Field::new(key, "", label);
    let members: Vec<String> = p.area_members(&id).iter().map(|e| e.tag.clone()).collect();
    let (min, max) = a.bounds();
    let zone = d
        .sheet
        .zone_of(min)
        .map_or(String::new(), |z| format!(" · zona {z}"));
    let (iso, zoom) = (id.clone(), id.clone());
    let isolated = w.pid.isolate.as_ref() == Some(&id);
    let chosen = form::section("Área elegida", "", cx)
        .child(
            form::grid("area-campos").children(
                [
                    f(AREA_CODE, "Código")
                        .required()
                        .help("Va en la etiqueta: 100, 200, A1"),
                    f(AREA_NAME, "Nombre").required(),
                    f(AREA_SERIES, "Serie de numeración")
                        .help("100 → tags del 100 al 199; 0 usa la del área madre"),
                    f(AREA_COLOR, "Color").help("#rrggbb; vacío usa el del tema"),
                ]
                .iter()
                .map(|x| field(w, x, None, &[], cx)),
            ),
        )
        .child(field(
            w,
            &f(AREA_POINTS, "Vértices").help("Pares «x,y» en mm separados por «;»"),
            Some("mm".into()),
            &[],
            cx,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(menu(
                    "area-nivel",
                    format!("Nivel: {}", a.level.label()),
                    AreaLevel::ALL.iter().map(|l| (*l, l.label().to_string())),
                    can,
                    this,
                    |w, l, _| w.change_area_draft(|a| a.level = l),
                ))
                .child(menu(
                    "area-madre",
                    format!(
                        "Dentro de: {}",
                        a.parent
                            .as_ref()
                            .and_then(|p| d.area(p))
                            .map_or("nada".to_string(), |x| x.title())
                    ),
                    std::iter::once((None, "Nada".to_string())).chain(
                        d.areas
                            .iter()
                            .filter(|x| x.id != id)
                            .map(|x| (Some(x.id.clone()), x.title())),
                    ),
                    can,
                    this,
                    |w, parent, _| w.change_area_draft(|a| a.parent = parent),
                ))
                .child(
                    pick(
                        "area-oculta".into(),
                        if a.hidden {
                            "Oculta".into()
                        } else {
                            "Visible".into()
                        },
                        a.hidden,
                    )
                    .disabled(!can)
                    .on_click(act(this, |w| w.change_area_draft(|a| a.hidden = !a.hidden))),
                )
                .child(
                    pick(
                        "area-bloqueo".into(),
                        if a.locked {
                            "Bloqueada".into()
                        } else {
                            "Sin bloqueo".into()
                        },
                        a.locked,
                    )
                    .disabled(!can)
                    .on_click(act(this, |w| w.change_area_draft(|a| a.locked = !a.locked))),
                ),
        )
        .child(form::fact(
            "Superficie",
            format!(
                "{:.2} m² · {:.0} × {:.0} mm{zone}",
                a.area_m2(),
                max.x - min.x,
                max.y - min.y
            ),
            cx,
        ))
        .child(form::fact(
            "Equipos",
            if members.is_empty() {
                "ninguno".into()
            } else {
                members.join(", ")
            },
            cx,
        ))
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("area-encuadrar", "Encuadrar en el plano")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(this, move |w| {
                            w.zoom_to_area(&zoom);
                            w.form.sheet = None;
                        })),
                )
                .child(
                    Button::new(
                        "area-aislar",
                        if isolated {
                            "Ver todo el plano"
                        } else {
                            "Aislar esta área"
                        },
                    )
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(this, move |w| {
                        w.pid.isolate = if isolated { None } else { Some(iso.clone()) };
                    })),
                ),
        );
    let preview = renumber(p, &id);
    let numbering = form::section(
        "Numeración por área",
        "Renumerar pone a los equipos la serie del área (de izquierda a derecha y de arriba abajo) y lleva con ellos los instrumentos de su lazo. Se puede deshacer.",
        cx,
    )
    .children(if preview.is_empty() {
        vec![div().text_sm().child("Los tags ya siguen la serie, o el área no tiene serie.")]
    } else {
        preview
            .iter()
            .map(|c| div().text_sm().child(format!("{} → {}{}", c.from, c.to, if c.sensor { " (instrumento)" } else { "" })))
            .collect()
    });
    let saved = d.area(&id).is_some();
    let why = (!can)
        .then(|| "Tu rol no puede editar el plano.".to_string())
        .or(w.status.clone());
    let buttons = div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(
            Button::new("area-guardar", "Guardar área")
                .variant(ButtonVariant::Primary)
                .disabled(!can)
                .on_click(act_cx(this, |w, cx| w.save_area(cx))),
        )
        .child(
            Button::new("area-renumerar", "Renumerar")
                .variant(ButtonVariant::Outline)
                .disabled(!(can && saved && !preview.is_empty()))
                .on_click(act_cx(this, |w, cx| w.renumber_area(cx))),
        )
        .child(
            Button::new("area-quitar", "Quitar área")
                .variant(ButtonVariant::Outline)
                .disabled(!(can && saved))
                .on_click(act_cx(this, |w, cx| w.remove_area(cx))),
        )
        .children(why.map(|t| div().w_full().text_sm().child(t)));
    vec![
        list.into_any_element(),
        chosen.child(buttons).into_any_element(),
        numbering.into_any_element(),
    ]
}
