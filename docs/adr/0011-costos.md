# ADR 0011: costos de producción

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 22 (migración `v21_a_v22`: da «Ver y editar costos» a quien editaba reglas)
- Plan: fase E de `docs/plan-estadisticas-y-costos.md`

## Contexto

Las estadísticas (ADR 0008), los experimentos (ADR 0007) y las fórmulas (ADR 0010) dicen cuánto tiempo, energía y material usa la planta, pero no cuánto cuesta. Para decidir cambios hace falta el costo por lote y por litro, su desglose y el retorno de una inversión.

## Decisión

### 1. Modelo por proyecto (`brew-core/src/cost/`, `Project::costs`)

- `CostSettings`: moneda (MXN por defecto, símbolo y decimales; formato es-MX `$1,234.56 MXN`), tarifas de recurso al estilo Arena (ocupado por hora, ocioso por hora y por uso; una por defecto y las propias de cada equipo o paso «Proceso»), mano de obra por turno o rol (operadores, costo por hora y recargo %), energía (por kWh; opcional por horario punta, intermedia y base con horas del día y hora de inicio de la simulación; cargo por demanda por kW al mes), agua y servicios (precio por unidad, cantidad por lote y por hora), indirectos fijos (monto por hora, día, mes o año prorrateado por tiempo), costo estándar por material, merma %, costo por hora de espera y de entidad, y una nota visible.
- Cada tarifa es `Rate`: un número o una fórmula de la fase D (en el archivo, número o texto). Una tarifa que falla al evaluarse vale cero y aparece en `problems` del reporte; una que no se lee no se guarda.
- Precio del lote: `InventoryCommand::Receive::unit_cost` lo guarda en `Lot::unit_cost`. El consumo FIFO o FEFO ya elige el lote, así que el material se valoriza con el precio del lote que salió; sin precio, el costo estándar.
- `EditCommand::SetCosts` (bloque entero, `Edit::Costs` con deshacer, evento `CostsChanged`, permiso nuevo `EditCosts` «Ver y editar costos»). No espera a que pare la secuencia.

### 2. Cálculo

- `run_cost(plant)`: la corrida desde el arranque o el último reinicio de estadísticas. Materiales y mermas registradas por los movimientos de ese tiempo; energía por periodo de `PlantStats::energy_wh` (potencia de los equipos encendidos, sin reiniciar el reloj del día) y la demanda máxima `peak_w` prorrateada a 730 h al mes; recursos con la utilización del reporte de estadísticas (`rec/<id>/uso`, arranques o veces usado); espera y tiempo de entidades con el reporte de entidades, repartido en VA y NVA por la clase de tiempo de la fase B.
- `batch_cost(plant, lote)`: consumos del lote, energía de su KPI (repartida por periodo como la de la corrida), mano de obra, servicios e indirectos por su duración, y recursos por `Kpis::on_time` (nuevo: tiempo encendido y arranques por equipo en el lote).
- `CostReport`: líneas por concepto (materiales, merma, energía, mano de obra, recursos ocupados, ociosos y por uso, servicios, indirectos, espera, tiempo de entidades) con su detalle «cantidad × precio»; total, por litro (litros medidos o esperados; por botella cuando exista envasado), ociosidad %, VA y NVA.
- `Roi::new(inversión, costo A, costo B, lotes por mes)`: ahorro por lote y por mes, recuperación en meses y lotes, ROI a un año.

### 3. Integración

- Fórmulas: `COSTO([concepto]; [lote])`, `COSTO_LITRO([lote])` y `TARIFA(nombre)`. Una tarifa no puede usar `COSTO` (#CICLO!) y `TARIFA` dentro de `TARIFA` tiene un tope.
- Experimentos: «+ Costo» agrega variables `COSTO(…)` con su IC 95 %.
- Historial: al cerrar una corrida, el reporte guarda también las filas «Costos» (`costo/total`, `costo/por_litro`, `costo/<concepto>`…), así se comparan corridas en la pestaña Historial.
- Consola: `costos` y `costos lote B-0001` (o `costos lote`, el abierto o el último).
- Recepción: campo «Precio por unidad»; la línea del lote muestra su precio.

### 4. Interfaz

- Pestaña «Costos» con su icono (abre la pestaña sin panel lateral): resultados en vivo de la corrida o de un lote (tarjetas de total, por litro, ociosidad y VA/NVA; cascada del desglose; tabla por línea; avisos), comparar escenarios (fijar A, B es lo de ahora; inversión y lotes por mes; ahorro, recuperación y ROI; barras A contra B) y tarifas por secciones plegables, editables en el lugar con ayuda.
- La plantilla HERMS trae tarifas de ejemplo (CFE PDBT aproximada, renta, depreciación, costos estándar) con la nota «valores de ejemplo, no verificados».

## Pendiente

- Costo por botella al llegar el envasado (fase 2).
- Energía del lote por periodo exacto (hoy se reparte como la de la corrida).
- Recursos de pasos «Proceso» en el costo de un lote (hoy solo equipos).
- Comparar escenarios desde dos corridas guardadas del historial con ROI (hoy el historial compara las cifras; el ROI usa A fijado contra lo de ahora).

## Consecuencias

- Sin dependencias nuevas; todo se prueba sin ventana (`cost/tests.rs`, `plant/queue_tests.rs` con M/M/1, `brew-store/tests/esquema22.rs`, consola).
- El reporte se recalcula al dibujar la pestaña; con muchas líneas de fórmula puede pesar.
