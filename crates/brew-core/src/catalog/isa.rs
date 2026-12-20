//! Identificación de instrumentos según ANSI/ISA-5.1. Un tag es la variable medida (primera
//! letra), las letras de función, un guion y el número de lazo con un sufijo opcional:
//! `TT-101`, `PI-301`, `LSH-102`, `TT-101A`.

/// Letras de función sucesivas que usa el catálogo, con su significado ISA-5.1.
pub const FUNCTIONS: [(char, &str); 10] = [
    ('A', "alarma"),
    ('C', "controlador"),
    ('E', "elemento primario"),
    ('G', "visor"),
    ('I', "indicador"),
    ('R', "registrador"),
    ('S', "interruptor"),
    ('T', "transmisor"),
    ('V', "válvula"),
    ('Y', "relé o cálculo"),
];

const MODIFIERS: [char; 2] = ['H', 'L'];

fn known(c: char) -> bool {
    FUNCTIONS.iter().any(|(l, _)| *l == c) || MODIFIERS.contains(&c)
}

/// Qué está mal en unas letras de función, si algo.
pub fn function_problem(function: &str) -> Option<String> {
    let first = function.chars().next();
    if function.is_empty() || function.len() > 3 {
        Some("la función ISA-5.1 lleva de 1 a 3 letras, por ejemplo T o SH".into())
    } else if let Some(bad) = function.chars().find(|c| !known(*c)) {
        Some(format!("«{bad}» no es una letra de función ISA-5.1"))
    } else if first.is_some_and(|c| MODIFIERS.contains(&c)) {
        Some("H y L modifican a otra letra (SH, AL); no van primero".into())
    } else {
        None
    }
}

/// Lo que dicen las letras de función, en palabras: `T` → «transmisor».
pub fn describe(function: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for c in function.chars() {
        match c {
            'H' => words.push("alto"),
            'L' => words.push("bajo"),
            _ => words.extend(FUNCTIONS.iter().find(|(l, _)| *l == c).map(|(_, w)| *w)),
        }
    }
    words.join(" ")
}

/// Revisa que `tag` tenga la forma ISA-5.1 y empiece con `letters` (variable y función).
pub fn tag_problem(tag: &str, letters: &str) -> Option<String> {
    let Some((head, loop_)) = tag.split_once('-') else {
        return Some(format!("«{tag}» no tiene la forma {letters}-101 (ISA-5.1)"));
    };
    let digits: String = loop_.chars().take_while(char::is_ascii_digit).collect();
    let suffix = &loop_[digits.len()..];
    let suffix_ok =
        suffix.is_empty() || (suffix.len() == 1 && suffix.chars().all(|c| c.is_ascii_uppercase()));
    if head != letters {
        Some(format!(
            "el tag «{tag}» debe empezar con {letters}: la primera letra es la variable y las siguientes la función (ISA-5.1)"
        ))
    } else if digits.is_empty() || digits.len() > 5 || !suffix_ok {
        Some(format!(
            "«{tag}» necesita un número de lazo, por ejemplo {letters}-101 o {letters}-101A"
        ))
    } else {
        None
    }
}

/// El primer tag libre para `letters`: el número del equipo donde se monta (TK-101 → TT-101),
/// con sufijo A, B… si ya está; sin número en el equipo, el siguiente de la serie 100.
pub fn next_tag<'a>(
    letters: &str,
    equipment_tag: &str,
    taken: impl IntoIterator<Item = &'a str>,
) -> String {
    let taken: Vec<&str> = taken.into_iter().collect();
    let free = |t: &String| !taken.contains(&t.as_str());
    let number: String = equipment_tag.chars().filter(char::is_ascii_digit).collect();
    if !number.is_empty() {
        let base = format!("{letters}-{number}");
        let mut candidates =
            std::iter::once(base.clone()).chain(('A'..='Z').map(|s| format!("{base}{s}")));
        if let Some(t) = candidates.find(free) {
            return t;
        }
    }
    (101..)
        .map(|n| format!("{letters}-{n}"))
        .find(free)
        .unwrap_or_else(|| format!("{letters}-1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_follow_isa_5_1() {
        assert_eq!(tag_problem("TT-101", "TT"), None);
        assert_eq!(tag_problem("LSH-102A", "LSH"), None);
        assert!(tag_problem("PT-301", "TT").is_some_and(|p| p.contains("variable")));
        assert!(tag_problem("TT101", "TT").is_some());
        assert!(tag_problem("TT-", "TT").is_some());
        assert!(tag_problem("TT-101ab", "TT").is_some());
        assert_eq!(function_problem("T"), None);
        assert_eq!(function_problem("SH"), None);
        assert!(function_problem("H").is_some());
        assert!(function_problem("Q").is_some());
        assert_eq!(describe("SH"), "interruptor alto");
    }

    #[test]
    fn next_tag_uses_the_equipment_loop() {
        assert_eq!(next_tag("TT", "TK-101", []), "TT-101");
        assert_eq!(next_tag("TT", "TK-101", ["TT-101"]), "TT-101A");
        assert_eq!(next_tag("PT", "Bomba", ["PT-101"]), "PT-102");
    }
}
