//! Catálogo de funciones: nombre en español e inglés, argumentos, ayuda y ejemplo. Lo usan el
//! evaluador para reconocer el nombre, y la interfaz para autocompletar y la ayuda.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Math,
    Stats,
    Logic,
    Engineering,
    /// Leen la planta, el almacén y los experimentos.
    System,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Self::Math,
        Self::Stats,
        Self::Logic,
        Self::Engineering,
        Self::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Math => "Matemáticas",
            Self::Stats => "Estadística",
            Self::Logic => "Lógica",
            Self::Engineering => "Ingeniería",
            Self::System => "Planta y datos",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionDoc {
    /// Nombre canónico (inglés).
    pub name: &'static str,
    /// Nombre en español.
    pub es: &'static str,
    pub args: &'static str,
    pub help: &'static str,
    pub example: &'static str,
    pub group: Group,
}

const fn f(
    name: &'static str,
    es: &'static str,
    args: &'static str,
    help: &'static str,
    example: &'static str,
    group: Group,
) -> FunctionDoc {
    FunctionDoc {
        name,
        es,
        args,
        help,
        example,
        group,
    }
}

use Group::*;

#[rustfmt::skip]
pub const FUNCTIONS: &[FunctionDoc] = &[
    f("SUM", "SUMA", "número1; [número2]; …", "Suma números y rangos; salta celdas vacías y texto de un rango.", "=SUMA(A1:A5; 10)", Math),
    f("AVERAGE", "PROMEDIO", "número1; [número2]; …", "Media aritmética; #DIV/0! si no hay números.", "=PROMEDIO(REPLICAS(\"Base\"; \"Energía (kWh)\"))", Stats),
    f("MIN", "MIN", "número1; [número2]; …", "El menor; 0 si no hay números.", "=MIN(B2:B10)", Stats),
    f("MAX", "MAX", "número1; [número2]; …", "El mayor; 0 si no hay números.", "=MAX(B2:B10)", Stats),
    f("COUNT", "CONTAR", "valor1; [valor2]; …", "Cuántos números hay.", "=CONTAR(A1:A20)", Stats),
    f("ROUND", "REDONDEAR", "número; [decimales]", "Redondea a los decimales (0 si se omite); la mitad se aleja del cero.", "=REDONDEAR(TAG(\"TT-101\"); 1)", Math),
    f("ABS", "ABS", "número", "Valor absoluto.", "=ABS(A1-B1)", Math),
    f("SQRT", "RAIZ", "número", "Raíz cuadrada; #NUM! si es negativo.", "=RAIZ(2)", Math),
    f("POWER", "POTENCIA", "base; exponente", "Potencia; igual que base^exponente.", "=POTENCIA(2; 10)", Math),
    f("LN", "LN", "número", "Logaritmo natural; #NUM! si no es positivo.", "=LN(10)", Math),
    f("LOG", "LOG", "número; [base]", "Logaritmo (base 10 si se omite).", "=LOG(8; 2)", Math),
    f("EXP", "EXP", "número", "e elevado al número.", "=EXP(1)", Math),
    f("PI", "PI", "", "El número π.", "=PI()*0,025^2/4", Math),
    f("MOD", "RESIDUO", "número; divisor", "Residuo con el signo del divisor.", "=RESIDUO(10; 3)", Math),
    f("INT", "ENTERO", "número", "Redondea hacia abajo al entero.", "=ENTERO(-2,5)", Math),
    f("SIGN", "SIGNO", "número", "1, 0 o -1.", "=SIGNO(A1)", Math),
    f("STDEV", "DESVEST", "número1; [número2]; …", "Desviación estándar de una muestra (n − 1); #DIV/0! con menos de dos.", "=DESVEST(REPLICAS(\"Base\"; 1))", Stats),
    f("VAR", "VAR", "número1; [número2]; …", "Varianza de una muestra (n − 1).", "=VAR(A1:A10)", Stats),
    f("MEDIAN", "MEDIANA", "número1; [número2]; …", "Valor central.", "=MEDIANA(A1:A9)", Stats),
    f("PERCENTILE", "PERCENTIL", "rango; k", "Percentil k (0 a 1), interpolando entre valores.", "=PERCENTIL(A1:A100; 0,95)", Stats),
    f("IF", "SI", "condición; si_verdadero; [si_falso]", "Elige un valor; solo evalúa el que toca.", "=SI(TAG(\"TT-101\")>=65; \"listo\"; \"calentando\")", Logic),
    f("IFERROR", "SI.ERROR", "valor; si_error", "El valor, o el segundo si el primero es un error.", "=SI.ERROR(A1/B1; 0)", Logic),
    f("AND", "Y", "lógico1; [lógico2]; …", "VERDADERO si todos lo son.", "=Y(TAG(\"TT-101\")>60; TAG(\"TT-101\")<70)", Logic),
    f("OR", "O", "lógico1; [lógico2]; …", "VERDADERO si alguno lo es.", "=O(A1>1; B1>1)", Logic),
    f("NOT", "NO", "lógico", "Invierte VERDADERO y FALSO.", "=NO(A1)", Logic),
    f("REYNOLDS", "REYNOLDS", "velocidad_m_s; diámetro_m; [densidad_kg_m3]; [viscosidad_Pa_s]", "Número de Reynolds ρ·v·D/μ (agua a 20 °C si se omiten).", "=REYNOLDS(1,5; 0,0229)", Engineering),
    f("DARCY", "DARCY", "reynolds; rugosidad_m; diámetro_m", "Factor de fricción de Darcy: 64/Re en laminar, Swamee-Jain en turbulento.", "=DARCY(34000; 0,0000015; 0,0229)", Engineering),
    f("VELOCITY", "VELOCIDAD", "caudal_L_s; diámetro_m", "Velocidad media en la tubería, m/s.", "=VELOCIDAD(0,5; 0,0229)", Engineering),
    f("JOUKOWSKY", "JOUKOWSKY", "densidad_kg_m3; celeridad_m_s; cambio_velocidad_m_s", "Sobrepresión por golpe de ariete ρ·a·Δv, Pa.", "=JOUKOWSKY(1000; 1200; 1,2)", Engineering),
    f("VAPOR_PRESSURE", "PRESION_VAPOR", "temperatura_C", "Presión de vapor del agua (Antoine), Pa.", "=PRESION_VAPOR(78)", Engineering),
    f("NPSHA", "NPSHA", "presión_manométrica_Pa; altura_m; pérdida_succión_m; temperatura_C; [densidad_kg_m3]", "NPSH disponible en la succión de una bomba, m.", "=NPSHA(0; 0,8; 0,3; 78)", Engineering),
    f("AMPACITY", "AMPACIDAD", "sección_mm2; [fases]", "Corriente que aguanta un cable de cobre (IEC 60364-5-52, método C), A.", "=AMPACIDAD(2,5)", Engineering),
    f("TAG", "TAG", "tag; [\"actual\" | \"promedio\" | \"min\" | \"max\"]", "Lectura de un sensor en su unidad del SI: la actual o la de la corrida (desde el inicio o el último reinicio de estadísticas).", "=TAG(\"TT-101\"; \"promedio\")", System),
    f("KPI", "KPI", "nombre", "KPI del lote abierto o del último: rendimiento, eficiencia, energia, litros, esperados, alertas, o una variable del proyecto marcada como KPI.", "=KPI(\"rendimiento\")", System),
    f("STAT", "ESTADISTICA", "clave", "Fila del reporte de estadísticas por su clave (categoría/sujeto/medida).", "=ESTADISTICA(\"recursos/P-101/uso\")", System),
    f("STOCK", "EXISTENCIA", "código_o_nombre", "Existencias disponibles de un material, en su unidad.", "=EXISTENCIA(\"MALTA-PILS\")", System),
    f("RUN", "CORRIDA", "id_corrida; variable", "Media de una variable en una corrida de experimento (por nombre o número de variable desde 1).", "=CORRIDA(\"exp-001-r03\"; 1)", System),
    f("REPLICAS", "REPLICAS", "experimento; variable", "Valores por réplica de la última corrida de un experimento, como lista.", "=PROMEDIO(REPLICAS(\"Base\"; \"Energía (kWh)\"))", System),
    f("PARAM", "PARAM", "nombre", "Parámetro de la simulación: ambiente (°C), paso (s), semilla, velocidad, tiempo (s), etapa (n.º), tiempo_etapa (s).", "=PARAM(\"ambiente\")", System),
    f("COST", "COSTO", "[concepto]; [lote]", "Costo de la corrida (o de un lote: \"lote\" es el abierto o el último, o su código B-0001). Conceptos: total, materiales, merma, energia, mano_obra, ocupado, ocioso, uso, servicios, indirectos, espera, entidades.", "=COSTO(\"energia\"; \"lote\")", System),
    f("COST_PER_LITER", "COSTO_LITRO", "[lote]", "Costo por litro de la corrida, o de un lote (\"lote\" o su código).", "=COSTO_LITRO(\"lote\")", System),
    f("RATE", "TARIFA", "nombre", "Una tarifa de la configuración de costos: energia, punta, intermedia, demanda, merma, espera, entidad, o el nombre de un rol, servicio o indirecto, o el tag de un recurso (su costo ocupado por hora).", "=TARIFA(\"energia\")*2", System),
    f("ELECTRIC_LOAD", "CARGA_ELECTRICA", "circuito; [\"corriente\" | \"potencia\" | \"caida\" | \"uso\"]", "Carga de un circuito con lo encendido ahora: A, W, % de caída o % de la protección.", "=CARGA_ELECTRICA(\"-Q1\")", System),
];

/// Mayúsculas y sin acentos, para comparar nombres.
pub fn fold(name: &str) -> String {
    name.to_uppercase()
        .chars()
        .map(|c| match c {
            'Á' => 'A',
            'É' => 'E',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' | 'Ü' => 'U',
            c => c,
        })
        .collect()
}

/// La función por su nombre en español o en inglés.
pub fn function(name: &str) -> Option<&'static FunctionDoc> {
    let n = fold(name);
    FUNCTIONS.iter().find(|d| d.name == n || d.es == n)
}

/// Funciones cuyo nombre empieza con `prefix`, para autocompletar.
pub fn starting_with(prefix: &str) -> impl Iterator<Item = &'static FunctionDoc> {
    let p = fold(prefix);
    FUNCTIONS
        .iter()
        .filter(move |d| d.es.starts_with(&p) || d.name.starts_with(&p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_found_in_both_languages() {
        for (i, a) in FUNCTIONS.iter().enumerate() {
            for b in &FUNCTIONS[i + 1..] {
                assert!(a.name != b.name && a.es != b.es, "{} repetida", a.name);
                assert!(
                    a.name != b.es && a.es != b.name,
                    "{} choca con {}",
                    a.name,
                    b.name
                );
            }
        }
        assert_eq!(function("raíz").map(|d| d.name), Some("SQRT"));
        assert_eq!(function("si.error").map(|d| d.name), Some("IFERROR"));
        assert_eq!(function("Stdev").map(|d| d.es), Some("DESVEST"));
        assert!(starting_with("pro").any(|d| d.name == "AVERAGE"));
    }
}
