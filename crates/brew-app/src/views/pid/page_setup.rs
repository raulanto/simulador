//! Pestaña «Hoja y rótulo»: tamaño ISO 216, orientación, escala y posición de la hoja; cuadro
//! de rotulación ISO 7200; tabla de revisiones y notas generales numeradas.

use brew_core::drawing::{Orientation, SheetSize};
use brew_core::{Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::pick;
use crate::app::PlantWindow;
use crate::app::pid_form::{NOTE_NEW, REV_FIELDS, SHEET_SCALE, SHEET_X, SHEET_Y, TITLE_FIELDS};
use crate::views::form::{self, Field, Submit, field};
use crate::views::rules::menu;
use crate::views::{act, act_cx};

pub fn page_setup(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::EditPlan);
    let Some(s) = w.form.pid.sheet.as_ref() else {
        return div().p_4().child("Nada que editar.").into_any_element();
    };
    let f = |key, label| Field::new(key, "", label);
    let (pw, ph) = s.paper_mm();
    let (cw, ch) = s.plant_mm();
    let (cols, rows) = s.zones();
    let paper = form::section("Hoja", "ISO 216 (tamaño), ISO 5457 (marco y zonas) y la escala del plano.", cx)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    pick("hoja-ver".into(), if s.show { "Hoja visible en el plano".into() } else { "Hoja oculta".into() }, s.show)
                        .on_click(act(this, |w| w.change_page(|s| s.show = !s.show))),
                )
                .child(menu(
                    "hoja-tamano",
                    format!("Tamaño: {}", s.size.label()),
                    SheetSize::ALL.iter().map(|z| (*z, format!("{} ({:.0} × {:.0} mm)", z.label(), z.mm().0, z.mm().1))),
                    can,
                    this,
                    |w, z, _| w.change_page(|s| s.size = z),
                ))
                .child(menu(
                    "hoja-orientacion",
                    format!("Orientación: {}", s.orientation.label()),
                    [Orientation::Landscape, Orientation::Portrait].map(|o| (o, o.label().to_string())),
                    can,
                    this,
                    |w, o, _| w.change_page(|s| s.orientation = o),
                )),
        )
        .child(
            form::grid("hoja-campos").children(
                [
                    f(SHEET_SCALE, "Escala 1:").required().help("20 → 1:20"),
                    f(SHEET_X, "Esquina, x").help("Dónde cae la esquina superior izquierda, en mm del plano"),
                    f(SHEET_Y, "Esquina, y"),
                ]
                .iter()
                .map(|x| field(w, x, None, &[], cx)),
            ),
        )
        .child(form::fact(
            "Medidas",
            format!("Papel {pw:.0} × {ph:.0} mm · en el plano {cw:.0} × {ch:.0} mm · zonas {cols} × {rows} (1–{cols}, A–{})", char::from(b'A' + (rows.saturating_sub(1)).min(25) as u8)),
            cx,
        ));
    let title = form::section(
        "Cuadro de rotulación",
        "ISO 7200: abajo a la derecha, 180 mm de ancho.",
        cx,
    )
    .child(
        form::grid("rotulo-campos").children(
            TITLE_FIELDS
                .iter()
                .map(|(k, l, _)| field(w, &f(k, l), None, &[], cx)),
        ),
    );
    let revisions = form::section(
        "Revisiones",
        "La última es la vigente y va en el cuadro.",
        cx,
    )
    .children(s.revisions.iter().enumerate().map(|(i, r)| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(div().flex_1().child(format!(
                "{} · {} · {} · {}",
                r.code, r.date, r.description, r.by
            )))
            .child(
                Button::new(format!("rev-quitar-{i}"), "Quitar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, move |w| {
                        w.change_page(|s| {
                            if i < s.revisions.len() {
                                s.revisions.remove(i);
                            }
                        })
                    })),
            )
    }))
    .child(
        form::grid("rev-campos").children(
            REV_FIELDS
                .iter()
                .map(|(k, l, _)| field(w, &f(k, l), None, &[], cx)),
        ),
    )
    .child(
        Button::new("rev-agregar", "Agregar revisión")
            .variant(ButtonVariant::Ghost)
            .disabled(!can)
            .on_click(act_cx(this, |w, cx| w.add_revision(cx))),
    );
    let notes = form::section(
        "Notas generales",
        "Se numeran en este orden, encima de las revisiones.",
        cx,
    )
    .children(s.notes.iter().enumerate().map(|(i, n)| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(div().flex_1().child(format!("{}. {n}", i + 1)))
            .child(
                Button::new(format!("nota-quitar-{i}"), "Quitar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, move |w| {
                        w.change_page(|s| {
                            if i < s.notes.len() {
                                s.notes.remove(i);
                            }
                        })
                    })),
            )
    }))
    .child(field(w, &f(NOTE_NEW, "Nota nueva"), None, &[], cx))
    .child(
        Button::new("nota-agregar", "Agregar nota")
            .variant(ButtonVariant::Ghost)
            .disabled(!can)
            .on_click(act_cx(this, |w, cx| w.add_general_note(cx))),
    );
    form::sheet(
        "pagina-hoja",
        "Hoja y rótulo".into(),
        "Marco, zonas de referencia, cuadro de rotulación, revisiones y notas del plano.",
        vec![
            paper.into_any_element(),
            title.into_any_element(),
            revisions.into_any_element(),
            notes.into_any_element(),
        ],
        Submit {
            label: "Guardar hoja",
            run: |w, cx| w.save_page(cx),
            allowed: can,
            blocked: (!can).then(|| "Tu rol no puede editar el plano.".to_string()),
            notice: w.status.clone(),
            extra: vec![],
        },
        this,
        cx,
    )
}
