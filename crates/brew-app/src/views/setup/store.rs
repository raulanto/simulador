//! Pasos Almacén y lotes, y Alertas (con las unidades de visualización por variable).

use brew_core::setup::NewProject;
use brew_core::{DisplayUnit, PickPolicy, SensorKind};
use ely_gpui_component::forms::Choice;
use gpui::{Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{Num, choose, grid, number, switch, text};
use crate::app::PlantWindow;

pub fn store(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let s = &w.setup.np.settings.store;
    let policies = [PickPolicy::Fefo, PickPolicy::Fifo]
        .map(|p| Choice::new(format!("{p:?}"), p.label()))
        .to_vec();
    let example = w
        .setup
        .np
        .settings
        .lot_code(1, jiff::civil::date(2026, 12, 18), "MAL", "AP");
    div().flex().flex_col().gap_3().child(grid(vec![
        text(w, "np-almacen", "almacen", "Almacén principal", "Nombre del almacén").into_any_element(),
        choose(w, this, ("politica", "Salida de material", "Qué lote se consume primero"), policies, format!("{:?}", s.policy), |np: &mut NewProject, v| np.settings.store.policy = if v == "Fifo" { PickPolicy::Fifo } else { PickPolicy::Fefo }).into_any_element(),
        text(w, "np-prefijo", "prefijo", "Prefijo del lote interno", "Letras o números, por ejemplo L").into_any_element(),
        text(w, "np-formato", "formato", "Formato del lote interno", "Con {prefijo}, {n} (contador), {fecha}, {aammdd}, {material} y {almacen}").into_any_element(),
        number(w, this, Num { key: "caducidad", label: "Aviso de caducidad", help: "Días antes de que caduque un lote", range: (0.0, 3650.0), step: 1.0, suffix: "días" }, f64::from(s.expiry_alert_days), |np, v| np.settings.store.expiry_alert_days = v.max(0.0) as u32).into_any_element(),
        div().pt_6().child(switch(this, "inspeccion", "Inspección obligatoria al recibir (cuarentena)", s.inspection_required, |np, v| np.settings.store.inspection_required = v)).into_any_element(),
        div().text_sm().child(format!("Ejemplo de lote interno: {example}")).into_any_element(),
        div().text_sm().child("El formato numera cada lote que entra, la política decide qué lote se aparta primero y, sin inspección obligatoria, lo recibido entra aprobado. Los almacenes y ubicaciones se editan en Materiales › Almacenes y ubicaciones.").into_any_element(),
    ]))
}

pub fn alerts(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let a = &w.setup.np.settings.alerts;
    div().flex().flex_col().gap_3().child(grid(vec![
        number(w, this, Num { key: "retardo", label: "Retardo por defecto", help: "Tiempo que un umbral debe cumplirse antes de alertar", range: (0.0, 3600.0), step: 1.0, suffix: "s" }, a.delay_s, |np, v| np.settings.alerts.delay_s = v).into_any_element(),
        number(w, this, Num { key: "histeresis", label: "Histéresis por defecto", help: "En la unidad del sensor, para no oscilar", range: (0.0, 1000.0), step: 0.1, suffix: "" }, a.hysteresis, |np, v| np.settings.alerts.hysteresis = v).into_any_element(),
        div().text_sm().child("Severidades fijas: Información, Advertencia y Crítica. Una Crítica dispara los interbloqueos que dependen de ella.").into_any_element(),
        div().text_sm().child("Los valores por defecto se guardan y se usarán al crear umbrales nuevos; los umbrales existentes no cambian.").into_any_element(),
    ]))
    .child(div().text_sm().child("Unidades de visualización (ISO 80000, UCUM). El dominio guarda en SI y convierte al mostrar y al capturar; cada sensor puede tener la suya."))
    .child(grid(SensorKind::ALL.iter().map(|k| unit(w, this, *k).into_any_element()).collect()))
}

/// La unidad en que se muestra una variable. El valor del Select lleva la variable porque
/// `choose` solo acepta funciones sin captura.
fn unit(w: &PlantWindow, this: &Entity<PlantWindow>, kind: SensorKind) -> impl IntoElement {
    let code = |u: DisplayUnit| format!("{kind:?}|{u:?}");
    let choices = DisplayUnit::options(kind)
        .iter()
        .map(|u| Choice::new(code(*u), format!("{} · {}", u.symbol(), u.ucum())))
        .collect();
    let now = w.setup.np.settings.units.for_kind(kind);
    choose(
        w,
        this,
        (
            kind.label(),
            kind.label(),
            "Unidad en que se muestra esta variable",
        ),
        choices,
        code(now),
        |np: &mut NewProject, v| {
            let found = SensorKind::ALL.iter().find_map(|k| {
                DisplayUnit::options(*k)
                    .iter()
                    .find(|u| format!("{k:?}|{u:?}") == v)
                    .map(|u| (*k, *u))
            });
            if let Some((k, u)) = found {
                np.settings.units.by_kind.insert(k, u);
            }
        },
    )
}
