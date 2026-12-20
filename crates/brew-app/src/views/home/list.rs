//! Todos los proyectos: buscador, filtro por tipo y estado, orden, y tarjetas o tabla. Cada uno
//! con su resumen y sus acciones (abrir, duplicar, renombrar, configurar, exportar, archivar y
//! borrar).

use brew_db::ProjectRow;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, ToggleGroup, ToggleItem},
    data_display::{Badge, Tone},
    feedback::EmptyState,
    forms::{Choice, SearchInput, Select},
    layout::{Card, CardHeader, SimpleGrid},
    primitives::IconName,
    tables::Table,
    theme::{ActiveTheme, ControlSize},
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};

use super::row::{badges, counts, menu};
use crate::app::PlantWindow;
use crate::app::home::{Sort, Status};
use crate::views::{act, act_cx};

fn shown<'a>(w: &PlantWindow, rows: &'a [ProjectRow], cx: &App) -> Vec<&'a ProjectRow> {
    let query = w.form.text("inicio-buscar", cx).to_lowercase();
    let h = &w.home;
    let mut out: Vec<&ProjectRow> = rows
        .iter()
        .filter(|r| match h.status {
            Status::Active => !r.archived,
            Status::Archived => r.archived,
            Status::All => true,
        })
        .filter(|r| h.kind.as_ref().is_none_or(|k| &r.kind == k))
        .filter(|r| {
            query.is_empty()
                || [&r.name, &r.kind, &r.summary.description]
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query))
        })
        .collect();
    if h.sort == Sort::Name {
        out.sort_by_key(|r| r.name.to_lowercase());
    }
    out
}

pub fn list(
    w: &PlantWindow,
    rows: &[ProjectRow],
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let h = &w.home;
    let mut kinds: Vec<String> = rows.iter().map(|r| r.kind.clone()).collect();
    kinds.sort();
    kinds.dedup();
    let kind_choices =
        std::iter::once(Choice::new("*", "Todos los tipos")).chain(kinds.iter().map(|k| {
            Choice::new(
                k.clone(),
                if k.is_empty() {
                    "Sin tipo".to_string()
                } else {
                    k.clone()
                },
            )
        }));
    let set = |f: fn(&mut PlantWindow, &str)| {
        let this = this.clone();
        move |v: &gpui::SharedString, _: &mut gpui::Window, cx: &mut App| {
            this.update(cx, |w, cx| {
                f(w, v);
                cx.notify();
            })
        }
    };
    let bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .children(w.form.field("inicio-buscar").map(|f| {
            div()
                .flex_1()
                .min_w(px(240.0))
                .child(SearchInput::new("inicio-busqueda", f))
        }))
        .child(
            Select::new("inicio-tipo", kind_choices)
                .selected(h.kind.clone().unwrap_or_else(|| "*".into()))
                .on_change(set(|w, v| w.home.kind = (v != "*").then(|| v.to_string()))),
        )
        .child(
            ToggleGroup::new("inicio-estado")
                .item(ToggleItem::new("activos").label("Activos"))
                .item(ToggleItem::new("archivados").label("Archivados"))
                .item(ToggleItem::new("todos").label("Todos"))
                .selected([match h.status {
                    Status::Active => "activos",
                    Status::Archived => "archivados",
                    Status::All => "todos",
                }])
                .on_change({
                    let this = this.clone();
                    move |v, _, cx| {
                        let status = match v.first().map(|s| s.as_ref()) {
                            Some("archivados") => Status::Archived,
                            Some("todos") => Status::All,
                            _ => Status::Active,
                        };
                        this.update(cx, |w, cx| {
                            w.home.status = status;
                            cx.notify();
                        })
                    }
                }),
        )
        .child(
            Select::new(
                "inicio-orden",
                [
                    Choice::new("fecha", "Más recientes"),
                    Choice::new("nombre", "Por nombre"),
                ],
            )
            .selected(if h.sort == Sort::Name {
                "nombre"
            } else {
                "fecha"
            })
            .on_change(set(|w, v| {
                w.home.sort = if v == "nombre" {
                    Sort::Name
                } else {
                    Sort::Date
                }
            })),
        )
        .child(
            ToggleGroup::new("inicio-vista")
                .item(
                    ToggleItem::new("tarjetas")
                        .icon(IconName::LayoutGrid)
                        .tooltip("Tarjetas"),
                )
                .item(
                    ToggleItem::new("tabla")
                        .icon(IconName::Table)
                        .tooltip("Tabla"),
                )
                .selected([if h.table { "tabla" } else { "tarjetas" }])
                .on_change({
                    let this = this.clone();
                    move |v, _, cx| {
                        let table = v.first().is_some_and(|s| s.as_ref() == "tabla");
                        this.update(cx, |w, cx| {
                            w.home.table = table;
                            cx.notify();
                        })
                    }
                }),
        );
    let shown = shown(w, rows, cx);
    let body = if shown.is_empty() {
        EmptyState::new("inicio-vacio", IconName::FolderPlus, "No hay proyectos que mostrar")
            .body(if rows.is_empty() {
                "Empieza con «Nuevo proyecto»: elige una plantilla (la cervecería, la planta de agua o una vacía) y configúrala paso a paso."
            } else {
                "Ningún proyecto coincide con la búsqueda o los filtros. Prueba con «Todos»."
            })
            .action(
                Button::new("inicio-vacio-nuevo", "Nuevo proyecto")
                    .variant(ButtonVariant::Primary)
                    .on_click(act(&this, |w| w.start_wizard(None))),
            )
            .into_any_element()
    } else if h.table {
        let mut table = Table::new([
            "Nombre",
            "Tipo",
            "Descripción",
            "Modificado",
            "Equipos",
            "Sensores",
            "Materiales",
            "Secuencias",
            "Estado",
            "",
        ]);
        for r in &shown {
            let s = &r.summary;
            table = table.row([
                div().child(r.name.clone()),
                div().child(r.kind.clone()),
                div().text_xs().child(s.description.clone()),
                div().text_xs().child(r.updated.clone()),
                div().child(s.equipment.to_string()),
                div().child(s.sensors.to_string()),
                div().child(s.materials.to_string()),
                div().child(s.sequences.to_string()),
                div().child(badges(r)),
                div().child(menu(r, &this)),
            ]);
        }
        table.into_any_element()
    } else {
        SimpleGrid::new("inicio-rejilla", px(320.0), px(16.0))
            .children(shown.iter().map(|r| card(w, r, &this, cx)))
            .into_any_element()
    };
    let header = div()
        .flex()
        .items_center()
        .gap_3()
        .child(Heading::h2("Proyectos"))
        .child(Badge::new(format!("{} de {}", shown.len(), rows.len())).tone(Tone::Neutral))
        .child(div().flex_1())
        .child(
            Button::new("proyectos-nuevo", "Nuevo proyecto")
                .icon(IconName::FolderPlus)
                .variant(ButtonVariant::Primary)
                .on_click(act(&this, |w| w.start_wizard(None))),
        );
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(header)
        .child(bar)
        .child(body)
}

/// Tarjeta compacta: doble clic abre; insignias y «Abrir» en la misma fila del pie.
fn card(w: &PlantWindow, r: &ProjectRow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let open = w.db.as_ref().is_some_and(|d| d.project_id == r.id);
    let (id, id2) = (r.id.clone(), r.id.clone());
    let this2 = this.clone();
    div()
        .id(gpui::SharedString::from(format!("tarjeta-{}", r.id)))
        .on_click(move |e, _, cx| {
            if e.click_count() == 2 {
                this2.update(cx, |w, cx| {
                    w.enter_project(&id2, cx);
                    cx.notify();
                })
            }
        })
        .child(
            Card::new()
                .header(
                    CardHeader::new(if open {
                        format!("● {}", r.name)
                    } else {
                        r.name.clone()
                    })
                    .description(format!(
                        "{} · {}",
                        if r.kind.is_empty() {
                            "Sin tipo"
                        } else {
                            &r.kind
                        },
                        r.template
                            .as_deref()
                            .map_or("sin plantilla".into(), |t| format!("plantilla {t}"))
                    ))
                    .action(menu(r, this)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when(!r.summary.description.is_empty(), |d| {
                            d.child(
                                div()
                                    .text_sm()
                                    .line_clamp(2)
                                    .text_ellipsis()
                                    .child(r.summary.description.clone()),
                            )
                        })
                        .child(div().text_xs().text_color(colors.fg_muted).child(counts(r)))
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors.fg_muted)
                                .child(format!("Modificado {}", r.updated)),
                        )
                        .child(
                            div()
                                .pt_1()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(badges(r))
                                .child(div().flex_1())
                                .child(
                                    Button::new(format!("abrir-{}", r.id), "Abrir")
                                        .icon(IconName::FolderOpen)
                                        .variant(ButtonVariant::Primary)
                                        .size(ControlSize::Sm)
                                        .on_click(act_cx(this, move |w, cx| {
                                            w.enter_project(&id, cx)
                                        })),
                                ),
                        ),
                ),
        )
}
