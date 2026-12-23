# Módulos del proyecto

Registro en `crates/brew-core/src/modules/registry.rs` (ADR 0016). «Exige» son dependencias obligatorias: sin ellas el módulo no se enciende, y si se apagan, el módulo se apaga también. «Usa» son opcionales: si están, el módulo las aprovecha.

| Nivel | Módulo | Id | Exige | Usa | Aporta |
|---|---|---|---|---|---|
| Núcleo | Proyecto | `project` | — | — | Panel Proyecto, Ayuda, Configuración › General |
| Núcleo | Usuarios y permisos | `users` | — | — | Usuarios y roles, Solicitudes, «Administrar módulos» |
| Núcleo | Bitácora | `log` | — | — | Bitácora general y por elemento |
| Núcleo | Plano P&ID | `drawing` | — | — | Capas, Dibujo P&ID, Banco de símbolos, Configuración › Plano |
| Base | Proceso y secuencias | `process` | — | equipos, materiales | Etapas, secuencias; consola `secuencia`, `etapa`; entidades, colas y pasos en Estadísticas |
| Base | Equipos y tuberías | `equipment` | — | — | Catálogo, Tablero; consola `encender`, `apagar`, `falla`, `restablecer`, `estado`; recursos en Estadísticas |
| Base | Sensores e instrumentos | `sensors` | equipos | — | Consola `leer`, `sensor` |
| Base | Alarmas e interbloqueos | `alarms` | sensores | — | Interbloqueos; Configuración › Alertas |
| Base | Eléctrico | `electrical` | equipos | — | Lista de cargas eléctricas |
| Base | Materiales y lotes | `materials` | — | — | Materiales, Lotes; consola de almacén; inventario en Estadísticas; Configuración › Almacén |
| Análisis | Simulación y estadísticas | `simulation` | — | proceso, equipos | Estadísticas; consola `sim`, `estadisticas`; formas Create, Process, Decide, Assign, Record, Batch, Separate, Dispose; Configuración › Simulación |
| Análisis | Experimentos | `experiments` | simulación | — | Experimentos; consola `experimento` |
| Análisis | Historial | `history` | simulación | — | Historial; consola `historial` |
| Análisis | Fórmulas y hojas | `formulas` | — | simulación | Fórmulas, Hojas; consola `formula`, `variable` |
| Planta | Costos | `costs` | simulación | materiales, manufactura | Costos; consola `costos` |
| Planta | Manufactura | `manufacturing` | equipos, simulación | — | Mantenimiento y turnos; consola `oee`, `mantenimiento`; OEE en Estadísticas |
| Planta | Envasado | `packaging` | materiales, manufactura | — | Línea de envasado; consola `envasado` |
| Planta | Inventario y compras | `supply` | materiales, simulación | — | Inventario y compras; consola `inventario`, `compras` |
| Planta | Logística y transporte | `transport` | inventario y compras | manufactura | Logística; consola `flota`, `rutas`; forma Transport; transporte en Estadísticas |

El plano es del núcleo, así que Logística no lo pide aparte. Sin ciclos: lo prueba `modules::tests::no_hay_ciclos_ni_dependencias_del_nucleo`, que recorre `requires` y `uses`.

## Árbol de dependencias obligatorias

- Núcleo (siempre): proyecto, usuarios, bitácora, plano.
- Equipos → sensores → alarmas.
- Equipos → eléctrico.
- Simulación → experimentos, historial, costos.
- Equipos + simulación → manufactura.
- Materiales + manufactura → envasado.
- Materiales + simulación → inventario y compras → logística.
- Proceso y fórmulas: sin dependencias obligatorias.

## Conjuntos de arranque

| Conjunto | Módulos además del núcleo |
|---|---|
| Básico | equipos, proceso, simulación |
| Proceso completo | Básico + sensores, alarmas, eléctrico, materiales, historial, fórmulas |
| Manufactura | Proceso completo + manufactura, costos, envasado, experimentos |
| Servicios | proceso, simulación, experimentos, historial, fórmulas, costos |
| Todo | todos |

## Plantillas de fábrica

| Plantilla | Módulos además del núcleo |
|---|---|
| Vacía | proceso, equipos, simulación |
| HERMS | todos |
| Agua | proceso, equipos, sensores, alarmas, materiales, simulación, historial |
| Banco y Urgencias | proceso, equipos, simulación, experimentos, historial, fórmulas |
