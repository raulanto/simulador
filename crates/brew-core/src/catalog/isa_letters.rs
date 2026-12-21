//! Tabla completa de letras de identificación ANSI/ISA-5.1: primera letra (variable medida o
//! iniciadora), modificadores de la variable y letras sucesivas (lectura, salida y sus
//! modificadores). Sirve al asistente de tags, a la validación de nomenclatura y a la guía.

/// Primera letra: la variable medida o iniciadora.
pub const FIRST: [(char, &str); 26] = [
    ('A', "análisis (pH, OD, CO₂, conductividad…)"),
    ('B', "quemador o combustión"),
    ('C', "a elección del usuario (conductividad)"),
    ('D', "a elección del usuario (densidad)"),
    ('E', "tensión eléctrica"),
    ('F', "caudal"),
    ('G', "a elección del usuario"),
    ('H', "manual"),
    ('I', "corriente eléctrica"),
    ('J', "potencia"),
    ('K', "tiempo o programa"),
    ('L', "nivel"),
    ('M', "a elección del usuario (humedad)"),
    ('N', "a elección del usuario"),
    ('O', "a elección del usuario"),
    ('P', "presión o vacío"),
    ('Q', "cantidad"),
    ('R', "radiación"),
    ('S', "velocidad o frecuencia"),
    ('T', "temperatura"),
    ('U', "multivariable"),
    ('V', "vibración"),
    ('W', "peso o fuerza"),
    ('X', "sin clasificar"),
    ('Y', "evento, estado o presencia"),
    ('Z', "posición o dimensión"),
];

/// Modificadores de la primera letra (van en segundo lugar).
pub const VARIABLE_MODIFIERS: [(char, &str); 7] = [
    ('D', "diferencial"),
    ('F', "relación"),
    ('J', "exploración"),
    ('K', "velocidad de cambio"),
    ('M', "momentáneo"),
    ('Q', "integral o totalizador"),
    ('S', "seguridad"),
];

/// Letras sucesivas: lectura pasiva o función de salida.
pub const SUCCEEDING: [(char, &str); 19] = [
    ('A', "alarma"),
    ('B', "a elección del usuario"),
    ('C', "control"),
    ('E', "elemento primario o sensor"),
    ('G', "visor o mirilla"),
    ('I', "indicador"),
    ('K', "estación de control"),
    ('L', "luz piloto"),
    ('N', "a elección del usuario"),
    ('O', "orificio o restricción"),
    ('P', "punto de prueba"),
    ('R', "registrador"),
    ('S', "interruptor"),
    ('T', "transmisor"),
    ('U', "multifunción"),
    ('V', "válvula o compuerta"),
    ('W', "pozo o vaina"),
    ('Y', "relé, cálculo o convertidor"),
    ('Z', "actuador o elemento final"),
];

/// Modificadores de función (van al final: LSH, TAHH).
pub const FUNCTION_MODIFIERS: [(char, &str); 3] =
    [('H', "alto"), ('L', "bajo"), ('M', "medio o intermedio")];

fn find(table: &[(char, &'static str)], c: char) -> Option<&'static str> {
    table.iter().find(|(l, _)| *l == c).map(|(_, w)| *w)
}

/// Las letras de un tag leídas en orden: variable, modificador opcional y funciones.
fn read(letters: &str) -> Result<Vec<&'static str>, String> {
    let mut chars = letters.chars().peekable();
    let first = chars.next().ok_or("el tag no tiene letras")?;
    let mut words =
        vec![find(&FIRST, first).ok_or(format!("«{first}» no es una primera letra ISA-5.1"))?];
    let rest: Vec<char> = chars.collect();
    if rest.is_empty() {
        return Err(format!(
            "«{letters}» necesita al menos una letra de función (TT, PI, LSH)"
        ));
    }
    for (i, c) in rest.iter().enumerate() {
        // En segundo lugar, una letra que no es de función solo puede modificar la variable.
        let modifier = (i == 0 && find(&SUCCEEDING, *c).is_none())
            .then(|| find(&VARIABLE_MODIFIERS, *c))
            .flatten();
        let ending = i > 0 && rest[..i].iter().any(|x| find(&SUCCEEDING, *x).is_some());
        let word = modifier
            .or_else(|| find(&SUCCEEDING, *c))
            .or_else(|| ending.then(|| find(&FUNCTION_MODIFIERS, *c)).flatten())
            .ok_or(format!("«{c}» no es una letra ISA-5.1 válida en ese lugar"))?;
        words.push(word);
    }
    if words.len() > 5 {
        return Err("ISA-5.1 pide como mucho 4 letras de función".into());
    }
    Ok(words)
}

/// Qué está mal en las letras de un tag (`TT`, `PDIT`, `LSHH`), si algo.
pub fn letters_problem(letters: &str) -> Option<String> {
    read(letters).err()
}

/// Un tag leído en palabras: `TT-101` → «temperatura · transmisor · lazo 101».
pub fn read_tag(tag: &str) -> Result<String, String> {
    let (letters, number) = crate::drawing::split_tag(tag)
        .ok_or_else(|| format!("«{tag}» no tiene la forma LETRAS-número (TT-101)"))?;
    let words = read(&letters)?;
    Ok(format!("{} · lazo {number}", words.join(" · ")))
}

/// Arma un tag: variable, modificador, funciones, lazo y sufijo.
pub fn compose(
    variable: char,
    modifier: Option<char>,
    functions: &str,
    number: u32,
    suffix: &str,
) -> String {
    let letters: String = std::iter::once(variable)
        .chain(modifier)
        .chain(functions.chars())
        .collect();
    format!("{letters}-{number}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_isa_letters() {
        assert_eq!(letters_problem("TT"), None);
        assert_eq!(letters_problem("PDIT"), None);
        assert_eq!(letters_problem("LSHH"), None);
        assert_eq!(letters_problem("FQI"), None);
        assert_eq!(letters_problem("AIC"), None);
        assert!(letters_problem("T").is_some());
        assert!(letters_problem("TH").is_some());
        assert!(letters_problem("ÑT").is_some());
        assert_eq!(
            read_tag("TT-101").as_deref(),
            Ok("temperatura · transmisor · lazo 101")
        );
        assert_eq!(compose('P', Some('D'), "IT", 201, "A"), "PDIT-201A");
    }
}
