//! Estado del asistente «Nuevo proyecto» y de la configuración del proyecto abierto. Lo que se
//! elige vive en `brew_core::setup::NewProject`; los textos viven en campos de `StoreForm` y se
//! pasan al modelo al cambiar de paso. La validación es del dominio.

use brew_core::setup::{NewProject, Step};
use brew_core::{EditCommand, Settings};
use gpui::{App, Context};

use super::session::SimSession;
use super::store_form::Sheet;
use super::{PlantWindow, Screen};

/// Campos de texto del asistente: clave y ayuda.
pub const FIELDS: [(&str, &str); 12] = [
    ("np-nombre", "Nombre del proyecto"),
    ("np-codigo", "Código, por ejemplo CERV-01"),
    ("np-descripcion", "Para qué es la planta"),
    ("np-industria", "Tipo de industria o proceso"),
    ("np-responsable", "Responsable"),
    ("np-ubicacion", "Ubicación"),
    ("np-zona", "Zona horaria, por ejemplo America/Mexico_City"),
    ("np-fecha", "Formato de fecha, por ejemplo AAAA-MM-DD"),
    ("np-almacen", "Nombre del almacén principal"),
    ("np-prefijo", "Prefijo del lote interno, por ejemplo L"),
    (
        "np-formato",
        "Formato: {prefijo}, {n}, {fecha}, {aammdd}, {material}, {almacen}",
    ),
    ("np-usuario", "Nombre del usuario nuevo"),
];

#[derive(Default)]
pub struct Setup {
    pub step: usize,
    pub np: NewProject,
    /// Lo que impidió avanzar: (campo, motivo).
    pub errors: Vec<(&'static str, String)>,
    /// Sección elegida de la configuración.
    pub tab: String,
    /// Rol del usuario que se va a agregar.
    pub new_role: Option<brew_core::ElementId>,
    /// Pantalla de la que se vino: el asistente vuelve ahí al cancelar; la configuración abierta
    /// desde el inicio se guarda directo en la base.
    pub back: Screen,
    /// Llenar los campos de texto en el siguiente dibujo (antes del primero aún no existen).
    pub fill: bool,
}

fn texts(np: &NewProject) -> [String; 11] {
    let (g, s) = (&np.settings.general, &np.settings.store);
    [
        np.name.clone(),
        g.code.clone(),
        g.description.clone(),
        g.industry.clone(),
        g.owner.clone(),
        g.location.clone(),
        g.timezone.clone(),
        g.date_format.clone(),
        s.warehouse.clone(),
        s.lot_prefix.clone(),
        s.lot_format.clone(),
    ]
}

impl PlantWindow {
    pub fn put_texts(&self, cx: &mut Context<Self>) {
        for ((key, _), value) in FIELDS.iter().zip(texts(&self.setup.np)) {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
    }

    /// Pasa lo escrito a `np`.
    pub fn take_texts(&mut self, cx: &App) {
        let t = |k| self.form.text(k, cx);
        let values = [
            t("np-nombre"),
            t("np-codigo"),
            t("np-descripcion"),
            t("np-industria"),
            t("np-responsable"),
            t("np-ubicacion"),
            t("np-zona"),
            t("np-fecha"),
            t("np-almacen"),
            t("np-prefijo"),
            t("np-formato"),
        ];
        let [
            name,
            code,
            description,
            industry,
            owner,
            location,
            zone,
            date,
            house,
            prefix,
            format,
        ] = values;
        let np = &mut self.setup.np;
        let g = &mut np.settings.general;
        np.name = name;
        (g.code, g.description, g.industry, g.owner, g.location) =
            (code, description, industry, owner, location);
        (g.timezone, g.date_format) = (zone, date);
        let s = &mut np.settings.store;
        (s.warehouse, s.lot_prefix, s.lot_format) = (house, prefix, format);
    }

    /// Abre el asistente con la plantilla `template` (o la vacía).
    pub fn start_wizard(&mut self, template: Option<&str>) {
        self.setup = super::setup::Setup {
            back: self.screen,
            ..Default::default()
        };
        self.choose_template(template.unwrap_or("vacio"));
        self.setup.fill = true;
        self.screen = Screen::Setup;
    }

    /// Toma de la plantilla sus roles, usuarios y tipo de proceso; lo escrito se conserva.
    pub fn choose_template(&mut self, id: &str) {
        let Some(db) = &self.db else { return };
        let Ok((row, t)) = db.ws.borrow().template(id) else {
            return;
        };
        let np = &mut self.setup.np;
        np.template = row.id;
        np.roles = t.roles;
        np.users = t.users;
        np.modules = Some(
            t.modules
                .unwrap_or_else(|| brew_core::modules::Preset::All.modules()),
        );
        np.skip_types.clear();
        if np.settings.general.industry.trim().is_empty() {
            np.settings.general.industry = row.kind;
        }
        self.setup.new_role = np.roles.first().map(|r| r.id.clone());
    }

    /// Atrás siempre; adelante solo si el paso actual no tiene problemas.
    pub fn setup_step(&mut self, to: usize, cx: &mut Context<Self>) {
        self.take_texts(cx);
        if to > self.setup.step {
            for s in Step::ALL.iter().take(to).skip(self.setup.step) {
                self.setup.errors = self.setup.np.problems(*s);
                if !self.setup.errors.is_empty() {
                    self.put_texts(cx);
                    return;
                }
            }
        }
        self.setup.errors.clear();
        self.setup.step = to.min(Step::ALL.len() - 1);
        self.put_texts(cx);
    }

    pub fn finish_wizard(&mut self, cx: &mut Context<Self>) {
        self.take_texts(cx);
        self.setup.errors = self.setup.np.problems(Step::Summary);
        if !self.setup.errors.is_empty() {
            return;
        }
        let Some(db) = &self.db else { return };
        let created = db.ws.borrow().create_project(&self.setup.np);
        match created {
            Ok(id) => {
                self.open_project(&id, cx);
                self.screen = Screen::Editor;
            }
            Err(e) => self.setup.errors = vec![("crear", e.to_string())],
        }
    }

    /// Configuración del proyecto abierto, en su pestaña de documento (o la enfoca).
    pub fn open_settings(&mut self) {
        if self.form.open.contains(&Sheet::Settings) {
            self.open_sheet(Sheet::Settings);
            self.screen = Screen::Editor;
            return;
        }
        let Ok(plant) = &self.plant else { return };
        self.setup = super::setup::Setup {
            np: NewProject {
                name: plant.project.name.clone(),
                settings: plant.project.settings.clone(),
                ..Default::default()
            },
            tab: "general".into(),
            back: self.screen,
            fill: true,
            ..Default::default()
        };
        self.screen = Screen::Editor;
        self.open_sheet(Sheet::Settings);
    }

    /// Guarda la configuración con su comando (evento y deshacer). Si cambian la semilla o el
    /// paso, la simulación vuelve a empezar.
    pub fn save_settings(&mut self, cx: &mut Context<Self>) {
        self.take_texts(cx);
        let np = &self.setup.np;
        let mut errors = np.problems(Step::General);
        errors.extend(
            np.settings
                .problems()
                .into_iter()
                .map(|p| (p.field, p.text)),
        );
        if !errors.is_empty() {
            self.setup.errors = errors;
            return;
        }
        let Ok(plant) = &self.plant else { return };
        let before: Settings = plant.project.settings.clone();
        self.edit(EditCommand::SetProjectInfo {
            name: np.name.clone(),
            settings: Box::new(np.settings.clone()),
        });
        if let Some(e) = self.status.clone() {
            self.setup.errors = vec![("guardar", e)];
            return;
        }
        let Ok(plant) = &self.plant else { return };
        if before.simulation != plant.project.settings.simulation {
            self.history.close(plant, self.sim.time_s());
            self.sim = SimSession::new(&plant.project);
        }
        self.status = Some("Configuración guardada (Ctrl+S la escribe en la base)".into());
        if self.setup.back == Screen::Welcome {
            // Desde el inicio no hay editor donde guardar después: va directo a la base.
            self.save();
        }
        self.close_sheet(Sheet::Settings);
    }
}
