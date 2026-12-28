//! Las mediciones de verdad, con llamadas directas a Windows (sin dependencias nuevas).
//! Fuera de Windows no se mide nada y la revisión deja abrir.

use std::path::Path;

use super::Facts;

pub fn gather(dir: &Path) -> Facts {
    let hardware = d3d(DRIVER_HARDWARE);
    Facts {
        windows_build: windows_build(),
        d3d_hardware: hardware,
        // Solo si la tarjeta falla: cada prueba de Direct3D cuesta unos milisegundos.
        d3d_software: if hardware == Some(false) {
            d3d(DRIVER_WARP)
        } else {
            None
        },
        writable: writable(dir),
        free_bytes: free_bytes(dir),
    }
}

/// Crea la carpeta si falta y escribe y borra un archivo; no deja nada.
fn writable(dir: &Path) -> Option<bool> {
    if std::fs::create_dir_all(dir).is_err() {
        return Some(false);
    }
    let probe = dir.join(format!(".brew-prueba-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(&probe);
    Some(ok)
}

const DRIVER_HARDWARE: i32 = 1;
const DRIVER_WARP: i32 = 5;

#[cfg(windows)]
fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
}

#[cfg(windows)]
fn windows_build() -> Option<u32> {
    #[repr(C)]
    struct OsVersionInfoW {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
    }
    let mut info = OsVersionInfoW {
        size: std::mem::size_of::<OsVersionInfoW>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
    };
    // RtlGetVersion da la versión real (GetVersionEx miente sin manifiesto). 0 = éxito.
    let status = unsafe { RtlGetVersion(&mut info) };
    (status == 0).then_some(info.build)
}

/// Si Direct3D 11 puede crear un dispositivo de nivel 10.1 o más con ese controlador, como
/// pide GPUI. Con salidas nulas solo comprueba, sin crear nada que haya que soltar.
#[cfg(windows)]
fn d3d(driver: i32) -> Option<bool> {
    #[link(name = "d3d11")]
    unsafe extern "system" {
        fn D3D11CreateDevice(
            adapter: *mut std::ffi::c_void,
            driver: i32,
            software: isize,
            flags: u32,
            levels: *const i32,
            count: u32,
            sdk: u32,
            device: *mut *mut std::ffi::c_void,
            level: *mut i32,
            context: *mut *mut std::ffi::c_void,
        ) -> i32;
    }
    // 11_1, 11_0 y 10_1, los mismos que acepta gpui-pre-d3d11. BGRA, como GPUI.
    let levels = [0xb100, 0xb000, 0xa100];
    let hr = unsafe {
        D3D11CreateDevice(
            std::ptr::null_mut(),
            driver,
            0,
            0x20,
            levels.as_ptr(),
            levels.len() as u32,
            7,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    Some(hr >= 0)
}

#[cfg(windows)]
fn free_bytes(dir: &Path) -> Option<u64> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            dir: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let mut available = 0u64;
    let path = wide(dir);
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(available)
}

#[cfg(not(windows))]
fn windows_build() -> Option<u32> {
    None
}

#[cfg(not(windows))]
fn d3d(_driver: i32) -> Option<bool> {
    None
}

#[cfg(not(windows))]
fn free_bytes(_dir: &Path) -> Option<u64> {
    None
}
