# Instrucciones para Copilot

Consulta `README.md` para el alcance y la hoja de ruta, y `CLAUDE.md` para el estado y las convenciones detalladas del repositorio. Antes de ampliar funcionalidades, confirma el alcance pedido y contrástalo con la implementación actual. Las decisiones de arquitectura están en `docs/adr/`.

## Comandos

Ejecuta desde la raíz del workspace:

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p brew-app -- projects/plantilla-herms.brew.json
```

Para iterar más rápido, prueba primero el crate afectado, sin compilar la interfaz:

```sh
cargo test -p brew-core
cargo test -p brew-core <filtro_de_prueba>
cargo test -p brew-sim --test <archivo> -- --nocapture
```

`brew-app` depende de GPUI y Ely y tarda más en compilar. El proyecto requiere Rust 1.100 o posterior y las dependencias nativas de la plataforma indicadas en `README.md`. Las revisiones de Ely y `gpui-pre` en `Cargo.toml` están fijadas por compatibilidad; no las actualices sin una ADR y una compilación correcta.

## Arquitectura

Es un workspace Rust con límites de dependencia intencionales:

- `brew-core`: dominio y reglas; comandos, eventos, equipos, sensores, etapas, permisos, materiales y secuencias.
- `brew-sim`: motor determinista, dependiente de `brew-core`.
- `brew-io`: interfaces de señales y actuadores, y drivers Sim/Real; conecta el motor con el dominio.
- `brew-store`: documentos `.brew.json`, bitácoras y migraciones de esquema.
- `brew-db`: espacio de trabajo SQLite, proyectos, plantillas y eventos persistidos.
- `brew-app`: interfaz de escritorio GPUI/Ely que presenta el dominio y envía comandos.

Flujo central: el driver entrega lecturas; `brew-core` avanza `Plant::tick`, valida reglas e interbloqueos y produce eventos; la interfaz y las bitácoras/KPIs consumen esos eventos. La persistencia guarda el documento del proyecto y el historial correspondiente. Mantén `brew-core`, `brew-sim`, `brew-io`, `brew-store` y `brew-db` libres de dependencias de GPUI/Ely; solo `brew-db` usa SQLite.

## Convenciones del dominio

- Toda acción de usuario pasa por un `Command` validado en `brew-core`. Los permisos se hacen cumplir en el dominio, no solo ocultando o deshabilitando controles de la interfaz.
- Los eventos son la fuente de las bitácoras; la bitácora de un elemento se deriva filtrando por `source_id`. No escribas bitácoras por un camino paralelo.
- Usa unidades SI en el dominio (incluidos mm para el plano). La simulación usa paso fijo y semilla explícita; no introduzcas tiempo de reloj no determinista en el motor.
- Los movimientos de inventario son inmutables: correcciones mediante nuevos ajustes con motivo. Calcula existencias desde los movimientos; aplica FEFO donde corresponda.
- Los proyectos `.brew.json` tienen un campo `schema`. Cada versión nueva requiere migración y prueba de carga desde una versión anterior. Las migraciones SQLite son independientes, en `brew-db` (`PRAGMA user_version`).
- El almacén y los proyectos viven en el documento del proyecto; SQLite es responsabilidad exclusiva de `brew-db`. Las plantillas integradas se registran en `brew-db/src/templates.rs` y se prueban en la siembra.
- Mantén la interfaz, los mensajes y la documentación en español; los identificadores de código van en inglés. Divide módulos por responsabilidad y vistas de GPUI por componente.
- Fase 1 no simula envasado ni implementa drivers reales de hardware. Respeta `ProcessModule` y los puntos de extensión existentes; no presentes el modo real como seguro para operar.
