# ADR 0009: historial de corridas

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 20 (migración `v19_a_v20`, sin cambios de datos)
- Base del espacio de trabajo: versión 5
- Plan: fase C de `docs/plan-estadisticas-y-costos.md`

## Contexto

Las corridas de experimentos vivían en el `.brew.json` (las últimas 20 por experimento, ADR 0007) y la corrida interactiva no dejaba nada al cerrar. Para comparar escenarios en el tiempo, ver tendencias pasadas y validar cambios hace falta un historial que crezca sin inflar el documento y sin frenar la simulación.

## Decisión

### 1. Qué decide el dominio (`brew-core/src/history/`)

- `Reducer`: una lectura se guarda si se mueve más que la banda muerta desde la última guardada, si pasa el latido (intervalo máximo) o si cambia su calidad NE 107. La banda es `band_pct` % del rango del sensor y nunca menos que su resolución (`band_for`).
- `Aggregator`: mínimo, máximo, promedio y último por minuto y por hora, con todas las lecturas (sin reducir).
- `Difference`: diferencia de medias entre dos escenarios con IC 95 % de Welch (grados de Welch–Satterthwaite); «se distingue» si el intervalo no toca el cero.
- `HistorySettings` en `Settings::history` (esquema 20): grabar o no, banda, latido y retención (detalle 30 días, minutos 365, horas sin límite). Se valida con la sección «simulacion» y se edita en Configuración › Simulación.
- Sin dependencias nuevas; nada de SQL en el dominio.

### 2. La base (`brew-db`, versión 5)

- `runs`: una fila por corrida interactiva y por réplica de experimento: tipo, escenario, semilla, inicio y fin en ms UTC, tiempo simulado, versión del programa y del esquema del proyecto, reporte de estadísticas al cierre (ADR 0008) y valores de la réplica.
- `samples` (detalle reducido con calidad), `samples_minute` y `samples_hour` (agregados), `state_changes` (equipos), `run_events` (eventos con marca de alarma ISA-18.2) y `experiment_runs` (la corrida completa como documento).
- Las marcas son enteros en ms UTC para que el orden y los índices funcionen.
- Solo agregar: las lecturas y los eventos no se editan; las corridas de experimentos tampoco se borran mientras exista su proyecto.
- WAL y `busy_timeout`, para que la ventana y el escritor usen la base a la vez.
- Al migrar desde la versión 4 se enlazan las corridas que ya estaban en los documentos. Guardar el proyecto y terminar un experimento también las enlazan (sin duplicar). El documento conserva las suyas: no se pierde nada.

### 3. Escritura sin frenar

- `Historian`: un hilo con su propia conexión. Recibe lotes por canal, junta lo que haya en una transacción y avisa errores sin detener la simulación.
- En la app, `history::Recorder` pasa cada paso de simulación por la reducción y los agregados, anota cambios de estado y eventos nuevos, y manda lotes al final de cada avance del reloj.
- La corrida se cierra con su reporte al reiniciar la simulación, al cambiar de proyecto o de configuración de simulación. Al cerrar se purga lo vencido.

### 4. Retención

- `Workspace::purge` borra detalle, minutos y horas vencidos según la configuración, solo de las corridas interactivas. Las réplicas y corridas de experimentos no vencen.
- El tamaño de la base se ve en la pestaña Historial.

### 5. Archivo suelto

- Sin base, lo grabado espera en memoria (hasta 20 000 lotes; lo que no cabe se cuenta y se avisa). «Guardar en la base» crea el proyecto en la base del espacio de trabajo, abre el escritor y le pasa lo pendiente.

### 6. Interfaz y consola

- Pestaña «Historial» (icono propio en la barra izquierda): filtros por tipo, fecha y escenario, lista de corridas, detalle con su reporte, comparación de dos o más corridas (tabla de diferencias y, entre réplicas de dos corridas de experimento, diferencia con IC 95 %), tendencia de varios tags superpuesta por corrida con acercamiento (toda, primera hora, primeros 10 min) y el nivel usado (detalle, minuto u hora), y exportar a CSV (lecturas, eventos y estadísticas).
- Consola: `historial corridas`, `historial exportar CORRIDA` y `historial tag TT-101 [DESDE [HASTA]]` con fechas UTC.

### 7. Rendimiento

- Prueba con 1 h simulada a paso de 1 s y 50 tags (180 000 lecturas): la banda deja unas 16 000. El escritor las guarda en unos 0,3 s (compilación de depuración) y la base queda en unos 3,5 MiB. La tendencia de un día sale en alrededor de 1 ms (límite de la prueba: 200 ms).

## Consecuencias

- La tendencia elige la tabla por el tramo pedido: hasta 2 h el detalle, hasta 3 días los minutos, más las horas. Si el detalle venció, cae a los agregados.
- Las réplicas de experimentos guardan sus valores y su semilla, no sus lecturas: repetirlas con la misma semilla da lo mismo.
- Segunda ronda (base versión 6, columna `runs.interrupted`): la corrida se cierra con su reporte al cerrar la ventana, al cambiar de proyecto, al reiniciar y al pausar la grabación; al abrir la base, `close_interrupted` cierra las que quedaron abiertas por un cierre inesperado con la última marca escrita y las marca «Interrumpida». La pestaña tiene «Grabar historial» (pausa de la sesión), rango de fechas con calendario (`DateRangePicker`) además de los días, filtro «hasta» en `RunFilter::until_ms`, acercar arrastrando sobre la gráfica (`LineChart::zoom`), tendencia por fecha entre corridas, CSV a una carpeta elegida con el diálogo del sistema (se recuerda en `ui_state`), aviso desde 500 MiB y nombres legibles (estado con insignia, fecha local, tag con variable y unidad).
- Pendiente: guardar las lecturas de las réplicas de experimentos (opción por experimento; hoy guardan valores y semilla, y repetirlas con la semilla da lo mismo).
