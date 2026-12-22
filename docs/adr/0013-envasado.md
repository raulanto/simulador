# ADR 0013: línea de envasado (fase 2)

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 24 (migración `v23_a_v24` sin cambios de datos)
- Depende de: ADR 0012 (fallas, mantenimiento, turnos y OEE)

## Contexto

El envasado estaba fuera de la fase 1: la cervecería llegaba a E8 «Listo para envasado» y el catálogo ya traía botella, tapa y etiqueta. Hace falta un proceso híbrido: la cerveza sale del tanque como líquido y se vuelve piezas (botellas, cajas, tarimas) que pasan por máquinas en serie con transportadores que acumulan.

## Decisión

### Modelo (`brew-core/src/packaging/`, `Project::packaging`)

- `Packaging`: tanque de origen, botella (mL), variación y mínimo del llenado, botellas por caja, cajas por tarima, insumos (botella, tapa, etiqueta, caja, CO₂ por botella), material del producto terminado y su ubicación, y `stations` en orden.
- `Station`: equipo, `Role` (enjuagadora, llenadora, tapadora, etiquetadora, codificadora, inspección, encajonadora, paletizadora), velocidad por minuto, cabezales, % de rechazo, capacidad del transportador que la sigue y cambio de formato al arrancar. La encajonadora junta `case_size` botellas en una caja y la paletizadora `cases_per_pallet` cajas en una tarima.
- Las máquinas son equipos `Generic` (sin física) con su símbolo del banco; tienen todo lo del ADR 0012: fallas, preventivo, turnos, OEE (el ciclo ideal sale de su velocidad si no hay otro, `Project::ideal_cycle_s`) y energía por su potencia.
- `Bottling` implementa `ProcessModule` para E8 y está en `MODULES`.
- `MaterialKind::{Case, Packaged}` y `Lot::batch_id`: el lote de producto terminado sabe de qué lote de cerveza salió.

### Marcha (`plant/packaging.rs`, `plant/packaging_line.rs`)

- `Command::Packaging(Start { liters })` (permiso «Gestionar lotes»): pide un lote abierto y estar en E8 si el proyecto tiene esa etapa; las botellas planeadas salen de los litros (o del volumen de la receta) y aparta los insumos de todas, todo o nada, con FIFO o FEFO según el material. Enciende las máquinas apagadas.
- En cada `Plant::tick`, después de la manufactura, de la última máquina a la primera: cada una avanza a su velocidad, toma de su transportador de entrada (la primera, del plan; la llenadora, de la cerveza que queda) y deja en el de salida hasta su capacidad. Sin material está en **hambruna** y sin lugar, **bloqueada**; el paro empieza tras 5 s seguidos y termina tras 5 s a todo lo que da, para no llenar la bitácora (lo más corto es pérdida de rendimiento). Una máquina en falla, mantenimiento o fuera de turno no avanza, y la línea la espera. El cambio de formato es un paro «cambio».
- La llenadora sortea el volumen (normal con la semilla del proyecto y el lote); debajo del mínimo se rechaza y su cerveza es merma, igual que una botella llena rechazada después. Cada máquina rechaza al azar su %.
- La cerveza que sale se avisa con `PackagingEvent::Drawn` y `brew-io::SimDriver::absorb` la descuenta del tanque en el motor.
- Al terminar (todo envasado, sin cerveza, o `Stop`): se consume lo usado de lo apartado (una botella por botella que entró, tapa y etiqueta por botella que pasó, una caja por caja hecha, CO₂ por botella llenada), se libera lo demás y las botellas buenas entran como un lote del producto terminado con `batch_id` (recepción de la «planta», aprobado). Lo que no completa una caja queda suelto en ese lote.

### Integración

- Trazabilidad: hacia atrás, `trace_back(lote)` ya incluye los insumos del envasado; hacia adelante, `trace_forward(lote del proveedor)` da el lote de cerveza y `produced_from` su producto terminado.
- Costos: `CostReport::{bottles, cases, per_bottle, per_case}`; los insumos se valorizan como cualquier material, y la energía, la mano de obra y el mantenimiento de las máquinas entran por los mismos conceptos.
- Estadísticas: OEE por máquina en «OEE y paros» y la fila «Línea de envasado» (OEE de la línea contra el cuello de botella, botellas, cajas, tarimas, rechazos, merma y litros envasados), así que sirven como variables de experimento y quedan en el historial.
- Consola: `envasado [estado | iniciar [L] | parar]`; «costos» muestra el costo por botella.
- `EditCommand::SetPackaging` (permiso «Editar reglas», con deshacer, evento `PackagingEvent::Saved`) y `packaging::problems`.
- Plantilla HERMS: área 400 «Envasado» con RN-401, FL-401, CP-401, LB-401, CD-401, IN-401, CK-401 y PZ-401, la línea L-017 de XV-302 a la llenadora, dos circuitos (-Q9 y -Q10), cajas de 24, producto «Pale ale 355 mL», almacén de producto terminado, lotes de botella, tapa, etiqueta y caja, y una falla exponencial en la llenadora. Los valores son de ejemplo.

### Interfaz

Pestaña «Línea de envasado» con su icono (abre la pestaña sin panel lateral): tarjetas (estado, botellas buenas, cajas y tarimas, rechazo y merma, OEE de la línea, costo por botella y por caja), cada máquina con su estado, paro, velocidad, piezas y OEE y el transportador que la sigue lleno a su nivel, botones «Envasar el lote» y «Terminar ya», y la configuración (formato, insumos por botella, máquinas en orden). En el banco de símbolos, ocho máquinas de envasado en «Proceso». «Costos» muestra el costo por botella.

## Pendiente

- Reordenar máquinas desde la pestaña (hoy se agregan al final; el orden se cambia quitando y agregando).
- Litros a envasar desde la pestaña (hoy usa el volumen de la receta; la consola acepta `envasado iniciar L`).
- Varias líneas o formatos por proyecto y cambio de formato entre lotes.
- Caducidad del producto terminado.

## Consecuencias

- Sin dependencias nuevas. Pruebas sin ventana: insumos por botella y trazabilidad en los dos sentidos, bloqueo y hambruna con el Pareto, una máquina fuera de turno que detiene la línea, costo por botella y por caja, arranque todo o nada que pide E8 y permiso, parar antes consume lo usado y libera el resto, y la línea HERMS completa de 20 L.
