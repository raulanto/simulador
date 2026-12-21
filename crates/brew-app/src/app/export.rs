//! Exportar el plano a SVG (`drawing::to_svg`): se guarda junto al proyecto o, con la base del
//! espacio de trabajo, en la carpeta actual.

use super::PlantWindow;

impl PlantWindow {
    pub fn export_svg(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let svg = brew_core::drawing::to_svg(&plant.project);
        let name: String = plant
            .project
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let file = format!("{name}-plano.svg");
        let path = if self.db.is_some() {
            std::env::current_dir().unwrap_or_default().join(file)
        } else {
            std::path::Path::new(&self.path).with_file_name(file)
        };
        self.status = Some(match std::fs::write(&path, svg) {
            Ok(()) => format!("Plano exportado a {}", path.display()),
            Err(e) => format!("No se pudo exportar el plano: {e}"),
        });
    }
}
