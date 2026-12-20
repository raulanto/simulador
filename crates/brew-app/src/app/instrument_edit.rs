//! Editor de los tipos de instrumento del catálogo y montaje de sensores en un equipo. Elegir un
//! tipo llena la ficha; guardar arma `SetInstrumentType`. Las reglas (ISA-5.1, rangos, tipo en
//! uso) son del dominio.

use brew_core::catalog::{Accuracy, InstrumentType, Signal};
use brew_core::{EditCommand, ElementId, Range, SensorKind};
use gpui::{App, Context};

use super::PlantWindow;
use super::store_form::{INSTRUMENT, number};

impl PlantWindow {
    /// Llena la ficha con el tipo `id`, o la vacía para uno nuevo de la variable elegida.
    pub fn pick_instrument(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let ty = id.as_ref().and_then(|id| {
            let p = &self.plant.as_ref().ok()?.project;
            p.instrument(id).cloned()
        });
        let (accuracy, span) = match ty.as_ref().map(|t| t.accuracy) {
            Some(Accuracy::Absolute(a)) => (format!("{a}"), false),
            Some(Accuracy::PercentOfSpan(p)) => (format!("{p}"), true),
            None => (String::new(), true),
        };
        let values: [String; 12] = match &ty {
            Some(t) => [
                t.name.clone(),
                t.function.clone(),
                t.principle.clone(),
                t.standard.clone(),
                format!("{}", t.range.min),
                format!("{}", t.range.max),
                accuracy,
                format!("{}", t.resolution),
                format!("{}", t.response_s),
                t.ip.clone(),
                t.wetted.clone(),
                t.connection.clone(),
            ],
            None => [
                String::new(),
                "T".into(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                "1".into(),
                "IP67".into(),
                String::new(),
                String::new(),
            ],
        };
        for ((key, _), value) in INSTRUMENT.iter().zip(values) {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
        self.form.accuracy_span = span;
        self.form.variable = ty.as_ref().map(|t| t.variable).or(self.form.variable);
        self.form.signal = ty.as_ref().map(|t| t.signal);
        self.form.rtd = ty.as_ref().and_then(|t| t.rtd_class);
        self.form.instrument = ty.map(|t| t.id);
    }

    /// Lo escrito pasa a ser un tipo nuevo, con «(copia)» en el nombre.
    pub fn duplicate_instrument(&mut self, cx: &mut Context<Self>) {
        let name = self.form.text("inst-nombre", cx);
        self.form.instrument = None;
        if let Some(f) = self.form.field("inst-nombre") {
            f.update(cx, |f, cx| f.set_text(format!("{name} (copia)"), cx));
        }
    }

    /// El instrumento tal como está escrito en la ficha, para validarlo mientras se escribe.
    pub fn instrument_draft(&self, cx: &App) -> Option<InstrumentType> {
        let plant = self.plant.as_ref().ok()?;
        let text = |k| self.form.text(k, cx);
        let name = text("inst-nombre");
        let id = self.form.instrument.clone().unwrap_or_else(|| {
            let base = format!("inst-{}", name.to_lowercase().replace(' ', "-"));
            let mut id = ElementId::new(base.clone());
            let mut n = 2;
            while plant.project.instrument(&id).is_some() {
                id = ElementId::new(format!("{base}-{n}"));
                n += 1;
            }
            id
        });
        let variable = self.form.variable.unwrap_or(SensorKind::Temperature);
        let accuracy = number(&text("inst-exactitud"));
        let ty = InstrumentType {
            id: id.clone(),
            name,
            variable,
            function: text("inst-funcion").to_uppercase(),
            principle: text("inst-principio"),
            standard: text("inst-norma"),
            range: Range {
                min: number(&text("inst-lrv")),
                max: number(&text("inst-urv")),
            },
            accuracy: if self.form.accuracy_span {
                Accuracy::PercentOfSpan(accuracy)
            } else {
                Accuracy::Absolute(accuracy)
            },
            resolution: number(&text("inst-resolucion")),
            response_s: number(&text("inst-respuesta")),
            signal: self.form.signal.unwrap_or(Signal::Current4To20),
            ip: text("inst-ip").to_uppercase(),
            wetted: text("inst-mojadas"),
            connection: text("inst-conexion"),
            rtd_class: self
                .form
                .rtd
                .filter(|_| variable == SensorKind::Temperature),
        };
        Some(ty)
    }

    pub fn save_instrument(&mut self, cx: &mut Context<Self>) {
        let Some(ty) = self.instrument_draft(cx) else {
            return;
        };
        let id = ty.id.clone();
        self.status = None;
        self.edit(EditCommand::SetInstrumentType {
            instrument: Box::new(ty),
        });
        if self.status.is_none() {
            self.form.instrument = Some(id);
            self.close_sheet(super::store_form::Sheet::Instrument);
            self.status = Some("Tipo de instrumento guardado".into());
        }
    }

    /// Abre la ficha del instrumento `id`, o de uno nuevo.
    pub fn open_instrument(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        self.status = None;
        self.pick_instrument(id, cx);
        self.open_sheet(super::store_form::Sheet::Instrument);
    }

    pub fn remove_instrument(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.instrument.clone() else {
            return;
        };
        self.edit(EditCommand::RemoveInstrumentType { instrument_id: id });
        if self.status.is_none() {
            self.close_sheet(super::store_form::Sheet::Instrument);
            self.pick_instrument(None, cx);
        }
    }

    /// Monta en el equipo un sensor del instrumento elegido; el tag lo pone el dominio.
    pub fn mount_sensor(&mut self, equipment_id: ElementId) {
        let Some(instrument_id) = self.form.mount.clone() else {
            self.status = Some("Elige qué instrumento montar.".into());
            return;
        };
        self.edit(EditCommand::AddSensor {
            instrument_id,
            equipment_id,
        });
    }

    pub fn unmount_sensor(&mut self, sensor_id: ElementId) {
        self.edit(EditCommand::RemoveSensor { sensor_id });
    }
}
