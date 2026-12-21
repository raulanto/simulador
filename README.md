# Cervecería · Simulador y tablero de proceso

Aplicación de escritorio en Rust para **diseñar, simular y operar** una planta cervecera casera: equipos, sensores y materiales sobre un canvas 2D a escala, con un tablero que enciende, apaga y arranca equipos en cadena, alertas, bitácoras por elemento y trazabilidad de materiales.

> **Estado: fase 1c terminada** (simulación determinista, tablero, secuencias, interbloqueos, alertas y etapas sobre el plano a escala de la 1b). Este documento fija el alcance de la fase 1 y las decisiones técnicas. No existe hardware físico: todo se ejecuta en **modo prueba**, y el modo real queda preparado para cuando haya sensores conectados.

---

## 1. Alcance de la fase 1

### Incluido

| Área | Qué entrega |
|---|---|
| **Proyecto de proceso** | Se crea, guarda y carga un archivo de proceso (`.brew.json`, versionado) con equipos, sensores, tuberías, materiales, reglas, secuencias y roles. Se incluye una plantilla base: planta eléctrica de 3 ollas (HERMS) con fermentador y tanque de madurado. |
| **Canvas 2D a escala** | Plano infinito con reglas, cuadrícula y guías en **milímetros reales**. Se arrastran equipos desde un catálogo, se conectan por puertos (tuberías y señales), se miden distancias y se ajustan a la cuadrícula. Al seleccionar cualquier elemento se abre su panel: parámetros, estado en vivo y su bitácora. |
| **Sensores y equipos** | Cada sensor tiene parámetros editables: tipo, unidad, rango, resolución, calibración (offset y ganancia), periodo de muestreo, ruido simulado y umbrales de alerta. Cada equipo tiene su estado, potencia y condiciones de arranque. El catálogo separa **equipos** (lo que se monta: recipientes, válvulas, equipos rotativos, eléctricos y de transferencia de calor, por clase ISO 14224, con ficha de diseño) de **instrumentos** (lo que mide: variable y función ISA-5.1, magnitud ISO 80000 con unidad SI y código UCUM, y la ficha IEC 61987 con principio, norma de producto, LRV–URV, exactitud, resolución, T90, señal, IP, partes mojadas y conexión). Cada sensor montado apunta a su instrumento y su tag sigue ISA-5.1 (ADR 0002). |
| **Modo prueba y modo real** | Un selector por proyecto. **Prueba**: los valores salen del motor de simulación. **Real**: los valores salen de un driver de hardware. En la fase 1 el driver real es solo una interfaz (`trait`) con una implementación vacía que avisa "sin hardware". Ambos modos usan el mismo tablero y las mismas reglas. |
| **Tablero de control** | Encender, apagar y **activación en cadena**: secuencias configurables (paso, condición para avanzar, tiempo máximo, acción si falla) que se guardan en el proyecto. Interbloqueos que impiden arranques inseguros y disparan paros. Paro de emergencia global. |
| **Etapas del proceso** | Máquina de estados del lote con etapas definidas (ver §3). Cada etapa tiene condiciones de entrada y salida y su propio registro. |
| **Alertas** | Tres severidades (información, advertencia, crítica), con origen, valor medido, umbral, hora y estado (activa, reconocida, resuelta). Una crítica detiene los equipos que dependen de ella. |
| **Bitácoras** | Una **bitácora por elemento** (cada sensor, equipo, etapa y material) y una **bitácora general** que las une. Filtros por elemento, severidad y rango de tiempo. Exportación a CSV. |
| **Roles y permisos** | Roles configurables (base: Operador, Supervisor, Administrador) con permisos finos: encender equipo, autorizar equipo crítico, editar canvas, editar reglas, recibir material, ajustar inventario, reconocer alertas. Cada acción queda en bitácora con su usuario. |
| **KPIs** | Tiempo por etapa, rendimiento del lote (L obtenidos contra L esperados), eficiencia de macerado, consumo de energía estimado, consumo de materia prima por lote, alertas por lote y disponibilidad de equipos. |
| **Materiales** | Recepción, inspección, almacén, consumo y ajustes con trazabilidad completa (ver §4). |

### Fuera de alcance en la fase 1

- **Simulación del envasado** (enjuagadora, llenadora, tapadora, etiquetadora). Queda un punto de extensión definido para integrarla en la fase 2 (ver §6).
- Drivers de hardware reales (Modbus, MQTT, GPIO). Solo existe la interfaz.
- Multiusuario en red, ventas, compras y contabilidad.

---

## 2. Arquitectura propuesta

Workspace de Cargo con el dominio separado de la interfaz, para que la lógica se pruebe sin abrir ventanas:

```
cerveceria/
├─ Cargo.toml                 # workspace y versiones fijadas
├─ crates/
│  ├─ brew-core/              # dominio puro, sin gpui: equipos, sensores, reglas,
│  │                          # etapas, alertas, materiales, roles, eventos
│  ├─ brew-sim/               # motor de simulación determinista (paso fijo, semilla)
│  ├─ brew-io/                # trait SignalSource / ActuatorSink; driver Sim y driver Real (vacío)
│  ├─ brew-store/             # guardar y cargar proyectos, bitácoras y movimientos (JSON + migraciones)
│  ├─ brew-db/                # espacio de trabajo en SQLite: proyectos, plantillas y bitácora (ADR 0001)
│  └─ brew-app/               # aplicación GPUI con Ely: canvas, tablero, paneles
├─ projects/
│  ├─ plantilla-herms.brew.json   # cervecería casera (plantilla base)
│  ├─ plantilla-agua.brew.json    # planta de agua simple, con su propio catálogo
│  └─ plantilla-vacia.brew.json   # proyecto vacío
└─ docs/adr/                  # decisiones de arquitectura
```

**Flujo de datos:** `brew-io` (Sim o Real) entrega lecturas → `brew-core` evalúa reglas, interbloqueos, etapas y alertas → emite **eventos** → los eventos alimentan las bitácoras, los KPIs y la interfaz. Toda acción del usuario entra como **comando** que `brew-core` valida contra los permisos antes de aplicarlo.

### Componentes de Ely que conviene usar

| Necesidad | Componente (`ely_gpui_component::…`) |
|---|---|
| Plano 2D con reglas, cuadrícula, guías y zoom | `canvas::InfiniteCanvas`, `Viewport`, `Frame`, `Guide`, `ZoomControls`, `MiniMap` |
| Equipos conectados por puertos | `canvas::NodeGraph`, `Node`, `Port`, `Edge` |
| Editor de secuencias (ventana propia, diagrama de flujo ISO 5807 y módulos estilo Arena, salidas «Sí» y «No») | `canvas::InfiniteCanvas` para las flechas, `MiniMap`, `ZoomControls`; las formas ISO se pintan con `PathBuilder` porque Ely solo trae rectángulo, rombo y terminal |
| Panel de parámetros del elemento | `canvas::InspectorPanel`, `LayerPanel`, `HistoryPanel` (deshacer) |
| Alertas e incidentes | `dashboard::AlertList`, `MonitorAlert`, `AlertState`, `Incident` |
| Bitácora en vivo | `dashboard::EventStream`, `StreamEvent` |
| Tarjetas de KPI y estado de equipos | `dashboard::DashboardGrid`, `DashboardCard`, `HealthCheck`, `ServiceStatus` |
| Gráficas de sensores | `charts::RealtimeChart`, `LineChart`, `BulletChart`, `GanttChart` (etapas) |

La galería en vivo de todos los componentes está en <https://elygpui.com>.

---

## 3. Etapas del proceso

Cada lote recorre estas etapas en orden. Una etapa solo avanza cuando se cumple su condición de salida, o cuando un supervisor la fuerza (queda en bitácora).

| # | Etapa | Entra cuando | Sale cuando | Equipos principales |
|---|---|---|---|---|
| E0 | Preparación | Se crea el lote y se reservan materiales | Materiales reservados y equipos sin falla | Tablero |
| E1 | Calentamiento de agua | Inicia la secuencia | TK-101 llega a la temperatura de macerado + margen | XV-100, EH-101 |
| E2 | Macerado | Agua transferida y malta añadida | Se cumple el tiempo y la temperatura de la receta | P-101, TK-102 |
| E3 | Recirculado y lavado | Termina el macerado | Volumen objetivo en el hervidor | P-102 |
| E4 | Hervor | TK-103 ≥ 98 °C | Se cumple el tiempo de hervor y las adiciones de lúpulo | EH-103, EF-103, DS-103 |
| E5 | Enfriado e inoculación | Termina el hervor | Mosto en FV-201 a temperatura de inoculación y levadura añadida | XV-104, HX-104, P-104 |
| E6 | Fermentación | Levadura inoculada | Densidad final estable | CH-200, XV-201 |
| E7 | Madurado y carbonatación | Fermentación terminada | Temperatura y presión de CO₂ objetivo | P-202, BT-301, XV-302 |
| E8 | Listo para envasado | Termina el madurado | *(fase 2)* | — |
| E9 | Cierre del lote | Producto entregado | KPIs calculados y lote archivado | — |

---

## 4. Flujo de materiales y trazabilidad

```
Orden de compra → Recepción → Inspección → Almacén → Reserva para lote → Consumo en etapa → Producto (lote de cerveza)
                                  │                                            │
                                  └─→ Rechazo / devolución                      └─→ Merma / ajuste (con motivo)
```

1. **Recepción**: proveedor, documento (factura o remisión), material, lote del proveedor, cantidad, unidad, fecha de caducidad y usuario que recibe. Se genera un **lote interno** único.
2. **Inspección**: aprobado, en cuarentena o rechazado, con observaciones. Solo el material aprobado pasa a almacén.
3. **Almacén**: existencias por lote interno, ubicación, caducidad y punto de reorden. Se consume primero lo que caduca antes (FEFO).
4. **Reserva**: al crear un lote de producción se reservan las cantidades de la receta.
5. **Consumo**: cada etapa descuenta lo que usa (malta en E2, lúpulo en E4, levadura en E5, CO₂ en E7) y registra de qué lote interno salió.
6. **Ajustes y mermas**: solo con permiso y siempre con motivo.

Cada movimiento es un registro **inmutable** (entrada, salida, reserva, ajuste) con usuario, hora, lote interno y lote de producción. Eso permite responder en los dos sentidos:
- *Hacia atrás*: ¿qué lotes de malta, lúpulo y levadura lleva este lote de cerveza?
- *Hacia adelante*: ¿en qué lotes de cerveza se usó este lote de lúpulo del proveedor?

### Cómo quedó en la fase 1d

- **Catálogo normalizado (esquema 9, ADR 0002)**: instrumentos y equipos en catálogos aparte; once instrumentos base con su norma (Pt100 IEC 60751, termopar K IEC 60584-1, nivel hidrostático y presión IEC 60770-1, radar, Bourdon EN 837-1, electromagnético ISO 20456, turbina, horquilla ISO 15212-2 y Coriolis ISO 10790). Los sensores se montan y se quitan desde el inspector con su tag ISA-5.1 automático; la migración `v8_a_v9` da a cada sensor el instrumento por defecto de su variable y a los tipos base su diseño típico sin cambiar nada más.
- **Base de datos (esquema 9, ADR 0001)**: los proyectos viven en una base SQLite del espacio de trabajo (`%APPDATA%\brew-sim\workspace.db` o `BREW_DB`), cada uno como su documento completo y con la bitácora aparte, de solo agregar. El `.brew.json` queda para importar y exportar, y todas las versiones de esquema siguen cargando. Cada proyecto trae su catálogo de componentes (tipos con modelo de simulación); hay plantillas «Proyecto vacío», «Cervecería casera HERMS (base)» y «Planta de agua simple», y cualquier proyecto se guarda como plantilla. Al abrir sin argumento se ve la pantalla de inicio: proyectos recientes y todos (buscar, filtrar, ordenar, tarjetas o tabla, abrir, duplicar, renombrar, configurar, exportar, archivar y borrar escribiendo el nombre), plantillas con vista previa y el asistente «Nuevo proyecto» en nueve pasos (general, plantilla y qué copiar, simulación, plano, catálogo, almacén y lotes, usuarios y roles, alertas y resumen). La misma configuración se edita después por pestañas desde el engrane de la barra.
- **Dónde vive**: almacén, recetas, lotes de producción, roles y usuarios van dentro del mismo `.brew.json` (esquema 4; el 5 pasa las secuencias a grafo y el 6 les da formas ISO y módulos estilo Arena), no en un `.brewdata.json` aparte. Un solo archivo se guarda de una vez y no puede quedar con un plano de una versión y un almacén de otra; la trazabilidad apunta a ids del plano (la olla donde entra la malta) y viaja con él. Si el historial crece mucho, separarlo es una migración más.
- **Movimientos**: `Receipt`, `Reservation`, `Release`, `Consumption`, `Adjustment` (con signo) y `Return`. Las existencias, lo reservado y lo disponible se calculan de ellos; no hay un saldo guardado que pueda desviarse. Un ajuste no puede dejar el lote bajo cero ni bajo lo reservado.
- **Lote de producción**: se crea en E0 y reserva toda la receta por FEFO (todo o nada; los lotes caducados o sin aprobar no cuentan). Sin lote, la planta no sale de E0 cuando el proyecto tiene recetas. Al entrar a cada etapa se consume lo que la receta pide ahí; la malta consumida entra como grano a la olla indicada y el macerado solo convierte si hay grano. Se cierra en E9 con sus KPIs y lo no usado se libera.
- **Permisos**: Operador, Supervisor y Administrador, con 12 permisos editables por rol. Todo `Command` se valida en `brew-core`. Encender un equipo marcado `requires_authorization` (EH-101 y EH-103 en la plantilla) sin «Autorizar equipo crítico» lo deja *esperando autorización* con una solicitud que un supervisor aprueba o rechaza. Arrancar una secuencia que enciende equipo crítico pide ese permiso, porque la secuencia lo enciende sin preguntar. Seguir más allá de un nodo «Autorización» de una secuencia también lo pide.
- **KPIs** (`brew-core/src/kpi`), calculados de los eventos del lote: tiempo por etapa, rendimiento (litros de LT-301 contra los de la receta), eficiencia aproximada del macerado (densidad de DT-201 al entrar a E6 contra el potencial de la malta consumida), energía en kWh, consumo contra receta, alertas y disponibilidad de cada equipo.

---

## 5. Dependencias y requisitos

```toml
[dependencies]
# Fijado a la última revisión de Ely que usa gpui-pre 0.3.16 (ver la nota de abajo).
ely-gpui-component = { git = "https://github.com/ELY-Open-Source/Ely-GPUI-Components", rev = "a8565ad5e05934de4cb675e3fc21baf3b441de6d" }
gpui = { package = "gpui-pre", version = "=0.3.16" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16", features = ["font-kit", "wayland", "x11"] }

[patch.crates-io]
gpui-pre = { git = "https://github.com/ELY-Open-Source/ely-gpui-pre.git", rev = "574a5d65c2af810fa252034a404efd0c366e7c22" }
gpui-pre-windows = { git = "https://github.com/ELY-Open-Source/ely-gpui-pre.git", rev = "574a5d65c2af810fa252034a404efd0c366e7c22" }
gpui-pre-macos = { git = "https://github.com/ELY-Open-Source/ely-gpui-pre.git", rev = "574a5d65c2af810fa252034a404efd0c366e7c22" }
gpui-pre-linux = { git = "https://github.com/ELY-Open-Source/ely-gpui-pre.git", rev = "574a5d65c2af810fa252034a404efd0c366e7c22" }
gpui-pre-d3d11 = { git = "https://github.com/ELY-Open-Source/ely-gpui-pre.git", rev = "574a5d65c2af810fa252034a404efd0c366e7c22" }
```

> **Importante: fijar `rev` en Ely.** El 16 de diciembre de 2026 (commit `bf1d9a19`, ADR 0068) Ely dejó `gpui-pre 0.3.16` y pasó a `gpui 0.3.0`. Sin `rev`, Cargo toma la rama principal, y Ely acabaría compilando con un `gpui` distinto al de la app: sus tipos no coincidirían y la compilación fallaría. `a8565ad5` es el último commit con `gpui-pre 0.3.16` y la misma revisión `574a5d65` del parche.

- **Rust 1.100 o más nuevo.** Ely declara `rust-version = "1.100"`, así que actualiza con `rustup update stable`.
- **Linux**: paquetes de desarrollo de Wayland, X11, xkbcommon, fontconfig y Vulkan.
- **Windows**: MSVC y el SDK de Windows.
- Ely parcha `pulldown-cmark` con una copia propia, y ese parche no llega a quien lo usa como dependencia. Si la primera compilación falla en `ely-documents`, agrega el mismo parche apuntando a esa revisión de Ely.

*Compilación completa verificada el 2026-12-17 con Rust 1.100.1 en Windows (MSVC). No hizo falta el parche de `pulldown-cmark`.*

---

## 6. Recomendaciones

1. **Separar dominio e interfaz desde el primer día.** `brew-core` y `brew-sim` no deben depender de `gpui`. Así las reglas, etapas y trazabilidad se prueban con `cargo test` en segundos, sin depender de una librería de interfaz que todavía es inestable (Ely declara que ningún crate es estable).
2. **Simulación determinista**: paso de tiempo fijo, semilla de ruido y velocidad ajustable (x1, x10, x60). Así una prueba repetida da el mismo resultado y una falla se puede reproducir.
3. **Una sola interfaz para Prueba y Real** (`trait SignalSource` y `trait ActuatorSink`). Cuando llegue el hardware solo se escribe un driver nuevo, sin tocar el tablero ni las reglas. Para el primer hardware se recomiendan **MQTT** (ESP32 con ESPHome) o **Modbus TCP** (PLC).
4. **Unidades del SI en el dominio** (°C, L, kg, Pa, mm, s). Las conversiones solo se hacen en la interfaz. El canvas guarda posiciones en milímetros, no en píxeles.
5. **Todo cambio es un evento.** Las bitácoras, los KPIs y la trazabilidad salen del mismo flujo de eventos, así nunca se contradicen.
6. **Archivos de proyecto con versión** (`"schema": 1`) y migraciones desde el inicio.
7. **Envasado como módulo enchufable**: definir ya el `trait ProcessModule` (etapas, equipos y consumos de material que aporta) e implementar la cocción con él. En la fase 2, el envasado se agrega como otro módulo que consume el lote de BT-301 y los materiales botella, tapa y etiqueta, sin cambiar el núcleo. Hecho en la 1d: `brew-core/src/module.rs` define `ProcessModule` (`name`, `stages`, `equipment`, `consumption(receta, etapa)`) y `Brewing` lo implementa con E0–E7 y E9. Para la fase 2: un `Packaging` que declare la etapa E8 y los tipos de equipo de envasado, se agrega a `MODULES`, sus líneas de receta (botella, tapa, etiqueta en E8) se consumen por el mismo camino que la malta, y su producto sale del lote de BT-301; el núcleo no cambia.
8. **Seguridad en el modo real**: el software no sustituye el paro de emergencia físico ni las protecciones eléctricas. Los interbloqueos críticos deben repetirse en el hardware.

---

## 7. Hoja de ruta

| Fase | Contenido |
|---|---|
| **0** | Definición: este README y `CLAUDE.md` *(actual)* |
| **1a** | Workspace, compilación base con Ely, `brew-core` con equipos, sensores, eventos y bitácoras, archivo de proyecto |
| **1b** | Canvas 2D a escala: catálogo, arrastrar, conectar, medir, panel del elemento con su bitácora |
| **1c** | Motor de simulación, tablero (encender, apagar, secuencias en cadena), interbloqueos, alertas y etapas |
| **1d** | Materiales: recepción, inspección, almacén, consumo y trazabilidad; roles y permisos; KPIs *(hecha)* |
| **1d+** | Diagrama de flujo con formas ISO 5807 y módulos de simulación estilo Arena (entidades, colas, recursos, distribuciones sembradas) conectados al almacén y a los lotes; plantillas «Recepción de materiales» y «Proceso completo» *(hecha)* |
| **1e** | Plataforma genérica: base de datos SQLite del espacio de trabajo, catálogo de componentes por proyecto, plantillas (vacío, cervecería, agua) y «Guardar como plantilla» *(primera ronda hecha, más pantalla de inicio, asistente y configuración por proyecto; faltan etapas, almacenes y reglas de lote configurables)* |
| **2** | Módulo de envasado |
| **3** | Driver real (MQTT o Modbus) con hardware de prueba |
