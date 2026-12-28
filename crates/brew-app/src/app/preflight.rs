//! Revisión al arrancar, antes de abrir la ventana: versión de Windows, Direct3D, permiso de
//! escritura y espacio en la carpeta de datos. Solo detiene lo que haría imposible abrir
//! (Windows sin las DLL que importa el ejecutable, sin ningún Direct3D 10.1); lo demás queda
//! como aviso en la ventana. Ante la duda (un dato que no se pudo leer) deja abrir.
//!
//! Si falta una DLL que el `.exe` importa (`icuuc.dll` llegó con Windows 10 1903), Windows no
//! llega a correr este código: muestra su propio error de «no se encontró la DLL».

mod probe;

use std::path::Path;

/// Windows 10 1903: desde ahí existe `icuuc.dll`, que el ejecutable importa.
pub const MIN_BUILD: u32 = 18362;
/// Por debajo de esto se avisa; SQLite y el historial necesitan algo de espacio.
pub const LOW_SPACE: u64 = 200 * 1024 * 1024;

/// Lo medido. `None`: no se pudo saber (no detiene nada).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facts {
    pub windows_build: Option<u32>,
    /// Direct3D 10.1 o más con la tarjeta de video.
    pub d3d_hardware: Option<bool>,
    /// Direct3D por software (WARP), el último recurso de GPUI.
    pub d3d_software: Option<bool>,
    pub writable: Option<bool>,
    pub free_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// No se puede abrir: se explica con el cuadro del sistema y se sale.
    pub blocking: bool,
    pub text: String,
}

fn block(text: String) -> Finding {
    Finding {
        blocking: true,
        text,
    }
}

fn warn(text: String) -> Finding {
    Finding {
        blocking: false,
        text,
    }
}

/// Qué pasa y qué hacer, por cada cosa que salió mal.
pub fn judge(f: &Facts, dir: &Path) -> Vec<Finding> {
    let mut out = vec![];
    if let Some(build) = f.windows_build.filter(|b| *b < MIN_BUILD) {
        out.push(block(format!(
            "Este equipo tiene Windows con la compilación {build}. La app necesita Windows 10 \
             versión 1903 (compilación {MIN_BUILD}) o más nuevo, o Windows 11. Actualiza Windows \
             desde Configuración › Windows Update."
        )));
    }
    match (f.d3d_hardware, f.d3d_software) {
        (Some(false), Some(false)) => out.push(block(
            "No se encontró Direct3D 10.1 ni por la tarjeta de video ni por software, y la app lo \
             necesita para dibujar. Actualiza el controlador de video desde la página del \
             fabricante (Intel, AMD o NVIDIA) o con Windows Update, y vuelve a abrirla."
                .into(),
        )),
        (Some(false), _) => out.push(warn(
            "La tarjeta de video no ofrece Direct3D 10.1: la app dibuja por software y puede ir \
             lenta. Actualizar el controlador de video suele resolverlo."
                .into(),
        )),
        _ => {}
    }
    if f.writable == Some(false) {
        out.push(warn(format!(
            "No se puede escribir en la carpeta de datos ({}): los cambios no se guardarán. \
             Revisa los permisos de la carpeta o define BREW_DB con una ruta donde sí puedas \
             escribir.",
            dir.display()
        )));
    }
    if let Some(free) = f.free_bytes.filter(|b| *b < LOW_SPACE) {
        out.push(warn(format!(
            "Queda poco espacio en el disco de la carpeta de datos ({} MiB libres en {}). Libera \
             espacio para que la base y el historial puedan guardarse.",
            free / (1024 * 1024),
            dir.display()
        )));
    }
    out
}

/// Mide, avisa y dice si se puede abrir la ventana.
pub fn run() -> bool {
    let db = brew_db::default_path();
    let dir = db.parent().unwrap_or(Path::new(".")).to_path_buf();
    let findings = judge(&probe::gather(&dir), &dir);
    let blocking: Vec<&str> = findings
        .iter()
        .filter(|f| f.blocking)
        .map(|f| f.text.as_str())
        .collect();
    if !blocking.is_empty() {
        super::boot_log::fatal(&blocking.join("\n\n"));
        return false;
    }
    for f in &findings {
        super::boot_log::report(&f.text);
    }
    true
}

#[cfg(test)]
mod tests;
