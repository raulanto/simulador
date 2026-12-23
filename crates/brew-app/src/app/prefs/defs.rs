//! El registro: cada ajuste con su id, nombre, ayuda, categoría, nivel y opciones.

use super::{Category, Def, Kind, Level};

const THEMES: &[(&str, &str)] = &[
    ("claro", "Claro"),
    ("oscuro", "Oscuro"),
    ("sistema", "Del sistema"),
];
const DENSITIES: &[(&str, &str)] = &[
    ("compacta", "Compacta"),
    ("estandar", "Estándar"),
    ("amplia", "Amplia"),
];
const SCALES: &[(&str, &str)] = &[
    ("90", "90 %"),
    ("100", "100 %"),
    ("110", "110 %"),
    ("125", "125 %"),
];
const THREADS: &[(&str, &str)] = &[
    ("0", "Automático (núcleos − 1)"),
    ("1", "1"),
    ("2", "2"),
    ("4", "4"),
    ("8", "8"),
    ("16", "16"),
];

const fn def(
    id: &'static str,
    name: &'static str,
    help: &'static str,
    category: Category,
    level: Level,
    kind: Kind,
) -> Def {
    Def {
        id,
        name,
        help,
        category,
        level,
        kind,
    }
}

use Category::*;
use Level::*;

pub const DEFS: &[Def] = &[
    def(
        "tema",
        "Tema",
        "Claro, oscuro o el del sistema al abrir la app. El botón del sol y la luna también lo cambia.",
        Appearance,
        Basic,
        Kind::Choice(THEMES),
    ),
    def(
        "escala",
        "Tamaño de la interfaz",
        "Agranda o achica el texto y los controles; útil en pantallas chicas o de alta densidad.",
        Appearance,
        Basic,
        Kind::Choice(SCALES),
    ),
    def(
        "densidad",
        "Densidad de los controles",
        "Cuánto espacio toman botones y campos.",
        Appearance,
        Basic,
        Kind::Choice(DENSITIES),
    ),
    def(
        "movimiento",
        "Reducir el movimiento",
        "Detiene las animaciones repetidas (medusas, entidades del diagrama) y acorta las demás.",
        Appearance,
        Basic,
        Kind::Toggle,
    ),
    def(
        "medusas",
        "Fondo animado en el inicio",
        "Las medusas detrás de la pantalla de inicio y la de bienvenida.",
        Appearance,
        Basic,
        Kind::Toggle,
    ),
    def(
        "contraste",
        "Alto contraste",
        "Refuerza bordes y textos de la paleta.",
        Appearance,
        Advanced,
        Kind::Toggle,
    ),
    def(
        "daltonismo",
        "Gráficas para daltonismo",
        "Colores de las series que se distinguen sin ver rojo y verde.",
        Appearance,
        Advanced,
        Kind::Toggle,
    ),
    def(
        "barras",
        "Barras de desplazamiento siempre visibles",
        "Sin esto, las barras aparecen al desplazar o al pasar el ratón.",
        Appearance,
        Advanced,
        Kind::Toggle,
    ),
    def(
        "bienvenida",
        "Mostrar la pantalla de bienvenida al iniciar",
        "La pantalla con «Comenzar» y «Entrar» antes de la lista de proyectos.",
        Startup,
        Basic,
        Kind::Toggle,
    ),
    def(
        "carpeta",
        "Carpeta de exportación",
        "Donde se proponen los CSV del historial y de las hojas.",
        Files,
        Basic,
        Kind::Info,
    ),
    def(
        "paneles",
        "Restablecer el acomodo de los paneles",
        "Anchos y visibilidad de los paneles y del panel inferior. No toca proyectos ni datos.",
        Files,
        Advanced,
        Kind::Info,
    ),
    def(
        "hilos",
        "Hilos para experimentos",
        "Cuántas réplicas corren a la vez. Nunca pasa de los núcleos del equipo ni de las réplicas.",
        Performance,
        Advanced,
        Kind::Choice(THREADS),
    ),
    def(
        "base",
        "Base del espacio de trabajo",
        "Ruta, tamaño, abrir la carpeta, respaldar ahora y los respaldos que hay.",
        Data,
        Advanced,
        Kind::Info,
    ),
    def(
        "registro",
        "Registro de errores",
        "Archivo brew-sim.log con los errores de arranque y de pintado.",
        Data,
        Advanced,
        Kind::Info,
    ),
    def(
        "acerca",
        "Versión y esquemas",
        "Versión de la app, del archivo de proyecto y de la base.",
        About,
        Basic,
        Kind::Info,
    ),
];
