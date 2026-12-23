//! Panel «Ayuda» de la barra de actividad: lo que hace la herramienta en curso, los atajos de
//! teclado, cómo leer un tag ISA-5.1, los tipos de línea de señal, la numeración por área y el
//! acceso a la guía de nomenclatura completa.

use brew_core::drawing::{AnnotationKind, SignalKind};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::store_form::Sheet;
use crate::app::{PlantWindow, Tool};
use crate::views::act;

const SHORTCUTS: [(&str, &str); 20] = [
    ("Ctrl+Z / Ctrl+Y", "Deshacer y rehacer"),
    ("Ctrl+C / Ctrl+V", "Copiar y pegar equipos"),
    ("Ctrl+D", "Duplicar la selección"),
    ("Supr", "Quitar la selección"),
    ("R / Mayús+R", "Girar la selección 90° (Mayús: al revés)"),
    ("F", "Espejar la selección"),
    (
        "Retroceso",
        "Al trazar una tubería, quitar el último quiebre",
    ),
    ("Flechas", "Mover 1 mm (10 mm con Mayús)"),
    ("Mayús o Ctrl + clic", "Sumar a la selección"),
    ("Esc", "Soltar el trazo; otra vez, volver a Seleccionar"),
    ("Intro o doble clic", "Cerrar el polígono que se dibuja"),
    ("Mayús+Intro", "Otra línea en una anotación (Intro guarda)"),
    (
        "Arrastrar desde una regla",
        "Agregar una guía (arrástrala a la regla para quitarla)",
    ),
    ("Ctrl+J", "Mostrar u ocultar el panel inferior"),
    ("Ctrl+Mayús+5", "Dividir el panel inferior"),
    ("Ctrl+W", "Cerrar la pestaña de documento"),
    ("Ctrl+Tab", "Pasar a la pestaña siguiente"),
    ("Doble clic en una burbuja", "Abrir la pestaña del sensor"),
    (
        "Clic en un símbolo del banco y clic en el plano",
        "Colocarlo (Esc termina); un instrumento se monta donde lo sueltas",
    ),
    (
        "Arrastrar una resistencia a su recipiente",
        "Anclarla: se mueve con él (también en Capas › Qué va dónde)",
    ),
];

fn tool_help(tool: Tool) -> &'static str {
    match tool {
        Tool::Select => {
            "Seleccionar: clic elige, arrastrar mueve (se pega a la cuadrícula, a otros equipos y a las guías), la esquina cambia el tamaño."
        }
        Tool::Hand => "Mano: arrastra para mover la vista.",
        Tool::Place(_) => {
            "Símbolo del banco: cada clic en el plano lo coloca; un instrumento se monta en el equipo o la tubería donde lo sueltas. Esc termina."
        }
        Tool::Route => {
            "Rutas: cada clic pone un nodo (o elige el que está debajo) y lo une con el anterior. Esc termina; nombres, carriles y vehículos en «Logística y transporte»."
        }
        Tool::Signal => {
            "Señal: clic en el instrumento (burbuja) o equipo de origen y clic en el destino; el tipo se elige en el panel «Dibujo P&ID»."
        }
        Tool::Connect => "Conectar: de un puerto de salida (derecha) a uno de entrada (izquierda).",
        Tool::Measure => "Medir: clic en dos equipos para ver la distancia entre ellos.",
        Tool::Area => {
            "Área: clic en una esquina y clic en la opuesta. Se abre la pestaña Áreas para darle código y nombre."
        }
        Tool::Polygon => {
            "Área poligonal: un clic por vértice; Intro o doble clic la cierra (3 vértices o más)."
        }
        Tool::Annotate(AnnotationKind::Text) => {
            "Texto: un clic donde va; el texto se escribe en «Señales y anotaciones»."
        }
        Tool::Annotate(AnnotationKind::Callout) => {
            "Llamada: clic en lo que se señala y clic donde va el texto."
        }
        Tool::Annotate(AnnotationKind::Dimension) => {
            "Cota: clic en los dos extremos; la medida sale sola en mm o m."
        }
        Tool::Annotate(AnnotationKind::Cloud) => {
            "Nube de revisión: dos esquinas; el texto es la revisión (A, B…)."
        }
    }
}

fn rows(items: impl IntoIterator<Item = (String, String)>, cx: &App) -> gpui::Div {
    let muted = cx.theme().colors.fg_muted;
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(items.into_iter().map(move |(k, v)| {
            div()
                .flex()
                .gap_2()
                .text_xs()
                .child(
                    div()
                        .w(px(130.0))
                        .flex_none()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(k),
                )
                .child(div().flex_1().text_color(muted).child(v))
        }))
}

fn title(text: &str) -> gpui::Div {
    div()
        .pt_2()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text.to_string())
}

pub fn help(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(title("Herramienta en curso"))
        .child(div().text_sm().child(tool_help(w.tool)))
        .child(title("Atajos"))
        .child(rows(SHORTCUTS.iter().map(|(k, v)| (k.to_string(), v.to_string())), cx))
        .child(title("Cómo leer un tag"))
        .child(div().text_xs().child(
            "TT-101A: T (temperatura, la variable) · T (transmisor, la función) · 101 (el lazo) · A (el primero de varios iguales). El número sigue la serie del área: 1xx en el área 100.",
        ))
        .child(title("Líneas de señal"))
        .child(rows(SignalKind::ALL.iter().map(|k| (k.label().to_string(), k.stroke().to_string())), cx))
        .child(title("Áreas y numeración"))
        .child(div().text_xs().child(
            "Sitio › área › celda › unidad (ISA-88). Un equipo es del área más chica que contiene su centro. Una área bloqueada no deja mover sus equipos; aislar muestra solo esa área. «Renumerar» pone la serie del área a sus equipos y a los instrumentos de su lazo, con vista previa y deshacer.",
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .pt_2()
                .child(
                    Button::new("ayuda-guia", "Guía de nomenclatura")
                        .variant(ButtonVariant::Outline)
                        .on_click(act(&this, |w| w.open_sheet(Sheet::NamingGuide))),
                )
                .child(
                    Button::new("ayuda-leyenda", "Leyenda")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(&this, |w| w.open_sheet(Sheet::Legend))),
                ),
        )
}
