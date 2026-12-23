//! Barra del P&ID sobre el plano, bajo la de herramientas: dibujar áreas (rectángulo o
//! polígono) y anotaciones (texto, llamada, cota, nube), las capas del dibujo (áreas, señales,
//! anotaciones y guías), el menú con las pestañas del P&ID y el buscador de tags.

use brew_core::drawing::AnnotationKind;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::Input,
    primitives::{Icon, IconName},
};
use gpui::{AnyElement, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::pid::SEARCH;
use crate::app::store_form::Sheet;
use crate::app::{PlantWindow, Tool};
use crate::views::rules::menu;

const DRAW: [(Tool, &str, IconName, &str); 8] = [
    (
        Tool::Signal,
        "pid-senal",
        IconName::Spline,
        "Línea de señal: clic en el origen (burbuja o equipo) y clic en el destino",
    ),
    (
        Tool::Area,
        "pid-area",
        IconName::Square,
        "Área: arrastra dos esquinas con dos clics",
    ),
    (
        Tool::Polygon,
        "pid-poligono",
        IconName::Layers,
        "Área poligonal: un clic por vértice; Intro o doble clic la cierra",
    ),
    (
        Tool::Annotate(AnnotationKind::Text),
        "pid-texto",
        IconName::Pencil,
        "Texto: un clic donde va",
    ),
    (
        Tool::Annotate(AnnotationKind::Callout),
        "pid-llamada",
        IconName::Info,
        "Llamada: clic en lo señalado y clic en el texto",
    ),
    (
        Tool::Annotate(AnnotationKind::Dimension),
        "pid-cota",
        IconName::Columns2,
        "Cota: clic en los dos extremos",
    ),
    (
        Tool::Annotate(AnnotationKind::Cloud),
        "pid-nube",
        IconName::CircleDot,
        "Nube de revisión: dos esquinas",
    ),
    (
        Tool::Route,
        "pid-rutas",
        IconName::MapPin,
        "Rutas de transporte: un clic por nodo, cada uno se une con el anterior; Esc termina",
    ),
];

const PAGES: [(Sheet, &str); 5] = [
    (Sheet::Areas, "Áreas del plano"),
    (Sheet::PageSetup, "Hoja y rótulo"),
    (Sheet::Marks, "Señales y anotaciones (panel lateral)"),
    (Sheet::Legend, "Leyenda"),
    (Sheet::NamingGuide, "Guía de nomenclatura"),
];

fn variant(on: bool) -> ButtonVariant {
    if on {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Ghost
    }
}

/// Un botón que cambia la ventana con `f`.
fn toggle(
    id: &'static str,
    icon: IconName,
    tip: String,
    on: bool,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut PlantWindow) + 'static,
) -> IconButton {
    let this = this.clone();
    IconButton::new(id, icon)
        .tooltip(tip)
        .variant(variant(on))
        .on_click(move |_, _, cx| {
            this.update(cx, |w, cx| {
                f(w);
                cx.notify();
            })
        })
}

pub fn bar(w: &PlantWindow, this: &Entity<PlantWindow>, float: gpui::Div) -> AnyElement {
    let layer = |shown: bool, name: &str| {
        format!(
            "Capa «{name}»: {}",
            if shown { "ocultar" } else { "mostrar" }
        )
    };
    let p = &w.pid;
    let (search, export) = (this.clone(), this.clone());
    float
        .children(DRAW.iter().map(|(tool, id, icon, tip)| {
            let tool = *tool;
            toggle(id, *icon, tip.to_string(), w.tool == tool, this, move |w| {
                w.set_tool(if w.tool == tool { Tool::Select } else { tool })
            })
        }))
        .child(div().w(px(1.0)).h(px(18.0)).mx_1())
        .child(toggle("capa-areas", IconName::LayoutGrid, layer(p.show_areas, "Áreas"), p.show_areas, this, |w| w.pid.show_areas = !w.pid.show_areas))
        .child(toggle("capa-senales", IconName::Spline, layer(p.show_signals, "Señales"), p.show_signals, this, |w| w.pid.show_signals = !w.pid.show_signals))
        .child(toggle("capa-notas", IconName::FileText, layer(p.show_notes, "Anotaciones"), p.show_notes, this, |w| w.pid.show_notes = !w.pid.show_notes))
        .child(toggle(
            "capa-guias",
            IconName::Crosshair,
            format!("{}. Arrastra desde una regla para agregar una guía; arrástrala de vuelta a la regla para quitarla", layer(p.show_guides, "Guías")),
            p.show_guides,
            this,
            |w| w.pid.show_guides = !w.pid.show_guides,
        ))
        .child(menu("pid-menu", "P&ID", PAGES.iter().map(|(s, t)| (*s, t.to_string())), true, this, |w, s, cx| match s {
            Sheet::PageSetup => w.open_page_setup(cx),
            Sheet::Areas => w.open_areas(),
            // Señales y anotaciones se editan en el panel lateral, sin pestaña.
            Sheet::Marks => w.open_drawing_panel(),
            s => w.open_sheet(s),
        }))
        .children(w.form.field(SEARCH).map(|f| {
            div().w(px(150.0)).child(Input::new(f).prefix(Icon::new(IconName::Search)).clearable())
        }))
        .child(Button::new("pid-buscar-ir", "Ir").variant(ButtonVariant::Ghost).on_click(move |_, _, cx| {
            search.update(cx, |w, cx| {
                w.find_tag(cx);
                cx.notify();
            })
        }))
        .child(Button::new("pid-exportar-svg", "Exportar SVG").variant(ButtonVariant::Ghost).on_click(move |_, _, cx| {
            export.update(cx, |w, cx| {
                w.export_svg();
                cx.notify();
            })
        }))
        .into_any_element()
}
