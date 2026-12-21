//! Pestaña «Guía de nomenclatura»: cómo se lee y se arma un tag ISA-5.1 (tablas de letras),
//! las formas de burbuja por ubicación, las líneas de señal, los colores de servicio ISO 20560,
//! las convenciones de numeración por área del proyecto y el asistente que arma un tag, lo
//! valida y lo pone a un instrumento.

use brew_core::catalog::isa_letters::{
    FIRST, FUNCTION_MODIFIERS, SUCCEEDING, VARIABLE_MODIFIERS, letters_problem, read_tag,
};
use brew_core::drawing::{SignalKind, split_tag};
use brew_core::piping::Service;
use brew_core::{Location, Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::app::PlantWindow;
use crate::app::pid_form::{TAG_FUNCTIONS, TAG_LOOP, TAG_SUFFIX};
use crate::views::act_cx;
use crate::views::form::{self, Field, field};
use crate::views::rules::menu;

fn table(rows: &[(char, &str)]) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .gap_x_4()
        .gap_y_1()
        .children(rows.iter().map(|(c, m)| {
            div()
                .w(px(240.0))
                .flex()
                .gap_2()
                .text_sm()
                .child(
                    div()
                        .w(px(18.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(c.to_string()),
                )
                .child(div().child(m.to_string()))
        }))
}

fn rows(lines: impl IntoIterator<Item = (String, String)>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(lines.into_iter().map(|(a, b)| {
            div()
                .flex()
                .gap_3()
                .text_sm()
                .child(
                    div()
                        .w(px(200.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(a),
                )
                .child(div().flex_1().child(b))
        }))
}

pub fn naming_guide(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditPlan);
    let s = &w.form.pid;
    let tag = w.composed_tag(cx);
    let verdict = match split_tag(&tag) {
        Some((letters, _)) => match letters_problem(&letters) {
            Some(e) => format!("✗ {e}"),
            None => read_tag(&tag).map_or_else(|e| format!("✗ {e}"), |r| format!("✓ {r}")),
        },
        None => "✗ Falta el número de lazo".into(),
    };
    let taken = p.sensors.iter().any(|x| x.tag == tag) || p.equipment.iter().any(|e| e.tag == tag);
    let target = s
        .tag_for
        .as_ref()
        .and_then(|id| p.sensor(id))
        .map_or("elegir".to_string(), |x| x.tag.clone());
    let assistant = form::section(
        "Asistente de tags",
        "Elige la variable medida, escribe las funciones y el lazo; el asistente lo lee y avisa si algo no es ISA-5.1.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "tag-variable",
                format!("Variable: {}", s.variable),
                FIRST.iter().map(|(c, m)| (*c, format!("{c} · {m}"))),
                true,
                this,
                |w, c, _| w.form.pid.variable = c,
            ))
            .child(menu(
                "tag-modificador",
                format!("Modificador: {}", s.modifier.map_or("ninguno".into(), |c| c.to_string())),
                std::iter::once((None, "Ninguno".to_string()))
                    .chain(VARIABLE_MODIFIERS.iter().map(|(c, m)| (Some(*c), format!("{c} · {m}")))),
                true,
                this,
                |w, c, _| w.form.pid.modifier = c,
            )),
    )
    .child(
        form::grid("tag-campos").children(
            [
                Field::new(TAG_FUNCTIONS, "", "Funciones").help("Letras siguientes: T transmisor, I indicador, C control, SHH interruptor muy alto…"),
                Field::new(TAG_LOOP, "", "Lazo").help("El número del lazo; por convención, la serie del área (101, 201…)"),
                Field::new(TAG_SUFFIX, "", "Sufijo").help("A, B… cuando hay varios del mismo lazo"),
            ]
            .iter()
            .map(|x| field(w, x, None, &[], cx)),
        ),
    )
    .child(form::fact("Tag", format!("{tag}{}", if taken { " · ya existe en el proyecto" } else { "" }), cx))
    .child(div().text_sm().child(verdict))
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "tag-sensor",
                format!("Instrumento: {target}"),
                p.sensors.iter().map(|x| (Some(x.id.clone()), x.tag.clone())),
                can,
                this,
                |w, id, _| w.form.pid.tag_for = id,
            ))
            .child(
                Button::new("tag-aplicar", "Poner este tag")
                    .variant(ButtonVariant::Primary)
                    .disabled(!can || taken || s.tag_for.is_none())
                    .on_click(act_cx(this, |w, cx| w.apply_tag(cx))),
            ),
    );
    let read = form::section(
        "Cómo se lee un tag",
        "TT-101A: la primera letra es la variable medida (T temperatura); un modificador opcional la precisa (D diferencial); las siguientes son lo que hace el instrumento (T transmisor); el número es el lazo y la letra final distingue instrumentos iguales del mismo lazo.",
        cx,
    )
    .child(rows([
        ("TT-101".into(), "Transmisor de temperatura del lazo 101".into()),
        ("TIC-201".into(), "Controlador indicador de temperatura del lazo 201".into()),
        ("PDIT-301".into(), "Transmisor indicador de presión diferencial".into()),
        ("LSHH-102".into(), "Interruptor de nivel muy alto".into()),
        ("XV-201".into(), "Válvula de una variable a elección del usuario (X), de solenoide".into()),
    ]));
    let letters = form::section("Letras ISA-5.1", "", cx)
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("Primera letra: variable medida o iniciadora"),
        )
        .child(table(&FIRST))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("Modificadores de la variable"),
        )
        .child(table(&VARIABLE_MODIFIERS))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("Letras siguientes: función"),
        )
        .child(table(&SUCCEEDING))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("Modificadores de la función"),
        )
        .child(table(&FUNCTION_MODIFIERS));
    let bubbles = form::section(
        "Burbujas: dónde se lee",
        "La forma dice el sistema; la línea central, el lugar.",
        cx,
    )
    .child(rows(
        Location::ALL
            .iter()
            .map(|l| (l.label().to_string(), l.symbol().to_string())),
    ));
    let signals = form::section("Líneas de señal", "", cx).child(rows(
        SignalKind::ALL
            .iter()
            .map(|k| (k.label().to_string(), k.stroke().to_string())),
    ));
    let services = form::section(
        "Colores de servicio (ISO 20560-1)",
        "El color de la tubería sale de lo que lleva.",
        cx,
    )
    .children(Service::ALL.iter().map(|sv| {
        let g = sv.color();
        div()
            .flex()
            .items_center()
            .gap_3()
            .text_sm()
            .child(div().size(px(14.0)).rounded_sm().bg(rgb(g.rgb())))
            .child(
                div()
                    .w(px(200.0))
                    .child(format!("{} ({})", sv.label(), sv.code())),
            )
            .child(div().child(g.label()))
    }));
    let areas = p.drawing.areas.iter().filter(|a| a.series > 0).map(|a| {
        (
            a.title(),
            format!("tags del {} al {}", a.series, a.series + 99),
        )
    });
    let numbering = form::section(
        "Numeración por área (convención del proyecto)",
        "Cada área con serie numera sus equipos e instrumentos en su centena: TK-101 y TT-101 en el área 100. Una celda sin serie usa la de su área madre. «Renumerar» en la pestaña Áreas la aplica.",
        cx,
    )
    .child(rows(areas))
    .child(rows([
        ("Equipos".into(), "Prefijo de la clase + número: TK tanque, P bomba, HX intercambiador, EH resistencia".into()),
        ("Líneas".into(), "DN-servicio-número-material-aislamiento: DN25-MOS-003-SS316L-N".into()),
        ("Planos".into(), "Número del plano en el rótulo; la revisión vigente es la última de la tabla".into()),
    ]));
    form::page(
        "pagina-guia",
        "Guía de nomenclatura".into(),
        "ISA-5.1, ISO 10628, ISO 20560 e ISA-88 aplicadas a este proyecto.",
        vec![],
        vec![
            assistant.into_any_element(),
            read.into_any_element(),
            letters.into_any_element(),
            bubbles.into_any_element(),
            signals.into_any_element(),
            services.into_any_element(),
            numbering.into_any_element(),
        ],
        cx,
    )
}
