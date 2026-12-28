# Cervecería · Simulador y tablero de proceso

Aplicación de escritorio en Rust para **diseñar, simular y operar** una planta de proceso; la cervecería casera es la referencia. Equipos, instrumentos, tuberías y materiales van sobre un plano P&ID a escala, con un tablero que enciende, apaga y arranca equipos en cadena, alarmas, interbloqueos, bitácoras por elemento y trazabilidad de materiales.

> **Estado: fase 1 terminada (versión 0.2.0, esquema de proyecto 16).** Están hechas las fases 1a a 1e y las rondas de normalización: catálogo, sensores, tuberías y plano P&ID (ADR 0001 a 0006). Las notas de versión están en [`docs/releases/v0.2.0.md`](docs/releases/v0.2.0.md) y [`v0.1.0.md`](docs/releases/v0.1.0.md). Lo que falta está en §8. No existe hardware físico: todo se ejecuta en **modo prueba**, y el modo real queda preparado para cuando haya sensores conectados.

---

## 1. Alcance

### Incluido

| Área | Qué entrega |
|---|---|
| **Proyecto de proceso** | Los proyectos viven en una base SQLite del espacio de trabajo. El archivo `.brew.json` (versionado, con migraciones desde el esquema 1) sirve para importar y exportar. Cada proyecto lleva equipos, sensores, tuberías, materiales, reglas, secuencias, etapas, roles y su configuración. Hay tres plantillas de fábrica: cervecería HERMS de 3 ollas con fermentador y tanque de madurado, planta de agua simple y proyecto vacío. Cualquier proyecto se guarda como plantilla. Al abrir sin argumento aparecen la pantalla de inicio y el asistente «Nuevo proyecto» (nueve pasos). |
| **Plano P&ID a escala** | Plano infinito con reglas, cuadrícula y guías en **milímetros reales**. Se arrastran equipos desde el catálogo y se conectan por puertos. Las tuberías se trazan con clics y quiebres, o se reenrutan solas esquivando equipos. También se mide, se alinea, se duplica en serie y se gira o espeja con R y F. Dibujo normalizado (ADR 0006): <ul><li>símbolos ISO 10628 y burbujas ISA-5.1;</li><li>áreas ISA-88 en polígono;</li><li>hoja y rótulo ISO 5457/7200;</li><li>líneas de señal y anotaciones;</li><li>leyenda y guía de nomenclatura;</li><li>capas con bloqueo;</li><li>exportación a SVG;</li><li>banco de 171 símbolos por categoría (válvulas, bombas, recipientes, instrumentos, eléctrico, anotaciones…) con buscador en español o inglés: clic en la tarjeta y clic en el plano crea el equipo, monta el instrumento en el equipo o la tubería de debajo o pone la marca;</li><li>anclaje: resistencias, extractores y difusores van anclados a su recipiente, se mueven con él y el árbol «Qué va dónde» de Capas lo muestra y cambia arrastrando.</li></ul>Al seleccionar cualquier elemento se abre su inspector: parámetros, estado en vivo y su bitácora. |
| **Capa eléctrica** | Acometida, tableros y circuitos con designación IEC 81346 (-XD, -A, -Q, -K, -T) y símbolos IEC 60617 en el banco. Cada circuito lleva protección (termomagnético, fusible o guardamotor, con diferencial), maniobra (directo, contactor, SSR o variador), cable de cobre (IEC 60364-5-52) y sus cargas. Pestaña «Lista de cargas» con potencia, corriente, uso de la protección y caída de tensión, «Crear circuito» para una carga suelta, y avisos: carga sin circuito, tensión incompatible, protección insuficiente, cable sin proteger. En la simulación una carga sin tensión no enciende; la protección dispara a mano (modo prueba) o por sobrecarga y apaga sus cargas. |
| **Tuberías** | Normalizadas (ADR 0003): <ul><li>servicio y color ISO 20560-1;</li><li>material, DN por norma y DN por boquilla;</li><li>accesorios con K y clases de tubería;</li><li>designación de línea y lista de líneas en CSV.</li></ul>El motor calcula el caudal contra la curva de la bomba, con pérdida de calor, NPSH requerido, golpe de ariete y congelamiento. Las fallas de línea se programan en modo prueba: fuga, obstrucción, válvula trabada y otras. |
| **Sensores y equipos** | Cada sensor tiene parámetros editables, sobre la base del ADR 0004: <ul><li>tipo y rango;</li><li>unidad: SI en el dominio y una unidad de visualización por variable o por sensor;</li><li>resolución y calibración con registro;</li><li>ruido simulado, perfiles de prueba, deriva, latencia y pérdida.</li></ul>Hay sensores en tuberías y variables de análisis (pH, OD, conductividad, CO₂ y turbidez). La red de sensores se simula con muestras con marca UTC y un receptor que detecta perdidas, fuera de orden y viejas. La salida se escribe en JSON, CSV o Modbus a un archivo o en proceso, sin puertos de red. Cada equipo tiene su estado, potencia y condiciones de arranque. El catálogo separa **equipos** (lo que se monta: recipientes, válvulas, equipos rotativos, eléctricos y de transferencia de calor, por clase ISO 14224, con ficha de diseño) de **instrumentos** (lo que mide: variable y función ISA-5.1, magnitud ISO 80000 con unidad SI y código UCUM, y la ficha IEC 61987 con principio, norma de producto, LRV–URV, exactitud, resolución, T90, señal, IP, partes mojadas y conexión). Cada sensor montado apunta a su instrumento y su tag sigue ISA-5.1 (ADR 0002). |
| **Modo prueba y modo real** | Un selector por proyecto. **Prueba**: los valores salen del motor de simulación. **Real**: los valores salen de un driver de hardware. En la fase 1 el driver real es solo una interfaz (`trait`) con una implementación vacía que avisa "sin hardware". Ambos modos usan el mismo tablero y las mismas reglas. |
| **Tablero de control** | Encender, apagar y **activación en cadena**: secuencias configurables (paso, condición para avanzar, tiempo máximo, acción si falla) que se guardan en el proyecto. Interbloqueos que impiden arranques inseguros y disparan paros. Paro de emergencia global. |
| **Etapas del proceso** | Máquina de estados del lote con etapas definidas (ver §3). Cada etapa tiene condiciones de entrada y salida y su propio registro. |
| **Etapas configurables** | Las etapas se definen por proyecto (ADR 0005). La cervecería usa E0 a E9 (§3). |
| **Alarmas e interbloqueos** | Alarmas por sensor según ISA-18.2 / IEC 62682: <ul><li>HH, H, L y LL;</li><li>prioridad, banda muerta, retardos y supresión.</li></ul>Diagnóstico NAMUR NE 107 y NE 43. Interbloqueos con: <ul><li>Y/O;</li><li>bloquear o avisar;</li><li>ruta segura, retardo y enclavamiento;</li><li>bypass con motivo y duración.</li></ul>Una alerta crítica detiene los equipos que dependen de ella. |
| **Bitácoras** | Una **bitácora por elemento** (cada sensor, equipo, etapa y material) y una **bitácora general** que las une. Filtros por elemento, severidad y rango de tiempo. Exportación a CSV. |
| **Roles y permisos** | Roles configurables (base: Operador, Supervisor, Administrador) con 14 permisos finos, entre ellos: <ul><li>encender equipo y autorizar equipo crítico;</li><li>forzar etapa;</li><li>editar el plano, las reglas y las alarmas;</li><li>hacer bypass de interbloqueos;</li><li>recibir material y ajustar inventario;</li><li>reconocer alertas.</li></ul> Cada acción queda en bitácora con su usuario. |
| **KPIs** | Tiempo por etapa, rendimiento del lote (L obtenidos contra L esperados), eficiencia de macerado, consumo de energía estimado, consumo de materia prima por lote, alertas por lote y disponibilidad de equipos. |
| **Materiales** | Recepción, inspección, almacenes y ubicaciones con traspasos y cuarentena, consumo FIFO o FEFO, clases de material y ajustes, con trazabilidad completa (ver §4). |
| **Interfaz** | <ul><li>Barra de título propia con el ícono de la app.</li><li>Barra de actividad con un panel por sección.</li><li>Barra de iconos a la derecha con inspector, proceso (etapas paso a paso con sus condiciones y forzar con confirmación en línea), secuencia en marcha y alertas; la etapa actual a la vista en la barra de título.</li><li>Secuencias paso a paso: cada paso hecho, en curso (lo que espera, su tiempo y su límite), falló o pendiente, y en modo prueba «Forzar paso» y «Saltar aquí» con confirmación en línea, también en el panel «Paso a paso» del editor.</li><li>Inspector por secciones.</li><li>Altas y ediciones en pestañas de documento, con punto de «sin guardar».</li><li>Panel inferior tipo terminal: bitácora, alertas, sensores, instrumentos, problemas de diseño, movimientos, KPIs y consola de órdenes.</li><li>Pantalla de inicio con fondo animado de medusas.</li><li>Tema claro y oscuro.</li></ul>Entre sesiones se guardan los paneles, la sección lateral, las pestañas, las capas y el encuadre del plano. |
| **Secuencias** | Editor en su propia ventana: diagrama de flujo ISO 5807 y módulos de simulación estilo Arena (entidades, colas, recursos y distribuciones sembradas), conectados al almacén y a los lotes. |
| **Experimentos** | Correr el proyecto muchas veces con semillas distintas, sin ventana y en hilos aparte (ADR 0007): <ul><li>réplicas, semilla base comunes o independientes, duración y calentamiento;</li><li>escenario: secuencia al inicio, temperatura ambiente y potencia de equipos;</li><li>variables: sensores (promedio, mínimo, máximo, final), energía, etapa, secuencia y su tiempo, pasos y existencias;</li><li>resumen con media, desviación, mínimo, máximo e IC 95 % con t de Student, aviso si el intervalo es ancho y cuántas réplicas harían falta;</li><li>tabla por réplica con su semilla, corridas guardadas y exportación a CSV.</li></ul> |
| **Historial** | Corridas guardadas en la base (ADR 0009): <ul><li>lecturas con banda muerta y latido, agregados por minuto y hora, cambios de estado, eventos y alarmas, y el reporte de estadísticas al cierre;</li><li>escritura en un hilo aparte, retención configurable y purga automática;</li><li>pestaña con filtros, comparación de corridas (diferencia con IC 95 % entre escenarios), tendencias superpuestas y CSV;</li><li>consola «historial corridas | exportar | tag».</li></ul> |
| **Fórmulas y hojas** | Cuentas propias sobre la planta (ADR 0010): <ul><li>sintaxis de hoja de cálculo en español, «;» entre argumentos y coma decimal, errores como Excel;</li><li>funciones matemáticas, estadísticas, lógicas, de ingeniería (Reynolds, Darcy, Joukowsky, NPSHa, ampacidad) y de la planta (TAG, KPI, ESTADISTICA, EXISTENCIA, CORRIDA, PARAM, CARGA_ELECTRICA);</li><li>variables con nombre, KPIs propios, condiciones de etapa y de paso, y variables de experimento;</li><li>hojas con referencias A1, rangos y otras hojas, valores en vivo o congelados, copiar y pegar, filas y columnas y CSV;</li><li>consola «formula =…» y «variable».</li></ul> |
| **Inventario y compras** | Reposición (ADR 0014): <ul><li>políticas (s, Q), (s, S) y (R, S) con stock de seguridad fijo o por nivel de servicio;</li><li>proveedores con tiempo de entrega sembrado, pedido mínimo, múltiplo y costo por pedido;</li><li>órdenes de compra que entran como lotes con caducidad;</li><li>pedidos de clientes con pendientes o ventas perdidas;</li><li>quiebres, fill rate, servicio de ciclo, cobertura, rotación y costo de mantener, como variables de experimento;</li><li>consola «inventario» y «compras».</li></ul> |
| **Logística y transporte** | Transporte de materiales (ADR 0015): <ul><li>red de rutas dibujada en el plano con nodos y segmentos (un sentido, un carril);</li><li>montacargas y AGV con velocidad cargado y vacío, carga y descarga, batería y cargador, fallas y turnos de su equipo;</li><li>bandas con largo, velocidad y celdas;</li><li>las compras viajan del andén al almacén y el producto terminado a su ubicación; sin red todo es instantáneo;</li><li>nodo «Transport» en las secuencias: la entidad pide su viaje, espera vehículo (cola del nodo) y el viaje (tiempo en el paso), y sin ruta o sin vehículo sale por «No»;</li><li><i>picking</i>: las cargas del mismo origen y destino que caben en el vehículo van en un viaje, y lo que no cabe se divide en varios; cargas por viaje y viajes ahorrados;</li><li>colas de servicio: fila máxima y paciencia en el Process (abandono y renuncia), con plantillas de banco y urgencias validadas contra la teoría;</li><li>utilización, viajes, viajes en vacío, distancia, espera por vehículo y congestión, como variables de experimento, y costo por hora y por km;</li><li>consola «flota» y «rutas».</li></ul> |
| **Línea de envasado** | Envasado (ADR 0013): <ul><li>enjuagadora, llenadora, tapadora, etiquetadora, codificadora, inspección, encajonadora y paletizadora con velocidad, rechazo, cambio de formato y transportador;</li><li>bloqueo, hambruna y fallas, mantenimiento y turnos de cada máquina;</li><li>botellas, tapas, etiquetas, cajas y CO₂ apartados y consumidos por lote;</li><li>producto terminado trazable al lote de cerveza y a los lotes del proveedor;</li><li>costo por botella y por caja, OEE por máquina y de la línea;</li><li>consola «envasado».</li></ul> |
| **Mantenimiento y turnos** | Fallas, mantenimiento y turnos (ADR 0012): <ul><li>fallas por equipo con MTBF y MTTR (fija, exponencial, Weibull, triangular) por tiempo de calendario, de operación o por ciclos, sembradas;</li><li>preventivo por calendario, uso o ciclos, y correctivo, con técnicos y cola;</li><li>calendarios con días, turnos, capacidad, descansos y festivos para equipos, pasos «Proceso» y roles;</li><li>OEE por equipo (disponibilidad, rendimiento, calidad y seis grandes pérdidas) y Pareto de tiempos muertos;</li><li>costo de mantenimiento, variables de experimento e historial;</li><li>consola «oee» y «mantenimiento».</li></ul> |
| **Costos** | Costo de la corrida y de cada lote (ADR 0011): <ul><li>tarifas por proyecto como número o fórmula: recursos ocupado, ocioso y por uso, mano de obra con recargo, energía por kWh, por horario y demanda, agua y servicios, indirectos prorrateados, costos estándar y merma;</li><li>materiales valorizados con el precio del lote de la recepción (FIFO o FEFO);</li><li>desglose en cascada, costo por litro, ociosidad, valor agregado y sin valor;</li><li>escenario A contra B con ahorro, recuperación y ROI; variables de experimento con IC; costos guardados en el historial;</li><li>consola «costos» y «costos lote B-0001».</li></ul> |
| **Estadísticas** | Reporte estilo Arena en vivo y como variables de experimento (ADR 0008): <ul><li>entidades por tipo: salidas, por hora, tiempo en el sistema, espera y tiempo de valor agregado, sin valor, transferencia, espera y otro;</li><li>recursos y equipos: utilización y tiempo por estado, arranques;</li><li>colas: espera, largo promedio y máximo; pasos: tiempo y espera;</li><li>inventario: nivel en el tiempo y veces bajo el reorden;</li><li>validado contra M/M/1, M/D/1 y la ley de Little; consola «estadisticas».</li></ul> |

### Fuera de alcance por ahora

- **Simulación del envasado** (enjuagadora, llenadora, tapadora, etiquetadora). Queda un punto de extensión definido para integrarla en la fase 2 (ver §6).
- Drivers de hardware reales (Modbus, MQTT, GPIO). Solo existe la interfaz.
- Multiusuario en red, ventas, compras y contabilidad.

---

## 2. Arquitectura

Workspace de Cargo (seis crates) con el dominio separado de la interfaz, para que la lógica se pruebe sin abrir ventanas:

```
cerveceria/
├─ Cargo.toml                 # workspace y versiones fijadas
├─ crates/
│  ├─ brew-core/              # dominio puro, sin gpui: equipos, sensores, reglas,
│  │                          # etapas, alertas, materiales, roles, eventos
│  ├─ brew-sim/               # motor de simulación determinista (paso fijo, semilla)
│  ├─ brew-io/                # trait SignalSource / ActuatorSink; driver Sim y driver Real (vacío)
│  ├─ brew-store/             # guardar y cargar proyectos, bitácoras y movimientos (JSON + migraciones)
│  ├─ brew-db/                # espacio de trabajo en SQLite: proyectos, plantillas, bitácora y estado de la interfaz (ADR 0001)
│  └─ brew-app/               # aplicación GPUI con Ely: canvas, tablero, paneles
├─ projects/
│  ├─ plantilla-herms.brew.json   # cervecería casera (plantilla base)
│  ├─ plantilla-agua.brew.json    # planta de agua simple, con su propio catálogo
│  └─ plantilla-vacia.brew.json   # proyecto vacío
└─ docs/adr/                  # decisiones de arquitectura
```

**Versiones de datos:**
- El `.brew.json` va en el **esquema 29**. `brew-store` migra cualquier versión anterior, desde la 1.
- La base del espacio de trabajo va en la **versión 4** (tablas por `PRAGMA user_version`).
- La base está en `%APPDATA%\brew-sim\workspace.db`, o en la ruta de la variable `BREW_DB`. Desde su versión 7 (ADR 0017) cada proyecto se guarda por partes: una fila por módulo en `project_parts`, y al guardar solo se reescriben las que cambiaron, en una transacción. Al migrar una base anterior se hace antes una copia junto a ella (`workspace-respaldo-v6-FECHA.db`) y `projects.document` se conserva como estaba.
- El paquete `Nombre.brewproj/` (`manifest.json`, un archivo por parte con sangría y `assets/`) sirve para exportar e importar; `brew_store::package`.
- Sin argumento, la app abre la base; con la ruta de un `.brew.json`, abre ese archivo suelto.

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
- **Permisos**: Operador, Supervisor y Administrador, con permisos editables por rol (12 en la 1d; hoy 14, con «Editar alarmas» y «Bypass de interbloqueos»). Todo `Command` se valida en `brew-core`. Encender un equipo marcado `requires_authorization` (EH-101 y EH-103 en la plantilla) sin «Autorizar equipo crítico» lo deja *esperando autorización* con una solicitud que un supervisor aprueba o rechaza. Arrancar una secuencia que enciende equipo crítico pide ese permiso, porque la secuencia lo enciende sin preguntar. Seguir más allá de un nodo «Autorización» de una secuencia también lo pide.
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
| **0** | Definición: este README y `CLAUDE.md` *(hecha)* |
| **1a** | Workspace, compilación base con Ely, `brew-core` con equipos, sensores, eventos y bitácoras, archivo de proyecto *(hecha)* |
| **1b** | Canvas 2D a escala: catálogo, arrastrar, conectar, medir, panel del elemento con su bitácora *(hecha)* |
| **1c** | Motor de simulación, tablero (encender, apagar, secuencias en cadena), interbloqueos, alertas y etapas *(hecha)* |
| **1d** | Materiales: recepción, inspección, almacén, consumo y trazabilidad; roles y permisos; KPIs *(hecha)* |
| **1d+** | Diagrama de flujo con formas ISO 5807 y módulos de simulación estilo Arena (entidades, colas, recursos, distribuciones sembradas) conectados al almacén y a los lotes; plantillas «Recepción de materiales» y «Proceso completo» *(hecha)* |
| **1e** | Plataforma genérica: base de datos SQLite del espacio de trabajo, catálogo de componentes por proyecto, plantillas (vacío, cervecería, agua) y «Guardar como plantilla», pantalla de inicio, asistente y configuración por proyecto; segunda ronda con etapas, almacenes, reglas de lote y clases de material configurables (ADR 0001 y 0005) *(hecha)* |
| **1f** | Normalización: catálogo de equipos e instrumentos (ADR 0002), alarmas ISA-18.2 e interbloqueos completos, tuberías (ADR 0003), sensores realistas (ADR 0004), plano P&ID (ADR 0006) y pulido del plano y la interfaz *(hecha, versión 0.2.0)* |
| **1g** | Banco de símbolos, anclaje de lo montado, panel «Dibujo P&ID» compacto y capa eléctrica normalizada (esquema 17) *(hecha)* |
| **1h** | Experimentos con réplicas y semillas e intervalo de confianza (fase A del plan de estadísticas y costos, esquema 18) *(hecha)* |
| **1i** | Estadísticas estilo Arena: entidades, recursos, colas, pasos e inventario, clase de tiempo por paso, validación con M/M/1 y M/D/1 (fase B, ADR 0008, esquema 19) *(hecha)* |
| **1j** | Historial de corridas en la base: lecturas reducidas con agregados por minuto y hora, estados, eventos y alarmas, corridas de experimentos, retención, comparación con IC y CSV (fase C, ADR 0009, esquema 20) *(hecha)* |
| **1k** | Fórmulas y hojas de cálculo: motor propio con funciones en español e inglés, de ingeniería y de la planta, variables con nombre y KPIs propios, condiciones y variables de experimento por fórmula, hojas con barra de fórmula y CSV (fase D, ADR 0010, esquema 21) *(hecha)* |
| **1l** | Costos de producción: moneda y tarifas por proyecto (recursos estilo Arena, mano de obra, energía por horario y demanda, servicios, indirectos, merma), precio por lote en la recepción, costo por corrida y por lote con desglose, por litro, ociosidad y VA/NVA, escenarios con ROI, fórmulas COSTO y TARIFA, consola «costos» (fase E, ADR 0011, esquema 22) *(hecha)* |
| **1m** | Manufactura: fallas con MTBF y MTTR sembrados (exponencial, Weibull, triangular, fija; por calendario, uso o ciclos), mantenimiento preventivo y correctivo con técnicos, calendarios de turnos con capacidad, estados «en mantenimiento» y «fuera de turno», tiempo muerto por causa con Pareto, OEE con las seis grandes pérdidas, consola «oee» y «mantenimiento» (fase F, ADR 0012, esquema 23) *(hecha)* |
| **2** | Módulo de envasado: línea de máquinas en serie con transportadores que acumulan (bloqueo y hambruna), llenado con variación y rechazo, insumos por botella con reservas FIFO/FEFO, producto terminado trazable, costo por botella y por caja, OEE de la línea, consola «envasado» y pestaña «Línea de envasado» (ADR 0013, esquema 24) *(hecha)* |
| **1n** | Inventario y compras: políticas (s, Q), (s, S) y (R, S) por material, stock de seguridad por nivel de servicio, proveedores con tiempo de entrega sembrado, pedido mínimo, múltiplo y costo, órdenes de compra que llegan como lotes, demanda de clientes con pendientes o ventas perdidas, quiebres, fill rate, servicio de ciclo, cobertura, rotación y costo de mantener y de pedir, consola «inventario» y «compras» (fase G, ADR 0014, esquema 25) *(hecha)* |
| **1o** | Logística y transporte: red de rutas en el plano, montacargas y AGV con batería, bandas, carriles únicos con congestión, recepciones y producto terminado en viaje, utilización, viajes, distancia y espera, costo por hora y por km, consola «flota» y «rutas»; colas de servicio con fila máxima y paciencia (abandono y renuncia) y plantillas de banco y de urgencias validadas contra la teoría; nodo «Transport» en las secuencias y <i>picking</i> con capacidad del vehículo (fase H, ADR 0015, esquemas 27 y 28) *(hecha)* |
| **3** | Driver real (MQTT o Modbus) con hardware de prueba |

---

## 8. Pendiente

**Cabos sueltos de las fases hechas**

- **Plano:**
  - tees, que necesitan un nodo de unión en el motor;
  - exportar a PDF;
  - SVG con los símbolos ISO (hoy lleva cajas);
  - el diagrama unifilar dibujado (hoy la capa eléctrica es una lista; los símbolos IEC 60617 del banco se colocan como dibujo).
- **Almacén y etapas:**
  - traspasos parciales de un lote;
  - capacidad de las ubicaciones con unidades;
  - almacenes intermedios entre etapas y tanques como inventario en proceso;
  - el nivel de inventario como tag del historial;
  - editor visual de las condiciones de entrada y salida de cada etapa.
- **Sensores:**
  - descarga de batería en los inalámbricos;
  - simular en un hilo aparte.
- **Alarmas:**
  - alarmas de diagnóstico configurables (hoy las fija NE 107);
  - banda muerta sombreada en la tendencia.
- **Fórmulas:** .xlsx, análisis dimensional y «Fórmula» en el editor de etapas.
- **Costos:** energía del lote por periodo exacto y ROI entre corridas del historial.
- **Envasado:** reordenar máquinas en la pestaña, litros desde la pestaña, varias líneas y caducidad del producto.
- **Logística:** arrastrar los nodos de la red en el plano; la capacidad del vehículo es una sola cifra en la unidad de cada material.

**Fases siguientes**

- Fase 3, driver real: Modbus TCP o MQTT, detrás de una feature apagada y solo en localhost, con hardware de prueba.
- Fuera de alcance mientras no se defina una fase:
  - ventas con trazabilidad hasta el cliente y contabilidad (la fase G ya modela la demanda de clientes como reservas y consumos);
  - registro y baja de activos;
  - multiusuario en red.

---

## 9. Compilar, correr y verificar

```sh
cargo run -p brew-app                                       # abre la base del espacio de trabajo
cargo run -p brew-app -- projects/plantilla-herms.brew.json # abre un archivo suelto
cargo build -p brew-app --release                           # ejecutable en target/release/brew-app.exe
powershell -ExecutionPolicy Bypass -File scripts/empaquetar.ps1   # zip portable en dist/, sin requisitos (docs/plan-instalador.md)

cargo build --workspace
cargo test --workspace                                      # el dominio se prueba sin ventana
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Para trabajar rápido, prueba primero los crates de dominio con `-p`, por ejemplo `cargo test -p brew-core`. `brew-app` arrastra GPUI y Ely y compila mucho más lento.

### Atajos y consola

El panel **Ayuda** de la barra de actividad tiene la lista completa. Los atajos principales son:

| Atajo | Qué hace |
|---|---|
| Ctrl+Z / Ctrl+Y | Deshacer y rehacer |
| Ctrl+C / Ctrl+V / Ctrl+D | Copiar, pegar y duplicar equipos |
| Supr | Quitar la selección |
| R / Mayús+R / F | Girar 90° y espejar la selección |
| Flechas | Mover 1 mm (10 mm con Mayús) |
| Retroceso / Esc | Al trazar una tubería: quitar el último quiebre / cancelar |
| Ctrl+J | Mostrar u ocultar el panel inferior |
| Ctrl+W / Ctrl+Tab | Cerrar la pestaña / pasar a la siguiente |

La consola del panel inferior acepta órdenes en español. `ayuda` las lista todas. Las más útiles:

| Orden | Qué hace |
|---|---|
| `encender TAG` / `apagar TAG` / `estado TAG` | Operar un equipo |
| `leer TAG` | Lectura de un sensor |
| `sensor TAG forzar 78` / `sensor TAG perfil seno 60 5 600` | Forzar valores y perfiles de prueba |
| `secuencia iniciar NOMBRE` | Arrancar una secuencia |
| `etapa forzar E3` | Forzar una etapa |
| `sim iniciar` / `sim velocidad 10` | Controlar la simulación |
| `paro` | Paro de emergencia |
| `stock` / `recibir …` / `transferir …` | Almacén |
| `traza LOTE` | Trazabilidad de un lote |
| `usuario supervisor` | Cambiar el usuario activo |
| `experimento ejecutar NOMBRE` / `experimento estado` | Correr las réplicas de un experimento y ver el avance |

### Normas de referencia

El modelo sigue estas normas como guía de nomenclatura, símbolos y comportamiento. **No es una certificación** ni sustituye la ingeniería de una planta real.

| Tema | Normas |
|---|---|
| Instrumentación y burbujas | ISA-5.1, IEC 61987, ISO 80000 y UCUM |
| Sensores | IEC 60751, IEC 60584-1, IEC 60770-1, EN 837-1, ISO 20456, ISO 15212-2 e ISO 10790 |
| Diagnóstico | NAMUR NE 107 y NE 43 |
| Alarmas | ISA-18.2 / IEC 62682 |
| Equipos | ISO 14224 |
| Tuberías | ISO 20560-1, DIN 11850, ASME BPE, ISO 1127 y ASME B36.19M |
| Dibujo | ISO 10628, ISO 216, ISO 5457, ISO 7200 e ISA-88 (áreas) |
| Eléctrico | IEC 60617, IEC 81346-2, IEC 60364-5-52, IEC 60898 e IEC 60947 |
| Diagramas de flujo | ISO 5807 |
