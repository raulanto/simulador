//! Textos del reporte: el nombre de cada sujeto como se lee en planta y una ayuda corta por
//! medida, con el término de Arena entre paréntesis. La clave queda en la ayuda.

use brew_core::Project;
use brew_core::stats::{Category, Row};

/// «P-101 Bomba» para un equipo; los demás sujetos ya traen su nombre.
pub fn subject(p: &Project, r: &Row) -> String {
    if r.category != Category::Resources {
        return r.subject.clone();
    }
    named(p, &r.subject)
}

/// El tag con el nombre del tipo de equipo; lo que no es equipo queda igual.
pub fn named(p: &Project, tag: &str) -> String {
    p.equipment
        .iter()
        .find(|e| e.tag == tag)
        .map(|e| {
            let name = p
                .component_of(e)
                .map_or(e.kind.label(), |c| c.name.as_str());
            format!("{} {name}", e.tag)
        })
        .unwrap_or_else(|| tag.to_string())
}

/// Qué mide la fila, en una frase.
pub fn help(r: &Row) -> &'static str {
    let last = r.key.rsplit('/').next().unwrap_or_default();
    match (r.category, last) {
        (Category::Entities, "salidas") => "Entidades que terminaron y salieron por un Dispose.",
        (Category::Entities, "por_hora") => {
            "Salidas por cada hora de tiempo medido (throughput, rendimiento)."
        }
        (Category::Entities, "lead") => {
            "Tiempo total en el sistema, desde que la entidad nace hasta que sale (lead time)."
        }
        (Category::Entities, "lead_max") => "El tiempo total en el sistema más largo (lead time).",
        (Category::Entities, "cola") => "Tiempo promedio esperando turno en las colas.",
        (Category::Entities, "va") => "Tiempo en pasos que agregan valor (VA, value added).",
        (Category::Entities, "nva") => {
            "Tiempo necesario que no agrega valor (NVA, non-value added)."
        }
        (Category::Entities, "transfer") => "Tiempo moviéndose entre pasos (transfer).",
        (Category::Entities, "espera") => "Tiempo en pasos marcados como espera (wait).",
        (Category::Entities, "otro") => "Tiempo en pasos sin clase de tiempo (other).",
        (Category::Entities, "wip") => {
            "Entidades dentro del sistema, promedio en el tiempo (WIP, trabajo en proceso)."
        }
        (Category::Entities, "wip_max") => "Lo más que hubo dentro del sistema a la vez (WIP).",
        (Category::Resources, "uso") => {
            "Parte del tiempo ocupado (utilización): equipo encendido o capacidad del paso en uso."
        }
        (Category::Resources, "ocioso") => "Parte del tiempo apagado y disponible (idle).",
        (Category::Resources, "falla") => "Parte del tiempo en falla (failed).",
        (Category::Resources, "retenido") => {
            "Parte del tiempo bloqueado por un interbloqueo o esperando autorización."
        }
        (Category::Resources, "arranques") => "Veces que el equipo pasó a encendido.",
        (Category::Resources, "en_uso") => {
            "Unidades de capacidad ocupadas en promedio (number busy)."
        }
        (Category::Resources, "veces") => "Entidades que tomaron el recurso (times used).",
        (Category::Queues, "espera") => {
            "Tiempo promedio que una entidad espera turno (waiting time)."
        }
        (Category::Queues, "espera_max") => "La espera más larga en esta cola.",
        (Category::Queues, "largo") => {
            "Entidades en la cola, promedio en el tiempo (number waiting)."
        }
        (Category::Queues, "largo_max") => "Lo más largo que llegó a estar la cola.",
        (Category::Processes, "entradas") => "Entidades que entraron al paso.",
        (Category::Processes, "proceso") => {
            "Tiempo promedio en el paso, sin contar la cola (process time)."
        }
        (Category::Processes, "espera") => "Tiempo promedio en la cola antes del paso.",
        (Category::Inventory, "nivel") => "Existencia disponible, promedio en el tiempo.",
        (Category::Inventory, "min") => "La existencia más baja medida.",
        (Category::Inventory, "max") => "La existencia más alta medida.",
        (Category::Inventory, "final") => "La existencia al último paso medido.",
        (Category::Inventory, "bajo_reorden") => {
            "Veces que la existencia bajó del punto de reorden."
        }
        _ => "",
    }
}

/// La ayuda con la clave, para el tooltip de la medida.
pub fn tip(r: &Row) -> String {
    let h = help(r);
    if h.is_empty() {
        format!("Clave: {}", r.key)
    } else {
        format!("{h}\nClave: {}", r.key)
    }
}

/// Lo que falta para que la categoría tenga filas.
pub fn empty(c: Category) -> &'static str {
    match c {
        Category::Entities => {
            "Aún no hay entidades: elige una secuencia con un paso Create y corre la simulación."
        }
        Category::Resources => "El proyecto no tiene equipos ni pasos Process que medir.",
        Category::Queues => {
            "Aún no hay colas: las forman los pasos Process y Batch de la secuencia en marcha."
        }
        Category::Processes => {
            "Aún no hay pasos que medir: inicia una secuencia desde la barra de simulación."
        }
        Category::Inventory => "El almacén no tiene materiales dados de alta.",
        Category::Transport => {
            "No hay vehículos ni bandas: configúralos en «Logística y transporte»."
        }
        Category::Oee => {
            "Ningún equipo tiene fallas, turnos, mantenimiento ni ciclo ideal: configúralos en «Mantenimiento y turnos»."
        }
    }
}
