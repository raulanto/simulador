# ADR 0001 · Plataforma genérica de simulación y base de datos SQLite

Estado: aceptada (ronda 1 en curso) · 2026-12-18

## Contexto

El simulador nació para una cervecería HERMS y hoy tiene fijo en el código:

| Qué | Dónde | Fijo para cervecería |
|---|---|---|
| Tipos de equipo | `equipment/kind.rs` (`EquipmentKind`) | Olla, Fermentador, Tanque de madurado, Difusor… |
| Catálogo del plano | `layout/catalog.rs` (`CATALOG`, 10 entradas) | Prefijos, tamaños, potencias y puertos |
| Tipos de sensor | `sensor/kind.rs` (`SensorKind`) | Temperatura, nivel, presión, flujo y densidad (genéricos) |
| Etapas | `stage.rs` (`Stage` E0–E9) | Macerado, hervor, fermentación… |
| Clases de material | `materials/mod.rs` (`MaterialKind`) | Malta, lúpulo, levadura, CO₂… |
| Recetas y lotes | `production/` | Receta de cerveza por etapa |
| Módulo de proceso | `module.rs` (`Brewing`) | Consumo por etapa cervecera |
| Persistencia | `brew-store` | Un `.brew.json` por proyecto, sin biblioteca |

El usuario pide que sirva para otros tipos de planta, con almacén, catálogo, lotes y usuarios propios
de cada proyecto, plantillas para empezar de cero y una base de datos donde vivan los proyectos.

## Decisión

1. **Base de datos SQLite local** en un crate nuevo, `brew-db`, con `rusqlite` y la feature `bundled`
   (compila SQLite, no hay nada que instalar en Windows). Una base por espacio de trabajo:
   `%APPDATA%\brew-sim\workspace.db`, o la ruta de la variable `BREW_DB`. Las migraciones de la
   base son propias (`PRAGMA user_version` + lista de SQL), como las de `brew-store`.
2. **El `.brew.json` sigue siendo el formato de importar y exportar.** La base guarda cada proyecto
   como su documento (el mismo JSON, en una transacción) y por eso todas las versiones de esquema
   siguen cargando por las migraciones de `brew-store`. Los eventos van además a una tabla propia,
   solo de agregar (un disparador rechaza `UPDATE`), con índices por `source_id`, tiempo y severidad.
3. **Catálogo de componentes por proyecto, definido por datos** (`catalog/`): nombre, categoría,
   prefijo de etiqueta, tamaño en mm, potencia, puertos y **modelo de simulación**. El modelo es el
   `EquipmentKind` de siempre (tanque, bomba, resistencia, intercambiador, válvula…): el motor
   elige su física por el modelo y nunca por la etiqueta. Un tipo nuevo («Tanque de cloración») es
   un dato que apunta a un modelo existente. Esquema 7 con migración `v6_a_v7`, que llena el
   catálogo con los diez tipos de hoy y liga cada equipo a su tipo.
4. **Plantillas en la base**: «Proyecto vacío», «Cervecería casera HERMS (base)» (la plantilla de
   siempre, completa) y «Planta de agua simple» (catálogo distinto, que simula). Cualquier proyecto
   se puede guardar como plantilla. Al primer arranque con la base vacía se cargan las plantillas y
   se crea la cervecería como proyecto.

## Consecuencias

- `brew-core` sigue sin `gpui`, sin Ely y sin SQLite; solo `brew-db` depende de `rusqlite`.
- Atajo de la ronda 1: lotes, movimientos, recetas y usuarios viven dentro del documento del
  proyecto en la base, no en tablas normalizadas. Basta para guardar sin datos a medias y para
  importar y exportar; se normalizan cuando haga falta consultarlos fuera del proyecto.
- Quedan para rondas siguientes: etapas configurables en lugar de E0–E9, varios almacenes con
  ubicaciones y capacidad, reglas de lote (numeración, caducidad, FEFO o FIFO por almacén) y clases
  de material definidas por datos, y el asistente de «Nuevo proyecto» por pasos.
