# Plan por fases: réplicas, estadísticas estilo Arena, historial, costos y fórmulas

Borrador para revisar antes de implementar. Ninguna fase está hecha. El orden recomendado está al final.

## Punto de partida (lo que ya hay)

- **Motor y semilla**
  - Motor determinista con paso fijo y semilla explícita (`brew-sim`).
  - Los nodos de secuencia usan distribuciones sembradas: fija, normal, triangular y exponencial (`sequence/params.rs`, `Rng` SplitMix64).
- **Contadores**
  - Por nodo, en `NodeStats`: entradas, segundos con recurso ocupado y suma de `Record`.
  - Por corrida, en `SequenceRun`: tiempo en marcha y entidades.
- **Datos que ya se guardan**
  - KPIs del lote (`kpi/`): tiempo por etapa, rendimiento, eficiencia de macerado, energía y materia prima.
  - Almacén con movimientos inmutables, FIFO/FEFO, almacenes y ubicaciones.
  - Bitácora de solo agregar en SQLite (`brew-db`).
- **Lo que falta para hacer estudios**
  - Correr muchas veces con semillas distintas.
  - Estadísticas de tiempo y de cola.
  - Costos.
  - Un historial de corridas para comparar.
  - Un motor de fórmulas.
- **Interfaz**
  - Ely trae `tables::DataGrid`, una cuadrícula tipo hoja de cálculo que se edita con teclado, copia y pega, y calcula `SUM`, `AVERAGE`, `MIN`, `MAX` y `COUNT`.
  - Ely es solo de la interfaz: el dominio no puede depender de él.

## Fase A: experimentos, réplicas y semillas (hecha, ADR 0007)

- **Qué**
  - `Experiment` en `brew-core/src/experiment/`, con:
    - escenario: el proyecto más los cambios de parámetros;
    - número de réplicas, semilla base, duración o condición de paro y calentamiento (*warm-up*: se descarta lo que pasa antes).
  - La semilla de cada réplica se deriva de la base con SplitMix64. Se puede repetir una réplica sola.
  - Ejecutor sin interfaz que corre la planta a máxima velocidad en **un hilo aparte**. También resuelve el pendiente «simular en un hilo aparte».
  - Avisa de su avance y se puede cancelar.
  - Variables de respuesta que elige el usuario: KPIs, estadísticas de la fase B y fórmulas de la fase D.
  - Resultado por réplica y un resumen con media, desviación, intervalo de confianza del 95 % (t de Student), mínimo y máximo.
- **Pruebas**
  - La misma semilla da el mismo resultado, bit a bit.
  - Semillas distintas dan varianza mayor que cero.
  - El intervalo se reduce con más réplicas.
  - El calentamiento se descarta.
- **Interfaz**
  - Pestaña «Experimentos»: configurar, correr con barra de avance y ver la tabla de réplicas con su resumen.

## Fase B: estadísticas estilo Arena *(hecha, ADR 0008, esquema 19)*

- **Dos tipos de estadística**
  - Por observación (*tally*): un valor por entidad.
  - Persistentes en el tiempo: ponderadas por duración, como el largo de la cola o el uso de un recurso.
- **Tiempos por entidad**
  - Tiempo total en el sistema (*lead time*).
  - Espera en cola.
  - Tiempo de valor agregado, sin valor agregado, de transferencia y de espera, según la clase de cada paso.
- **Utilización por recurso y por equipo**
  - Porcentaje del tiempo ocupado, ocioso, en falla y fuera de turno.
- **Capacidad y volumen**
  - Unidades producidas (*throughput*) por hora y por réplica.
  - Largo promedio y máximo de cada cola.
  - Trabajo en proceso.
- **Dónde**
  - Se amplía `NodeStats`.
  - Un módulo `stats/` con acumuladores (media, varianza en línea, mínimo y máximo) y su reporte por réplica.
- **Pruebas**
  - Una cola M/M/1 con semilla fija da el largo y la espera de la teoría, dentro del intervalo.
  - La utilización de un recurso con servicio fijo es exacta.

## Fase C: historial que se guarda *(hecha, ADR 0009, esquema 20, base versión 5)*

- **Base de datos** (`brew-db`, versión 5): tablas `runs` (experimento, réplica, semilla, versión del proyecto, fecha y duración), `run_stats` (variable, valor e intervalo) y `samples`.
  - `samples` guarda las lecturas de sensores y variables con **reducción de datos** (cada N s, o solo cuando el cambio pasa de una banda).
  - La retención es configurable para que la base no crezca sin límite.
- **Qué permite**
  - Ver corridas pasadas, comparar dos escenarios (diferencia con su intervalo) y exportar a CSV.
  - Gráficas de tendencia de una corrida guardada con `charts`.
- **Reglas**
  - Las corridas son de solo agregar, como la bitácora.
  - Cambiar el proyecto no altera las corridas guardadas: cada una anota con qué versión se hizo.
- **Pruebas**
  - Guardar y leer una corrida.
  - La retención borra solo lo vencido.
  - La migración de la base va con su prueba.

## Fase D: motor de fórmulas y hojas de cálculo

*Hecha (ADR 0010, esquema 21).* La hoja usa una cuadrícula propia y no el `DataGrid` de Ely, que calcula con su propio motor; .xlsx sigue pendiente.

- **Motor en el dominio** (`brew-core/src/formula/`, propio y sin dependencias nuevas, como pide la regla del crate)
  - Analizador y evaluador con errores tipados, sin `unwrap`, y detección de ciclos.
  - Variables con nombre:
    - lecturas de sensores (`TT-101`);
    - KPIs (`rendimiento`);
    - estadísticas (`util("P-101")`, `espera("Q-1")`);
    - parámetros del escenario y celdas de una hoja.
  - Funciones: `SUM`, `AVERAGE`, `MIN`, `MAX`, `COUNT`, `IF`, `AND`, `OR`, `NOT`, `ROUND`, `ABS`, `SQRT`, `EXP`, `LN`, `POW`, `STDEV` y `PERCENTILE`, con unidades del SI.
  - Usos:
    - KPIs propios del proyecto;
    - fórmulas de costo (fase E);
    - variables de respuesta de los experimentos;
    - condiciones de etapa escritas como fórmula (camino al editor visual de condiciones, que está pendiente).
- **Editor**
  - Pestaña «Fórmulas» con lista, nombre, unidad y vista previa en vivo con el valor actual.
  - Error bajo el campo y quién usa cada fórmula, como ya se hace con los sensores.
  - Cada fórmula se guarda en el proyecto con `EditCommand` y deshacer, lo que es un cambio de esquema con su migración.
- **Hojas**
  - Pestaña «Hoja de cálculo» con `DataGrid` de Ely.
  - Columnas de datos (corridas, lotes, lecturas guardadas) y columnas calculadas con el motor del dominio.
- **Si se quiere compatibilidad completa con Excel y archivos .xlsx**
  - Un crate aparte `brew-calc` (con su ADR) con una de estas librerías de Rust:
    - **IronCalc**: motor de hoja de cálculo que lee y escribe .xlsx. Está en desarrollo y su API todavía cambia.
    - **formualizer**: más de 320 funciones de Excel, recálculo incremental y matrices dinámicas.
  - `xlformula_engine` es muy limitada (pocas funciones y trabaja en f32), así que no conviene.
  - Recomiendo empezar con el motor propio y agregar `brew-calc` solo si hace falta importar o exportar .xlsx.
- **Pruebas**
  - Precedencia de operadores, funciones, errores (división entre cero, nombre desconocido, ciclo) y una fórmula sobre datos de una corrida.

## Fase E: costos

*Hecha (ADR 0011, esquema 22).*

- **Tarifas** en la configuración del proyecto:
  - costo por hora de recurso ocupado, ocioso y por uso;
  - mano de obra por turno;
  - energía en $/kWh: la potencia ya sale de la capa eléctrica;
  - agua.
- **Costo de materiales**
  - Precio unitario por lote de proveedor en la recepción.
  - El consumo FIFO o FEFO valoriza el costo real del lote.
- **Resultados**
  - Costo por entidad procesada y por lote de cerveza.
  - Costo de ociosidad.
  - Desglose por concepto.
  - ROI de un cambio: escenario A contra B con la inversión que el usuario indique.
- **Pruebas**
  - El costo de un lote cuadra con los movimientos y la energía.
  - Un recurso ocioso suma solo su costo de ocio.

## Fase F: recursos, turnos, fallas y mantenimiento

*Hecha (ADR 0012, esquema 23).*

- **Recursos**
  - Operadores, herramientas y equipos como recursos con capacidad.
  - Calendario de turnos con capacidad por horario.
- **Fallas y mantenimiento**
  - Fallas por equipo con distribuciones de tiempo entre fallas (MTBF) y tiempo de reparación (MTTR), sembradas.
  - Mantenimiento preventivo por tiempo o por uso.
  - Tiempo muerto registrado con su causa.
- **Indicadores**
  - OEE = disponibilidad × rendimiento × calidad.
  - Tiempo muerto por causa (Pareto).
- **Pruebas**
  - Con MTBF y MTTR fijos, la disponibilidad es la de la teoría.
  - Fuera de turno, el recurso no atiende.

## Fase G: inventario y almacenes

*Hecha (ADR 0014, esquema 25).* Políticas, stock de seguridad, tiempo de entrega como distribución e indicadores; el buffer lleno que bloquea la etapa anterior es el transportador del envasado (ADR 0013). Siguen pendientes la capacidad con unidades y los almacenes intermedios entre etapas.

- **Políticas**
  - Punto de reorden y stock de seguridad.
  - Políticas (s, Q) y (s, S).
  - Tiempo de entrega por proveedor, como distribución.
- **Capacidad**
  - Capacidad de almacenes y ubicaciones con unidades (pendiente de la ronda 2).
  - Almacenes intermedios (*buffers*) entre etapas.
- **Indicadores**
  - Quiebres de stock, nivel de servicio, inventario promedio y costo de mantener inventario.
- **Pruebas**
  - La reposición llega a tiempo.
  - Un buffer lleno bloquea la etapa anterior.

## Fase H: transporte y otros dominios *(hecha, ADR 0015, esquemas 27 y 28)*

> Transporte hecho en el ADR 0015 (esquema 27): red de rutas, montacargas, AGV con batería y bandas; recepción y producto terminado en viaje. Colas de servicio con abandono y renuncia, y plantillas de banco y urgencias, también. El nodo «Transport» de las secuencias y el *picking* (varias cargas en un viaje según la capacidad del vehículo) cierran la fase (esquema 28). Queda arrastrar los nodos de la red en el plano.

- **Transporte de materiales**
  - Bandas transportadoras, montacargas y AGV como recursos de transporte.
  - Distancias tomadas del plano, que ya está en mm.
  - Recepción, *picking* y despacho.
- **Colas de servicio**
  - Abandono y renuncia a la fila (*balk* / *renege*), un módulo nuevo.
  - Plantillas de ejemplo: banco o *call center* y urgencias de un hospital. Sirven para validar las estadísticas contra la teoría, y la plataforma ya es genérica (ADR 0001).
- **Procesos híbridos**
  - El continuo con empaque discreto (embotellado a cajas y pallets) es justo la **fase 2 de envasado**, que sigue esperando a que se pida.

## Orden recomendado

| Orden | Fase | Por qué va ahí |
|---|---|---|
| 1 | A + B | Sin réplicas ni estadísticas no hay nada que medir |
| 2 | C | Los resultados se guardan y se comparan |
| 3 | D | Las fórmulas las usan los costos y los experimentos |
| 4 | E | Costos, con lo anterior ya hecho |
| 5 | F y G | Recursos, fallas e inventario, que mejoran el realismo |
| 6 | H | Transporte y otros dominios |

Cada fase deja:
- sus pruebas en el dominio;
- su migración si cambia el esquema;
- su pestaña en la app;
- el README y `CLAUDE.md` al día.

Ninguna fase toca el envasado.
