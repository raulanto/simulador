# Plan de pulido de las interfaces

Análisis de la interfaz tal como quedó después de las fases 1 a H y del envasado. Sale de leer el código de cada vista (`crates/brew-app/src/views/`), no de capturas: los tamaños y la apariencia exacta hay que confirmarlos con la app abierta antes de cada fase de pulido.

**Regla de este plan:** no se quita nada. Lo que se reordena cambia de lugar o de forma (una sección pasa a subpestaña, un texto a tooltip), pero sigue estando. Antes de tocar una vista se hace su lista de comprobación, como pide `CLAUDE.md`.

## 1. Resumen

La aplicación hace mucho y casi todo está bien resuelto por dentro, pero por fuera se nota que cada fase agregó su pestaña sin un recorrido común. Los cinco problemas de fondo:

1. **No hay un camino de primer uso.** Después de la bienvenida y del inicio, el editor abre con el plano, dos barras con unos 25 iconos sin texto, una barra de simulación y una de etapas. Nada dice «empieza aquí» ni en qué orden se usan las cosas. Lo que el usuario necesita para ver un resultado (correr la simulación o arrancar una secuencia) no está señalado desde las pestañas que lo necesitan.
2. **Resultados y configuración en el mismo desplazamiento.** Las pestañas de las fases E a H (Costos, Mantenimiento, Envasado, Inventario, Transporte) siguen el patrón *tarjetas → resultados → «Configuración» al final*, todo en una sola columna larga. La primera vez los resultados están en cero o en «—» y la configuración, que es lo primero que hay que hacer, queda abajo y plegada.
3. **Estados vacíos que solo describen.** Casi todos dicen qué falta («Sin paros todavía», «Corre la simulación para ver…», «agrégalos en la configuración») pero no traen el botón que lo hace. Solo Experimentos, Hojas, Fórmulas, Historial, Costos y Estadísticas usan `EmptyState` de Ely, y casi siempre sin acción.
4. **Términos técnicos a la vista.** «Fill rate», «servicio de ciclo», «(s, Q)», «MTBF», «OEE», «WIP», «IC 95 %», «FEFO», «Create», «Dispose», «Process», los comandos de consola en el subtítulo de la pestaña («consola: envasado estado | iniciar [L] | parar») y menciones de ADR. Algunos tienen tooltip, pero no hay un glosario ni un patrón común.
5. **Pestañas que no se encuentran.** Etapas, Almacenes, Clases de material, Especificaciones de tubería, Lista de líneas, Lista de cargas, Áreas, Hoja y rótulo, Leyenda y Guía de nomenclatura solo se abren desde otro lugar (el panel Proceso, Materiales, el inspector, el panel Dibujo o Ayuda). No tienen icono propio y no aparecen en ningún índice.

## 2. Recorrido de primer uso

### 2.1 Lo que el usuario necesita lograr

Un primer resultado visible en menos de cinco minutos, con una plantilla, sin leer documentación:

| Paso | Qué hace | Dónde está hoy | Dónde se pierde |
|---|---|---|---|
| 1 | Entra | Pantalla de entrada → «Entrar» | — |
| 2 | Elige una plantilla o abre un proyecto | Inicio: portada, recientes, lista y plantillas | La portada ofrece «Nuevo proyecto» (asistente vacío) antes que las plantillas, que están al final de la página |
| 3 | Mira la planta | Plano con equipos y tuberías | Nada explica qué es cada barra; ~25 iconos sin rótulo |
| 4 | Corre la simulación | Barra de simulación (iniciar, pausa, velocidad) | No se sabe que hay que arrancarla ni que las pestañas de resultados dependen de ella |
| 5 | Arranca una secuencia o una etapa | Panel derecho «Proceso» o «Secuencia», o el editor de secuencias en otra ventana | Una plantilla de servicio (banco, urgencias) solo da resultados si se arranca su secuencia; no está dicho |
| 6 | Ve resultados | Tablero, alertas, Estadísticas | Estadísticas está en la barra derecha, en el segundo grupo de iconos |
| 7 | Experimenta | Experimentos | Ya trae el experimento de la plantilla, pero hay que saber que existe |
| 8 | Analiza | Costos, Mantenimiento, Envasado, Inventario, Transporte | Cada una pide configurar algo que el usuario no sabe que falta |

### 2.2 Cómo guiarlo

1. **Primeros pasos del proyecto** (nuevo): una tarjeta plegable al abrir un proyecto, en el panel izquierdo «Proyecto» o como pestaña fija, con avance (`Stepper` o `Steps` de Ely, ya usados en el asistente). Cada paso se marca solo, a partir del estado del proyecto:
   1. Revisa el plano (hecho al tener equipos).
   2. Corre la simulación (hecho cuando `stats().time_s > 0`).
   3. Arranca una secuencia o una etapa (hecho cuando hubo una corrida).
   4. Mira las estadísticas (hecho al abrir la pestaña).
   5. Corre un experimento (hecho con una corrida guardada).
   6. Opcional, según lo que traiga el proyecto: costos, mantenimiento, inventario, logística, envasado.

   Cada paso tiene un botón que lleva al lugar («Iniciar simulación», «Abrir Proceso», «Abrir Estadísticas»). Se puede ocultar y se recuerda en `ui_state` por proyecto.
2. **Inicio:** las plantillas suben junto a la portada. La portada ofrece dos acciones del mismo peso: «Empezar con una plantilla» y «Proyecto vacío». Las plantillas dicen qué se ve al abrirlas («corre su secuencia y verás la fila y la espera»).
3. **Estados vacíos con acción** en todas las pestañas de resultados (regla 3.3).
4. **Barra de estado de la simulación visible desde cualquier pestaña de resultados:** si la simulación no ha corrido, un aviso arriba de la pestaña («Estos resultados salen de la simulación. Aún no ha corrido.» y el botón «Iniciar»).
5. **Rótulos en las barras de iconos:** al pasar el ratón ya hay tooltip; agregar el nombre del grupo como separador con texto («Construir», «Almacén», «Personas»; «Operar», «Analizar», «Planta»), y la opción de mostrar los nombres junto a los iconos.

## 3. Reglas de presentación comunes

### 3.1 Estructura de una pestaña

Todas las pestañas de documento ya usan `form::page` (encabezado con título, descripción y acciones). Sobre eso:

1. **Encabezado:** título, una frase de qué es en lenguaje del usuario y las acciones principales a la derecha. Sin comandos de consola ni ADR en la descripción: los comandos pasan a un tooltip del icono de ayuda del encabezado o a la ayuda.
2. **Subpestañas «Resultados» y «Configurar»** (`navigation::Tabs` de Ely, como en Configuración del proyecto) en Costos, Mantenimiento, Envasado, Inventario, Transporte y Experimentos. Si la configuración está incompleta, la pestaña abre en «Configurar» y lo dice; si ya hay datos, abre en «Resultados».
3. **Resultados:** primero las tarjetas KPI (las `tile` de `statistics`), luego el contenido principal (tabla o gráfica) y al final el detalle.
4. **Configurar:** secciones plegables (`Accordion`) con su ayuda. Los errores de `problems()` arriba, con un enlace a la sección que falla.

### 3.2 Configuración larga: simple y avanzado

En las configuraciones de más de una pantalla (Costos, Mantenimiento, Inventario, Transporte, Sensor, Línea de tubería), un interruptor «Mostrar opciones avanzadas». En modo simple solo quedan los campos sin los que no corre. Ejemplos de lo que pasa a avanzado: distribuciones Weibull y triangular, demanda por periodos de energía, carriles únicos, batería, red simulada de sensores. Nada se borra: está detrás del interruptor.

### 3.3 Estados vacíos

Siempre con `EmptyState` de Ely y estas tres partes:

- qué se verá aquí, en una frase;
- qué falta para que haya datos;
- un botón a la acción que falta: «Iniciar simulación», «Configurar vehículos», «Agregar una política», «Crear experimento», «Arrancar la secuencia».

Nunca una tabla vacía ni una fila de ceros sin explicación. Un «—» en una tarjeta lleva tooltip con el motivo.

### 3.4 Términos y ayuda

- **Glosario** nuevo en el panel Ayuda, con búsqueda: OEE, MTBF, MTTR, disponibilidad, rendimiento, calidad, fill rate, servicio de ciclo, (s, Q), (s, S), (R, S), stock de seguridad, punto de reorden, cobertura, rotación, WIP, utilización, IC 95 %, réplica, semilla, calentamiento, VA/NVA, FEFO, FIFO, Create, Process, Decide, Dispose, Transport, abandono, renuncia, NPSH, ISA-5.1, ISA-18.2, NE 107.
- **El término en pantalla en español primero**: «Pedidos servidos al momento (fill rate)», «Disponibilidad × rendimiento × calidad (OEE)», «Tiempo medio entre fallas (MTBF)». La sigla queda entre paréntesis, con tooltip que abre la entrada del glosario.
- **Módulos estilo Arena con nombre en español**: «Llegada (Create)», «Proceso con recurso (Process)», «Decidir (Decide)», «Salida (Dispose)», «Viaje (Transport)». Hoy `StepKind::label` pone el inglés primero.

### 3.5 Nombres, números y unidades

- Una sola forma de nombrar cada cosa en todas las vistas. Hoy: «Inventario y compras» en el icono y la pestaña, `doc-compras` y «compras» en el id; «Línea de envasado» y «Envasado»; «Mantenimiento y turnos» y «OEE». El icono, la pestaña y la sección de ayuda usan el mismo nombre.
- Todos los números por `views/format.rs` (`number`, `percent`, `money`, duraciones). Revisar que ninguna vista use `format!("{:.1}")` directo para mostrar.
- Las duraciones largas en h y min, no en s: «espera 3 min 30 s», no «210 s», salvo en tablas técnicas.
- Moneda con el símbolo de la configuración del proyecto.

### 3.6 Densidad y retroalimentación

- Margen y espacio iguales en todas las páginas (los de `form::page` y `form::section`).
- Un máximo de 4 a 6 tarjetas KPI por fila; el resto, en la tabla.
- Toda acción que cambia algo deja un aviso breve (la barra de estado ya existe: `PlantWindow::status`). Las que no se deshacen (borrar, forzar etapa, saltar paso) piden confirmación en línea, como ya hace «Forzar».

## 4. Auditoría por vista

Prioridad: **alta** = bloquea el primer uso o confunde a todos; **media** = se entiende con esfuerzo; **baja** = pulido.

### 4.1 Entrada, inicio y marco

| Vista | Para qué sirve | Necesita antes | Primera vez | Problema | Propuesta | Prioridad |
|---|---|---|---|---|---|---|
| Pantalla de entrada (`home/splash.rs`) | Entrar a la app | — | Medusas y «Entrar» | Recién hecha; el interruptor para no mostrarla está en la configuración del proyecto, que solo existe con un proyecto abierto | Mover el interruptor también al inicio (menú de la barra) | baja |
| Inicio (`home/`) | Abrir o crear un proyecto | Base del espacio de trabajo | Portada, recientes, lista, plantillas | Las plantillas, que son la forma rápida de empezar, están al final; «Nuevo proyecto» lleva al asistente vacío | Plantillas junto a la portada; dos acciones del mismo peso; cada plantilla dice qué mostrará | **alta** |
| Barra de título y herramientas (`toolbar.rs`) | Usuario, modo, paro, guardar, deshacer, configuración, editor de secuencias, etapa | — | Muchos botones con icono | Mezcla navegación, edición y seguridad; el paro de emergencia al lado de guardar | Agrupar: navegación (inicio, configuración) · edición (guardar, deshacer, rehacer) · operación (modo, etapa, paro, a la derecha y separado) | media |
| Barra de simulación (`sim_bar.rs`) | Iniciar, pausar, velocidad | — | Botones sin explicación | Es lo primero que hay que usar y no se distingue | Botón «Iniciar simulación» primario mientras no ha corrido; tiempo simulado siempre visible | **alta** |
| Barras de iconos (`rail.rs`, `side_panel.rs`, `right_bar.rs`) | Abrir paneles y pestañas | — | ~25 iconos | Sin texto; los grupos no tienen nombre; secciones secundarias sin icono | Nombre de grupo en los separadores; opción de mostrar nombres; un índice «Todas las vistas» en Ayuda | **alta** |
| Panel inferior (`dock/`) | Bitácora, alertas, sensores, instrumentos, problemas, movimientos, KPIs, consola | — | Vacío o con bitácora | Ocho vistas en pestañas pequeñas; «Problemas de diseño» es importante y queda escondido | Insignia con el número de problemas en su pestaña y en la barra de título | media |
| Consola (`dock/` + `brew-core/console`) | Órdenes por texto | Saber los comandos | Línea vacía | Los comandos solo se descubren en subtítulos de pestañas | `ayuda` en la consola con la lista; autocompletar con los nombres que ya conoce | baja |
| Configuración del proyecto (`setup/`) | Datos generales, simulación, plano, almacén, alertas, historial | Proyecto abierto | Pestañas con muchos campos | Larga; mezcla lo de todos los días con lo raro | Modo simple y avanzado (3.2); la preferencia de la app separada en su propio bloque | media |
| Ayuda (`help.rs`) | Atajos, ISA-5.1, señales, numeración | — | Lista de atajos | Solo cubre el plano | Agregar glosario (3.4), índice de vistas y los primeros pasos | **alta** |

### 4.2 Construir (barra izquierda)

| Vista | Para qué sirve | Necesita antes | Primera vez | Problema | Propuesta | Prioridad |
|---|---|---|---|---|---|---|
| Plano (`canvas/`) | Dibujar y ver la planta | — | La planta de la plantilla | Muchas capas y herramientas; la barra P&ID tiene 8 herramientas con icono | Tooltip con atajo en cada herramienta (ya hay algunos); recordatorio en la barra de estado de la herramienta en curso | media |
| Proyecto (`projects.rs`) | Guardar, importar, exportar, guardar como plantilla | — | Botones | Aquí cabe la tarjeta de primeros pasos | Agregar «Primeros pasos» (2.2) | **alta** |
| Capas (`layers.rs`, `layer_kinds.rs`, `mount_tree.rs`) | Qué se ve, orden y bloqueo, qué va dónde | — | Árbol | Tres cosas en un panel | Secciones plegables con nombre claro | baja |
| Dibujo P&ID (`pid/side.rs`) | Editar lo elegido del dibujo | Algo elegido | Vacío si no hay nada elegido | Las pestañas Áreas, Hoja, Señales, Leyenda y Nomenclatura solo salen de aquí | Estado vacío que liste esas pestañas como enlaces | media |
| Banco de símbolos (`bank.rs`) | Poner símbolos en el plano | — | Buscador y categorías | Bien | — | baja |
| Catálogo (`catalog/`) | Tipos de equipo e instrumentos | — | Lista | Ficha técnica larga | Modo simple y avanzado | baja |
| Materiales (`pages/materials.rs`) | Catálogo de materiales, existencias y lotes | — | Lista de la plantilla | Almacenes y Clases de material solo se abren desde aquí | Botones visibles en el encabezado («Almacenes», «Clases») | media |
| Lotes (`pages/lots.rs`) | Lotes de producción y trazabilidad | Receta y materiales | Lista | Bien estructurado | Estado vacío con «Crear lote» | baja |
| Usuarios y roles (`pages/users.rs`) | Personas y permisos | — | Lista | Matriz de permisos ancha | Agrupar permisos por área | baja |
| Solicitudes (`requests.rs`) | Autorizaciones pendientes | Equipo crítico | Vacío | Sin explicar cuándo aparecen | Estado vacío que lo explique | baja |

### 4.3 Operar (barra derecha, paneles)

| Vista | Para qué sirve | Necesita antes | Primera vez | Problema | Propuesta | Prioridad |
|---|---|---|---|---|---|---|
| Inspector (`inspector/`) | Datos de lo elegido | Algo elegido | Vacío | Seis secciones; bien | Estado vacío «Elige un equipo o una tubería en el plano» | baja |
| Proceso (`process.rs`) | Etapas paso a paso y forzar | Etapas | Lista de etapas | Es el lugar donde se arranca el proceso y no se anuncia así | Botón «Arrancar» primario en la etapa actual; enlace a «Etapas del proceso» visible | **alta** |
| Secuencia (`sequences.rs`, `step_row.rs`) | Secuencia en marcha | Secuencias | Lista | Arrancar una secuencia es clave para las plantillas de servicio | Botón «Arrancar» por secuencia, y abrir el editor | **alta** |
| Alertas (`alerts.rs`) | Alarmas activas | Simulación | Vacío | Bien | Estado vacío | baja |
| Tablero (`board.rs`) | Encender y apagar equipos | — | Botones por equipo | Bien | — | baja |
| Interbloqueos (`interlocks.rs`) | Reglas de seguridad | — | Lista | Bien | — | baja |
| Editor de secuencias (`flow/`) | Diagrama de pasos | — | Diagrama | Paleta con 21 formas (ISO y Arena) mezcladas; nombres en inglés primero | Paleta en dos grupos con nombre («Diagrama de flujo», «Simulación de entidades»); nombres en español primero (3.4) | media |

### 4.4 Analizar (barra derecha, pestañas)

| Vista | Para qué sirve | Necesita antes | Primera vez | Problema | Propuesta | Prioridad |
|---|---|---|---|---|---|---|
| Experimentos (`experiments/`) | Comparar escenarios con réplicas | Una secuencia o etapa que produzca algo | `EmptyState` con «Nuevo experimento» si no hay | La definición tiene muchos campos; «IC 95 %», «semillas comunes» sin explicar | Subpestañas Definir y Resultados; glosario | media |
| Estadísticas (`statistics/`) | Reporte estilo Arena | Simulación corrida con una secuencia | «Sin tiempo medido todavía: inicia la simulación» | Siete categorías y claves técnicas; sin botón para iniciar | Estado vacío con «Iniciar simulación» y «Arrancar secuencia»; claves solo en el tooltip | **alta** |
| Historial (`history/`) | Corridas guardadas y comparación | Base y corridas cerradas | Lista vacía | «Diferencia de Welch» a la vista; filtros arriba | Glosario; estado vacío que explique cuándo se guarda una corrida | media |
| Fórmulas (`formulas/`) | Variables y KPIs propios | — | Lista y editor | Bien resuelta; catálogo extenso | — | baja |
| Hojas de cálculo (`sheets/`) | Hojas con fórmulas | — | `EmptyState` | Bien | — | baja |

### 4.5 Planta (barra derecha, pestañas de las fases E a H)

| Vista | Para qué sirve | Necesita antes | Primera vez | Problema | Propuesta | Prioridad |
|---|---|---|---|---|---|---|
| Costos (`costs/`) | Cuánto cuesta la corrida y cada lote | Tarifas y simulación | Desglose vacío con aviso | Resultados, escenarios y tarifas en una columna; las tarifas, que van primero, están al final | Subpestañas Resultados · Escenarios · Tarifas; abrir en Tarifas si están vacías | **alta** |
| Mantenimiento y turnos (`maintenance/`) | Fallas, reparaciones, turnos y OEE | Equipos con fallas, turnos o ciclo ideal | «Ningún equipo tiene fallas, turnos…» sin botón | OEE, MTBF, MTTR y Pareto a la vista sin explicar; configuración larga | Subpestañas Resultados · Configurar; botón «Agregar falla a un equipo»; glosario; modo simple | **alta** |
| Línea de envasado (`packaging/`) | Embotellar un lote | Lote en E8 e insumos | «El proyecto no tiene línea» | Subtítulo con comandos de consola; iniciar depende de la etapa y no se dice | Encabezado con «Iniciar envasado» y el motivo si no se puede; comandos al tooltip | media |
| Inventario y compras (`supply/`) | Reposición, órdenes y servicio | Políticas y demanda; simulación | Tarjetas en «—» y tablas vacías | «Fill rate», «servicio de ciclo», «(s, Q)» y la fórmula del punto de reorden en el texto; configuración al final | Subpestañas; términos en español con glosario; estado vacío con «Agregar política» | **alta** |
| Logística y transporte (`transport/`) | Flota, viajes y costo | Red, vehículos y reglas | «No hay vehículos ni bandas» | Configurar la red con números (X, Y en m) en vez de dibujarla; la capa «Rutas» del plano no se anuncia | Subpestañas; botón «Dibujar en el plano» que active `Tool::Route`; estado vacío con acción | **alta** |
| Lista de líneas, cargas eléctricas y especificaciones de tubería (`piping/`, `electrical/`) | Listas de ingeniería | Plano | Tablas | Solo se abren desde el inspector o un enlace | Índice de vistas en Ayuda; enlace desde Configuración › Plano | media |
| Etapas, Almacenes y Clases de material | Configuración del proceso y del almacén | — | Formularios | Solo desde Proceso o Materiales | Índice de vistas y enlaces en Configuración | media |

### 4.6 Componentes de Ely

Lo que ya se usa bien: `Tabs` (Configuración), `Accordion` (configuraciones), `EmptyState` (6 vistas), `Card`, `KpiCard`, `BarChart`, `LineChart`, `Histogram`, `WaterfallChart`, `ProgressBar`, `Steps` (asistente), `Switch`, `Select`, `NumberInput`, `InlineMessage`, `Callout`.

Lo que encajaría mejor:

- `Tabs` para Resultados y Configurar en las pestañas de la sección 4.5.
- `EmptyState` con acción en todas las vistas de resultados.
- `Stepper` o `Steps` para los primeros pasos del proyecto.
- `Callout` para el aviso «la simulación no ha corrido».
- `Tooltip` en cada sigla, que abra la entrada del glosario.
- `SearchInput` en el glosario y en el índice de vistas.

Antes de cada fase se revisa en el código de Ely de la revisión fijada (`a8565ad5`) qué ofrece cada componente.

## 5. Fases de pulido

Cada fase deja su lista de comprobación antes y después, la app compilada, las pruebas en verde y `README.md` y `CLAUDE.md` al día.

| Fase | Contenido | Vistas |
|---|---|---|
| **P1. Recorrido y estados vacíos** | Primeros pasos del proyecto con avance; plantillas arriba en el inicio; botón «Iniciar simulación» destacado; aviso «la simulación no ha corrido» en las pestañas de resultados; `EmptyState` con acción en todas | Inicio, Proyecto, barra de simulación, Proceso, Secuencia, Estadísticas, Costos, Mantenimiento, Inventario, Transporte, Envasado |
| **P2. Resultados contra configuración** | Subpestañas Resultados y Configurar; abrir en la que haga falta; modo simple y avanzado en las configuraciones largas | Costos, Mantenimiento, Envasado, Inventario, Transporte, Experimentos, Configuración del proyecto |
| **P3. Glosario y ayuda** | Glosario con búsqueda en Ayuda; términos en español con la sigla entre paréntesis y tooltip; nombres de módulos en español; comandos de consola al tooltip y a `ayuda` en la consola; índice de todas las vistas | Ayuda, todas las vistas con siglas, paleta del editor de secuencias, consola |
| **P4. Vistas por grupo** | Nombres de grupo en las barras de iconos y opción de mostrar nombres; barra de título agrupada; nombres consistentes; revisión de formato numérico y duraciones | Barras, barra de título, panel inferior, todas |

**Estado de P2 (hecha, 2026-12-23).** Componente común `views/result_tabs.rs` y lógica en `app/config_mode.rs`:

- **Pestañas con subpestañas:** Costos, Mantenimiento y turnos, Inventario y compras, Logística y transporte, Línea de envasado y Experimentos.
- **Subpestaña al abrir:** la primera vez abre «Configurar» si al módulo le falta lo mínimo, y «Resultados» si no. En Logística sin red abre «Resultados», cuyo aviso lleva a dibujar rutas en el plano.
- **Qué se recuerda:** la subpestaña elegida y el modo avanzado se guardan por proyecto en `ProjectUi`.
- **Avisos de P1:** su botón «Configurar…» cambia de subpestaña y pone primero, y abierta, la sección que falta.
- **Modo simple y avanzado** en Costos, Mantenimiento, Inventario y Logística:

  | Pestaña | Simple | Solo en avanzado |
  |---|---|---|
  | Costos | Moneda, Energía, Mano de obra, Recursos y equipos | Materiales, Agua y servicios, Indirectos, Merma, entidades y mantenimiento |
  | Mantenimiento | Fallas, Planes | Inicio y técnicos, Calendarios y turnos, Ciclos ideales |
  | Inventario | Políticas, Proveedores | Costo de mantener, Demanda de clientes |
  | Logística | Nodos, Segmentos, Vehículos | Bandas, Movimientos |

  En modo simple, si una sección avanzada tiene algo distinto de lo predeterminado, se avisa: «N ajustes avanzados activos», con sus nombres y un botón «Ver». Cada sección lleva una frase arriba.
- **Envasado y Experimentos** no tienen modo, porque su configuración es corta.
- **Cambios pendientes:** en Experimentos, el borrador sin guardar marca «Configurar •». En las demás, cada campo se guarda al salir de él, también al cambiar de subpestaña, y se deshace con Ctrl+Z.
- **Archivos divididos:** `views/costs/settings.rs` (700 líneas) quedó en `settings.rs`, `labor.rs` y `lists.rs`, y `views/transport/settings.rs` en `settings.rs` y `fleet.rs`.
- **Pendiente de P2:** la Configuración del proyecto ya va en pestañas y no se tocó.

Orden sugerido: P1 primero, porque es lo que hoy impide empezar. P2 y P3 pueden ir en cualquier orden. P4 cierra.
