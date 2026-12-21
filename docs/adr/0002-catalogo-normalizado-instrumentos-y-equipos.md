# ADR 0002: catálogo normalizado de instrumentos y equipos

- Estado: aceptada
- Fecha: 2026-12-19
- Esquema de proyecto: 9

## Contexto

Hasta el esquema 8 el catálogo del proyecto solo tenía tipos de **equipo** (`ComponentType`), agrupados por una categoría de texto libre. Los **sensores** no tenían tipo de catálogo. Cada sensor guardaba su variable (`SensorKind`), su unidad y sus parámetros de calibración, pero no decía con qué principio mide, qué señal entrega ni bajo qué norma. Tampoco había forma de agregar o quitar sensores desde la app, así que un proyecto nuevo sin plantilla no podía tener ninguno.

Una olla, una válvula y una resistencia son cosas distintas, y un instrumento no es un equipo. Por eso el catálogo se separa en dos y se normaliza con normas públicas.

## Decisión

### Dos catálogos

- **Equipos** (`catalog/equipment.rs`, `ComponentType`): tipos que se colocan en el plano.
- **Instrumentos** (`catalog/instrument.rs`, `InstrumentType`): tipos de sensor que se montan en un equipo.

Los dos viajan dentro del proyecto (`Project::catalog` y `Project::instruments`), se editan con comandos que dejan evento y se pueden deshacer. El motor elige la física por el **modelo** (`EquipmentKind`, `SensorKind`), nunca por el nombre.

### Equipos: clases según ISO 14224

Cada modelo pertenece a una clase de equipo de la taxonomía de ISO 14224 (`EquipmentClass`), y la clase decide qué datos de diseño tienen sentido (`Design`):

| Grupo en la interfaz | Clase (ISO 14224) | Modelos | Datos de diseño |
|---|---|---|---|
| Recipientes | Recipiente o tanque | Olla, fermentador, tanque de madurado | Volumen nominal (L), material, presión de diseño (Pa), temperatura de diseño (°C), camisa |
| Válvulas | Válvula | Válvula | Tipo (bola, mariposa, solenoide, retención), actuador, posición normal (NA/NC), DN (ISO 6708), Kv (m³/h) |
| Equipos rotativos | Bomba, ventilador | Bomba, extractor | Caudal nominal (L/s), altura nominal (m), tensión, fases, grado IP |
| Equipos eléctricos | Calentador eléctrico | Resistencia | Tensión (V), fases, grado IP (IEC 60529) |
| Transferencia de calor | Intercambiador, unidad de refrigeración | Intercambiador, enfriador | Material, presión de diseño |
| Accesorios | Accesorio | Difusor | Material |

### Instrumentos: ISA-5.1, ISO 80000 e IEC 61987

- **Variable medida e identificación (ANSI/ISA-5.1).** La primera letra del tag es la variable medida: T temperatura, L nivel, P presión, F flujo y D densidad. Las siguientes letras son la función: T transmisor, I indicador, E elemento primario y S interruptor. Después va el número de lazo, con un sufijo opcional (`TT-101`, `PI-301`, `LT-102A`). La app genera el tag a partir del equipo donde se monta, y el dominio rechaza un tag cuya primera letra o función no coincida con su tipo de instrumento.
- **Magnitud y unidad (ISO 80000, SI).** Cada variable declara su magnitud, la parte de ISO 80000 que la define, la unidad que usa el dominio y su código UCUM, que es el que se guarda:

| Letra | Magnitud | ISO 80000 | Unidad | UCUM |
|---|---|---|---|---|
| T | Temperatura Celsius *t* | 80000-5 | °C | `Cel` |
| L | Nivel expresado como volumen *V* | 80000-3 | L | `L` |
| P | Presión manométrica *p* | 80000-4 | Pa | `Pa` |
| F | Caudal volumétrico *q_V* | 80000-4 | L/s | `L/s` |
| D | Densidad másica *ρ* | 80000-4 | kg/m³ | `kg/m3` |

- **Atributos del instrumento (estructura de IEC 61987):** principio de medición, norma de producto, rango (LRV y URV), exactitud (% del span o valor absoluto), resolución, tiempo de respuesta T90, señal de salida, grado de protección IP (IEC 60529), material de las partes mojadas y conexión a proceso.
- **Señales de salida:**
  - 4–20 mA (IEC 60381-1), con los niveles de falla de NAMUR NE 43 (≤ 3,6 mA y ≥ 21 mA);
  - 4–20 mA con HART;
  - 0–10 V (IEC 60381-2);
  - Modbus RTU;
  - IO-Link (IEC 61131-9);
  - pulsos;
  - contacto;
  - indicación local.
- **RTD:** clase de tolerancia según IEC 60751, con tolerancia ±(a + b·|t|) °C:

| Clase | a | b |
|---|---|---|
| AA | 0,1 | 0,0017 |
| A | 0,15 | 0,002 |
| B | 0,3 | 0,005 |
| C | 0,6 | 0,01 |

### Catálogo base de instrumentos

| Tag | Instrumento | Norma |
|---|---|---|
| TT | Pt100 clase A, 3 hilos, en termopozo | IEC 60751 |
| TT | Termopar tipo K, clase 1 | IEC 60584-1 |
| TI | Termómetro bimetálico | EN 13190 |
| LT | Nivel hidrostático | IEC 60770-1 |
| LT | Radar de 80 GHz | ETSI EN 302 729 |
| PT | Presión manométrica de 0 a 4 bar (también para la presión de CO₂ en tanques) | IEC 60770-1 |
| PI | Manómetro de Bourdon | EN 837-1 |
| FT | Caudalímetro electromagnético | ISO 20456 |
| FT | Caudalímetro de turbina con sensor Hall | — |
| DT | Densímetro de horquilla vibrante | ISO 15212-2 |
| DT | Densímetro Coriolis | ISO 10790 |

### Migración al esquema 9

- El proyecto recibe el catálogo base de instrumentos.
- Cada sensor existente apunta al instrumento por defecto de su variable: Pt100, nivel hidrostático, presión manométrica, electromagnético u horquilla vibrante.
- Los tipos de equipo base reciben sus datos de diseño por defecto.
- No se toca ningún otro campo: el rango, la calibración, el ruido y los umbrales de cada sensor quedan como estaban.

## Consecuencias

- Agregar y quitar sensores es un comando con evento y deshacer. Quitar un sensor que una regla, un interbloqueo o una secuencia usa se rechaza con motivo.
- El rango, la resolución y el ruido del instrumento son los valores iniciales del sensor nuevo; cada sensor los puede ajustar después (calibración).

## Pendiente

- **Variables de análisis** (A: pH, conductividad, oxígeno disuelto, CO₂ disuelto), peso (W), velocidad (S) y posición (Z): necesitan un modelo en el motor antes de entrar al catálogo, para no tener instrumentos que no miden nada.
- **Unidades de visualización** (°F, K, kPa, bar, psi, m³/h, °Plato, SG) con conversión, y un selector global y por sensor.
- **Alarmas por sensor según ISA-18.2 / IEC 62682** (HH, H, L, LL, banda muerta, retardos y estados). Hoy siguen los umbrales con severidad.
- **Diagnóstico NAMUR NE 107** y la simulación de fallas con los niveles de NE 43.
- **Simulación desde la ficha:** usar la exactitud, la saturación al rango y el tiempo de respuesta como filtro de primer orden.
- **Plano:** burbujas ISA para los instrumentos, símbolos de clase según ISO 10628-2 y designación de referencia según IEC 81346.
