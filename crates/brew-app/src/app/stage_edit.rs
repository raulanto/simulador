//! Pestaña «Etapas del proceso»: borrador de la lista de etapas (alta, edición, orden y bajas)
//! que «Guardar etapas» manda entero como `EditCommand::SetStages` (se deshace y queda en la
//! bitácora). Las condiciones de cada etapa viajan con ella sin cambiar.

use brew_core::{EditCommand, Stage, StageDef, StageRule};
use gpui::Context;

use super::PlantWindow;
use super::store_form::Sheet;

pub const STAGE_CODE: &str = "etapa-codigo";
pub const STAGE_NAME: &str = "etapa-nombre";
pub const STAGE_DESC: &str = "etapa-descripcion";
pub const STAGE_COLOR: &str = "etapa-color";

pub fn stage_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (STAGE_CODE, "E3"),
        (STAGE_NAME, "Recirculado y lavado"),
        (STAGE_DESC, "Qué pasa en esta etapa"),
        (STAGE_COLOR, "#RRGGBB, vacío: el del tema"),
    ]
    .into_iter()
}

#[derive(Default)]
pub struct StageForm {
    pub defs: Vec<StageDef>,
    pub rules: Vec<StageRule>,
    /// Posición de la etapa elegida en `defs`.
    pub at: usize,
}

impl PlantWindow {
    pub fn open_stages(&mut self, cx: &mut Context<Self>) {
        let Ok(plant) = self.plant.as_ref() else {
            return;
        };
        let p = &plant.project;
        self.form.stages = StageForm {
            defs: p.stage_defs.clone(),
            rules: p.stages.clone(),
            at: p.stage_position(plant.stage).unwrap_or(0),
        };
        self.load_stage(cx);
        self.open_sheet(Sheet::Stages);
    }

    fn load_stage(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.form.stages.defs.get(self.form.stages.at).cloned() else {
            return;
        };
        for (key, value) in [
            (STAGE_CODE, d.code),
            (STAGE_NAME, d.name),
            (STAGE_DESC, d.description),
            (STAGE_COLOR, d.color.unwrap_or_default()),
        ] {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
    }

    /// Pasa lo escrito a la etapa elegida del borrador.
    fn commit_stage(&mut self, cx: &mut Context<Self>) {
        let (code, name, desc, color) = (
            self.form.text(STAGE_CODE, cx),
            self.form.text(STAGE_NAME, cx),
            self.form.text(STAGE_DESC, cx),
            self.form.text(STAGE_COLOR, cx),
        );
        let at = self.form.stages.at;
        if let Some(d) = self.form.stages.defs.get_mut(at) {
            d.code = code.trim().into();
            d.name = name.trim().into();
            d.description = desc.trim().into();
            d.color = Some(color.trim().to_string()).filter(|c| !c.is_empty());
        }
    }

    pub fn pick_stage(&mut self, i: usize, cx: &mut Context<Self>) {
        self.commit_stage(cx);
        self.form.stages.at = i;
        self.load_stage(cx);
    }

    pub fn add_stage(&mut self, cx: &mut Context<Self>) {
        self.commit_stage(cx);
        let s = &mut self.form.stages;
        let id = s.defs.iter().map(|d| d.id.0).max().map_or(0, |m| m + 1);
        let at = (s.at + 1).min(s.defs.len());
        s.defs
            .insert(at, StageDef::new(id, &format!("N{id}"), "Etapa nueva"));
        s.at = at;
        self.load_stage(cx);
    }

    /// Sube (-1) o baja (+1) la etapa elegida.
    pub fn move_stage(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.commit_stage(cx);
        let s = &mut self.form.stages;
        let to = s.at as isize + delta;
        if to >= 0 && (to as usize) < s.defs.len() {
            s.defs.swap(s.at, to as usize);
            s.at = to as usize;
        }
    }

    /// Quita la elegida y sus condiciones del borrador; el dominio verifica al guardar.
    pub fn remove_stage(&mut self, cx: &mut Context<Self>) {
        let s = &mut self.form.stages;
        if s.defs.len() <= 1 || s.at >= s.defs.len() {
            return;
        }
        let gone: Stage = s.defs.remove(s.at).id;
        s.rules.retain(|r| r.stage != gone);
        s.at = s.at.min(s.defs.len() - 1);
        self.load_stage(cx);
    }

    pub fn change_stage_def(&mut self, f: impl FnOnce(&mut StageDef)) {
        let at = self.form.stages.at;
        if let Some(d) = self.form.stages.defs.get_mut(at) {
            f(d);
        }
    }

    pub fn save_stages(&mut self, cx: &mut Context<Self>) {
        self.commit_stage(cx);
        let s = &self.form.stages;
        self.edit(EditCommand::SetStages {
            defs: s.defs.clone(),
            rules: s.rules.clone(),
        });
        if self.status.is_none() {
            self.status = Some("Etapas guardadas (se puede deshacer)".into());
        }
    }
}
