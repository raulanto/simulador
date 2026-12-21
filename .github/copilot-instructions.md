# Instrucciones para Copilot

## Contexto del proyecto

Lee `README.md` para el alcance vigente y `CLAUDE.md` para las convenciones detalladas del repositorio. La interfaz, los mensajes al usuario y la documentación se escriben en español; los identificadores de Rust, en inglés. No implementes fases futuras sin que se solicite.

## Comandos

Ejecuta desde la raíz del workspace:

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p brew-app -- projects/plantilla-herms.brew.json
```

Para validar cambios más acotados, prueba primero el crate afectado:

```sh
cargo test -p brew-core
cargo test -p brew-core nombre_de_la_prueba
cargo test -p brew-io --test escenarios nombre_de_la_prueba -- --exact --nocapture
```

La app arranca desde el espacio de trabajo si se ejecuta sin una ruta; con una ruta abre ese archivo `.brew.json`. La compilación de `brew-app` incluye GPUI y Ely, por lo que las pruebas de dominio suelen ser más rápidas.

## Arquitectura

- `brew-core` es el dominio independiente de la interfaz: proyecto, comandos, validación, permisos, eventos, etapas, reglas, materiales y bitácora.
- `brew-sim` calcula el proceso de forma determinista; depende del dominio, no de la interfaz.
- `brew-io` adapta las fuentes de señales y actuadores al motor de simulación. El driver real es solo una interfaz vacía; no agregues control de hardware sin solicitud explícita.
- `brew-store` serializa y migra documentos `.brew.json`. `brew-db` gestiona el espacio de trabajo SQLite, proyectos, plantillas y eventos, usando `brew-store` para los documentos.
- `brew-app` compone la interfaz GPUI/Ely y conecta las acciones de las vistas con el dominio. Mantén las vistas en componentes y no traslades reglas de negocio a ellas.

En ejecución, las acciones de usuario llegan como `Command` a `Plant::execute`, donde se verifican permisos y reglas; los rechazos también se registran. Los cambios emiten eventos que alimentan bitácoras, KPIs y persistencia. El paso de planta evalúa lecturas, alarmas, interbloqueos, secuencias y etapas. Conserva este flujo en lugar de modificar el estado desde una vista o escribir directamente en una bitácora.

## Convenciones propias

- Divide el dominio por responsabilidad y mantén `lib.rs` como declaración y reexportación. Cuando un concepto crezca, usa un módulo con submódulos; procura que los archivos no superen aproximadamente 300 líneas.
- Toda acción que cambie el dominio debe seguir el patrón `Command` → validación en `brew-core` → evento. Los permisos se hacen cumplir en el dominio, aunque la interfaz oculte o deshabilite acciones. Devuelve errores tipados; no uses `unwrap()` ni `expect()` en el dominio.
- Las bitácoras se derivan de eventos. Los movimientos de inventario son inmutables: correcciones y mermas se registran como movimientos nuevos con motivo.
- Conserva unidades SI en el dominio y milímetros para posiciones y medidas del canvas; convierte unidades de visualización en la interfaz.
- Mantén la simulación reproducible: paso fijo, semilla explícita y sin reloj de pared dentro del motor. Usa escenarios con semilla fija para probar comportamientos de simulación.
- Al cambiar el esquema de `.brew.json`, incrementa la versión y agrega una migración y una prueba de compatibilidad en `brew-store`. Los cambios de tablas SQLite requieren una migración independiente en `brew-db`.
- Los componentes de proceso implementan `ProcessModule` y se registran en `MODULES`. El envasado corresponde a una fase futura; no simules E8 ni amplíes el alcance sin petición.
- Las revisiones fijadas de Ely y `gpui-pre` son intencionales. No las actualices sin una ADR y una compilación completa satisfactoria.
