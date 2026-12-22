# ADR 0010: fórmulas y hojas de cálculo

- Estado: aceptada
- Fecha: 2026-12-22
- Esquema de proyecto: 21 (migración `v20_a_v21`, sin cambios de datos)
- Plan: fase D de `docs/plan-estadisticas-y-costos.md`

## Contexto

Los KPIs, las condiciones de etapa y las variables de experimento solo podían ser lo que el código ya traía. La fase E (costos) necesita cuentas que defina el usuario, y quien diseña la planta quiere hacer números con lo que mide sin salir a otra herramienta.

## Decisión

### 1. Motor propio en el dominio (`brew-core/src/formula/`)

- Sin dependencias nuevas (regla del crate): `lex` (tokens con su posición), `parse` (Pratt, `Expr`), `eval` (`Evaluator` perezoso con memoria y pila para ciclos), `builtin` y `engineering` (funciones puras), `system` (`PlantEnv`: lo que lee la planta), `check` (problemas por campo), `usage` (quién usa una variable), `assist` (sugerencias y ayuda del argumento) y `docs` (catálogo `FUNCTIONS`).
- **Sintaxis** como una hoja de cálculo en español:
  - «;» separa argumentos. La coma entre dígitos es decimal (`1,5`); fuera de un número, la coma también separa, así `MAX(1, 2)` funciona. Por eso `MAX(1,2)` es 1,2: está documentado en la ayuda del campo.
  - Operadores `+ - * / ^ & = <> < <= > >=` y `%` al final. El menos unario liga más que `^` (como Excel): `-2^2 = 4`.
  - Referencias `A1`, `$A$1`, rangos `A1:B5` y otras hojas `Costos!B2` o `'Mi hoja'!B2`. Una celda sin hoja solo vale dentro de una hoja.
  - Nombres de función en español o en inglés (`SUMA`/`SUM`, `SI`/`IF`, `SI.ERROR`/`IFERROR` …), sin distinguir mayúsculas ni acentos.
- **Errores** como Excel con mensaje en español: `#DIV/0!`, `#REF!`, `#NAME?`, `#VALUE!`, `#N/A`, `#NUM!`, `#CICLO!` y `#ERROR!` (sintaxis). Se propagan; `SI.ERROR` los atrapa.
- **Funciones**: matemáticas, estadísticas (`PROMEDIO`, `DESVEST`, `PERCENTIL` inclusivo …), lógicas, de ingeniería (`REYNOLDS`, `DARCY`, `VELOCIDAD`, `JOUKOWSKY`, `PRESION_VAPOR`, `NPSHA`, `AMPACIDAD`, que llaman a `piping::hydraulics` y `electrical`) y de la planta: `TAG(tag; modo)` (actual, promedio, mín., máx.), `KPI`, `ESTADISTICA`, `EXISTENCIA`, `CORRIDA`, `REPLICAS`, `PARAM` y `CARGA_ELECTRICA`.
- **Unidades**: el resultado lleva la unidad que el usuario declara para mostrarlo; los sensores se leen en SI. No hay análisis dimensional (`shortcut:` en `formula/mod.rs`).
- Límites: 200 niveles de anidación y 100 000 celdas por rango.

### 2. En el proyecto (esquema 21)

- `Project::formulas` (`Formulas { variables, sheets }`), con `Formula { id, name, expr, unit, description, kpi }` y `Spreadsheet { id, name, rows, cols, cells, frozen }`; las celdas se guardan como texto («=…» es fórmula).
- `EditCommand::{SetFormula, RemoveFormula, SetSpreadsheet, RemoveSpreadsheet, SetCells, ShiftSheet}` como `Edit::Formulas` con deshacer y el evento `FormulasChanged`. Piden «Editar reglas» y no esperan a que pare la secuencia.
- Una variable no se guarda con problemas (nombre, sintaxis, función o nombre desconocido, hoja que falta, ciclo «a → b → a»). No se renombra ni se quita si alguien la usa (`usage`).
- Insertar o quitar filas y columnas corre las referencias de todo el libro; lo quitado queda `#REF!`. Renombrar una hoja reescribe sus referencias.

### 3. Usos

- `Condition::Formula { expr }` en reglas de etapa y condiciones de avance de los pasos: avanza si es VERDADERO o un número distinto de cero. Las demás condiciones no cambian.
- `ResponseKind::Formula { expr, label }` como variable de experimento, medida al final de la réplica.
- KPIs propios: una variable con `kpi` sale como tarjeta en la pestaña Fórmulas. `KPI()` solo lee los KPIs de lote del código; los propios se usan por su nombre.
- Consola: `formula =EXPR` (o «=EXPR» solo) y `variable [NOMBRE]`.
- La plantilla HERMS trae dos variables y la hoja «Resumen» de ejemplo.

### 4. En la app

- Pestaña «Fórmulas»: KPIs propios, lista con valor en vivo y usos, editor con resaltado, sugerencias en el cursor, ayuda del argumento, error bajo el campo y vista previa; catálogo buscable con «Insertar».
- Pestaña «Hojas de cálculo»: cuadrícula propia (la `Spreadsheet` de Ely calcula con su propio motor y no ve la planta), barra de fórmula con las mismas ayudas, filas y columnas, copiar y pegar con referencias relativas, congelar valores y CSV con «;».
- «+ Fórmula» en las condiciones de paso del editor de secuencias y en las variables de experimento.

## Pendiente

- Importar y exportar .xlsx: un crate aparte `brew-calc` con IronCalc o formualizer y su propia ADR, solo si hace falta.
- Análisis dimensional de unidades.
- Matrices dinámicas, funciones de texto y fecha, nombres de rango.
- Editor de condiciones de etapa con «Fórmula» en la pestaña de etapas (hoy se escriben en el proyecto o en la secuencia).
- Columnas de datos ligadas a corridas y lotes guardados.

## Consecuencias

- El dominio sigue sin dependencias nuevas y todo se prueba sin ventana (`formula/tests.rs`, `plant/formula_tests.rs`, `brew-io/tests/escenarios.rs`).
- Una fórmula se recalcula cada vez que se dibuja; con hojas grandes puede pesar. Congelar valores lo evita.
