# ADR 0007: experimentos, réplicas y semillas

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 18 (migración `v17_a_v18`, sin cambios de datos)
- Plan: fase A de `docs/plan-estadisticas-y-costos.md`

## Contexto

Una corrida de la simulación es una sola muestra: con ruido, distribuciones y fallas sembradas, un resultado aislado no dice cuánto varía. Para comparar escenarios hace falta correr el mismo modelo muchas veces con semillas distintas y resumir con un intervalo de confianza, como en Arena.

## Decisión

### 1. Experimento en el dominio (`brew-core/src/experiment/`)

- `Experiment`: nombre, réplicas (1 a 1000), semilla base, modo de semillas, duración, calentamiento, secuencia que arranca al inicio, cambios del escenario (`Override::{Power, Ambient}`) y variables a medir (`ResponseKind`).
- Variables: promedio, mínimo, máximo o valor final de un sensor; energía (kWh de los equipos encendidos); etapa alcanzada; secuencia terminada y su tiempo; entradas y ocupación de un paso; existencias de un material.
- Lo que pasa durante el calentamiento no se mide (`Collector`).
- `ExperimentRun`: la definición tal como corrió, la fecha, la versión del motor, la semilla y los valores de cada réplica (en orden de réplica) y el resumen por variable. Se cancela sin perder lo que ya terminó (`cancelled`).
- Se guardan en el documento del proyecto (`Project::experiments`), con las últimas 20 corridas por experimento. La fase C las pasa a la base con retención.
- `EditCommand::{SetExperiment, RemoveExperiment, RecordExperimentRun}` como `Edit::Experiments`, con deshacer y evento `ExperimentsChanged`. Guardar o quitar pide «Editar reglas»; registrar una corrida pide «Operar equipos». Ninguna espera a que pare la secuencia de la ventana: no tocan el plano.

### 2. Semillas

- `replica_seed(modo, base, id, k)`: SplitMix64 sobre la base, el número de réplica y, en modo independiente, una sal del id del experimento.
- **Comunes** (por defecto): dos experimentos con la misma base usan las mismas semillas por réplica, para comparar escenarios con menos ruido (números aleatorios comunes).
- **Independientes**: cada experimento tiene las suyas.
- El generador de las secuencias (`SequenceRun`) ahora parte de la semilla del proyecto y del id de la corrida. Antes dependía solo del id, así que una corrida anterior con distribuciones puede dar otros valores.

### 3. Resumen

- `Summary::of`: n, media, desviación muestral, mínimo, máximo y semiancho del IC 95 % con t de Student (tabla hasta 30 grados de libertad, luego 1,96).
- `wide()`: semiancho mayor al 10 % de la media, o menos de dos réplicas. `replicas_for(h)` sugiere cuántas réplicas darían ese semiancho, por n ≈ n₀·(h₀/h)².

### 4. Ejecutor sin ventana (`brew-io/src/experiment.rs`)

- Cada réplica clona el proyecto, le pone su semilla y los cambios del escenario, lo pasa a modo prueba y le quita los usuarios (solo simula). Luego corre `Plant` y `SimDriver` paso a paso como la ventana, con marcas de tiempo fijas.
- Las réplicas se reparten entre `núcleos − 1` hilos (al menos uno). Cada resultado sale por un canal (`Update::{Replica, Failed, Finished}`) y una bandera compartida cancela.
- La app arranca el ejecutor en un hilo propio, recoge los avisos en su reloj y, al terminar, guarda la corrida con `RecordExperimentRun`. Si en medio se cambió de proyecto, no la guarda.
- La simulación interactiva sigue en el hilo de la ventana, como antes.

### 5. Interfaz y consola

- Sección «Experimentos» en la barra de actividad (resumen) y pestaña de documento «Experimentos»: definición, variables, Ejecutar con avance y Cancelar, resumen con aviso de IC ancho, tabla por réplica, corridas anteriores y exportar a CSV.
- Consola: `experimento ejecutar NOMBRE` y `experimento estado`.

## Consecuencias

- Mismo proyecto, misma semilla base y misma versión: mismos valores (prueba `brew-io/tests/experimentos.rs`).
- Las corridas guardadas son la base de las fases B (indicadores de colas y recursos) y C (historial en la base).
- Pendiente: condición de paro distinta de la duración, más cambios de escenario (parámetros de pasos y distribuciones), y comparar dos experimentos lado a lado.
