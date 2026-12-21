//! Pestañas de trabajo de Materiales, Lotes y Usuarios: lo elegido y los filtros. El panel
//! lateral de cada sección queda como resumen con un botón que abre su pestaña.

use brew_core::{ElementId, LotStatus};

use super::PlantWindow;
use super::store_form::Sheet;

pub const MAT_FILTER: &str = "pag-materiales-filtro";
pub const LOT_FILTER: &str = "pag-lotes-filtro";
pub const BATCH_FILTER: &str = "pag-produccion-filtro";

pub fn page_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (MAT_FILTER, "Buscar por código, nombre o proveedor"),
        (
            LOT_FILTER,
            "Buscar por lote, material, proveedor o ubicación",
        ),
        (BATCH_FILTER, "Buscar por código o receta"),
    ]
    .into_iter()
}

#[derive(Default)]
pub struct PageState {
    /// Material elegido en la tabla (su detalle y sus lotes).
    pub material: Option<ElementId>,
    /// Filtro por clase: `None` todas, `Some(None)` sin clase.
    pub class: Option<Option<ElementId>>,
    /// Filtro por almacén: materiales con existencias en alguna de sus ubicaciones.
    pub warehouse: Option<ElementId>,
    /// Filtro de lotes de material por estado.
    pub lot_status: Option<LotStatus>,
    /// Lote de material o de producción elegido para ver su trazabilidad.
    pub trace: Option<String>,
}

impl PlantWindow {
    pub fn open_page(&mut self, sheet: Sheet) {
        self.open_sheet(sheet);
    }

    /// Prepara la pestaña de ajuste con el lote escrito y la abre (para traspasar o ajustar).
    pub fn adjust_lot(&mut self, lot: &ElementId, cx: &mut gpui::Context<Self>) {
        if let Some(f) = self.form.field("ajuste-lote") {
            let id = lot.0.clone();
            f.update(cx, |f, cx| f.set_text(id, cx));
        }
        self.open_sheet(Sheet::Adjust);
    }
}
