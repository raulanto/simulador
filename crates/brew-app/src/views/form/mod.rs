//! Patrón único para crear y editar: un diálogo amplio con título y descripción, cuerpo con
//! scroll en secciones, campos en una rejilla que se adapta al ancho del diálogo (una columna
//! en angosto, dos o tres en ancho) y pie fijo con Cancelar y Guardar. Los campos marcan si son
//! obligatorios, llevan la unidad dentro y la norma en un tooltip; el error del dominio va
//! debajo del campo que lo causa y Guardar queda deshabilitado mientras haya problemas.

mod field;

pub use field::{Field, field};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::SimpleGrid,
    overlays::Dialog,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::app::PlantWindow;
use crate::app::store_form::Sheet;

/// Ancho y alto del diálogo; Ely lo limita a la ventana y el cuerpo hace scroll.
const WIDTH: f32 = 820.0;
const HEIGHT: f32 = 700.0;
/// Ancho mínimo de una columna de la rejilla: con menos, los campos se apilan.
const COLUMN: f32 = 230.0;

type Run = fn(&mut PlantWindow, &mut gpui::Context<PlantWindow>);

/// Lo que hace el pie: el botón principal, si está habilitado, y por qué no.
pub struct Submit {
    pub label: &'static str,
    pub run: Run,
    pub allowed: bool,
    /// El primer problema, o por qué no se puede (permiso); se muestra junto al botón.
    pub blocked: Option<String>,
    /// Lo que respondió el dominio al último intento (por ejemplo, un prefijo repetido); no
    /// bloquea el botón.
    pub notice: Option<String>,
    /// Botones extra antes de Cancelar (Borrar, Duplicar…), con su acción.
    pub extra: Vec<(&'static str, ButtonVariant, bool, Run)>,
}

fn close(this: &Entity<PlantWindow>) -> impl Fn(&mut gpui::Window, &mut App) + 'static {
    let this = this.clone();
    move |_, cx| {
        this.update(cx, |w, cx| {
            w.form.sheet = None;
            cx.notify();
        })
    }
}

fn button(
    id: String,
    label: &'static str,
    variant: ButtonVariant,
    enabled: bool,
    this: &Entity<PlantWindow>,
    run: Run,
) -> Button {
    Button::new(id, label)
        .variant(variant)
        .disabled(!enabled)
        .on_click(crate::views::act_cx(this, run))
}

/// El diálogo de alta, con `body` ya armado en secciones.
pub fn sheet(
    id: &'static str,
    title: String,
    detail: &'static str,
    body: Vec<AnyElement>,
    submit: Submit,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Dialog {
    let danger = cx.theme().colors.danger;
    let mut d = Dialog::new(id, title, close(this))
        .detail(detail)
        .width(px(WIDTH))
        .height(px(HEIGHT))
        .close_button(true)
        .child(div().flex().flex_col().gap_4().pb_2().children(body));
    if let Some(why) = submit.blocked.clone().or(submit.notice.clone()) {
        d = d.action(move |_| {
            div()
                .max_w(px(360.0))
                .text_sm()
                .text_color(danger)
                .child(why)
        });
    }
    for (n, (label, variant, enabled, run)) in submit.extra.into_iter().enumerate() {
        let this = this.clone();
        d = d.action(move |_| {
            button(
                format!("{id}-extra-{n}"),
                label,
                variant,
                enabled,
                &this,
                run,
            )
        });
    }
    let cancel = this.clone();
    let main = this.clone();
    d.action(move |_| {
        button(
            format!("{id}-cancelar"),
            "Cancelar",
            ButtonVariant::Ghost,
            true,
            &cancel,
            |w, _| w.form.sheet = None,
        )
    })
    .action(move |_| {
        button(
            format!("{id}-guardar"),
            submit.label,
            ButtonVariant::Primary,
            submit.allowed && submit.blocked.is_none(),
            &main,
            submit.run,
        )
    })
}

/// Una sección del cuerpo: título, nota opcional y su contenido.
pub fn section(title: &'static str, note: &str, cx: &App) -> gpui::Div {
    let colors = &cx.theme().colors;
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .pb_1()
                .border_b_1()
                .border_color(colors.border)
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .when(!note.is_empty(), |s| {
            s.child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child(note.to_string()),
            )
        })
}

/// Rejilla de campos: tantas columnas como quepan en el ancho del diálogo.
pub fn grid(id: &'static str) -> SimpleGrid {
    SimpleGrid::new(id, px(COLUMN), px(16.0))
}

/// Un dato de solo lectura dentro de una sección.
pub fn fact(label: &'static str, value: String, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .gap_x_2()
        .text_sm()
        .child(div().text_color(cx.theme().colors.fg_muted).child(label))
        .child(div().min_w_0().child(value))
}

/// El diálogo que toque, si hay uno abierto.
pub fn open(
    w: &PlantWindow,
    plant: &brew_core::Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Option<Dialog> {
    Some(match w.form.sheet? {
        Sheet::Component => crate::views::catalog::component_form(w, plant, &this, cx),
        Sheet::Instrument => crate::views::catalog::instrument_form(w, plant, &this, cx),
        Sheet::Receive => crate::views::store_forms::receive_form(w, plant, &this, cx),
        Sheet::Adjust => crate::views::store_forms::adjust_form(w, plant, &this, cx),
        Sheet::NewUser => crate::views::store_forms::user_form(w, plant, &this, cx),
    })
}
