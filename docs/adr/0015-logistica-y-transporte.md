# ADR 0015: logística, transporte y colas de servicio (fase H)

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 27 (migración `v26_a_v27` sin cambios de datos)
- Depende de: ADR 0006 (plano en mm), ADR 0008 (estadísticas), ADR 0011 (costos), ADR 0012 (fallas y turnos), ADR 0013 (envasado), ADR 0014 (compras)

## Contexto

Las compras llegaban al almacén y el producto terminado aparecía en su ubicación al instante. La fase H del plan pide bandas, montacargas y AGV como recursos de transporte, distancias tomadas del plano y recepción, *picking* y despacho que tomen tiempo.

## Decisión

### Modelo (`brew-core/src/transport/`, `Project::transport`)

- Red de rutas: `Node` (id, nombre, posición en mm del plano) y `Segment` (de, a, un sentido, un carril, largo a mano o la recta entre nodos). `shortest` es Dijkstra sobre la red, respeta los sentidos.
- `Vehicle`: montacargas o AGV, nodo de salida, velocidad cargado y vacío (m/s), capacidad, tiempos de carga y descarga, costo por hora en servicio y por km, `Battery` opcional (autonomía andando, carga completa, umbral, nodo cargador) y equipo opcional del plano para heredar fallas, mantenimiento y turnos (ADR 0012).
- `Conveyor`: banda de un nodo a otro con largo, velocidad y celda (caben largo ÷ celda cargas; entra otra cuando la anterior avanzó una celda).
- `MoveRule`: qué movimientos viajan. `Receipt` (la orden de compra va del andén al almacén) y `FinishedGoods` (el lote de producto terminado va de la salida de envasado a su ubicación con `InventoryCommand::Transfer`), por vehículo (de un tipo o cualquiera) o por banda.
- `problems` valida ids, velocidades, celdas, rutas y reglas repetidas; `SetTransport` se rechaza con el primer problema.

### Marcha (`plant/transport.rs`, `plant/transport_move.rs`)

- `advance_transport` va después de las compras en `Plant::tick`. Sin vehículos ni bandas no hace nada: **sin red todo sigue instantáneo**, como antes.
- Cada viaje en espera, en orden de pedido, va al vehículo libre más cercano por ruta (del tipo pedido, sin falla y con batería sobre el umbral). Un viaje cuyo vehículo tuvo que ir por la carga cuenta como viaje en vacío.
- El vehículo va vacío al origen, carga, va cargado al destino y descarga. El tiempo que sobra al terminar una fase sigue en la siguiente dentro del mismo paso, así que el tiempo de viaje no depende de `dt`.
- Un segmento de un carril lo ocupa un vehículo a la vez: el otro espera en el nodo hasta que se libera (se guarda la hora exacta de liberación) y eso cuenta como congestión.
- El AGV gasta batería solo andando; al terminar un viaje bajo el umbral va al cargador y no toma viajes hasta llenarse.
- Un vehículo o banda cuyo equipo está en falla, mantenimiento o fuera de turno no se mueve (cuenta «fuera de servicio»).
- Al entregar: `Receipt` recibe la orden por el mismo camino de siempre (`receive_order`), `FinishedGoods` transfiere el lote; si falla, `TransportEvent::Failed` con el motivo.
- `Command::Transport(Trip)` pide un viaje a mano (permiso «Gestionar lotes»); `EditCommand::SetTransport` guarda todo con deshacer (permiso «Editar reglas», no espera a que pare la secuencia). Eventos `Requested`, `Delivered`, `Failed`, `Charging` y `Saved`.
- Misma semilla, mismo resultado: el transporte no sortea nada; lo aleatorio viene de las compras y la demanda.

### Indicadores, costos y consola

- Filas `trn/<vehículo|banda>/{utilizacion, viajes, vacios, distancia_km, cargado, vacio, congestion, carga, fuera, ocupacion}` y `trn/flota/{utilizacion, viajes, distancia_km, espera, congestion, entregados, pendientes}` en la categoría «Transporte»: sirven como variables de experimento (`ResponseKind::Statistic`) y quedan en el historial con el reporte.
- Concepto de costo «Transporte»: horas en servicio × $/h + km × $/km por vehículo.
- Consola «flota» y «rutas [A B | viaje A B [QUÉ]]».

### Interfaz

- Pestaña «Logística y transporte» (`Sheet::Transport`, icono mapa, grupo Planta de la barra derecha): tarjetas de la flota, tabla de vehículos y bandas, viajes, y la configuración en secciones (nodos, segmentos, vehículos, bandas, movimientos).
- Capa «Rutas de transporte» en Capas por tipo y herramienta «Rutas» en la barra del P&ID: cada clic pone un nodo (o elige el que está debajo) y lo une con el anterior; los vehículos se ven donde van durante la corrida.

### Plantilla

HERMS trae una red de ejemplo (andén, almacén, molienda por un carril, cargador, salida de envasado, almacén de producto terminado y embarque), un patín eléctrico para las recepciones y un AGV con batería para el producto terminado. Los valores son de ejemplo, no verificados.

### Colas de servicio (bloque 2)

- `StepParams::queue_limit` (*balk*): en un Process, si al llegar ya están adentro capacidad + fila entidades, la nueva no se forma. `StepParams::patience` (*renege*): paciencia sorteada al llegar; si espera más en la fila, renuncia. Las dos salen por «No» del nodo, o se van si no tiene. Se cuentan en `NodeStats::{balked, reneged}` y en las filas `cola/<nodo>/{abandonos, renuncias, perdidas}`; la espera y el tiempo del paso siguen siendo de las atendidas (`SequenceRun::drop_out`). Solo cuentan las entidades ya adentro (`SequenceRun::inside`), no las que llegaron en este paso y aún no entran.
- En el editor de secuencias, «Fila» y «Paciencia» en el Process (`views/flow/abandon.rs`).
- Validado: una M/M/1/K (ρ = 0,6, K = 3) pierde 9,45 ± 1,30 % contra 9,93 % de la teoría.
- Plantillas de fábrica «Banco: sucursal con cajas» y «Hospital: urgencias» (`projects/plantilla-{banco,urgencias}.brew.json`), con catálogo de servicio, plano, etapas, KPIs y un experimento cada una; valores de ejemplo. El banco sin abandono da la utilización y la espera de la M/M/3 (Erlang C). Una base que ya existía recibe las plantillas de fábrica nuevas al arrancar.
- El coordinador propuso una línea de ensamble y una clínica o banco; el plan pide banco o *call center* y urgencias, y manda el plan: no hay plantilla de línea de ensamble.

### Nodo Transport y *picking* (cierre, esquema 28)

- `StepKind::Transport`: el nodo pide `count` cargas de `quantity` de `from_node` a `to_node` (tipo de vehículo opcional). La entidad espera vehículo hasta que recogen todas sus cargas (cuenta como cola del nodo: `cola/<nodo>/espera`) y después el viaje (tiempo en el paso: `paso/<nodo>/proceso`); sigue por «Sí» al entregarse. Sin origen o destino, sin vehículo del tipo pedido o sin ruta sale por «No» con el motivo, o se va si el nodo no tiene «No». Pide el permiso «Gestionar lotes» al arrancar la secuencia, como un viaje a mano. No agrega valor (clase NVA por defecto).
- *Picking*: al asignar un viaje, las demás cargas en espera con el mismo origen y destino (y tipo de vehículo compatible) que caben en `Vehicle::capacity` junto con la primera, en orden de pedido, van en el mismo viaje; lo que no cabe espera otro. Capacidad 0 = sin límite; una sola carga más grande que la capacidad va sola. Vale para las líneas de un nodo Transport, para las órdenes de compra que llegan juntas al andén y para los traspasos de producto terminado. Indicadores `trn/flota/{cargas_por_viaje, viajes_ahorrados}`.
- Esquema 28 (`v27_a_v28` sin cambios de datos): lo nuevo es opcional en el documento.
- HERMS: secuencia «Malta del almacén a molienda» con tres sacos de 25 kg en un viaje del patín (capacidad 1000 kg).
- Límite: la capacidad es una cifra en la unidad de cada material, sin conversión entre unidades.

## Consecuencias

- Un archivo de la versión 26 abre sin red y se guarda igual (`transport` se omite vacío).
- Pendiente: paso de secuencia «Transport» (almacén → molienda dentro de una secuencia; hoy se pide a mano con «rutas viaje»), capacidad del vehículo mayor que una carga por viaje, bandas que no acumulan (hoy la entrega no se bloquea, así que acumular no cambia nada), *picking* por línea de pedido y despacho de las ventas, y arrastrar nodos en el plano (hoy se mueven con su X e Y en la pestaña).
