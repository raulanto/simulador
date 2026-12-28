# Ícono de la aplicación

- `app-icon.svg`: el original (cuatro esquinas y un círculo, `#73b6ff`).
- `app-icon-{16,24,32,48,64,128,256}.png` y `app-icon.ico` (los mismos PNG dentro de un ICO): generados del SVG. Están en el repositorio para que compilar no dependa de herramientas externas.
- `build.rs` arma el recurso de Windows (ícono con id 1 y ficha de versión tomada de `Cargo.toml`) y lo incrusta en el `.exe` con `embed-resource`. GPUI en Windows lee el ícono con id 1 para la ventana y la barra de tareas; el Explorador muestra el mismo.
- La pantalla de inicio muestra `app-icon-128.png` junto al título.

Para regenerarlos después de cambiar el SVG:

```sh
cargo run --manifest-path tools/icono/Cargo.toml -- crates/brew-app/assets/icon
```

Si Windows sigue mostrando el ícono viejo en el Explorador o en un acceso directo, es su caché de íconos: se renueva al reiniciar el Explorador o con `ie4uinit.exe -show`.
