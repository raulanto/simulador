# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Guía para agentes que trabajan en este repositorio. Lee también `README.md`, que fija el alcance vigente.

## Estado actual del código

Fase 1a hecha: workspace con los cinco crates (hoy seis, con `brew-db`), compilación completa con Ely en `a8565ad5` (sin necesidad del parche de `pulldown-cmark`), `brew-core` con modelo, comandos, eventos y bitácoras en módulos, `brew-store` con migraciones y la plantilla HERMS. Fase 1b: plano a escala en `brew-app` (`InfiniteCanvas` de Ely con reglas en mm, figuras a tamaño real y enlaces, más una capa propia en `views/canvas/overlay.rs` para arrastrar, conectar y medir) y edición del plano en `brew-core` (`edit/`, `layout/`, `EditCommand`, deshacer y rehacer). Fase 1c: `brew-sim` (recipientes con balance de calor, bombas y tomas siguiendo las tuberías, intercambiador, glicol, macerado y fermentación de juguete, sensores con ganancia, offset, ruido sembrado y resolución), `brew-io::SimDriver` sobre el motor, y en `brew-core` interbloqueos (`interlock.rs`, `condition.rs`), alertas con retardo e histéresis (`alert/`), secuencias (`sequence/`, `plant/sequence.rs`), reglas de etapa (`StageRule`), paro de emergencia y modo (`plant/safety.rs`) y el paso `Plant::tick`. Esquema 2 con migración `v1_a_v2`. En la app: barra de simulación, barra de etapas, tablero, secuencias con editor de pasos, alertas, gráfica en vivo y lecturas en el plano. Editor del plano (antes de la 1d): estilo por equipo y tubería (`style/`), restricciones de lo montado (`Constraints`), comandos de diseño con deshacer (`edit/style.rs`: marco exacto, estilo, nombre, orden de capas, duplicar, lotes), esquema 3 con migración `v2_a_v3`; en la app, sección «Diseño» del inspector, pestaña «Capas» (`LayerPanel`), selección múltiple, alinear, asa de tamaño, guías de ajuste y atajos de teclado (`app/keys.rs`). Barra de actividad de iconos a la izquierda (`ActivityBar`, un panel por sección) e inspector por secciones (`views/inspector/`: General, Diseño, Restricciones, Conexiones, Sensores, Bitácora). Panel inferior tipo terminal (`app/dock.rs`, `views/dock/`): grupos divididos con pestañas de bitácora, alertas, sensores y consola de órdenes; el intérprete de órdenes está en `brew-core/src/console.rs`. Fase 1d: almacén (`materials/`: catálogo, proveedores, lotes internos, movimientos inmutables, FEFO, trazabilidad en los dos sentidos y avisos), recetas y lotes de producción (`production/`, `plant/batch.rs`), roles y permisos (`auth/`, `plant/access.rs`, solicitudes de autorización), KPIs (`kpi/`), `ProcessModule` con `Brewing` (`module.rs`), órdenes de consola de almacén (`console/store.rs`), esquema 4 con migración `v3_a_v4`. `brew-io::SimDriver::absorb` lleva la malta consumida al motor (el macerado solo convierte con grano). En la app: usuario activo en la barra, secciones Materiales, Lotes, Usuarios y roles y Solicitudes, y vistas Movimientos, KPIs y Solicitudes en el panel inferior. Editor de secuencias en su propia ventana (`app/sequence_window.rs`, `app/sequence_diagram.rs`, `views/flow/`): lee la planta de la ventana principal (`Entity<PlantWindow>`) y le manda los comandos. Las secuencias son un grafo de pasos (`sequence/graph.rs`: id por paso, `next` «Sí», `fail_to` «No», posición `at`), con `OnFail::{Retry, Goto}`; el ejecutor está en `plant/sequence_step.rs` y los avisos por nodo en `sequence/check.rs`. `EditCommand::{RemoveSequence, SetSensor, SetPower}`. Esquema 5 con migración `v4_a_v5`. Formas y módulos: `StepKind` (`sequence/kind.rs`) tiene las formas ISO 5807 (Proceso, Decisión, Autorización, Lectura de datos, Entrada manual, Documento, Proceso predefinido, Retardo, Preparación, Almacenamiento, Conector, Conector fuera de página) y los módulos estilo Arena (Create, Process `Module`, Decide, Assign, Record, Batch, Separate, Dispose), con `StepParams` y distribuciones sembradas (`sequence/params.rs`, `Rng` SplitMix64, sin dependencias). La corrida lleva varias entidades (`SequenceRun::entity`, `others`, `stats`, llamadas a predefinidos); lo que hace cada clase está en `plant/sequence_node.rs` y lo que toca el almacén y los lotes (recepción real, dictamen, devolución, lote de producción con reserva) en `plant/sequence_material.rs`, por los mismos comandos y permisos (`access.rs::sequence_needs`). Esquema 6 con migración `v5_a_v6`. En la app las formas se pintan en `views/flow/shapes.rs` (Ely solo engancha las flechas a figuras de texto vacío), las entidades se animan en `views/flow/entities.rs` (respeta `reduced_motion` del tema) y el editor trae su reloj (`views/flow/clock.rs`). Plataforma genérica (ADR 0001): catálogo de componentes por proyecto (`catalog/`, `Project::catalog`, `Equipment::component`; el motor elige la física por el modelo `EquipmentKind`, nunca por la etiqueta), `EditCommand::{SetComponentType, RemoveComponentType}` y `AddEquipment { component_id }`, esquema 7 con migración `v6_a_v7`. Crate `brew-db` (SQLite con `rusqlite` `bundled`): proyectos y plantillas como documento, bitácora de solo agregar con índices, migraciones por `PRAGMA user_version`, plantillas de fábrica (`projects/plantilla-{vacia,herms,agua}.brew.json`, metidas con `include_str!`) y siembra al primer arranque. En la app: sección «Proyectos y plantillas» (`views/projects.rs`, `app/workspace.rs`) y editor del catálogo (`views/catalog/`, `app/catalog_edit.rs`). Configuración por proyecto (`settings/`: general, simulación, plano, almacén y lotes, alertas; validación en `settings/check.rs`; `Plant::grid()` sale de ella), `EditCommand::SetProjectInfo` con evento y deshacer, esquema 8 con migración `v7_a_v8`. Asistente de nuevo proyecto sin interfaz en `setup/` (`Step`, `NewProject`, `problems(step)`, `build` con qué partes copiar de la plantilla); `brew-db` agrega `create_project`, `rename`, `delete` protegido por nombre y el resumen por proyecto (`summary.rs`). En la app: pantalla de inicio (`Screen::Welcome`, `app/home.rs`, `views/home/`: `WelcomePage`, recientes, lista con buscador, filtros, orden y tarjetas o tabla, plantillas, diálogos de renombrar, borrar y salir sin guardar), asistente `Wizard` y configuración en `Tabs` (`app/setup.rs`, `views/setup/`), y botones «Volver al inicio» y «Configuración» en la barra. La simulación toma semilla, paso y velocidad de la configuración. Catálogo normalizado (ADR 0002): `catalog/` separa equipos (`equipment.rs`, `ComponentType::design` con `Design` por clase ISO 14224 en `design.rs`; `EquipmentClass` y `ClassGroup` en `equipment/class.rs`) de instrumentos (`instrument.rs`: `InstrumentType` con variable y función ISA-5.1, rango LRV–URV, `Accuracy`, `Signal`, `RtdClass` IEC 60751; base en `base_instruments.rs`; tags en `isa.rs`). `SensorKind::quantity()` da la magnitud ISO 80000 y `Unit::ucum()` el código UCUM. `Project::instruments`, `Sensor::instrument`, `EditCommand::{SetInstrumentType, RemoveInstrumentType, AddSensor, RemoveSensor}` (`edit/sensor.rs`, `Edit::{Instrument, Mount}`), esquema 9 con migración `v8_a_v9`. En la app el catálogo tiene pestañas Equipos e Instrumentos con ficha técnica (`views/catalog/`, `app/instrument_edit.rs`) y el inspector muestra el sensor normalizado y monta o quita sensores. Altas y ediciones en pestañas de documento, como un editor de código (`navigation::EditorTabs` de Ely en `views/documents.rs`, modelo en `app/documents.rs`: el plano fijado primero, `StoreForm::{sheet, open}`, Ctrl+W y Ctrl+Tab, menú con clic derecho y reordenar); la página es `views/form/` (`sheet` con encabezado, cuerpo con secciones que se desplaza y barra inferior con Cancelar y Guardar; `Field` con unidad como sufijo, norma en el tooltip y error bajo el campo desde `ComponentType::problems`, `Design::problems` e `InstrumentType::problems`; rejilla `SimpleGrid` de 1 a 3 columnas según el ancho). Documentos: tipo de equipo, instrumento, recepción, ajuste o devolución y usuario (`views/store_forms.rs`). La barra superior se compacta en ventanas angostas (`PlantWindow::window_px`) y los paneles ceden ancho (`resize::fitted`). Catálogo completo (esquema 10, migración `v9_a_v10`, que pasa los umbrales viejos a alarmas sin perder datos): variables de análisis (`SensorKind::{Ph, DissolvedOxygen, Conductivity, Co2, Turbidity}`, instrumentos base en `catalog/base_analysis.rs`, química del líquido en `brew-sim/src/process.rs`; HERMS trae AT-201 pH y AT-202 OD en FV-201 y AT-301 CO₂ en BT-301); unidades de visualización (`units/display.rs`: `DisplayUnit` con conversión de ida y vuelta, °P, %sat y vol de CO₂; preferencia por variable en `settings/units.rs` y por sensor en `Sensor::display`; el dominio guarda SI y `plant/display.rs` convierte al mostrar y capturar); alarmas ISA-18.2/IEC 62682 por sensor (`sensor/alarm.rs`: HH/H/L/LL, prioridad, banda muerta, retardos y modo; estados en `alert/`: no reconocida, reconocida, retorno sin reconocer, normal; suprimida y fuera de servicio por alarma); diagnóstico NAMUR NE 107 y NE 43 (`sensor/diagnostic.rs`, `Command::SetSensorFault` solo en modo prueba, `Plant::diagnosis`; una lectura F o C sale de `readings` y los interbloqueos siguen `Interlock::on_bad_signal`: disparar o ignorar ese sensor); el motor usa la ficha del instrumento (`brew-sim/src/sensors.rs`: exactitud como cota k = 2, resolución, saturación en LRV/URV, T90 como primer orden τ = T90/2,303, fallas, corriente del lazo); en el plano, burbujas ISA-5.1 con su línea según `Sensor::location` (`views/canvas/bubbles.rs`) y símbolos ISO 10628 por clase (`views/canvas/symbols.rs`), con las capas «Instrumentos» y «Símbolos o cajas» en la paleta. Reglas e instrumentos (esquema 11, migración `v10_a_v11`: id `il-NNN` por interbloqueo y permisos nuevos para quien ya tenía «Editar reglas»): sensores en tuberías (`Sensor::pipe` con `PipeMount`, `EditCommand::AddSensorOnPipe`; el tag sale del equipo aguas arriba; quitar una tubería con sensores que algo usa se rechaza en `edit/rules.rs`; el motor lee el fluido que pasa en `brew-sim/src/engine/pipe.rs` con `flow::route`; HERMS trae FT-101, FT-104 y TT-104A en tubería); alarmas editables (`EditCommand::SetAlarms`, validación por campo en `sensor/alarm_check.rs`, `Alarm` con motivo y usuario del modo, mensaje y acción, permiso `EditAlarms`); interbloqueos completos (`interlock/`: id, Y/O, acción bloquear o avisar, ruta segura disparar/ignorar/mantener, retardo, enclavamiento, bypass con motivo y duración; en marcha en `plant/interlocks.rs`, órdenes en `plant/interlocks/command.rs`, `EditCommand::{SetInterlock, RemoveInterlock}`, `Command::Interlock`, permiso `BypassInterlocks`, eventos `SafetyEvent`); calibración con registro (`Command::Calibrate`, `plant/calibrate.rs`); quién usa un sensor en `project/usage.rs`. En la app: pestañas «Alarmas de <tag>», interbloqueo con vista previa en vivo y «Sensor <tag>» (`views/rules/`, estado en `app/{alarm_edit,interlock_edit,rules_form}.rs`), sección «Interbloqueos» en la barra de actividad (`views/interlocks.rs`), inspector de tubería (`views/inspector/pipe.rs`, se elige con el punto en la mitad de la tubería), burbujas sobre la tubería (doble clic abre la pestaña del sensor) y la vista «Estado de instrumentos» del panel inferior (`views/dock/instruments.rs`). Pendiente: alarmas de diagnóstico configurables (hoy las fija NE 107) y la banda muerta sombreada en la tendencia (hoy es una línea). Pendiente de la plataforma (segunda ronda): usar en la lógica la temperatura ambiente, el formato y la política de lote, la inspección y los valores por defecto de alertas; etapas configurables en lugar de E0–E9, varios almacenes con ubicaciones y reglas de lote y clases de material por datos. Sigue la fase 2 (envasado) cuando se pida.

## Proyecto

Aplicación de escritorio en Rust (GPUI + Ely GPUI Components) para diseñar, simular y operar una planta cervecera casera. **No hay hardware**: todo se ejecuta en modo prueba. El modo real existe solo como interfaz.

- Idioma de la interfaz, los mensajes de bitácora y la documentación: **español**. Identificadores de código en inglés.
- Fase actual: ver la hoja de ruta en `README.md` §7. No implementes nada fuera de la fase en curso sin que se pida.
- **El envasado está fuera de la fase 1.** No lo simules. Respeta el punto de extensión `ProcessModule` y la etapa `E8 Listo para envasado`. Para conectarlo en la fase 2: un módulo nuevo que implemente `ProcessModule` (etapa E8, equipos de envasado y sus consumos), registrado en `MODULES` de `module.rs`; sus materiales (botella, tapa, etiqueta) ya están en el catálogo de la plantilla y se consumen por el mismo flujo de reservas y movimientos.

## Estructura

| Crate | Responsabilidad | Puede depender de |
|---|---|---|
| `brew-core` | Dominio: equipos, sensores, reglas, interbloqueos, etapas, alertas, materiales, roles, comandos y eventos | `serde`, `thiserror`, `jiff` |
| `brew-sim` | Motor de simulación determinista | `brew-core`, `rand_chacha` |
| `brew-io` | `trait SignalSource` / `ActuatorSink`; drivers `Sim` y `Real` (vacío) | `brew-core`, `brew-sim` |
| `brew-store` | Persistencia de proyectos, bitácoras y movimientos; migraciones de esquema | `brew-core`, `serde_json` |
| `brew-db` | Espacio de trabajo en SQLite: proyectos, plantillas y bitácora de solo agregar | `brew-core`, `brew-store`, `serde`, `serde_json`, `rusqlite` |
| `brew-app` | Interfaz GPUI con Ely | todos los anteriores, `gpui`, `ely-gpui-component` |

**Regla dura:** `brew-core`, `brew-sim`, `brew-io`, `brew-store` y `brew-db` **no** dependen de `gpui` ni de Ely. Solo `brew-db` usa SQLite.

## Arquitectura de archivos

- **Un módulo por responsabilidad.** Un tipo del dominio y sus reglas viven en su propio archivo (`project.rs`, `command.rs`, `log.rs`…). Cuando un concepto crece, pasa a carpeta con `mod.rs` y submódulos (`equipment/{mod.rs,kind.rs,state.rs}`, `sensor/{mod.rs,kind.rs,thresholds.rs}`).
- **`lib.rs` y `main.rs` solo declaran y reexportan.** `lib.rs` lleva `mod` y `pub use`; `main.rs` solo arranca la aplicación. Nada de lógica ahí.
- **Límite orientativo: unas 300 líneas por archivo**, pruebas incluidas. Si un archivo lo pasa, divídelo por responsabilidad, no por tamaño.
- **Vistas de GPUI separadas por componente**: `brew-app/src/views/<componente>.rs`; `app.rs` solo compone; `theme.rs` fija el significado de los colores.
- **Pruebas junto a su módulo** (`#[cfg(test)] mod tests`). Las que cruzan módulos o leen archivos del repositorio van en `tests/` del crate. Los fixtures compartidos del dominio están en `brew-core/src/test_support.rs`.
- **Errores**: un `error.rs` por crate cuando el crate tiene su propio tipo de error.

## Refactorizaciones

- **No se quita información ni funcionalidad existente** al reordenar la interfaz o el código, salvo que el usuario lo pida. Si algo cambia de lugar o de forma (un botón pasa a icono, un texto a tooltip), debe seguir estando.
- Antes de empezar, haz una lista de comprobación de lo que muestra y permite cada vista que tocas (datos, botones, avisos, atajos). Al terminar, recórrela contra la app y contra `git diff` del último commit, y restaura lo que falte.

## Commits

Los commits los hace el usuario. El agente deja los cambios sin confirmar, informa qué cambió y sugiere un mensaje de commit. No hagas `commit`, `push` ni reescribas la historia salvo que el usuario lo pida en ese momento.

## Reglas de dominio

- **Comandos y eventos.** Toda acción del usuario es un `Command`. `brew-core` lo valida contra permisos, interbloqueos y estado, y lo acepta o rechaza con motivo. Todo cambio de estado emite un `Event` con `source_id`, `user_id`, marca de tiempo de simulación y de reloj, y severidad.
- **Las bitácoras se derivan de los eventos.** La bitácora de un elemento es la general filtrada por `source_id`. Nunca escribas en una bitácora por fuera del flujo de eventos.
- **Permisos en el dominio, no en la interfaz.** La interfaz solo oculta o deshabilita botones. La autoridad es `brew-core`. Cada `Command` pide un `Permission` (`auth/required.rs`); un proyecto sin usuarios no restringe nada (fixtures y archivos viejos). El equipo con `requires_authorization` queda `Pending` con una solicitud si quien lo enciende no puede autorizarlo.
- **Unidades del SI** en el dominio (°C, L, kg, Pa, mm, s). El canvas guarda posiciones y medidas en **mm**.
- **Simulación determinista**: paso fijo (`dt` configurable, 1 s por defecto), semilla explícita y sin `Instant::now()` dentro del motor.
- **Movimientos de material inmutables.** Una corrección es un ajuste nuevo con motivo, nunca una edición del movimiento original. Consumo FEFO por lote interno. Las existencias se calculan de los movimientos (`materials/stock.rs`); no guardes saldos. El inventario viaja dentro del documento del proyecto (en la base y en el `.brew.json`), no en un archivo aparte.
- **Alertas**: severidad `Info | Warning | Critical`, estado `Active | Acknowledged | Resolved`. Una `Critical` dispara los interbloqueos que dependen de ella.
- **Etapas**: E0 a E9 según `README.md` §3. Cada etapa declara sus condiciones de entrada y salida. Forzar una etapa requiere permiso y deja un evento.
- **Secuencias en cadena**: pasos con condición de avance, tiempo máximo y acción si fallan. Se guardan dentro del proyecto.

## Dependencias

- Las revisiones de `ely-gpui-component` (`a8565ad5…`) y de `gpui-pre` (`574a5d65…`) están **fijadas a propósito**. La rama principal de Ely ya usa `gpui 0.3.0` y no es compatible con `gpui-pre 0.3.16`. No las actualices sin una ADR en `docs/adr/` y una compilación verde.
- Si la compilación falla en `ely-documents`, Ely parcha `pulldown-cmark` con una copia propia que no se hereda: replica ese `[patch]` apuntando a la misma revisión de Ely.
- Rust ≥ 1.100 (`rustup update stable`). En Windows hace falta MSVC y el SDK de Windows; en Linux, los paquetes de desarrollo de Wayland, X11, xkbcommon, fontconfig y Vulkan.
- Antes de agregar una dependencia nueva, revisa si Ely o `ely-core` ya la trae.

## Interfaz (Ely)

- Componentes preferidos: `canvas::InfiniteCanvas` y `NodeGraph` para el plano, `canvas::FlowChart` para las secuencias, `dashboard::AlertList` y `EventStream` para alertas y bitácoras, `charts::RealtimeChart` para los sensores. Consulta <https://elygpui.com> y el código fuente de esa revisión antes de inventar un componente propio.
- Arranque: `ely_gpui_component::init(cx)` con `Assets` como fuente de recursos. Respeta el tema claro y oscuro de Ely.
- El color de estado tiene significado fijo: encendido, apagado, esperando autorización, falla y bloqueado. No lo uses para decorar.

## Archivos de proyecto

- Extensión `.brew.json`, con el campo `"schema"` numérico. Cada cambio de esquema agrega una migración en `brew-store` y una prueba que carga un archivo de la versión anterior.
- Plantilla de referencia: `projects/plantilla-herms.brew.json`.
- **Base del espacio de trabajo**: `%APPDATA%\brew-sim\workspace.db` o la ruta de `BREW_DB`. Sin argumento la app abre la base; con una ruta abre ese `.brew.json` suelto. Un cambio de tablas es una entrada nueva en `brew-db/src/schema.rs` (`MIGRATIONS`) con su prueba.
- **Plantillas**: las de fábrica son los `.brew.json` de `projects/` listados en `BUILTIN` (`brew-db/src/templates.rs`); para agregar una, crea el archivo en el esquema actual, agrégalo a `BUILTIN` y a la prueba de siembra. Desde la app, «Guardar el abierto como plantilla» guarda una propia en la base (sin lotes de producción, existencias ni bitácora).

## Comandos

```sh
cargo build --workspace
cargo test --workspace                                 # el dominio se prueba sin ventana
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p brew-app -- projects/plantilla-herms.brew.json

# Una sola prueba o un solo crate (rápido, sin compilar la interfaz)
cargo test -p brew-core                                # solo el dominio
cargo test -p brew-core nombre_de_la_prueba            # filtra por nombre
cargo test -p brew-sim --test <archivo> -- --nocapture   # un archivo de tests/, con salida
```

Prueba primero los crates de dominio con `-p`: `brew-app` arrastra GPUI y Ely, y su compilación es mucho más lenta.

## Pruebas

- Cada regla, interbloqueo, transición de etapa y movimiento de material tiene una prueba en `brew-core`.
- Las simulaciones se prueban con escenarios de semilla fija (por ejemplo, "lote completo sin fallas" o "falla de bomba en E3") y verifican los eventos emitidos.
- La trazabilidad se prueba en los dos sentidos: de lote de cerveza a lotes de proveedor, y al revés.

## Lo que no se debe hacer

- No simular el envasado en la fase 1.
- No escribir drivers de hardware reales sin hardware y sin que se pida.
- No mezclar lógica de dominio en las vistas de GPUI.
- No usar `unwrap()` ni `expect()` en el dominio: devuelve errores tipados.
- No presentar el modo real como seguro para operar: el paro físico y las protecciones eléctricas son obligatorios.
