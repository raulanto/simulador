# ADR 0012: manufactura — fallas, mantenimiento, turnos y OEE

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 23 (migración `v22_a_v23`: da «Mantenimiento y turnos» a quien editaba reglas)
- Plan: fase F de `docs/plan-estadisticas-y-costos.md`

## Contexto

La planta se simulaba sin fallas aleatorias, sin mantenimiento y sin horario: todos los equipos estaban disponibles siempre. Para medir capacidad real, OEE y costo de paro hace falta modelar las tres cosas, igual para cualquier equipo o recurso (no solo para el envasado).

## Decisión

### Modelo (`brew-core/src/manufacturing/`, `Project::manufacturing`)

- **Fallas** (`FailureModel`): por equipo, tiempo entre fallas (MTBF) y de reparación (MTTR) con `Life`: fija, exponencial, Weibull (forma y escala; media con Γ de Lanczos) o triangular. Base de envejecimiento: tiempo de calendario, tiempo de operación o ciclos (arranques). Cada equipo tiene su propio generador sembrado con `semilla/equipo/fallas`, así la misma semilla falla igual y un equipo no cambia los sorteos de otro.
- **Mantenimiento preventivo** (`PmPlan`): por calendario, por horas de uso o por ciclos; duración, si detiene el equipo y si lo deja como nuevo (reinicia la edad). Órdenes con estado espera técnico, en curso y hecha. **Correctivo**: al fallar se encola una reparación; con `technicians` > 0 hay cola (las reparaciones antes que el preventivo), con 0 empiezan al momento. Una falla inyectada a mano en un equipo con modelo también se repara sola; restablecerla a mano cierra la reparación.
- **Calendarios** (`Calendar`): días laborables, turnos con horario y capacidad (pueden cruzar la medianoche), descansos y festivos (día de la simulación). `Clock` dice el día de la semana y la hora en t = 0. Miembros: equipos, pasos «Proceso» y roles de mano de obra.
- **Estados nuevos** de equipo: `Maintenance` («En mantenimiento») y `OffShift` («Fuera de turno»). Fuera de turno un equipo no enciende (transición rechazada) y al volver el turno regresa como estaba; un paso «Proceso» con calendario toma la capacidad del turno (0 fuera de él, como los *Schedules* de Arena) y no atiende si su equipo está en falla, en mantenimiento o fuera de turno.
- **Tiempo muerto con causa** (`Cause`): falla, mantenimiento, cambio de formato, falta de material, bloqueado aguas abajo y sin operador; `pareto` ordena por horas con el % acumulado. «Sin operador» se registra cuando un paso «Proceso» con calendario espera con su equipo listo y nadie en turno. Cambio, hambruna y bloqueo los registra la línea de envasado (ADR 0013) con `Plant::set_down`.
- **OEE** (`Oee::of`): disponibilidad × rendimiento × calidad. Tiempo planeado = total − fuera de turno − preventivo; disponibilidad pierde por fallas, cambios y falta de operador; rendimiento = piezas × ciclo ideal / tiempo disponible (sin ciclo ideal, tiempo encendido / disponible); calidad = buenas / hechas. Las seis grandes pérdidas en horas.
- `EditCommand::SetManufacturing` (bloque entero, `Edit::Manufacturing` con deshacer, evento `ManufacturingEvent::Saved`), `Command::RunMaintenance { plan_id }` (orden manual), permiso nuevo `Maintenance` «Mantenimiento y turnos». Eventos de marcha: falla (aviso), reparación, preventivo debido, empieza y termina, paro y fin de paro con causa.

### Marcha (`plant/manufacturing.rs`)

En cada `Plant::tick`, antes de la secuencia: tiempos del OEE por estado y causa, turnos, edad y fallas, fin de reparaciones y órdenes, órdenes que tocan y arranque de trabajos con los técnicos libres. Lo de la corrida (`manufacturing::Runtime`) no se guarda en el proyecto; `reset_stats` borra lo medido (fin del calentamiento) sin tocar edades ni órdenes.

### Integración

- Estadísticas: categoría «OEE y paros» (`oee/<id>/{oee, disponibilidad, rendimiento, calidad, planeado, piezas, buenas, fallas, mtbf, mttr, paro_<causa>}`) y en Recursos «En mantenimiento» y «Fuera de turno». Por ser filas del reporte, sirven como variables de experimento («+ Estadística») con IC y se guardan en el historial.
- Costos: concepto «Mantenimiento y reparaciones» (horas de técnico en reparaciones y preventivo, y refacciones por falla; tarifas `technician_per_h` y `per_failure`, `TARIFA("tecnico")` y `TARIFA("falla")`); la mano de obra de un rol con calendario se paga por sus horas en turno.
- Consola: `oee [TAG]` y `mantenimiento [hacer PLAN]`.
- Plantilla HERMS: fallas Weibull en P-101 y P-102, por ciclos en EH-101, dos preventivos por uso, un técnico y el turno «Turno de cervecería» para el rol Cervecero.

### Interfaz

Pestaña «Mantenimiento y turnos» con su icono (abre la pestaña sin panel lateral): tarjetas (OEE promedio, fallas, órdenes abiertas, técnicos y la hora de la simulación), tabla de OEE por equipo con la pérdida mayor, Pareto de paros, órdenes y reparaciones, y la configuración en secciones plegables (inicio y técnicos, fallas, planes con «Hacer ahora», calendarios con turnos, descansos, festivos, miembros y roles, ciclos ideales). Estadísticas tiene la gráfica de OEE.

## Pendiente

- Calendario por día específico (hoy los festivos son días de la simulación, no fechas).
- Fallas que dependan de la carga o de la temperatura.
- Repuestos como material del almacén.

## Consecuencias

- Sin dependencias nuevas; todo se prueba sin ventana: disponibilidad con MTBF y MTTR fijos (10/11) y exponenciales dentro del IC de 20 réplicas, turnos que no dejan encender ni atender fuera de horario, preventivo que detiene y renueva, cola de un técnico, OEE con números conocidos, Pareto, consola y la migración.
- Los equipos sin nada de manufactura se comportan como antes.
