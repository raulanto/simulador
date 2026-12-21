# ADR 0005: plataforma, segunda ronda

- Estado: aceptada
- Fecha: 2026-12-21
- Esquema de proyecto: 14 (migración `v13_a_v14`)
- Base del espacio de trabajo: versión 3

## Contexto

La primera ronda de la plataforma genérica (ADR 0001) dejó cinco cosas fijas de la cervecería o solo guardadas:

- etapas E0–E9 en el código;
- un almacén único con ubicación de texto libre;
- formato de lote y política FIFO/FEFO guardados pero no aplicados;
- clases de material como enum;
- usuarios, lotes y movimientos solo dentro del documento del proyecto.

## Decisión

### 1. Etapas configurables

- `Stage` pasa a ser un id estable (`Stage(u16)`). El orden y los datos viven en `Project::stage_defs` (`StageDef`), que lleva:
  - código, nombre, descripción y color;
  - `can_force`;
  - la secuencia que arranca al entrar.
- Las condiciones siguen en `Project::stages` (`StageRule`) y se identifican por id. Por eso reordenar no toca ninguna referencia.
- Los archivos viejos que guardaban la etapa por nombre (`"E2Mashing"`) se leen igual (`RawStage`).
- `EditCommand::SetStages` reemplaza la lista entera, con deshacer. Rechaza:
  - una lista vacía;
  - ids o códigos repetidos;
  - una regla huérfana;
  - una etapa que una receta usa;
  - quitar la etapa actual (`plant/editing.rs`).
- La franja, la consola, los lotes, la bitácora y los KPI usan los nombres del proyecto:
  - un lote se crea en la primera etapa y se cierra en la última;
  - forzar respeta `can_force` (`Plant::force_stage`).
- Plantillas:
  - HERMS: E0–E9 idénticas;
  - agua: A0–A3, y A1 arranca «Llenar y clorar»;
  - vacía: P0.
- El envasado de la fase 2 será una etapa más.

### 2. Almacenes y ubicaciones

- Estructuras:
  - `Inventory::warehouses`: `Warehouse` con código, nombre y tipo (materia prima, en proceso, producto terminado o cuarentena).
  - `Location` en jerarquía (`parent`), con capacidad y rango de temperatura opcionales.
- Un lote está entero en una ubicación:
  - la de su recepción (`Lot::location`, el id);
  - o la del último `MovementKind::Transfer` (`Movement::to`).
- `Inventory::location_of` lo calcula de los movimientos; no se guarda un saldo por ubicación.
- Lo que está en un almacén de cuarentena no está disponible.
- Un lote rechazado va solo a la primera ubicación de cuarentena y no puede salir de ahí.
- Una ubicación con lotes o traspasos no se quita.
- Migración: «Almacén principal», con «Recepción» y una ubicación por cada texto que ya usaban los lotes y los pasos de secuencia. El id de cada ubicación es ese texto, así los lotes no cambian.
- Un proyecto sin almacenes sigue aceptando texto libre.

### 3. Reglas de lote

- El código del lote interno sale de `Store::lot_format`, con las marcas `{prefijo}`, `{n}`, `{fecha}`, `{aammdd}`, `{material}` y `{almacen}` (`settings/lot.rs`). La configuración rechaza marcas desconocidas.
- Lote del proveedor: de 1 a 40 caracteres, letras, números, espacio y `- _ / .`.
- `Inventory::pick` aplica FEFO o FIFO según `Project::pick_policy`, que usa la clase del material o, si no tiene, la del proyecto.
- Sin inspección obligatoria (ni del proyecto ni de la clase), lo recibido entra aprobado.
- Una alarma nueva toma la banda muerta y el retardo de `Settings::alerts`.
- El motor usa `Settings::simulation.ambient_c` en lugar de 18 °C fijos (`Simulation::ambient_c`).

### 4. Clases de material como datos

- `Inventory::classes` (`MaterialClass`) define:
  - código, nombre y unidad base;
  - `model` (el `MaterialKind` que entienden el motor y los KPI);
  - si pide lote del proveedor (si no, «S/L») y si pide caducidad;
  - política propia e inspección obligatoria;
  - almacén por defecto;
  - rango de temperatura y otras condiciones.
- `Material::class` apunta a una clase, que debe tener su misma unidad y modelo.
- La ubicación de una recepción o de un traspaso debe caber en el rango de la clase. Solo se compara lo que las dos dicen.
- Migración: las nueve clases fijas pasan a datos con las reglas de antes, que dan el mismo resultado.

### 5. Tablas propias en la base

- La versión 3 de la base agrega las tablas `warehouses`, `locations`, `lots`, `movements`, `batches`, `roles` y `users`.
- **Fuente de verdad: el documento del proyecto.** Las tablas son una proyección que `brew-db/src/tables.rs` rehace en la misma transacción que guarda el documento (`save`, `create`).
- Los movimientos solo se agregan (`INSERT OR IGNORE` por `seq`). Unos disparadores impiden editarlos o borrarlos mientras el proyecto exista.
- Al abrir una base de la versión 2, se llenan las tablas de todos los proyectos.
- El `.brew.json` sigue llevando todo: se exporta e importa igual y al importar se proyecta.
- No hay contraseñas: el dominio no las tiene y no se inventa autenticación.

## Consecuencias

- Las tablas sirven para consultar con SQL (existencias por ubicación, movimientos por lote) sin abrir el documento. Escribir en ellas por fuera no cambia el proyecto.
- Las plantillas guardadas («Guardar como plantilla») y el asistente conservan clases y almacenes, sin lotes ni movimientos (`Inventory::catalog_only`).
- La cervecería da los mismos resultados:
  - el formato por defecto sigue dando `L-0001`;
  - la política es FEFO;
  - el ambiente sigue a 18 °C.

## Pendiente

- Traspasos parciales (hoy se mueve el lote entero).
- Capacidad con conversión de unidades.
- Editor visual de las condiciones de cada etapa (hoy se ven y se conservan).
- La densidad original se sigue tomando al entrar a la etapa con id 6.
