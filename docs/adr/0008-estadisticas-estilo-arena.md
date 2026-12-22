# ADR 0008: estadísticas estilo Arena

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 19 (migración `v18_a_v19`, sin cambios de datos)
- Plan: fase B de `docs/plan-estadisticas-y-costos.md`

## Contexto

Los experimentos (ADR 0007) resumían sensores, energía y conteos de pasos, pero no lo que un simulador de eventos reporta siempre: tiempo de las entidades en el sistema y en cola, utilización de recursos, largo de colas, trabajo en proceso y niveles de inventario. Sin eso no se puede validar el motor contra la teoría de colas ni comparar escenarios de capacidad.

## Decisión

### 1. Acumuladores (`brew-core/src/stats/`)

- `Tally`: por observación (un valor por entidad), con media y varianza en línea (Welford), mínimo, máximo y n.
- `TimeStat`: persistente en el tiempo, ponderada por cuánto duró cada valor (integración del paso fijo), con mínimo, máximo y último valor.
- Sin dependencias nuevas. Viven solo en memoria: no se guardan en el proyecto.

### 2. Qué se mide

- **Entidades** (`SequenceRun::entity_stats`, por tipo; el tipo es el nombre del Create, «Entidad» sin Create): salidas, salidas por hora, tiempo en el sistema, espera en cola y tiempo por clase (valor agregado, sin valor agregado, transferencia, espera, otro). Además el trabajo en proceso (`wip`).
- **Recursos**: por nodo Process, utilización (en uso promedio entre la capacidad), en uso promedio y veces usado; por equipo (`PlantStats`), parte del tiempo en cada `EquipmentState` y arranques.
- **Colas**: por Process y Batch, espera por entidad y largo promedio y máximo.
- **Procesos**: por paso, entradas, tiempo en el paso sin la cola y espera.
- **Inventario**: nivel disponible de cada material en el tiempo y veces que bajó del punto de reorden.
- Se registra al salir de un paso (`SequenceRun::jump`), al final de cada paso de tiempo (`sample`) y en `Plant::tick` (`PlantStats::observe`).
- `Plant::reset_stats` borra lo medido sin mover las entidades; el ejecutor de experimentos lo llama al terminar el calentamiento. Reiniciar la simulación también lo borra.

### 3. Clase del tiempo y llegadas sorteadas

- `StepParams::value: Option<ValueClass>`; sin elegir, la clase sale del tipo (`ValueClass::default_for`): Process y Preparación agregan valor, Retardo y Batch esperan, captura, documentos, autorización y almacenamiento no agregan valor, lo demás es «otro». La espera por un recurso siempre cuenta como espera.
- `StepParams::interarrival: Option<Distribution>` en el Create: llegadas exponenciales (pueden caer varias en un paso). Sin ella sigue el intervalo fijo.
- Ambos campos son opcionales; por eso la migración no cambia datos.

### 4. Reporte y claves

- `stats::report(plant, secuencia)` arma filas por categoría con una clave estable `categoría/sujeto/medida` (por ejemplo `cola/n2/espera`, `rec/P-101/uso`, `ent/Cliente/lead`). Las filas salen del proyecto, así que existen aunque aún no haya datos.
- Los experimentos eligen una fila como variable (`ResponseKind::Statistic`) y la resumen con su IC 95 % como las demás.

### 5. Validación contra la teoría

- M/M/1 con λ = 1/100 s y μ = 1/60 s, 8 réplicas: Wq, W, Lq, L y la utilización caen en el IC de la teoría con un margen por el paso de 2 s; la ley de Little se cumple por réplica.
- M/D/1 con la misma carga: Wq = 45 s (Pollaczek–Khinchine).
- Servicio fijo: utilización exacta y sin cola.

### 6. Interfaz y consola

- Pestaña «Estadísticas» en vivo (sección propia en la barra de actividad): tarjetas KPI, control segmentado por categoría, tabla con la clave, barras apiladas del estado de cada equipo, tendencia de entidades y cola, tiempo por paso y nivel de inventario.
- En el editor de secuencias, «Tiempo cuenta como» por nodo y llegadas fijas o exponenciales en el Create.
- En experimentos, «+ Estadística».
- Consola: `estadisticas` y `estadisticas recurso TAG` (equipo o nodo).

## Consecuencias

- El paso fijo suma hasta un paso por nodo a cada entidad: con pasos grandes frente a los tiempos de servicio, las esperas salen algo altas. Las pruebas lo toleran explícitamente.
- Los niveles de inventario se recalculan solo cuando cambian movimientos o lotes (las reservas solas no los mueven hasta el siguiente movimiento).
- Pendiente: fuera de turno y mantenimiento (no hay turnos en el modelo), caudal en L/h para planta continua, utilización instantánea en la tendencia y un Gantt por equipo con el tiempo real de cada estado.
