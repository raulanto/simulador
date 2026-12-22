# ADR 0014: inventario y compras (fase G)

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 25 (migración `v24_a_v25` sin cambios de datos)
- Depende de: ADR 0005 (almacenes y reglas de lote), ADR 0008 (estadísticas), ADR 0011 (costos), ADR 0013 (envasado)

## Contexto

El almacén ya registraba recepciones, reservas, consumos FEFO y avisaba bajo el punto de reorden, pero nadie reponía: el material se acababa y había que recibir a mano. La fase G del plan pide políticas de reposición, stock de seguridad, tiempo de entrega por proveedor como distribución e indicadores (quiebres, nivel de servicio, inventario promedio, costo de mantener).

## Decisión

### Modelo (`brew-core/src/supply/`, `Project::supply`)

- `Policy` por material: proveedor, `Rule` (`FixedQty` = (s, Q), `UpTo` = (s, S) o mínimo y máximo, `Periodic` = (R, S)), demanda esperada por día con su desviación, `Safety` (fijo o por nivel de servicio de ciclo) y vida de anaquel de lo que llega.
- Stock de seguridad `SS = z·√(L·σd² + d²·σL²)` (con L fijo, `z·σd·√L`); `z` por la aproximación de Acklam. Punto de reorden `s = d·L + SS`. La cantidad respeta el pedido mínimo y el múltiplo del proveedor.
- `Terms` por proveedor: tiempo de entrega en días (`Distribution`: fija, normal sin negativos, triangular, exponencial y la nueva lognormal), pedido mínimo, múltiplo y costo por pedido.
- `CustomerDemand`: pedidos de clientes con intervalo y cantidad sorteados; lo que falta queda pendiente o se pierde.
- `holding_pct_year`: costo de mantener como % anual sobre el valor (25 % por defecto).

### Marcha (`plant/supply.rs`, `plant/supply_demand.rs`)

- Cada minuto simulado (`REVIEW_S`), después del envasado: llegan las órdenes vencidas, se atienden los pedidos de clientes (primero lo pendiente), se revisan las políticas y se cuentan los quiebres.
- La posición es disponible + en camino − pendiente con clientes. Con revisión continua se pide al quedar en `s` o menos y **nunca hay dos órdenes del mismo material en camino**; con (R, S) se pide en cada revisión lo que falta para S.
- El tiempo de entrega se sortea con la semilla del proyecto (`"{semilla}/compras"`): misma semilla, mismas órdenes.
- Una orden que llega entra por `InventoryCommand::Receive` como un lote nuevo (documento y lote de proveedor = número de orden, caducidad por la vida de anaquel), con las mismas reglas de clase, inspección y ubicación; si la recepción la rechaza queda «rechazada» con el motivo.
- Una venta es una reserva y un consumo sin lote de producción (motivo «Venta a cliente»), FIFO o FEFO según el material.
- `Command::Supply(Order)` pide a mano (permiso «Gestionar lotes»); `EditCommand::SetReplenishment` guarda todo con deshacer (permiso «Editar reglas», evento `SupplyEvent::Saved`). Los eventos `Ordered`, `Arrived`, `Refused`, `Sold` y `StockOut` dejan bitácora.

### Indicadores

- `SupplyRun` por material: pedido, servido, perdido, pendiente, quiebres, ciclos y ciclos sin quiebre, órdenes, vendido y el nivel en el tiempo (diente de sierra, hasta 2000 puntos).
- Filas «Inventario» del reporte (`stats/supply_rows.rs`, claves `inv/<material>/…`): fill rate, nivel de servicio de ciclo, quiebres, órdenes, en camino, pendiente, ventas perdidas, días de cobertura, rotación, punto de reorden, stock de seguridad, costo de mantener y de pedir; y `inv/wip/transportadores` con las botellas en los transportadores del envasado. Por ser filas del reporte sirven como variable de experimento (con su IC) y quedan en el historial al cerrar la corrida.
- Costos: concepto «Compras e inventario» con los pedidos (órdenes × costo) y el costo de mantener (nivel promedio × precio × % anual × horas / 8760; precio de sus lotes o el costo estándar).

### Interfaz

- Pestaña «Inventario y compras» (`Sheet::Supply`, icono propio en el grupo Planta de la barra derecha): tarjetas, tabla por material con estado y «Pedir», diente de sierra con el punto de reorden, órdenes y configuración plegable (general, políticas, proveedores, demanda).
- Consola «inventario [MATERIAL]» y «compras [pedir MATERIAL [CANTIDAD]]».
- HERMS trae políticas para malta, botella y tapa, términos de dos proveedores y demanda de cerveza envasada; son **valores de ejemplo**, no verificados.

## Consecuencias

- La revisión cada minuto simulado es un atajo: el disponible se suma de los movimientos en cada consulta. Si hace falta precisión de segundos, pasar a un saldo por evento.
- Capacidad de almacenes con unidades y almacenes intermedios entre etapas siguen pendientes: hoy la capacidad de una ubicación es una cantidad sin unidad, y los únicos buffers que bloquean son los transportadores del envasado (ADR 0013, ya probados). Los tanques no cuentan todavía como WIP.
- El nivel de inventario va al historial como filas del reporte, no como tag con muestras.
