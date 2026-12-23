//! Errores de arranque y de pintado que antes solo salían por la consola (que en release no
//! existe): van a `%APPDATA%\brew-sim\brew-sim.log` y quedan pendientes para mostrarse en la
//! ventana. Si Ely no inicia y no puede haber ventana, un cuadro de mensaje de Windows.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

static PENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Archivo del registro de errores, junto a la base por defecto.
pub fn log_path() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("brew-sim")
        .join("brew-sim.log")
}

/// Anota el error en la consola (si hay), en el archivo y para mostrarlo en la ventana.
pub fn report(message: &str) {
    eprintln!("{message}");
    let path = log_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "{} {message}", jiff::Timestamp::now());
    }
    if let Ok(mut p) = PENDING.lock() {
        p.push(message.to_string());
    }
}

/// Los errores que la ventana no ha mostrado.
pub fn take() -> Vec<String> {
    PENDING
        .lock()
        .map(|mut p| std::mem::take(&mut *p))
        .unwrap_or_default()
}

/// Para cuando no habrá ventana: anota y avisa con un cuadro de mensaje del sistema.
pub fn fatal(message: &str) {
    report(message);
    let text = format!("{message}\n\nDetalle en {}", log_path().display());
    message_box(&text);
}

#[cfg(windows)]
fn message_box(text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, caption) = (wide(text), wide("Simulador de planta"));
    // MB_ICONERROR. Las dos cadenas terminan en 0 y viven hasta que vuelve la llamada.
    unsafe {
        MessageBoxW(0, text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(not(windows))]
fn message_box(_text: &str) {}

impl super::PlantWindow {
    /// Pasa los errores pendientes al aviso de la ventana; `true` si hubo alguno.
    pub fn show_boot_errors(&mut self) -> bool {
        let Some(last) = take().pop() else {
            return false;
        };
        let text = format!("{last} · detalle en {}", log_path().display());
        self.status = Some(text.clone());
        self.boot_notice = Some(text);
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reported_errors_wait_for_the_window_once() {
        super::PENDING.lock().map(|mut p| p.push("uno".into())).ok();
        let got = super::take();
        assert!(got.contains(&"uno".to_string()));
        assert!(!super::take().contains(&"uno".to_string()));
    }
}
