//! Campos de los formularios de almacén y usuarios. Se crean al pintar (necesitan la ventana) y
//! al enviar se arma el `Command`; la validación es del dominio.

use brew_core::auth::AuthCommand;
use brew_core::materials::InventoryCommand;
use brew_core::{Command, ElementId, UserId};
use ely_gpui_component::forms::TextInput;
use gpui::{App, AppContext, Context, Entity, Window};

use super::PlantWindow;

/// Campos con su texto de ayuda, en el orden del formulario.
pub const RECEIVE: [(&str, &str); 7] = [
    ("cantidad", "Cantidad, en la unidad del material"),
    ("lote", "Lote del proveedor"),
    ("documento", "Factura o remisión"),
    ("orden", "Orden de compra (opcional)"),
    ("caduca", "Caducidad AAAA-MM-DD (opcional)"),
    ("ubicacion", "Ubicación, por ejemplo «Bodega A · R1»"),
    ("precio", "Precio por unidad (opcional)"),
];
pub const ADJUST: [(&str, &str); 3] = [
    ("ajuste-lote", "Lote interno, por ejemplo L-0002"),
    ("ajuste-cantidad", "Cantidad (con signo para ajustar)"),
    ("ajuste-motivo", "Motivo (obligatorio)"),
];
pub const NEW_USER: (&str, &str) = ("nuevo-usuario", "Nombre del usuario nuevo");
pub const PROJECT_NAME: (&str, &str) = ("proyecto-nombre", "Nombre (opcional)");
/// Editor de un tipo del catálogo de componentes.
pub const COMPONENT: [(&str, &str); 8] = [
    ("tipo-nombre", "Nombre, por ejemplo «Tanque de cloración»"),
    ("tipo-categoria", "Categoría, por ejemplo «Recipientes»"),
    ("tipo-prefijo", "Prefijo de la etiqueta, por ejemplo TC"),
    ("tipo-ancho", "Ancho en mm"),
    ("tipo-alto", "Alto en mm"),
    ("tipo-potencia", "Potencia en W (vacío si no consume)"),
    ("tipo-entradas", "Puertos de entrada, separados por coma"),
    ("tipo-salidas", "Puertos de salida, separados por coma"),
];

/// Datos de diseño de un tipo de equipo; cuáles se ven depende de su clase (ISO 14224).
pub const DESIGN: [(&str, &str); 14] = [
    ("dis-volumen", "Volumen nominal en L"),
    ("dis-presion", "Presión de diseño manométrica en kPa"),
    ("dis-temperatura", "Temperatura de diseño en °C"),
    ("dis-material", "Material, por ejemplo 1.4301 (AISI 304)"),
    ("dis-valvula", "Bola, mariposa, solenoide o retención"),
    ("dis-actuador", "Manual, neumático o eléctrico"),
    ("dis-dn", "DN, por ejemplo 25"),
    ("dis-kv", "Kv en m³/h"),
    ("dis-caudal", "Caudal nominal en L/s"),
    ("dis-altura", "Altura nominal en m"),
    ("dis-npsh", "NPSH requerido en m"),
    ("dis-tension", "Tensión en V"),
    ("dis-fases", "1 o 3"),
    ("dis-ip", "Por ejemplo IP55"),
];
/// Ficha de un tipo de instrumento (estructura de IEC 61987).
pub const INSTRUMENT: [(&str, &str); 12] = [
    ("inst-nombre", "Por ejemplo «Pt100 clase A, 3 hilos»"),
    (
        "inst-funcion",
        "T transmisor, I indicador, E elemento, SH interruptor alto",
    ),
    (
        "inst-principio",
        "Cómo mide, por ejemplo «RTD Pt100, 3 hilos»",
    ),
    ("inst-norma", "Norma de producto, por ejemplo IEC 60751"),
    ("inst-lrv", "LRV, en la unidad de la variable"),
    ("inst-urv", "URV, en la unidad de la variable"),
    ("inst-exactitud", "Exactitud ±"),
    ("inst-resolucion", "Resolución, en la unidad de la variable"),
    ("inst-respuesta", "T90 en s"),
    ("inst-ip", "Por ejemplo IP67"),
    ("inst-mojadas", "Por ejemplo 1.4404 (AISI 316L)"),
    ("inst-conexion", "Por ejemplo Tri-Clamp 1,5\" (DIN 32676)"),
];

/// Alta o edición que se abre como pestaña de documento (`app/documents.rs`, `views/form`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sheet {
    Component,
    Instrument,
    Receive,
    Adjust,
    NewUser,
    /// «Alarmas de <tag>» (`RulesForm::sensor`).
    Alarms,
    /// Un interbloqueo nuevo o en edición (`RulesForm::interlock`).
    Interlock,
    /// «Sensor <tag>»: estado, tendencia, alarmas, usos y calibración (`RulesForm::view`).
    Sensor,
    /// «Línea <designación>»: especificación de una tubería (`PipeForm::line`).
    Line,
    /// Especificaciones de tubería: las clases del proyecto (`PipeForm::class`).
    PipeClasses,
    /// Lista de líneas en tabla, con filtro y exportación a CSV.
    LineList,
    /// Capa eléctrica: acometida, tableros, circuitos con su carga y validaciones.
    LoadList,
    Experiments,
    /// Reporte de estadísticas de la corrida (ADR 0008).
    Statistics,
    /// Corridas guardadas, comparación y tendencias (ADR 0009).
    History,
    /// Variables con nombre, KPIs propios y catálogo de funciones (ADR 0010).
    Formulas,
    /// Hojas de cálculo del proyecto (ADR 0010).
    Sheets,
    /// Costos de la corrida y de los lotes, escenarios y tarifas (ADR 0011).
    Costs,
    /// Fallas, mantenimiento, turnos y OEE (ADR 0012).
    Maintenance,
    /// Línea de envasado (ADR 0013).
    Packaging,
    /// Inventario y compras (ADR 0014).
    Supply,
    /// Logística y transporte (ADR 0015).
    Transport,
    /// Configuración del proyecto abierto.
    Settings,
    /// Las etapas del proyecto (`StageForm`).
    Stages,
    /// Almacenes y ubicaciones (`WarehouseForm`).
    Warehouses,
    /// Clases de material (`ClassForm`).
    MaterialClasses,
    /// Pestaña de trabajo «Materiales»: tabla, filtros y detalle (`PageState`).
    MaterialsPage,
    /// Pestaña de trabajo «Lotes»: producción, lotes de material y trazabilidad.
    LotsPage,
    /// Pestaña de trabajo «Usuarios y roles».
    UsersPage,
    /// Áreas del plano (ISA-88) con su numeración.
    Areas,
    /// Hoja, marco, cuadro de rotulación, revisiones y notas.
    PageSetup,
    /// Líneas de señal y anotaciones.
    Marks,
    /// Leyenda generada del proyecto.
    Legend,
    /// Guía de nomenclatura con el asistente de tags.
    NamingGuide,
}

#[derive(Default)]
pub struct StoreForm {
    /// La pestaña de documento activa; `None` es el plano.
    pub sheet: Option<Sheet>,
    /// Pestañas de documento abiertas, en orden (el plano va antes, siempre).
    pub open: Vec<Sheet>,
    /// Pedido del menú de pestañas: número creciente y punto del clic derecho.
    pub tab_menu: Option<(u64, gpui::Point<gpui::Pixels>)>,
    pub fields: Vec<(&'static str, Entity<TextInput>)>,
    /// Material elegido para recibir.
    pub material: Option<ElementId>,
    /// Tipo del catálogo en edición (`None`: uno nuevo) y su modelo de simulación.
    pub component: Option<ElementId>,
    pub model: Option<brew_core::EquipmentKind>,
    /// Datos de diseño que no son texto: camisa y posición sin energía (NA/NC).
    pub jacketed: bool,
    pub normally_open: Option<bool>,
    /// Pestaña del catálogo: instrumentos (`true`) o equipos.
    pub instruments_tab: bool,
    /// Tipo de instrumento en edición (`None`: uno nuevo) y lo que no es texto de su ficha.
    pub instrument: Option<ElementId>,
    pub variable: Option<brew_core::SensorKind>,
    pub accuracy_span: bool,
    pub signal: Option<brew_core::catalog::Signal>,
    pub rtd: Option<brew_core::catalog::RtdClass>,
    /// Instrumento elegido para montar en el equipo del inspector.
    pub mount: Option<ElementId>,
    /// Alarmas, interbloqueos y vista del sensor.
    pub rules: super::rules_form::RulesForm,
    /// Líneas, clases de tubería y problemas de línea.
    pub pipe: super::pipe_edit::PipeForm,
    pub stages: super::stage_edit::StageForm,
    pub warehouse: super::warehouse_edit::WarehouseForm,
    pub class: super::class_edit::ClassForm,
    /// Selección y filtros de las pestañas de Materiales y Lotes.
    pub pages: super::pages::PageState,
    /// Áreas, hoja, anotaciones, señales y asistente de tags del P&ID.
    pub pid: super::pid_form::PidForm,
}

impl StoreForm {
    pub fn field(&self, key: &str) -> Option<&Entity<TextInput>> {
        self.fields.iter().find(|(k, _)| *k == key).map(|(_, f)| f)
    }

    pub(crate) fn text(&self, key: &str, cx: &App) -> String {
        self.field(key)
            .map(|f| f.read(cx).text().trim().to_string())
            .unwrap_or_default()
    }

    pub(crate) fn clear(&self, keys: &[&str], cx: &mut Context<PlantWindow>) {
        for k in keys {
            if let Some(f) = self.field(k) {
                f.update(cx, |f, cx| f.set_text("", cx));
            }
        }
    }
}

pub(crate) fn number(text: &str) -> f64 {
    text.replace(',', ".").parse().unwrap_or(f64::NAN)
}

impl PlantWindow {
    pub fn ensure_store_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.form.fields.is_empty() {
            return;
        }
        self.formulas.grid_focus = Some(cx.focus_handle());
        for (key, hint) in RECEIVE
            .iter()
            .chain(&ADJUST)
            .chain([&NEW_USER, &PROJECT_NAME])
            .chain(&COMPONENT)
            .chain(&DESIGN)
            .chain(&INSTRUMENT)
            .chain(&super::setup::FIELDS)
            .chain(&super::home::FIELDS)
            .copied()
            .chain(super::rules_form::rules_fields())
            .chain(super::pipe_edit::pipe_fields())
            .chain(super::stage_edit::stage_fields())
            .chain(super::warehouse_edit::warehouse_fields())
            .chain(super::class_edit::class_fields())
            .chain(super::pages::page_fields())
            .chain(super::pid::pid_fields())
            .chain(super::pid_form::pid_form_fields())
            .chain(super::bank::bank_fields())
            .chain(super::experiment::experiment_fields())
            .chain(super::formulas::formula_fields())
        {
            let f = cx.new(|cx| {
                let f = TextInput::new(window, cx).placeholder(hint);
                // Las fórmulas se colorean mientras se escriben.
                let f = match key {
                    super::formulas::FX_EXPR => {
                        f.highlighter(crate::views::formulas::highlight::formula)
                    }
                    super::formulas::SHEET_BAR => {
                        f.highlighter(crate::views::formulas::highlight::cell)
                    }
                    _ => f,
                };
                // El texto de una anotación puede tener varias líneas (Mayús+Intro).
                if key == super::pid_form::MARK_TEXT {
                    f.multi_line(1, 6)
                } else {
                    f
                }
            });
            // Intro guarda el texto de una anotación o el nombre de un área (en sitio o en el panel).
            if matches!(key, super::pid_form::MARK_TEXT | super::pid_form::AREA_NAME) {
                cx.subscribe(
                    &f,
                    move |w, _, ev: &ely_gpui_component::forms::InputEvent, cx| {
                        match ev {
                            ely_gpui_component::forms::InputEvent::Submit => w.commit_text(key, cx),
                            ely_gpui_component::forms::InputEvent::Blur => w.pid.editing = None,
                            _ => return,
                        }
                        cx.notify();
                    },
                )
                .detach();
            }
            // Intro en la barra de la hoja guarda la celda.
            if key == super::formulas::SHEET_BAR {
                cx.subscribe(
                    &f,
                    |w, _, ev: &ely_gpui_component::forms::InputEvent, cx| match ev {
                        ely_gpui_component::forms::InputEvent::Submit => {
                            w.sheet_commit(cx);
                            cx.notify();
                        }
                        ely_gpui_component::forms::InputEvent::Changed => cx.notify(),
                        _ => {}
                    },
                )
                .detach();
            }
            // El banco filtra mientras se escribe; las fórmulas muestran su vista previa.
            if key == super::bank::SEARCH
                || matches!(
                    key,
                    super::formulas::FX_NAME
                        | super::formulas::FX_EXPR
                        | super::formulas::FX_UNIT
                        | super::formulas::FX_SEARCH
                )
            {
                cx.subscribe(
                    &f,
                    |_, _, ev: &ely_gpui_component::forms::InputEvent, cx| {
                        if matches!(ev, ely_gpui_component::forms::InputEvent::Changed) {
                            cx.notify();
                        }
                    },
                )
                .detach();
            }
            self.form.fields.push((key, f));
        }
    }

    pub fn receive(&mut self, cx: &mut Context<Self>) {
        let Some(material_id) = self.form.material.clone() else {
            self.status = Some("Elige el material que llega.".into());
            return;
        };
        let Ok(plant) = &self.plant else { return };
        let inv = &plant.project.inventory;
        let supplier = inv
            .material(&material_id)
            .and_then(|m| m.supplier_id.clone());
        let Some(supplier_id) = supplier.or_else(|| inv.suppliers.first().map(|s| s.id.clone()))
        else {
            self.status = Some("No hay proveedores en el catálogo.".into());
            return;
        };
        let f = &self.form;
        let expires = f.text("caduca", cx);
        let expires = match expires.as_str() {
            "" => None,
            d => match d.parse() {
                Ok(d) => Some(d),
                Err(_) => {
                    self.status = Some(format!("Fecha no válida «{d}»; usa AAAA-MM-DD."));
                    return;
                }
            },
        };
        let order = Some(f.text("orden", cx)).filter(|o| !o.is_empty());
        let price = f.text("precio", cx);
        let unit_cost = match price.trim() {
            "" => None,
            t => match number(t) {
                v if v.is_finite() && v >= 0.0 => Some(v),
                _ => {
                    self.status = Some(format!("Precio no válido «{t}»."));
                    return;
                }
            },
        };
        let command = Command::Inventory(InventoryCommand::Receive {
            material_id,
            supplier_id,
            document: f.text("documento", cx),
            supplier_lot: f.text("lote", cx),
            quantity: number(&f.text("cantidad", cx)),
            expires,
            location: f.text("ubicacion", cx),
            order,
            unit_cost,
        });
        self.run(command);
        if self.status.is_none() {
            let keys: Vec<&str> = RECEIVE.iter().map(|(k, _)| *k).collect();
            self.form.clear(&keys, cx);
            self.close_sheet(Sheet::Receive);
        }
    }

    /// `give_back`: devolución al proveedor en vez de ajuste.
    pub fn adjust(&mut self, give_back: bool, cx: &mut Context<Self>) {
        let f = &self.form;
        let lot_id = ElementId::new(f.text("ajuste-lote", cx).to_uppercase());
        let quantity = number(&f.text("ajuste-cantidad", cx));
        let reason = f.text("ajuste-motivo", cx);
        self.run(Command::Inventory(if give_back {
            InventoryCommand::Return {
                lot_id,
                quantity,
                reason,
            }
        } else {
            InventoryCommand::Adjust {
                lot_id,
                delta: quantity,
                reason,
            }
        }));
        if self.status.is_none() {
            self.form.clear(&["ajuste-cantidad", "ajuste-motivo"], cx);
            self.close_sheet(Sheet::Adjust);
        }
    }

    pub fn add_user(&mut self, cx: &mut Context<Self>) {
        let name = self.form.text(NEW_USER.0, cx);
        let id = UserId(
            name.to_lowercase()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join("-"),
        );
        self.run(Command::Auth(AuthCommand::AddUser {
            id,
            name,
            role: ElementId::new("operador"),
        }));
        if self.status.is_none() {
            self.form.clear(&[NEW_USER.0], cx);
            self.close_sheet(Sheet::NewUser);
        }
    }
}
