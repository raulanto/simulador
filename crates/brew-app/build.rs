//! Incrusta en el .exe de Windows el ícono y la ficha de versión (Propiedades › Detalles).
//! GPUI toma el ícono de la ventana y la barra de tareas del recurso con id 1
//! (`LoadImageW(.., 1, IMAGE_ICON, ..)` en gpui-pre-windows). El manifiesto (Windows 10,
//! DPI por monitor v2, asInvoker) ya lo pone GPUI con su característica `windows-manifest`.
//! La versión sale de `Cargo.toml`: el `.rc` se arma aquí, en `OUT_DIR`.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/app-icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let (Ok(dir), Ok(out)) = (
        std::env::var("CARGO_MANIFEST_DIR"),
        std::env::var("OUT_DIR"),
    ) else {
        panic!("cargo no dio CARGO_MANIFEST_DIR u OUT_DIR");
    };
    let icon = std::path::Path::new(&dir).join("assets/icon/app-icon.ico");
    let num = |k: &str| std::env::var(k).unwrap_or_else(|_| "0".into());
    let (major, minor, patch) = (
        num("CARGO_PKG_VERSION_MAJOR"),
        num("CARGO_PKG_VERSION_MINOR"),
        num("CARGO_PKG_VERSION_PATCH"),
    );
    let version = num("CARGO_PKG_VERSION");
    let rc = format!(
        r#"#pragma code_page(65001)
#include <winver.h>
1 ICON "{icon}"
VS_VERSION_INFO VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS VOS_NT_WINDOWS32
FILETYPE VFT_APP
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "080a04b0"
    BEGIN
      VALUE "CompanyName", "Raúl de la Cruz"
      VALUE "FileDescription", "Simulador de planta"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "brew-app"
      VALUE "LegalCopyright", "Apache License 2.0"
      VALUE "OriginalFilename", "simulador-planta.exe"
      VALUE "ProductName", "Simulador de planta"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x080a, 1200
  END
END
"#,
        icon = icon.display().to_string().replace('\\', "\\\\"),
    );
    let path = std::path::Path::new(&out).join("app.rc");
    if let Err(e) = std::fs::write(&path, rc) {
        panic!("no se pudo escribir {}: {e}", path.display());
    }
    embed_resource::compile(&path, embed_resource::NONE)
        .manifest_required()
        .unwrap_or_else(|e| panic!("no se pudo incrustar el ícono y la versión: {e}"));
}
