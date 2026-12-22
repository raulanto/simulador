//! Los símbolos del banco, por categoría. El tamaño sale del dibujo típico a escala casera.

use super::{Place, Symbol, SymbolCategory as C};
use crate::equipment::EquipmentKind as K;
use crate::sensor::SensorKind as S;

#[allow(
    clippy::too_many_arguments,
    reason = "una fila de la tabla: más legible plana"
)]
const fn eq(
    key: &'static str,
    name: &'static str,
    en: &'static str,
    category: C,
    kind: K,
    prefix: &'static str,
    size: (f64, f64),
    label: &'static str,
) -> Symbol {
    Symbol {
        key,
        name,
        en,
        category,
        place: Place::Equipment { kind, prefix, size },
        label,
    }
}

const fn ins(
    key: &'static str,
    name: &'static str,
    en: &'static str,
    c: C,
    v: S,
    label: &'static str,
) -> Symbol {
    Symbol {
        key,
        name,
        en,
        category: c,
        place: Place::Instrument(v),
        label,
    }
}

const fn note(
    key: &'static str,
    name: &'static str,
    en: &'static str,
    label: &'static str,
) -> Symbol {
    Symbol {
        key,
        name,
        en,
        category: C::Annotations,
        place: Place::Note,
        label,
    }
}

const V: (f64, f64) = (120.0, 120.0);
const PU: (f64, f64) = (200.0, 150.0);
const HX: (f64, f64) = (300.0, 200.0);
const IN: (f64, f64) = (120.0, 80.0);
const BOX: (f64, f64) = (150.0, 120.0);

#[rustfmt::skip]
pub static SYMBOLS: [Symbol; 171] = [
    // Válvulas (ISO 10628-2, ISA-5.1).
    eq("valvula-compuerta", "Compuerta", "Gate Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-globo", "Globo", "Globe Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-bola", "Bola", "Ball Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-mariposa", "Mariposa", "Butterfly Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-retencion", "Retención", "Check Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-control", "Control", "Control Valve", C::Valves, K::Valve, "FV", V, ""),
    eq("valvula-alivio", "Alivio / PSV", "Relief PSV", C::Valves, K::Valve, "PSV", V, ""),
    eq("valvula-aguja", "Aguja", "Needle Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-3-vias", "3 vías", "3-Way Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-solenoide", "Solenoide", "Solenoid Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-macho", "Macho", "Plug Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-diafragma", "Diafragma", "Diaphragm Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-compuerta-nc", "Compuerta normalmente cerrada", "Gate Valve normally closed", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-angulo", "Ángulo", "Angle Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-4-vias", "4 vías", "Four-Way Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-guillotina", "Guillotina", "Knife Gate Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-pinza", "Pinza", "Pinch Valve", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-presion-vacio", "Alivio presión / vacío", "Pressure Vacuum Breaker", C::Valves, K::Valve, "PSV", V, ""),
    eq("valvula-reguladora", "Reguladora de presión", "Pressure Regulator", C::Valves, K::Valve, "PCV", V, ""),
    eq("valvula-control-piston", "Control · pistón", "Control Valve piston", C::Valves, K::Valve, "FV", V, ""),
    eq("valvula-control-motor", "Control · motorizada", "Control Valve motor", C::Valves, K::Valve, "FV", V, "M"),
    eq("valvula-volante", "Con volante", "Valve handwheel operated", C::Valves, K::Valve, "XV", V, ""),
    eq("valvula-bola-motor", "Bola motorizada", "Motor-Operated Ball Valve", C::Valves, K::Valve, "XV", V, "M"),
    eq("valvula-mariposa-diafragma", "Mariposa · diafragma", "Butterfly Valve diaphragm", C::Valves, K::Valve, "XV", V, ""),
    // Bombas.
    eq("bomba-centrifuga", "Centrífuga", "Centrifugal Pump", C::Pumps, K::Pump, "P", PU, ""),
    eq("bomba-dp", "Desplazamiento positivo", "PD Pump", C::Pumps, K::Pump, "P", PU, ""),
    eq("bomba-vacio", "Vacío", "Vacuum Pump", C::Pumps, K::Pump, "P", PU, ""),
    eq("bomba-diafragma", "Diafragma", "Diaphragm Pump", C::Pumps, K::Pump, "P", PU, ""),
    eq("bomba-sumergible", "Sumergible", "Submersible Pump", C::Pumps, K::Pump, "P", (120.0, 200.0), ""),
    eq("bomba-engranes", "Engranes", "Gear Pump", C::Pumps, K::Pump, "P", PU, ""),
    eq("bomba-tornillo", "Tornillo", "Screw Pump", C::Pumps, K::Pump, "P", PU, ""),
    eq("bomba-turbina-vertical", "Turbina vertical", "Vertical Turbine Pump", C::Pumps, K::Pump, "P", (120.0, 220.0), ""),
    // Recipientes.
    eq("tanque-abierto", "Tanque abierto", "Open Tank", C::Vessels, K::Tank, "TK", (400.0, 450.0), ""),
    eq("recipiente-presion", "Recipiente a presión", "Pressure Vessel", C::Vessels, K::Tank, "V", (300.0, 550.0), ""),
    eq("columna", "Columna / torre", "Column Tower", C::Vessels, K::Tank, "C", (200.0, 800.0), ""),
    eq("reactor-agitado", "Reactor agitado", "Reactor Agitated", C::Vessels, K::Tank, "R", (350.0, 550.0), ""),
    eq("tambor-horizontal", "Tambor horizontal", "Horizontal Drum", C::Vessels, K::Tank, "V", (550.0, 250.0), ""),
    eq("separador-trifasico", "Separador trifásico", "3-Phase Separator", C::Vessels, K::Tank, "V", (650.0, 300.0), ""),
    eq("tambor-vertical", "Tambor vertical", "Vertical Drum", C::Vessels, K::Tank, "V", (250.0, 450.0), ""),
    eq("tanque-esferico", "Tanque esférico", "Spherical Tank", C::Vessels, K::Tank, "TK", (450.0, 500.0), ""),
    eq("recipiente-enchaquetado", "Recipiente enchaquetado", "Jacketed Vessel", C::Vessels, K::Fermenter, "FV", (400.0, 650.0), ""),
    eq("tanque-almacenamiento", "Tanque de almacenamiento", "Storage Tank", C::Vessels, K::Tank, "TK", (500.0, 400.0), ""),
    eq("tanque-techo-flotante", "Techo flotante", "Floating-Roof Tank", C::Vessels, K::Tank, "TK", (500.0, 400.0), ""),
    eq("tanque-techo-conico", "Techo cónico", "Cone-Roof Tank", C::Vessels, K::Tank, "TK", (500.0, 450.0), ""),
    eq("silo", "Silo", "Silo", C::Vessels, K::Tank, "SL", (300.0, 600.0), ""),
    eq("columna-empacada", "Columna empacada", "Packed Column", C::Vessels, K::Tank, "C", (200.0, 800.0), ""),
    // Intercambiadores de calor.
    eq("hx-tubo-coraza", "Tubo y coraza", "Shell Tube HX", C::HeatExchangers, K::HeatExchanger, "HX", (450.0, 180.0), ""),
    eq("hx-placas", "Placas", "Plate HX", C::HeatExchangers, K::HeatExchanger, "HX", (250.0, 300.0), ""),
    eq("hx-aire", "Enfriador por aire", "Air Cooler", C::HeatExchangers, K::HeatExchanger, "HX", (400.0, 150.0), ""),
    eq("hx-condensador", "Condensador", "Condenser", C::HeatExchangers, K::HeatExchanger, "HX", (400.0, 150.0), ""),
    eq("hx-kettle", "Rehervidor tipo kettle", "Kettle Reboiler", C::HeatExchangers, K::HeatExchanger, "HX", (500.0, 250.0), ""),
    eq("hx-doble-tubo", "Doble tubo (horquilla)", "Double-Pipe Hairpin", C::HeatExchangers, K::HeatExchanger, "HX", (450.0, 180.0), ""),
    eq("hx-horno", "Horno / calentador a fuego", "Fired Heater Furnace", C::HeatExchangers, K::HeatExchanger, "H", (300.0, 400.0), ""),
    // Compresores y ventiladores.
    eq("compresor-centrifugo", "Centrífugo", "Centrifugal Compressor", C::Compressors, K::Pump, "K", HX, ""),
    eq("ventilador", "Ventilador", "Fan", C::Compressors, K::Pump, "K", PU, ""),
    eq("compresor-reciprocante", "Reciprocante", "Reciprocating Compressor", C::Compressors, K::Pump, "K", HX, ""),
    eq("soplador", "Soplador", "Blower", C::Compressors, K::Pump, "K", PU, ""),
    eq("compresor-tornillo", "Tornillo", "Screw Compressor", C::Compressors, K::Pump, "K", HX, ""),
    // Accesorios de tubería: el fluido los atraviesa.
    eq("par-bridas", "Par de bridas", "Flange Pair", C::Piping, K::Generic, "FL", IN, ""),
    eq("reductor", "Reductor", "Reducer", C::Piping, K::Generic, "RD", IN, ""),
    eq("filtro-y", "Filtro Y", "Y-Strainer", C::Piping, K::Generic, "STR", IN, ""),
    eq("placa-orificio", "Placa de orificio", "Orifice Plate", C::Piping, K::Generic, "FO", IN, ""),
    eq("trampa-vapor", "Trampa de vapor", "Steam Trap", C::Piping, K::Generic, "ST", IN, ""),
    eq("brida-ciega", "Brida ciega", "Blind Flange", C::Piping, K::Generic, "BF", IN, ""),
    eq("disco-ruptura", "Disco de ruptura", "Rupture Disc", C::Piping, K::Generic, "PSE", IN, ""),
    eq("junta-expansion", "Junta de expansión", "Expansion Joint", C::Piping, K::Generic, "EJ", IN, ""),
    eq("figura-8", "Figura 8", "Spectacle Blind", C::Piping, K::Generic, "SB", IN, ""),
    eq("desobrecalentador", "Desobrecalentador", "Desuperheater", C::Piping, K::Generic, "DSH", IN, "DSH"),
    eq("manguera", "Manguera flexible", "Flexible Hose", C::Piping, K::Generic, "HS", IN, ""),
    eq("conexion-muestreo", "Conexión de muestreo", "Sample Connection", C::Piping, K::Generic, "SC", IN, ""),
    eq("tapon-cap", "Tapón (cap)", "Pipe Cap", C::Piping, K::Generic, "CP", IN, ""),
    eq("tapon-plug", "Tapón (plug)", "Plug", C::Piping, K::Generic, "PL", IN, ""),
    eq("reductor-excentrico", "Reductor excéntrico", "Eccentric Reducer flat", C::Piping, K::Generic, "RD", IN, ""),
    eq("filtro-canasta", "Filtro canasta", "Basket Strainer", C::Piping, K::Generic, "STR", IN, ""),
    eq("silenciador-venteo", "Silenciador de venteo", "Vent Silencer", C::Piping, K::Generic, "SIL", (80.0, 120.0), ""),
    eq("embudo-drenaje", "Embudo de drenaje", "Tundish Drain Funnel", C::Piping, K::Generic, "DF", (80.0, 120.0), ""),
    // Instrumentos (ISA-5.1): se montan en el equipo o la tubería donde se sueltan.
    ins("ti", "Indicador de temperatura", "Temperature Indicator", C::Instruments, S::Temperature, "TI"),
    ins("tic", "Controlador de temperatura", "Temperature Controller", C::Instruments, S::Temperature, "TIC"),
    ins("tt", "Transmisor de temperatura", "Temperature Transmitter", C::Instruments, S::Temperature, "TT"),
    ins("pi", "Indicador de presión", "Pressure Indicator", C::Instruments, S::Pressure, "PI"),
    ins("pic", "Controlador de presión", "Pressure Controller", C::Instruments, S::Pressure, "PIC"),
    ins("pt", "Transmisor de presión", "Pressure Transmitter", C::Instruments, S::Pressure, "PT"),
    ins("fi", "Indicador de caudal", "Flow Indicator", C::Instruments, S::Flow, "FI"),
    ins("fic", "Controlador de caudal", "Flow Controller", C::Instruments, S::Flow, "FIC"),
    ins("ft", "Transmisor de caudal", "Flow Transmitter", C::Instruments, S::Flow, "FT"),
    ins("li", "Indicador de nivel", "Level Indicator", C::Instruments, S::Level, "LI"),
    ins("lic", "Controlador de nivel", "Level Controller", C::Instruments, S::Level, "LIC"),
    ins("lt", "Transmisor de nivel", "Level Transmitter", C::Instruments, S::Level, "LT"),
    ins("psh", "Interruptor de presión alta", "Pressure Switch High", C::Instruments, S::Pressure, "PSH"),
    ins("lsh", "Interruptor de nivel alto", "Level Switch High", C::Instruments, S::Level, "LSH"),
    ins("lsl", "Interruptor de nivel bajo", "Level Switch Low", C::Instruments, S::Level, "LSL"),
    ins("ai", "Indicador analítico", "Analytical Indicator", C::Instruments, S::Ph, "AI"),
    ins("aic", "Controlador analítico", "Analytical Controller", C::Instruments, S::Ph, "AIC"),
    ins("tsh", "Interruptor de temperatura alta", "Temp Switch High", C::Instruments, S::Temperature, "TSH"),
    ins("tsl", "Interruptor de temperatura baja", "Temp Switch Low", C::Instruments, S::Temperature, "TSL"),
    ins("fsh", "Interruptor de caudal alto", "Flow Switch High", C::Instruments, S::Flow, "FSH"),
    eq("fcv", "Válvula de control de caudal", "Flow Control Valve", C::Instruments, K::Valve, "FCV", V, "FCV"),
    ins("isa-campo", "Burbuja ISA (campo)", "Custom ISA Balloon", C::Instruments, S::Temperature, "TI"),
    ins("isa-panel", "Burbuja ISA (panel)", "Custom ISA Panel", C::Instruments, S::Temperature, "TI"),
    ins("isa-dcs", "Burbuja ISA (DCS)", "Custom ISA DCS", C::Instruments, S::Temperature, "TI"),
    ins("rotametro", "Rotámetro", "Rotameter", C::Instruments, S::Flow, "FI"),
    ins("manometro", "Manómetro local", "Local Pressure Gauge", C::Instruments, S::Pressure, "PI"),
    ins("mirilla-nivel", "Mirilla de nivel", "Level Gauge Glass", C::Instruments, S::Level, "LG"),
    eq("display-compartido", "Display compartido", "Shared Display Control", C::Instruments, K::Generic, "HMI", BOX, ""),
    eq("plc", "Controlador lógico (PLC)", "Programmable Logic Controller", C::Instruments, K::Generic, "PLC", BOX, ""),
    eq("funcion-computadora", "Función de computadora", "Computer Function", C::Instruments, K::Generic, "UY", BOX, ""),
    eq("enclavamiento", "Enclavamiento / lógica", "Interlock Logic", C::Instruments, K::Generic, "UZ", BOX, "I"),
    // Motores y accionamientos.
    eq("motor-electrico", "Motor eléctrico", "Electric Motor", C::Motors, K::Generic, "M", BOX, "M"),
    eq("turbina-vapor", "Turbina de vapor", "Steam Turbine", C::Motors, K::Generic, "ST", BOX, ""),
    eq("variador", "Variador de velocidad", "Variable Speed Drive VFD", C::Motors, K::Generic, "U", BOX, "VSD"),
    eq("motor-diesel", "Motor diésel", "Diesel Engine", C::Motors, K::Generic, "M", BOX, "DE"),
    // Seguridad.
    eq("esdv", "Válvula de paro de emergencia (ESDV)", "ESDV", C::Safety, K::Valve, "ESDV", V, ""),
    eq("psv-disco", "PSV + disco de ruptura", "PSV Rupture Disc", C::Safety, K::Valve, "PSV", V, ""),
    eq("valvula-purga", "Válvula de purga (blowdown)", "Blowdown Valve", C::Safety, K::Valve, "BDV", V, ""),
    eq("arrestallamas", "Arrestallamas", "Flame Arrester", C::Safety, K::Generic, "FA", IN, ""),
    // Sólidos.
    eq("banda", "Banda transportadora", "Belt Conveyor", C::Solids, K::Generic, "CV", (450.0, 120.0), ""),
    eq("tornillo-transportador", "Tornillo transportador", "Screw Conveyor", C::Solids, K::Generic, "CV", (450.0, 120.0), ""),
    eq("tolva", "Tolva", "Hopper", C::Solids, K::Generic, "HP", (250.0, 300.0), ""),
    eq("ciclon", "Ciclón", "Cyclone Separator", C::Solids, K::Generic, "CY", (200.0, 350.0), ""),
    eq("filtro-mangas", "Filtro de mangas", "Bag Filter", C::Solids, K::Generic, "BF", (250.0, 350.0), ""),
    eq("valvula-rotatoria", "Válvula rotatoria", "Rotary Valve", C::Solids, K::Generic, "RV", (150.0, 150.0), ""),
    // Varios.
    eq("mezclador-estatico", "Mezclador estático", "Static Mixer", C::Misc, K::Generic, "MX", (250.0, 100.0), ""),
    eq("filtro", "Filtro", "Filter", C::Misc, K::Generic, "F", (150.0, 150.0), ""),
    eq("eyector", "Eyector", "Ejector", C::Misc, K::Generic, "EJ", (300.0, 150.0), ""),
    eq("mirilla", "Mirilla", "Sight Glass", C::Misc, K::Generic, "SG", IN, ""),
    eq("torre-enfriamiento", "Torre de enfriamiento", "Cooling Tower", C::Misc, K::HeatExchanger, "CT", (350.0, 450.0), ""),
    eq("agitador", "Agitador / mezclador", "Agitator Mixer", C::Misc, K::Generic, "AG", (120.0, 300.0), ""),
    eq("centrifuga", "Centrífuga", "Centrifuge", C::Misc, K::Generic, "CF", (250.0, 250.0), ""),
    eq("quemador", "Quemador (flare)", "Flare Stack", C::Misc, K::Generic, "FS", (120.0, 450.0), ""),
    eq("secador-rotatorio", "Secador rotatorio", "Rotary Dryer", C::Misc, K::Generic, "DR", (500.0, 180.0), ""),
    // Anotaciones: marcas del dibujo, sin equipo.
    note("flecha-flujo", "Flecha de flujo", "Flow Arrow", ""),
    note("cambio-especificacion", "Cambio de especificación", "Spec Break", ""),
    note("conector-salida", "Conector a otra hoja (sale)", "Off-Page Connector", ""),
    note("conector-entrada", "Conector de otra hoja (entra)", "Off-Page From", ""),
    note("marca-aislamiento", "Marca de aislamiento", "Pipe Insulation Marker", ""),
    note("marca-traceado", "Marca de traceado", "Heat Trace Marker", ""),
    note("limite-bateria", "Límite de batería", "Battery Limit", ""),
    note("punto-empalme", "Punto de empalme (tie-in)", "Tie-In Point", ""),
    note("venteo", "Venteo a atmósfera", "Vent to Atmosphere", ""),
    note("punto-drenaje", "Punto de drenaje", "Drain Point", ""),
    note("falla-cierra", "Falla cerrada (FC)", "Fail Closed FC", "FC"),
    note("falla-abre", "Falla abierta (FO)", "Fail Open FO", "FO"),
    note("falla-mantiene", "Falla en posición (FL)", "Fail Locked FL", "FL"),
    // Elementos primarios de caudal: instrumentos en la tubería.
    ins("venturi", "Tubo Venturi", "Venturi Tube", C::FlowElements, S::Flow, "FE"),
    ins("electromagnetico", "Electromagnético", "Magnetic Flowmeter", C::FlowElements, S::Flow, "MAG"),
    ins("turbina", "Turbina", "Turbine Flowmeter", C::FlowElements, S::Flow, "TUR"),
    ins("vortice", "Vórtice", "Vortex Flowmeter", C::FlowElements, S::Flow, "VOR"),
    ins("coriolis", "Coriolis", "Coriolis Flowmeter", C::FlowElements, S::Flow, "COR"),
    ins("ultrasonico", "Ultrasónico", "Ultrasonic Flowmeter", C::FlowElements, S::Flow, "US"),
    ins("pitot", "Tubo Pitot", "Pitot Tube", C::FlowElements, S::Flow, "FE"),
    ins("termopozo", "Termopozo", "Thermowell", C::FlowElements, S::Temperature, "TW"),
    ins("sello-diafragma", "Sello de diafragma", "Diaphragm Seal", C::FlowElements, S::Pressure, "PE"),
    // Eléctrico (IEC 60617, letras IEC 81346-2).
    eq("acometida", "Acometida / red", "Utility Supply", C::Electrical, K::Generic, "XD", BOX, "~"),
    eq("tablero", "Tablero / CCM", "Panel MCC", C::Electrical, K::Generic, "A", (200.0, 250.0), ""),
    eq("interruptor", "Interruptor termomagnético", "Circuit Breaker", C::Electrical, K::Generic, "Q", (80.0, 120.0), ""),
    eq("diferencial", "Interruptor diferencial", "Residual Current Device RCD", C::Electrical, K::Generic, "Q", (80.0, 120.0), "Δ"),
    eq("fusible", "Fusible", "Fuse", C::Electrical, K::Generic, "F", (60.0, 120.0), ""),
    eq("contactor", "Contactor", "Contactor", C::Electrical, K::Generic, "Q", (80.0, 120.0), ""),
    eq("ssr", "Relé de estado sólido (SSR)", "Solid State Relay SSR", C::Electrical, K::Generic, "K", (100.0, 100.0), "SSR"),
    eq("arrancador", "Arrancador / guardamotor", "Motor Starter", C::Electrical, K::Generic, "Q", (100.0, 120.0), ""),
    eq("transformador", "Transformador", "Transformer", C::Electrical, K::Generic, "T", (120.0, 150.0), ""),
    eq("fuente-24v", "Fuente 24 V DC", "24 VDC Power Supply", C::Electrical, K::Generic, "G", (120.0, 100.0), "24V"),
    eq("tierra", "Puesta a tierra", "Ground Earth", C::Electrical, K::Generic, "PE", (80.0, 80.0), ""),
    eq("paro-emergencia", "Paro de emergencia", "Emergency Stop", C::Electrical, K::Generic, "S", (100.0, 100.0), ""),
    // Cervecería: lo de la plantilla.
    eq("olla", "Olla", "Kettle Mash Tun", C::Process, K::Tank, "TK", (450.0, 550.0), ""),
    eq("fermentador", "Fermentador cónico", "Conical Fermenter", C::Process, K::Fermenter, "FV", (500.0, 800.0), ""),
    eq("tanque-madurado", "Tanque de madurado", "Bright Tank", C::Process, K::BrightTank, "BT", (450.0, 700.0), ""),
    eq("resistencia", "Resistencia de inmersión", "Immersion Heater", C::Process, K::Heater, "EH", (250.0, 100.0), ""),
    eq("extractor", "Extractor de vapor", "Exhaust Fan", C::Process, K::ExhaustFan, "EF", (250.0, 150.0), ""),
    eq("difusor", "Difusor", "Sparger", C::Process, K::Sparger, "DS", (150.0, 150.0), ""),
    eq("chiller", "Chiller de glicol", "Glycol Chiller", C::Process, K::Chiller, "CH", (400.0, 300.0), ""),
];
