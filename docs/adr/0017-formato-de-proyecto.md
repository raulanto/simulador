# ADR 0017: el proyecto guardado por partes

- Estado: **aceptada** (2026-12-23; rau eligió «En la base, una parte por módulo»)
- Depende de: ADR 0016 (módulos), base del espacio de trabajo (`brew-db`)

## Contexto: cómo se guardaba

- **La fuente de verdad es la base**, no el `.brew.json`. Hasta la versión 6 de la base, `brew-db` guardaba cada proyecto como un documento JSON entero en `projects.document`, dentro de `workspace.db` (SQLite). Al guardar proyectaba además tablas propias: almacenes, lotes, movimientos, lotes de producción, roles y usuarios.
- **El `.brew.json` suelto** sirve para abrir un archivo con `cargo run -- ruta`, para importar y exportar, y para las plantillas de fábrica.
- **Migraciones**: 28 pasos `vN_a_vN+1` sobre el documento entero, cada uno con su prueba.
- **Tamaño**: HERMS pesa 125 KB con sangría y unos 70 KB compacto. Las partes más grandes son equipos, secuencias, inventario y tuberías, de unos 10 KB cada una. El historial y la bitácora ya vivían en tablas aparte.

## Opciones evaluadas

| Criterio | A. Paquete `Nombre.brewproj/` como formato principal | B. Un SQLite por proyecto | C. La base con el documento entero, paquete para intercambio | **D. La base con una fila por parte, paquete para intercambio** |
|---|---|---|---|---|
| Diffs en git | Buenos | Malos (binario) | Buenos en lo exportado | Buenos en lo exportado |
| Corrupción | Puede quedar a medias entre archivos; necesita un diario | Muy baja | Muy baja (transacción) | Muy baja: todas las partes en una transacción |
| Sincronizar en OneDrive | Conflictos por archivo | Archivo bloqueado | Igual que hoy | Igual que hoy |
| Escribir lo que cambió | Sí | Sí | No (todo el documento) | **Sí**: solo las filas cuyo contenido cambió |
| Simplicidad | Una segunda forma de guardar | Duplica `workspace.db` | La más simple | Una tabla y partir y unir; las migraciones no cambian |

## Decisión: D

1. **Partir y unir** (`brew_store::package::{split, join, PARTS}`):
   - Cada campo de primer nivel del proyecto pertenece a una sola parte, que corresponde a un módulo del registro. Las partes son `plano`, `catalogo`, `instrumentacion`, `proceso`, `materiales`, `usuarios`, `configuracion`, `electrico`, `experimentos`, `formulas`, `costos`, `manufactura`, `envasado`, `inventario` y `logistica`.
   - El manifiesto lleva el esquema, el nombre, el modo y los módulos.
   - Si se agrega un campo sin parte, `split` falla y una prueba lo detecta. Así no se pierde en silencio.
   - Unir da el mismo documento, y las migraciones de siempre corren sobre el documento ya unido.
2. **Base, versión 7**: la tabla `project_parts` guarda proyecto, parte, contenido, revisión y fecha. `Workspace::save` escribe con `ON CONFLICT … WHERE content <> excluded.content`, así que una parte igual no se reescribe ni sube de revisión. Todo va en la transacción del guardado, con las tablas propias y el historial.
3. **Abrir**: se unen las partes, se migra y se valida. Un proyecto sin partes se lee de `projects.document`.
4. **Migración de una base anterior**:
   - Antes de tocar nada se hace una copia con `VACUUM INTO`, que SQLite deja consistente aunque haya datos en el WAL. Queda junto a la base, como `workspace-respaldo-v6-AAAAMMDD-HHMMSS.db`, y la app avisa la ruta al arrancar.
   - En una sola transacción se crea la tabla y se parte cada proyecto. Después se comprueba que lo unido es idéntico, como documento y como `Project`. Si un proyecto no vuelve igual, se revierte todo y la base queda en la versión 6.
   - Un proyecto que antes de la migración ya no abría se deja como estaba.
   - `projects.document` se conserva como estaba, de respaldo, hasta una versión posterior. Los proyectos nuevos lo dejan vacío.
5. **Paquete `.brewproj`, solo para intercambio** (`brew_store::package::{export, import}`):
   - Lleva `manifest.json` (formato, esquema, versión de la app, id, nombre, modo, módulos y lista de partes), un archivo por parte con sangría y llaves en orden, y `assets/`.
   - Se escribe en una carpeta temporal y se pone en su lugar con un renombrado; los `assets/` de un paquete anterior se conservan.
   - Nunca borra una carpeta que no sea un paquete.
   - Un paquete incompleto o dañado se rechaza con un motivo que nombra el archivo.
   - El `.zip` no se hizo: pide una dependencia nueva.
6. `.brew.json`, las plantillas (siguen como documento en `templates`), duplicar, exportar e importar siguen igual.

## Medida (HERMS, `cargo test -p brew-db --release --test medida -- --ignored --nocapture`)

| Operación | Antes | Ahora |
|---|---|---|
| Guardar | 0,7 ms (solo serializar y escribir el documento) | 3,2 ms (con la proyección a las tablas propias y al historial, que el guardado de antes también hacía) |
| Abrir | 2,0 ms | 1,8 ms |

Las dos cifras quedan muy por debajo del guardado cada 2 s de la app.

## Consecuencias

- Un cambio en costos reescribe una fila de pocos KB, no el proyecto entero, y cada parte lleva su revisión.
- Lo que lee el documento entero (`load`, resumen de la lista, plantillas, exportar) pasa por unir.
- Exportar e importar el paquete están en el inicio (menú de cada proyecto y barra) y en el panel Proyecto; importar siempre crea un proyecto nuevo.
- Queda pendiente para una versión posterior: quitar `projects.document` y el `.zip` del paquete (con una ADR por la dependencia).
