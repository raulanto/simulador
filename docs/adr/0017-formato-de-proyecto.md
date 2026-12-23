# ADR 0017: formato del proyecto en disco

- Estado: **propuesta, pendiente de decisión** (no hay código todavía)
- Fecha: 2026-12-23
- Depende de: ADR 0016 (módulos), base del espacio de trabajo (`brew-db`)

## Contexto: cómo se guarda hoy

- **La fuente de verdad ya es la base**, no el `.brew.json`. `brew-db` guarda cada proyecto como un documento JSON en `projects.document` (SQLite en `%APPDATA%\brew-sim\workspace.db`). Al guardar proyecta además tablas propias (almacenes, lotes, movimientos, lotes de producción, roles, usuarios), pero el documento manda.
- **El `.brew.json` suelto** se usa para tres cosas: abrir un archivo con `cargo run -- ruta`, importar y exportar, y las plantillas de fábrica de `projects/`.
- **Migraciones**: 28 pasos `vN_a_vN+1` sobre el documento entero en `serde_json::Value` (`brew-store/src/migrations/`), cada uno con su prueba y su archivo de la versión anterior.
- **Tamaño medido**: HERMS, la plantilla más grande, pesa 125 KB con sangría y unos 70 KB compacta. Por partes (compacta): equipos 10 KB, secuencias 9 KB, inventario 9 KB, tuberías 9 KB, instrumentos 7 KB, sensores 6 KB; lo demás, menos de 3 KB cada uno. El historial y la bitácora ya viven en tablas aparte y no crecen el documento.
- **Guardado**: `brew_store::save` escribe a un temporal y renombra; `brew-db` reescribe la fila en una transacción. Reescribir 70 KB tarda menos de un milisegundo.

## Opciones

| Criterio | A. Paquete `Nombre.brewproj/` (un archivo por módulo) | B. Un SQLite por proyecto | C. Base como hoy + paquete solo para exportar e importar |
|---|---|---|---|
| Diffs en git | Buenos, por archivo | Malos (binario) | Buenos en lo exportado |
| Corrupción | Riesgo de quedar a medias entre archivos: renombrar es atómico por archivo, no por el conjunto. Hace falta un diario o un manifiesto con versión | Muy bajo (transacciones, WAL) | Igual que hoy (transacción en la base) |
| Sincronizar en carpetas de nube (OneDrive, donde está este repositorio) | Conflictos por archivo y copias «-PC» dentro del paquete | Un archivo bloqueado mientras está abierto | Un solo archivo exportado |
| Rendimiento | Escribir solo lo que cambió ahorra decenas de KB, que hoy no cuestan nada | Bueno | Igual que hoy |
| Simplicidad | Hay que partir las 28 migraciones por módulo o seguir migrando el documento unido. Además habría dos formas de guardar: la base y la carpeta | Duplica lo que ya hace `workspace.db` | Una función pura que parte y une el documento, sin tocar el guardado |
| Compartir | Hay que comprimir la carpeta | Un archivo | `.zip` del paquete o `.brew.json` |

## Riesgo encontrado

La petición supone que el proyecto vive en un `.brew.json`. En realidad vive en la base. La opción A crearía una **segunda fuente de verdad** con su propio guardado atómico, a la par de la base. Tampoco hay hoy un problema de tamaño ni de rendimiento que lo pida: 70 KB.

Por eso, según lo pedido («si el formato nuevo es riesgoso, reporta antes de migrar»), no lo implementé y dejo la decisión abierta.

## Recomendación

**C**: la base sigue siendo la fuente de verdad, y el paquete `.brewproj` es el formato de intercambio.

1. **Exportar** a `Nombre.brewproj/`, o a su `.zip`, con:
   - `manifest.json` con esquema, versión de la app, id, nombre y módulos activos;
   - un archivo por parte: `plano.json` (equipos, tuberías y dibujo), `instrumentos.json`, `secuencias.json`, `materiales.json`, `costos.json`, `manufactura.json`, `envasado.json`, `inventario.json`, `logistica.json`, `experimentos.json`, `formulas.json`, `electrico.json`, `configuracion.json`, `usuarios.json`;
   - una carpeta `assets/`.

   Cada archivo va en JSON con sangría y orden estable, para que los diffs en git se lean bien.
2. **Importar** un paquete: se une en un documento, se migra con las mismas migraciones de siempre y se valida.
3. Una parte de un módulo apagado **también se exporta**: apagar no borra.
4. **Ida y vuelta** probada: `.brew.json` viejo → migrado → paquete → unido debe dar el mismo `Project`. El guardado del paquete escribe a una carpeta temporal y la renombra, y solo reescribe los archivos cuyo contenido cambió.
5. `.brew.json` sigue abriéndose, importándose y exportándose igual.

Si se quiere de todos modos la opción A, como fuente de verdad sin base, hace falta una decisión aparte sobre la base del espacio de trabajo. También hace falta un diario de escritura para el guardado de varios archivos.
