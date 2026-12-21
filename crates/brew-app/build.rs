//! Incrusta el ícono en el .exe de Windows. GPUI toma el de la ventana y la barra de tareas del
//! recurso de ícono con id 1 (`LoadImageW(.., 1, IMAGE_ICON, ..)` en gpui-pre-windows).

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/app-icon.ico");
    println!("cargo:rerun-if-changed=assets/icon/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/icon/app.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap_or_else(|e| panic!("no se pudo incrustar el ícono: {e}"));
    }
}
