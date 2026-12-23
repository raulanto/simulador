//! Patrón único para crear y editar: una página dentro de su pestaña de documento, con
//! encabezado, cuerpo con scroll en secciones, campos en una rejilla que se adapta al ancho (una
//! columna en angosto, dos o tres en ancho) y una barra inferior con Cancelar y Guardar. Los
//! campos marcan si son obligatorios, llevan la unidad dentro y la norma en un tooltip; el error
//! del dominio va debajo del campo que lo causa y Guardar queda deshabilitado mientras haya
//! problemas.

mod field;
mod select;

pub use field::{Field, field};
pub use select::select;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::SimpleGrid,
    primitives::{Icon, IconName, Tooltip},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::app::PlantWindow;
use crate::app::store_form::Sheet;

/// Ancho máximo del contenido: en una ventana muy ancha los campos no se estiran de más.
const MAX_WIDTH: f32 = 1100.0;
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

/// Una pestaña de trabajo (sin Guardar): encabezado, acciones a la derecha y cuerpo con
/// scroll; las acciones de cada fila actúan al momento por el dominio.
pub fn page(
    id: &'static str,
    title: String,
    detail: &'static str,
    actions: Vec<AnyElement>,
    body: Vec<AnyElement>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let (detail, console) = split_console(detail);
    // Al pasar a «Configurar» desde un aviso, la página vuelve arriba.
    let scroll = cx.try_global::<crate::app::guide::PageScroll>();
    if let Some(s) = scroll
        && s.to_top.replace(false)
    {
        s.handle.scroll_to_top_of_item(0);
    }
    let console = console.map(|c| {
        div()
            .id(format!("{id}-consola"))
            .text_color(colors.fg_muted)
            .child(Icon::new(IconName::Terminal))
            .tooltip(Tooltip::text(format!("Consola: {c}")))
    });
    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(colors.bg)
        .child(
            div()
                .flex_none()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .px_6()
                .py_3()
                .border_b_1()
                .border_color(colors.border)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(240.0))
                        .child(Heading::h4(title))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_sm()
                                .text_color(colors.fg_muted)
                                .child(detail)
                                .children(console),
                        ),
                )
                .child(div().flex().flex_wrap().gap_2().children(actions)),
        )
        .child(
            div()
                .id(id)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .when_some(scroll, |d, s| d.track_scroll(&s.handle))
                .flex()
                .flex_col()
                .gap_6()
                .px_6()
                .py_4()
                // Una caja por sección: el desplazamiento las cuenta para bajar a una.
                .children(body.into_iter().map(|b| div().flex_none().child(b))),
        )
        .into_any_element()
}

/// Separa los comandos de consola del subtítulo («… · consola: …»): van al tooltip.
fn split_console(detail: &str) -> (&str, Option<&str>) {
    match detail.find("consola:") {
        Some(i) => (
            detail[..i].trim_end_matches([' ', '·', '(', ',']),
            Some(detail[i + "consola:".len()..].trim().trim_end_matches(')')),
        ),
        None => (detail, None),
    }
}

/// La página del documento, con `body` ya armado en secciones: encabezado, cuerpo con scroll y
/// barra inferior propia con el aviso, los botones extra, Cancelar (cierra la pestaña) y Guardar.
pub fn sheet(
    id: &'static str,
    title: String,
    detail: &'static str,
    body: Vec<AnyElement>,
    submit: Submit,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let why = submit.blocked.clone().or(submit.notice.clone());
    let enabled = submit.allowed && submit.blocked.is_none();
    let extra = submit
        .extra
        .into_iter()
        .enumerate()
        .map(|(n, (label, variant, on, run))| {
            button(format!("{id}-extra-{n}"), label, variant, on, this, run)
        });
    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(colors.bg)
        .child(
            div()
                .flex_none()
                .px_6()
                .py_3()
                .border_b_1()
                .border_color(colors.border)
                .child(Heading::h4(title))
                .child(div().text_sm().text_color(colors.fg_muted).child(detail)),
        )
        .child(
            div().id(id).flex_1().min_h_0().overflow_y_scroll().child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .max_w(px(MAX_WIDTH))
                    .px_6()
                    .py_4()
                    .children(body),
            ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap_2()
                .px_6()
                .py_2()
                .border_t_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.0))
                        .text_sm()
                        .text_color(colors.danger)
                        .children(why),
                )
                .children(extra)
                .child(button(
                    format!("{id}-cancelar"),
                    "Cancelar",
                    ButtonVariant::Ghost,
                    true,
                    this,
                    |w, _| w.close_active(),
                ))
                .child(button(
                    format!("{id}-guardar"),
                    submit.label,
                    ButtonVariant::Primary,
                    enabled,
                    this,
                    submit.run,
                )),
        )
        .into_any_element()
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

/// Rejilla de campos: tantas columnas como quepan en el ancho de la página.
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

/// La página de la pestaña activa, si no es el plano.
pub fn open(
    w: &PlantWindow,
    plant: &brew_core::Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Option<AnyElement> {
    let sheet = w.form.sheet?;
    // Pestaña de un módulo apagado: queda abierta, con el aviso y el botón para encenderlo.
    if let Some(m) = crate::views::side_panel::module_of_sheet(sheet)
        && !plant.project.module_on(m)
    {
        return Some(crate::views::guide::module_off(plant, m, &this));
    }
    Some(match sheet {
        Sheet::Component => crate::views::catalog::component_form(w, plant, &this, cx),
        Sheet::Instrument => crate::views::catalog::instrument_form(w, plant, &this, cx),
        Sheet::Receive => crate::views::store_forms::receive_form(w, plant, &this, cx),
        Sheet::Adjust => crate::views::store_forms::adjust_form(w, plant, &this, cx),
        Sheet::NewUser => crate::views::store_forms::user_form(w, plant, &this, cx),
        Sheet::Alarms => crate::views::rules::alarm_form(w, plant, &this, cx),
        Sheet::Interlock => crate::views::rules::interlock_form(w, plant, &this, cx),
        Sheet::Sensor => crate::views::rules::sensor_sheet(w, plant, &this, cx),
        Sheet::Line => crate::views::piping::line_form(w, plant, &this, cx),
        Sheet::PipeClasses => crate::views::piping::classes_form(w, plant, &this, cx),
        Sheet::LineList => crate::views::piping::line_list_sheet(w, plant, &this, cx),
        Sheet::LoadList => crate::views::electrical::load_list(w, plant, &this, cx),
        Sheet::Experiments => crate::views::experiments::experiments_page(w, plant, &this, cx),
        Sheet::Statistics => crate::views::statistics::statistics_page(w, plant, &this, cx),
        Sheet::History => crate::views::history::history_page(w, plant, &this, cx),
        Sheet::Formulas => crate::views::formulas::formulas_page(w, plant, &this, cx),
        Sheet::Sheets => crate::views::sheets::sheets_page(w, plant, &this, cx),
        Sheet::Costs => crate::views::costs::costs_page(w, plant, &this, cx),
        Sheet::Maintenance => crate::views::maintenance::maintenance_page(w, plant, &this, cx),
        Sheet::Packaging => crate::views::packaging::packaging_page(w, plant, &this, cx),
        Sheet::Supply => crate::views::supply::supply_page(w, plant, &this, cx),
        Sheet::Transport => crate::views::transport::transport_page(w, plant, &this, cx),
        Sheet::Settings => crate::views::setup::settings_sheet(w, &this, cx),
        Sheet::Stages => crate::views::stages::stages_form(w, plant, &this, cx),
        Sheet::Warehouses => crate::views::warehouses::warehouses_form(w, plant, &this, cx),
        Sheet::MaterialClasses => crate::views::material_classes::classes_form(w, plant, &this, cx),
        Sheet::MaterialsPage => crate::views::pages::materials_page(w, plant, &this, cx),
        Sheet::LotsPage => crate::views::pages::lots_page(w, plant, &this, cx),
        Sheet::UsersPage => crate::views::pages::users_page(w, plant, &this, cx),
        Sheet::Areas => crate::views::pid::areas_page(w, plant, &this, cx),
        Sheet::PageSetup => crate::views::pid::page_setup(w, plant, &this, cx),
        Sheet::Marks => crate::views::pid::marks_page(w, plant, &this, cx),
        Sheet::Legend => crate::views::pid::legend_page(w, plant, &this, cx),
        Sheet::NamingGuide => crate::views::pid::naming_guide(w, plant, &this, cx),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn los_comandos_de_consola_salen_del_subtitulo() {
        let (d, c) = super::split_console("Botellas del lote · consola: envasado estado | parar");
        assert_eq!(d, "Botellas del lote");
        assert_eq!(c, Some("envasado estado | parar"));
        assert_eq!(super::split_console("Solo texto"), ("Solo texto", None));
    }
}
