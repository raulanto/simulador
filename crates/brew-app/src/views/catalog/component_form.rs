//! Diálogo de alta y edición de un tipo de equipo: identificación y modelo de simulación, tamaño
//! en el plano y potencia, puertos, y la ficha de diseño de su clase ISO 14224.

use brew_core::{CATALOG, EquipmentKind, Permission, Plant};
use ely_gpui_component::{
    buttons::ButtonVariant,
    menus::{DropdownMenu, Menu, MenuItem},
    overlays::Dialog,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement};

use super::design_sheet::design_sheet;
use crate::app::PlantWindow;
use crate::views::form::{self, Field, Submit, field};

const NAME: [Field; 3] = [
    Field::new("tipo-nombre", "name", "Nombre").required(),
    Field::new("tipo-categoria", "", "Categoría")
        .help("Agrupa el tipo a tu manera; la clase ISO 14224 sale del modelo"),
    Field::new("tipo-prefijo", "prefix", "Prefijo del tag")
        .required()
        .help("Letras de la etiqueta del equipo en el plano, por ejemplo TK para TK-101"),
];
const PLAN: [Field; 3] = [
    Field::new("tipo-ancho", "size", "Ancho")
        .unit("mm")
        .required(),
    Field::new("tipo-alto", "size", "Alto")
        .unit("mm")
        .required(),
    Field::new("tipo-potencia", "power_w", "Potencia eléctrica")
        .unit("W")
        .help("Vacío si no consume energía"),
];
const PORTS: [Field; 2] = [
    Field::new("tipo-entradas", "", "Puertos de entrada")
        .help("Separados por coma, por ejemplo in, retorno"),
    Field::new("tipo-salidas", "", "Puertos de salida").help("Separados por coma, por ejemplo out"),
];

fn fields(
    w: &PlantWindow,
    id: &'static str,
    list: &[Field],
    problems: &[(&str, String)],
    cx: &App,
) -> AnyElement {
    form::grid(id)
        .children(list.iter().map(|f| field(w, f, None, problems, cx)))
        .into_any_element()
}

pub fn component_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Dialog {
    let p = &plant.project;
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    let draft = w.component_draft(cx);
    let problems = draft.as_ref().map(|d| d.problems()).unwrap_or_default();
    let model = w.form.model.unwrap_or(EquipmentKind::Tank);
    let models = CATALOG.iter().fold(Menu::new(), |menu, e| {
        let (this, kind) = (this.clone(), e.kind);
        menu.item(MenuItem::new(kind.label()).on_click(move |_, cx| {
            this.update(cx, |w, cx| {
                w.form.model = Some(kind);
                cx.notify();
            })
        }))
    });
    let editing = w.form.component.as_ref().and_then(|id| p.component(id));
    let title = editing.map_or("Nuevo tipo de equipo".to_string(), |t| {
        format!("Editar «{}»", t.name)
    });
    let body = vec![
        form::section("Identificación", "", cx)
            .child(fields(w, "tipo-id", &NAME, &problems, cx))
            .child(form::fact(
                "Modelo de simulación",
                "la física que usa el motor para este tipo".into(),
                cx,
            ))
            .child(
                DropdownMenu::new("tipo-modelo", model.label(), models)
                    .icon(IconName::Cpu)
                    .variant(ButtonVariant::Outline),
            )
            .into_any_element(),
        form::section(
            "Plano y energía",
            "Medidas reales del equipo; el plano las dibuja a escala.",
            cx,
        )
        .child(fields(w, "tipo-plano", &PLAN, &problems, cx))
        .into_any_element(),
        form::section(
            "Puertos",
            "Por donde se conectan las tuberías y señales.",
            cx,
        )
        .child(fields(w, "tipo-puertos", &PORTS, &problems, cx))
        .into_any_element(),
        design_sheet(w, model, &problems, this, cx).into_any_element(),
    ];
    let editing = editing.is_some();
    let submit = Submit {
        label: if editing {
            "Guardar tipo"
        } else {
            "Crear tipo"
        },
        run: |w, cx| w.save_component(cx),
        allowed: can_edit,
        blocked: if can_edit {
            problems
                .first()
                .map(|(_, p)| format!("Falta corregir: {p}"))
        } else {
            Some("Tu rol no puede editar el plano.".into())
        },
        notice: w.status.clone(),
        extra: if editing {
            vec![
                ("Borrar", ButtonVariant::Danger, can_edit, |w, cx| {
                    w.remove_component(cx)
                }),
                ("Duplicar", ButtonVariant::Outline, true, |w, cx| {
                    w.duplicate_component(cx)
                }),
            ]
        } else {
            Vec::new()
        },
    };
    form::sheet(
        "dlg-tipo",
        title,
        "Un tipo es una plantilla: cada equipo que agregas al plano parte de él.",
        body,
        submit,
        this,
        cx,
    )
}
