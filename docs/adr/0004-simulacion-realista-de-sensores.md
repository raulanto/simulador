# ADR 0004: simulación realista de sensores

- Estado: aceptada
- Fecha: 2026-12-21
- Esquema de proyecto: 13

## Contexto

Un simulador de sensores útil imita al dispositivo físico: la señal sigue al proceso o a un patrón lógico, tiene límites, resolución y exactitud, ruido, deriva y fallas, llega con un ritmo, un retardo y una marca de tiempo, y sale en el mismo formato que el hardware. Revisamos lo que ya había (esquemas 9 a 12) contra cinco pilares y cubrimos lo que faltaba.

## Matriz de brechas

Estado: **cumplía** (ya estaba y se dejó), **pulido** (estaba y se mejoró), **nuevo** (se agregó) o **pendiente**.

| Pilar | Aspecto | Dónde | Estado |
|---|---|---|---|
| 1. Señal | La lectura sale del proceso simulado | `brew-sim/src/engine.rs` (`truth`, `pipe_truth`) | cumplía |
| 1. Señal | Perfiles de prueba: constante, rampa, senoidal, escalón y ciclo diario de 24 h | `brew-core/src/sensor/sim.rs` (`Profile`), usado en `engine.rs::sample` | nuevo |
| 1. Señal | Rango LRV–URV con saturación; NAMUR NE 43 en 4–20 mA (3,8/20,5 saturado, < 3,6 o > 21 falla) | `brew-sim/src/sensors.rs`, `sensor/diagnostic.rs` | cumplía |
| 1. Señal | Resolución como paso de cuantización | `sensors.rs` (la mayor entre sensor e instrumento) | cumplía |
| 1. Señal | Exactitud de la ficha (IEC 60751, IEC 60770-1, % del span) aplicada como error | `sensors.rs`: σ = exactitud/2 (k = 2), recortado en ±2σ, así nunca la pasa | pulido |
| 1. Señal | T90 como primer orden (τ = T90/ln 10) | `sensors.rs::Probe::follow`, con prueba | cumplía |
| 2. Ruido | Ruido gaussiano configurable (σ) | `sensors.rs::gaussian` (Box–Muller sembrado); antes era uniforme | pulido |
| 2. Ruido | Deriva por uso que se corrige al calibrar | `SensorSim::drift_per_h`; `Probe::wear` vuelve a cero cuando cambia `Sensor::calibration` | nuevo |
| 2. Ruido | Deriva como falla | `SensorFault::Drift` (ya estaba); ahora crece con el tiempo real entre lecturas | pulido |
| 2. Ruido | Valor congelado, sobrerango, bajo rango, lazo abierto, cortocircuito, ruido excesivo | `SensorFault`, `diagnose` | cumplía |
| 2. Ruido | Picos (outliers) con probabilidad y tamaño | `SensorFault::Spikes`, `SensorSim::{spike_chance, spike_size}` | nuevo |
| 2. Ruido | Pérdida de comunicación | `SensorFault::CommLoss`: no hay lectura nueva; NE 107 F | nuevo |
| 2. Ruido | Batería baja (solo inalámbricos) | `SensorFault::LowBattery` (NE 107 M, se pierde una de cada cuatro); solo con `Signal::Wireless` (WirelessHART, IEC 62591) | nuevo |
| 2. Ruido | Descarga de la batería en el tiempo | — | pendiente |
| 2. Ruido | Estado NE 107 por falla | `diagnose`, con prueba por cada falla | pulido |
| 3. Tiempo | Frecuencia de muestreo por sensor, independiente del paso (muestreo y retención) | `Sensor::period_s`, `engine.rs::sample` | cumplía |
| 3. Tiempo | Periodo por defecto según la variable al montar un sensor | `sensor/sim.rs::default_period_s` (caudal y presión 0,5 s; temperatura 1 s; análisis 5 a 10 s) | nuevo |
| 3. Tiempo | Latencia, jitter y pérdida en la entrega | `brew-io/src/link.rs` (cola con hora de llegada, semilla propia) | nuevo |
| 3. Tiempo | Marca UTC ISO 8601 y número de secuencia por muestra | `brew-io/src/sample.rs`; tiempo de simulación sumado a un inicio UTC (`SimDriver::set_epoch`; la app usa la hora al abrir) | nuevo |
| 3. Tiempo | Receptor que ordena por secuencia y detecta perdidas, fuera de orden y vieja | `brew-io/src/receiver.rs` (`Track`); se ve en la pestaña del sensor | nuevo |
| 4. Protocolo | Transporte separado del formato | `brew-io/src/wire/transport.rs` (`Transport`) | nuevo |
| 4. Protocolo | JSON (JSONL) con esquema documentado | `wire/text.rs::json`; esquema en `wire/mod.rs` | nuevo |
| 4. Protocolo | CSV (RFC 4180) | `wire/text.rs::csv` | nuevo |
| 4. Protocolo | Registros Modbus (float32 big-endian) y trama Modbus TCP en hex | `wire/modbus.rs` (mapa de 6 registros, FC 16) | nuevo |
| 4. Protocolo | Transporte en proceso y a archivo | `Loopback`, `FileSink` | nuevo |
| 4. Protocolo | Servidor Modbus TCP y publicador MQTT | — (el trait y los formatos están listos) | pendiente |
| 5. Escala | Sin hilo por sensor; prueba de carga | `brew-io/tests/red.rs`: 5 000 sensores, unos 40 ms por paso en depuración; se quitaron dos búsquedas O(n²) | nuevo |
| 5. Escala | Control en vivo: forzar, perfil, ruido, deriva, latencia, pérdida, periodo, picos y fallas | consola «sensor TAG …» (`console/sensor.rs`) y pestaña «Sensor TAG» (`views/rules/sensor_sim.rs`) | nuevo |
| 5. Escala | Con comando, evento, deshacer, permiso y bitácora; solo en modo prueba | `EditCommand::SetSensor` (deshacer, permiso «Editar reglas») y `Command::SetSensorFault`; `edit/params.rs` rechaza cambiar la simulación en modo real | nuevo |
| 5. Escala | La simulación no bloquea la interfaz | el paso corre en el mismo hilo que la interfaz, por lotes | pendiente (hilo aparte) |

## Decisiones

- **`Sensor::sim` (`SensorSim`)** guarda todo lo que no es del instrumento real: perfil, valor forzado, deriva por uso, picos y red. Sus valores por defecto dejan al sensor leyendo la planta como antes, así que no se guarda si no cambia (`skip_serializing_if`).
- **El ruido es gaussiano y recortado en ±2σ.** Con instrumento, σ es al menos su exactitud/2: la exactitud de la ficha se declara con k = 2 (≈ 95 %), y el recorte evita que una lectura sola pase la cota. Así se conservan las pruebas que piden que el error no pase la exactitud.
- **Un perfil reemplaza al proceso antes del filtro T90.** Así se ve la respuesta del instrumento a una rampa o a un escalón.
- **El valor forzado sale sin filtro ni ruido**, como un forzado en el control. El dominio lo diagnostica igual (fuera de rango da S).
- **La red vive en `brew-io`, no en el motor.** El motor produce lecturas; `SimDriver` las convierte en `Sample`, las manda por `Link` si el sensor tiene red simulada (`SensorSim::networked`) y entrega a la planta lo último que llegó al receptor. Sin red, el valor es el mismo que antes en el mismo paso, y los escenarios con semilla no cambian.
- **JSON, CSV y Modbus se escriben a mano.** Son planos, y así `brew-io` no suma `serde_json`. Solo se agregó `jiff`, que ya estaba en el árbol, para las marcas de tiempo.
- **No se abren puertos.** Los transportes de red quedan pendientes. Cuando se hagan, irán detrás de una «feature» de cargo apagada por defecto, escucharán o conectarán solo a `localhost`, y la configuración del proyecto los encenderá.
- **El control en vivo usa los comandos que ya había.** `SetSensor` ya tenía deshacer, permiso y evento, y `SetSensorFault` ya era solo de modo prueba. Para no agrandar `Command`, `SetSensor` lleva el sensor en una `Box`.

## Esquema 13

La migración `v12_a_v13` no cambia el documento: los campos nuevos tienen valor por defecto. Los periodos de muestreo de los sensores existentes no se tocan; los nuevos toman el típico de su variable. Las plantillas se subieron a 13. Prueba: `brew-store/tests/esquema13.rs`, con el fixture `plantilla-v12.brew.json`.

## Consecuencias

- Los valores con ruido cambiaron un poco: la distribución pasó de uniforme a gaussiana. Los escenarios usan semilla fija y siguen pasando sin tocarlos; solo se ajustó la cota de una prueba unitaria a ±2σ.
- Pendiente: descarga de batería en el tiempo, transportes de red (Modbus TCP y MQTT), simular en un hilo aparte de la interfaz, y probar en carga a `Plant::tick` (el dominio) además del motor.
