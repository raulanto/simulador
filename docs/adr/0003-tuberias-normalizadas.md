# ADR 0003: tuberías normalizadas, hidráulica y problemas de línea

- Estado: aceptada
- Fecha: 2026-12-20
- Esquema de proyecto: 12

## Contexto

Hasta el esquema 11 una tubería (`Connection`) solo unía dos puertos y tenía un aspecto (color, grosor, punteado). No decía qué fluido lleva, de qué está hecha, su diámetro, su recorrido ni sus accesorios. El motor movía un caudal fijo por bomba (0,15 L/s), así que una tubería larga, delgada u obstruida se comportaba igual que una corta y ancha. Tampoco se podía simular una fuga o una obstrucción.

Un sistema de tuberías correcto necesita una designación única por línea, la especificación de cada línea según normas públicas, la hidráulica que sale de esos datos y los problemas reales que se pueden introducir para entrenar y probar.

## Decisión

### Línea y clase de tubería («pipe class»)

Cada proyecto tiene un catálogo de **clases de tubería** (`Project::pipe_classes`, `piping/class.rs`). Cada clase fija:

- el material (`Material`): AISI 304 (1.4301), AISI 316L (1.4404), PVC-U, PP-R, PEX, cobre o manguera alimentaria, con su rugosidad absoluta y sus límites de temperatura;
- la norma de dimensiones (`DimStandard`) con el diámetro exterior y el espesor por DN: tubo sanitario DIN 11850 serie 2, ASME BPE (OD en pulgadas, equivalencia de DN aproximada), ISO 1127, cédula 10S de ASME B36.19M y PVC según EN 1452 (PN 10);
- la presión nominal PN (EN 1333 / ISO 7268) y el rango de temperatura;
- el acabado interior Ra (ASME BPE SF1–SF6), si aplica;
- la conexión por defecto de los extremos (`Joint`): tri-clamp (ISO 2852 / DIN 32676), DIN 11851, soldada, roscada (ISO 228-1) o bridada (EN 1092-1).

Cada tubería lleva su **especificación de línea** (`Connection::spec`, `piping/line.rs`):

- número de línea, servicio (fluido), clase, DN (ISO 6708) y conexión de cada extremo;
- aislamiento (tipo y espesor), traceado y pendiente de drenaje;
- presión y temperatura de diseño y de operación;
- accesorios en línea con su coeficiente K (Crane TP-410): codos de 90° y 45°, tees, reducciones, válvulas en línea, filtros, mirillas y check;
- recorrido: quiebres (waypoints, en mm del plano) y elevación de cada extremo.

La **designación** sigue la práctica de ISO 10628 / ISA-5.1 y se genera de esos datos: `DN25-MOS-003-SS316L-N` (DN, código del servicio, número, código de la clase y aislamiento: N sin, H caliente, C frío, P protección personal).

El **servicio** (`Service`) tiene su código, su color de identificación según ISO 20560-1 / DIN 2403 (agua verde, vapor gris, gases ocre, aire azul claro, ácidos y álcalis violeta, otros líquidos negro), sus propiedades de referencia (densidad, viscosidad, temperatura de operación) y su rango de velocidad recomendado. El plano pinta la línea con ese color y con un grosor según el DN; el estilo propio del usuario sigue mandando si lo fijó.

Las válvulas siguen siendo **equipos**. «Insertar una válvula en la tubería» parte la línea en dos (`EditCommand::SplitPipe`), y las dos mitades conservan la especificación.

### Hidráulica

- **Fórmulas puras en el dominio** (`brew-core/src/piping/hydraulics.rs`): velocidad, Reynolds, factor de fricción de Swamee-Jain (64/Re en laminar), Darcy-Weisbach con pérdidas menores ΣK·v²/2g, volumen retenido, tiempo de tránsito, golpe de ariete de Joukowsky y NPSH disponible. Están en el dominio porque las validaciones de diseño las necesitan sin motor.
- **Simulación en `brew-sim`** (`engine/pipe.rs` y `engine/pump.rs`):
  - el caudal de cada bomba sale del **punto de operación**: la curva H–Q de la bomba (de su ficha: caudal y altura nominales, H₀ = 1,25·Hₙ) contra la curva del sistema de la ruta (fricción, accesorios, obstrucciones, ensuciamiento y diferencia de altura), resuelto por bisección;
  - cada tubería guarda el líquido que retiene: lo que entra se mezcla con lo retenido según el caudal del paso, que da el **retardo de tránsito**;
  - el líquido retenido pierde calor por U·A·ΔT, con U según el aislamiento;
  - el **NPSH disponible** en la succión se compara con el requerido (2 m por defecto); si no alcanza, hay cavitación, que baja el caudal y deja una alarma.

### Problemas de línea (modo prueba)

`PipeFault` (`piping/fault.rs`) se programa en una línea con inicio y duración, o al momento. `Command::Pipe(PipeCommand::SetFault | ClearFault)` exige el modo prueba y el permiso «Operar equipos». Cada problema tiene su efecto físico en el motor:

| Problema | Efecto |
|---|---|
| Fuga (% del caudal) | lo que sale no llega al destino; la merma se registra como evento en litros |
| Obstrucción parcial o total | suma una pérdida K grande o corta el paso; la bomba queda contra válvula cerrada |
| Ensuciamiento | baja el diámetro efectivo y sube la rugosidad |
| Aire atrapado | suma pérdida y el caudal oscila (×0,6 en pasos alternos) |
| Ruptura | pérdida total del caudal; evento crítico que sugiere paro de emergencia |
| Congelamiento | en glicol, la línea se tapa |

Lo que observa el motor (golpe de ariete al cortarse el caudal de golpe con Δp = ρ·a·Δv, cavitación, merma por fuga) vuelve a la planta como `PipeObservation`. `Plant::observe_piping` lo convierte en eventos con su severidad: crítico si el golpe supera la PN.

### Validaciones de diseño

`piping/check.rs` devuelve los problemas de cada línea, con severidad y el campo que los causa:

- errores que impiden guardar: designación vacía o duplicada, clase inexistente, DN fuera de la norma de la clase, valores sin sentido;
- avisos de diseño:
  - PN menor que la presión de diseño;
  - material no apto para la temperatura o el fluido;
  - velocidad fuera de rango al caudal de diseño;
  - pendiente menor al 1 % en servicios sanitarios;
  - DN distinto al de la válvula conectada, sin reducción;
  - tramo muerto mayor que 2·D hacia una válvula sin salida (ASME BPE);
  - tuberías que se cruzan sin puente.

  La vista «Problemas de diseño» del panel inferior, la sección «Problemas» del inspector de la tubería y un ⚠ junto a la designación en el plano los muestran.

No hace falta validar el sentido de flujo contra la bomba: una conexión siempre va de un puerto de salida a uno de entrada, así que no puede quedar al revés.

### Migración

`v11_a_v12` agrega las clases base y da a cada tubería:

- su servicio, deducido de los puertos (`glycol*` → glicol, `co2*` → CO₂) y de la toma de agua (agua de red); lo demás es mosto o cerveza según el equipo de destino;
- la clase por defecto de ese servicio;
- DN 25 (DN 15 en gases);
- un número correlativo y recorrido en codo, sin quiebres.

No se pierde nada de lo que ya había.

## Consecuencias

- Toda tubería con especificación la pinta la app (color del servicio, grosor del diámetro exterior a escala, flecha de flujo, quiebres), con la misma geometría que las burbujas y el punto de selección (`piping::route::through`). Ely solo dibuja las señales sin estilo.
- Los escenarios de semilla fija siguen pasando. El caudal de las bombas sale de la hidráulica: P-101 de la plantilla HERMS (0,3 L/s a 4 m, líneas DN 25 cortas) trabaja cerca de su caudal máximo, unos 0,6 L/s, en lugar de los 0,15 L/s fijos de antes; la prueba de FT-101 ahora pide un caudal entre 0,3 y 0,7 L/s y que el transmisor lo lea.
- En el plano se arrastran los quiebres de la tubería elegida (al soltar se ajustan a la cuadrícula); el inspector agrega, quita o vuelve al codo.
- Pendiente:
  - los puertos de los equipos no tienen DN propio (la comparación usa el DN de la ficha del equipo);
  - no hay tees reales (una línea une dos puertos) ni unir dos líneas en una;
  - la válvula atascada es una falla del equipo válvula y no de la línea;
  - no hay herramienta para trazar la tubería con clics ni ruteo ortogonal automático alrededor de obstáculos (se conecta con la herramienta «Conectar» y el recorrido sin quiebres es un codo);
  - el NPSH requerido es fijo (2 m), no sale de la ficha de la bomba;
  - el congelamiento es una falla forzada, no sale de la temperatura de la línea.
