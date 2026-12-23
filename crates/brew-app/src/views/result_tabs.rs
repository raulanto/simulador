//! Pestaña de módulo con subpestañas «Resultados» y «Configurar» (fase P2): encabezado con
//! título, frase y acciones (`form::page`), y debajo las dos subpestañas con `Tabs` de Ely. La
//! que abre primero y el modo simple o avanzado salen de `app/config_mode.rs`.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::{Choice, Switch},
    layout::AccordionItem,
    navigation::Tabs,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::config_mode::{Part, Sub, active_advanced};
use crate::app::guide::Facts;
use crate::app::store_form::Sheet;
use crate::views::{act_cx, form};

const RESULTS: &str = "Resultados";
const CONFIGURE: &str = "Configurar";

/// Lo que lleva la pestaña; `pending` marca «Configurar» con un punto (borrador sin guardar).
pub struct Tabbed {
    pub id: &'static str,
    pub title: String,
    pub detail: &'static str,
    pub actions: Vec<AnyElement>,
    pub results: Vec<AnyElement>,
    pub configure: Vec<AnyElement>,
    pub pending: bool,
}

pub fn page(
    w: &PlantWindow,
    plant: &Plant,
    sheet: Sheet,
    this: &Entity<PlantWindow>,
    t: Tabbed,
    cx: &App,
) -> AnyElement {
    let sub = w.config_ui.current(sheet, &Facts::of(w, plant));
    let mut items = match sub {
        Sub::Results => t.results,
        Sub::Configure => t.configure,
    };
    // El aviso de lo que falta va en resultados: su botón lleva a «Configurar».
    if sub == Sub::Results
        && let Some(n) = crate::views::guide::notice(w, plant, sheet, this)
    {
        items.insert(0, n);
    }
    let configure = if t.pending {
        format!("{CONFIGURE} •")
    } else {
        CONFIGURE.to_string()
    };
    let this = this.clone();
    let tabs = Tabs::new(
        format!("{}-sub", t.id),
        [
            Choice::new(RESULTS, RESULTS),
            Choice::new(CONFIGURE, configure),
        ],
        match sub {
            Sub::Results => RESULTS,
            Sub::Configure => CONFIGURE,
        },
    )
    .on_change(move |v, _, cx| {
        let sub = if v.as_ref() == CONFIGURE {
            Sub::Configure
        } else {
            Sub::Results
        };
        this.update(cx, |w, cx| {
            w.config_ui.choose(sheet, sub);
            cx.notify();
        })
    })
    .panel(div().pt_4().flex().flex_col().gap_6().children(items));
    form::page(
        t.id,
        t.title,
        t.detail,
        t.actions,
        vec![tabs.into_any_element()],
        cx,
    )
}

/// Arriba de una configuración larga: el interruptor «Avanzado» y, en simple, qué ajustes
/// avanzados tienen algo escrito, para que nada quede escondido sin saberse.
pub fn mode_bar<T: Part + std::fmt::Debug>(
    w: &PlantWindow,
    plant: &Plant,
    sheet: Sheet,
    label: impl Fn(T) -> &'static str,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let advanced = w.config_ui.is_advanced(sheet);
    let active = active_advanced::<T>(&plant.project);
    let set = |on: bool| {
        act_cx(this, move |w: &mut PlantWindow, _| {
            w.config_ui.set_advanced(sheet, on)
        })
    };
    let note = (!advanced && !active.is_empty()).then(|| {
        let names: Vec<&str> = active.iter().map(|p| label(*p)).collect();
        let n = active.len();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                Badge::new(if n == 1 {
                    "1 ajuste avanzado activo".to_string()
                } else {
                    format!("{n} ajustes avanzados activos")
                })
                .tone(Tone::Warning),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().colors.fg_muted)
                    .child(names.join(", ")),
            )
            .child(
                Button::new(format!("{}-ver-avanzado", sheet.id()), "Ver")
                    .variant(ButtonVariant::Ghost)
                    .on_click(set(true)),
            )
    });
    let this = this.clone();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .child(
            Switch::new(format!("{}-avanzado", sheet.id()), advanced)
                .label("Avanzado")
                .on_change(move |on, _, cx| {
                    this.update(cx, |w, cx| {
                        w.config_ui.set_advanced(sheet, on);
                        cx.notify();
                    })
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child(if advanced {
                    "Se ven todas las secciones."
                } else {
                    "Solo lo indispensable; «Avanzado» muestra todo."
                }),
        )
        .children(note)
        .into_any_element()
}

/// Una sección con su frase arriba.
pub fn item<T: Part>(part: T, title: String, body: AnyElement, cx: &App) -> AccordionItem {
    AccordionItem::new(title)
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child(part.help()),
        )
        .child(body)
}
