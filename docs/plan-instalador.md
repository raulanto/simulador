# Plan: de un `.exe` a un instalador

Meta: que quien reciba la app no tenga que instalar nada aparte, que elija dónde guardar sus datos y que la instale y la quite como cualquier programa de Windows.

| Fase | Qué | Estado |
|---|---|---|
| 1 | Ejecutable sin requisitos, revisión al arrancar y paquete portable | **Hecha** |
| 2 | Carpeta de datos al primer arranque | Pendiente |
| 3 | Instalador (Inno Setup) | Pendiente |
| 4 | Release automático | Pendiente |
| 5 | Firma y actualizaciones | Pendiente |

## Fase 1 – Ejecutable sin requisitos (hecha)

- `.cargo/config.toml` compila con `+crt-static` en `x86_64-pc-windows-msvc`: el runtime de C va dentro del `.exe` y ya no pide el «Visual C++ Redistributable». SQLite (`rusqlite` con `bundled`) se compila con el mismo runtime. Cambiar `rustflags` recompila todo la primera vez.
- `crates/brew-app/build.rs` arma el recurso de Windows en `OUT_DIR`: ícono (id 1, el que usa GPUI) y ficha de versión (producto, descripción, derechos y versión tomada de `Cargo.toml`, sin escribirla a mano en otro lado). El manifiesto (Windows 10, DPI por monitor v2, `asInvoker`) lo pone GPUI con su característica `windows-manifest`; no se duplica.
- Requisitos reales: Windows 10 u 11 de 64 bits y Direct3D con nivel 10.1 o más (lo que acepta `gpui-pre-d3d11`). Las plantillas, el ícono y los recursos de Ely ya iban dentro del `.exe`.
- Revisión al arrancar (`app/preflight.rs`, antes de abrir la ventana, sin dependencias nuevas): versión de Windows (`RtlGetVersion`), Direct3D 10.1 o más con la tarjeta y, si falla, por software (WARP), como lo acepta GPUI; permiso de escritura (escribe y borra un archivo) y espacio libre en la carpeta de datos. Solo detiene lo que haría imposible abrir: Windows anterior a 10 versión 1903 o sin ningún Direct3D, con el cuadro del sistema de `boot_log`, en español y en `brew-sim.log`. Lo demás (Direct3D solo por software, carpeta sin permiso, menos de 200 MiB libres) es un aviso dentro de la app. Un dato que no se puede leer deja abrir. Pruebas con datos inyectados en `app/preflight/tests.rs`.
- Límite: si falta una DLL que el ejecutable importa (`icuuc.dll` llegó con Windows 10 1903; `dcomp.dll` y `d3d11.dll` vienen desde antes), Windows falla antes de correr la revisión y muestra su propio error.
- `scripts/empaquetar.ps1` compila en release y deja en `dist/` (fuera de git) `simulador-planta-<versión>-windows-x64.zip` con `simulador-planta.exe`, `LEEME.txt` y `LICENSE.txt`, más su `.sha256`. No publica nada.
- `scripts/probar-en-sandbox.wsb` abre `dist/` en Windows Sandbox para probarlo en una Windows limpia.

## Fase 2 – Carpeta de datos al primer arranque

- La ruta no puede vivir en la base (la base está en esa ruta): va en `%APPDATA%\brew-sim\config.json`, como versión para usuarios de `BREW_DB`, que sigue mandando si está definida.
- Sin ese archivo, un paso «¿Dónde guardo tus datos?» antes de la bienvenida, con la ruta de hoy por defecto y «Elegir carpeta». Dentro: `workspace.db`, `respaldos\`, `exportaciones\` y `registro\`.
- Se ve en «Configuración de la aplicación». Mover una base con datos a otra carpeta es otra tarea.

## Fase 3 – Instalador

- Inno Setup, script `installer/simulador.iss`, instalación por usuario en `%LOCALAPPDATA%\Programs` sin pedir administrador.
- Páginas: licencia, carpeta del programa, carpeta de datos (escribe el `config.json` de la fase 2) y accesos directos.
- El desinstalador conserva los datos salvo que se pida borrarlos. Instalar encima actualiza; la base se migra sola con respaldo previo.

## Fase 4 – Release automático

- GitHub Actions: al subir una etiqueta, compila, prueba, corre el script de empaquetado y el instalador, y los adjunta al release.

## Fase 5 – Firma y actualizaciones

- Firma de código para que SmartScreen no diga «editor desconocido» (requiere certificado; opcional).
- Aviso de versión nueva dentro de la app.
