# ADR 0006: plano P&ID normalizado

- Estado: aceptada
- Fecha: 2026-12-21
- Esquema de proyecto: 15 (migración `v14_a_v15`)

## Contexto

El plano ya era un diagrama a escala:

- Equipos con símbolos ISO 10628 y tuberías con designación y color ISO 20560.
- Burbujas ISA-5.1 en campo, en tablero y en DCS.
- Reglas en mm, cuadrícula, ajuste a otros equipos, alinear, capas, medir entre dos equipos, bloquear y ocultar por equipo.

Para leerse como un P&ID le faltaba lo siguiente:

| Falta | Norma | Estado tras esta ADR |
|---|---|---|
| Secciones del plano con jerarquía | ISA-88 | Hecho: áreas en rectángulo o polígono; sitio › área › celda › unidad |
| Numeración por sección | Convención del proyecto | Hecho: serie por área, renumerar con vista previa y deshacer |
| Hoja con marco, zonas y rótulo | ISO 216, ISO 5457, ISO 7200 | Hecho: A4–A0, orientación, escala, zonas, rótulo, revisiones y notas |
| Líneas de señal | ISA-5.1 | Hecho: proceso, eléctrica, neumática, capilar, hidráulica, datos e inalámbrica |
| Burbuja por ubicación | ISA-5.1 | Hecho: 7 ubicaciones con su forma y su línea central |
| Letras de tags y validación | ISA-5.1 | Hecho: tablas, lector, asistente y validador en «Problemas de diseño» |
| Leyenda | — | Hecho: generada de lo que se usa, copiada en CSV |
| Guías y ajuste a guías | — | Hecho: clic en la regla, arrastrar, soltar en la regla quita |
| Anotaciones | ISO 129 (cotas) | Hecho: texto, llamada, cota y nube de revisión |
| Buscar un tag y centrarlo | — | Hecho |
| Ayuda contextual | — | Hecho: panel «Ayuda» y pestaña «Guía de nomenclatura» |
| Rotar y espejar equipos | — | Pendiente: el modelo no guarda giro y los puertos van fijos izquierda→derecha |
| Duplicar en serie, repartir | — | Pendiente: hoy hay duplicar y alinear |
| Trazar señales con clics en el plano | — | Pendiente: hoy se agregan desde la pestaña |
| Asignar un equipo a un área a mano | — | Pendiente: la pertenencia es geométrica |
| Exportar el plano (PDF/SVG) | — | Pendiente |

## Decisión

1. **Módulo `brew-core/src/drawing/`.**
   - Contiene `Project::drawing` con áreas, anotaciones, señales, guías y hoja.
   - Todo se edita por `EditCommand::{SetArea, RemoveArea, RenumberArea, SetAnnotation, RemoveAnnotation, SetSignal, RemoveSignal, SetSheet, SetGuides}`.
   - Un cambio del dibujo es `Edit::Drawing` con el antes y el después, así que se puede deshacer y deja el evento `DrawingChanged`.
   - Renumerar es un lote de `Rename` y `Sensor`.
2. **Pertenencia derivada.**
   - Un equipo es del área más chica que contiene su centro (`Project::area_of`).
   - Su serie es la del ancestro más cercano que tenga serie (`series_area`).
   - Un área bloqueada impide mover y editar sus equipos (`edit/style.rs::unlocked`).
   - No se guarda la pertenencia: mover un equipo lo cambia de área sin pasos extra.
3. **Letras ISA-5.1 como datos** en `catalog/isa_letters.rs`. El validador (`drawing/nomenclature.rs`) avisa y no bloquea, porque un proyecto viejo puede tener tags libres.
4. **Ubicación de la burbuja.** `Location` pasa de 3 a 7 valores (campo, tablero, tablero auxiliar, detrás del tablero, DCS, PLC, computadora), con `shape()` y `line()`. Los valores viejos se leen igual.
5. **Migración `v14_a_v15`.** Un proyecto con equipos recibe el área «100 – General», que los cubre a todos, sin renumerar nada. Las plantillas traen áreas propias:
   - HERMS: 100 Cocimiento, 200 Fermentación, 300 Maduración y servicio, y una hoja A3 a 1:20.
   - Agua: el área 100 con tres celdas (C1 Captación, C2 Tratamiento y bombeo, C3 Distribución).
6. **Interfaz, sin modales.**
   - **En el plano:** la hoja (`sheet_frame.rs`), las áreas, señales y anotaciones (`pid_draw.rs`, `stroke.rs`), la entrada de las herramientas y de las guías (`drawing_input.rs`) y la barra del P&ID (`pid_bar.rs`).
   - **Pestañas** en `views/pid/`: Áreas, Hoja y rótulo, Señales y anotaciones, Leyenda y Guía de nomenclatura.
   - **Árbol de áreas** en Capas, con ocultar, aislar, bloquear, encuadrar y editar.
   - **Avisos de nomenclatura** en «Problemas de diseño» y un **panel «Ayuda»** en la barra de actividad.

## Consecuencias

- El documento crece con `drawing`; un archivo sin ese campo lo lee vacío (`serde(default)`).
- La hoja se dibuja en mm de papel multiplicados por la escala, sobre el plano. Su texto se oculta por debajo de unos 6 px para no ensuciar al alejarse.
- Lo pendiente de la tabla queda para otra ronda.
