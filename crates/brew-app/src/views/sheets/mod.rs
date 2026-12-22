//! Pestaña «Hojas de cálculo» (ADR 0010): varias hojas por proyecto, barra de fórmula con
//! resaltado, sugerencias y ayuda, cuadrícula con valores en vivo (o congelados), filas y
//! columnas, copiar y pegar, y CSV.

mod grid;

use brew_core::formula::{Axis, cell_name};
use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    feedback::EmptyState,
    forms::{Input, Switch},
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::app::formulas::{SHEET_BAR, SHEET_NAME};
use crate::views::formulas::{editor::assist, shown, why};
use crate::views::{act_cx, form};

fn tool(
    id: &'static str,
    label: &'static str,
    icon: IconName,
    tip: &'static str,
    enabled: bool,
    this: &Entity<PlantWindow>,
    run: fn(&mut PlantWindow, &mut gpui::Context<PlantWindow>),
) -> AnyElement {
    div()
        .id(format!("{id}-tip"))
        .tooltip(Tooltip::text(tip))
        .child(
            Button::new(id, label)
                .icon(icon)
                .variant(ButtonVariant::Ghost)
                .disabled(!enabled)
                .on_click(act_cx(this, run)),
        )
        .into_any_element()
}

pub fn sheets_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::EditRules);
    let book = &plant.project.formulas;
    let actions = vec![
        Button::new("hoja-nueva", "Nueva hoja")
            .icon(IconName::Plus)
            .variant(ButtonVariant::Secondary)
            .disabled(!can)
            .on_click(act_cx(this, |w, cx| w.sheet_new(cx)))
            .into_any_element(),
    ];
    let page = |body| {
        form::page(
            "doc-hojas",
            "Hojas de cálculo".into(),
            "Celdas con valores o fórmulas que leen la planta",
            actions,
            body,
            cx,
        )
    };
    if book.sheets.is_empty() {
        return page(vec![
            EmptyState::new("hoja-vacia", IconName::FileSpreadsheet, "Sin hojas todavía")
                .body(
                    "Una hoja tiene celdas A1, B2… con valores o fórmulas como \
                     =SUMA(A1:A5)*TAG(\"TT-101\"). Las fórmulas leen sensores, variables, \
                     KPIs y otras hojas, y se recalculan con la simulación.",
                )
                .into_any_element(),
        ]);
    }
    let tabs = div()
        .flex()
        .flex_wrap()
        .gap_1()
        .children(book.sheets.iter().map(|s| {
            let id = s.id.clone();
            let on = w.formulas.sheet.as_ref() == Some(&s.id);
            Button::new(format!("hoja-tab-{}", s.id), s.name.clone())
                .icon(IconName::FileSpreadsheet)
                .variant(if on {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(act_cx(this, move |w, cx| w.sheet_pick(id.clone(), cx)))
        }));
    let Some(s) = w
        .formulas
        .sheet
        .as_ref()
        .and_then(|id| book.sheet_by_id(id))
    else {
        return page(vec![
            tabs.into_any_element(),
            div()
                .text_sm()
                .child("Elige una hoja arriba.")
                .into_any_element(),
        ]);
    };
    let frozen_values = w.formulas.frozen.get(&s.id);
    let values = match frozen_values {
        Some(v) if s.frozen => v.clone(),
        _ => crate::app::sheets::values(plant, s),
    };
    let (c0, r0, c1, r1) = w.formulas.range();
    let place = if (c0, r0) == (c1, r1) {
        cell_name(c0, r0)
    } else {
        format!("{}:{}", cell_name(c0, r0), cell_name(c1, r1))
    };
    let at = w.formulas.at;
    let now = values.get(&at);
    let toolbar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .child(
            div()
                .w(px(180.0))
                .children(w.form.field(SHEET_NAME).map(Input::new)),
        )
        .child(tool(
            "hoja-renombrar",
            "Renombrar",
            IconName::Pencil,
            "Cambia el nombre y las referencias a esta hoja en todo el proyecto",
            can,
            this,
            |w, cx| w.sheet_rename(cx),
        ))
        .child(tool(
            "hoja-fila-mas",
            "Fila",
            IconName::Plus,
            "Inserta filas antes de lo elegido (tantas como abarca)",
            can,
            this,
            |w, cx| w.sheet_shift(Axis::Rows, true, cx),
        ))
        .child(tool(
            "hoja-fila-menos",
            "Fila",
            IconName::Minus,
            "Quita las filas elegidas; lo que las nombraba queda #REF!",
            can,
            this,
            |w, cx| w.sheet_shift(Axis::Rows, false, cx),
        ))
        .child(tool(
            "hoja-col-mas",
            "Columna",
            IconName::Plus,
            "Inserta columnas antes de lo elegido",
            can,
            this,
            |w, cx| w.sheet_shift(Axis::Cols, true, cx),
        ))
        .child(tool(
            "hoja-col-menos",
            "Columna",
            IconName::Minus,
            "Quita las columnas elegidas",
            can,
            this,
            |w, cx| w.sheet_shift(Axis::Cols, false, cx),
        ))
        .child(tool(
            "hoja-mas-filas",
            "+10 filas",
            IconName::ChevronDown,
            "Agranda la hoja visible",
            can,
            this,
            |w, _| w.sheet_grow(Axis::Rows),
        ))
        .child(tool(
            "hoja-mas-cols",
            "+2 columnas",
            IconName::ChevronRight,
            "Agranda la hoja visible",
            can,
            this,
            |w, _| w.sheet_grow(Axis::Cols),
        ))
        .child(tool(
            "hoja-copiar",
            "Copiar",
            IconName::Copy,
            "Ctrl+C con el foco en la cuadrícula",
            true,
            this,
            |w, cx| w.sheet_copy(cx),
        ))
        .child(tool(
            "hoja-pegar",
            "Pegar",
            IconName::Clipboard,
            "Ctrl+V: las referencias relativas se corren",
            can,
            this,
            |w, cx| w.sheet_paste(cx),
        ))
        .child(tool(
            "hoja-borrar",
            "Borrar",
            IconName::Eraser,
            "Supr: vacía las celdas elegidas",
            can,
            this,
            |w, cx| w.sheet_clear(cx),
        ))
        .child(tool(
            "hoja-csv",
            "Exportar CSV",
            IconName::Download,
            "Valores calculados, separados por «;», en la carpeta de exportación del Historial",
            true,
            this,
            |w, _| w.sheet_csv(),
        ))
        .child(tool(
            "hoja-quitar",
            "Quitar hoja",
            IconName::Trash2,
            "Se puede deshacer",
            can,
            this,
            |w, _| w.sheet_remove(),
        ));
    let freeze = {
        let this = this.clone();
        Switch::new("hoja-congelar", s.frozen)
            .label("Congelar valores")
            .disabled(!can)
            .on_change(move |_, _, cx| {
                this.update(cx, |w, cx| {
                    w.sheet_freeze();
                    cx.notify();
                })
            })
    };
    let bar = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .w(px(90.0))
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(place),
        )
        .child(
            div()
                .flex_1()
                .children(w.form.field(SHEET_BAR).map(Input::new)),
        )
        .child(
            Button::new("hoja-escribir", "Guardar celda")
                .icon(IconName::Check)
                .disabled(!can)
                .on_click(act_cx(this, |w, cx| w.sheet_commit(cx))),
        );
    let result = div()
        .flex()
        .items_center()
        .gap_2()
        .text_sm()
        .child(div().text_xs().text_color(colors.fg_muted).child("Valor"))
        .child(match now {
            Some(v) => match why(v) {
                Some(e) => div().text_color(colors.danger).child(e),
                None => div().child(shown(v, "")),
            },
            None => div().text_color(colors.fg_muted).child("vacía"),
        })
        .children(
            s.frozen
                .then(|| Badge::new("Congelada: no sigue la simulación").tone(Tone::Info)),
        );
    page(vec![
        tabs.into_any_element(),
        toolbar.into_any_element(),
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(freeze)
            .child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child("Intro en la barra guarda y baja; con el foco en la cuadrícula: flechas, Mayús para un rango, Intro o F2 para escribir."),
            )
            .into_any_element(),
        bar.into_any_element(),
        assist(w, plant, SHEET_BAR, this, cx),
        result.into_any_element(),
        grid::grid(w, s, &values, this, cx),
        div()
            .text_xs()
            .text_color(colors.fg_muted)
            .child(format!(
                "{} filas × {} columnas · {} celdas con contenido. Una fórmula de otra hoja o \
                 variable nombra esta como {}!A1.",
                s.rows,
                s.cols,
                s.cells.len(),
                brew_core::formula::sheet_text(&s.name)
            ))
            .into_any_element(),
    ])
}
