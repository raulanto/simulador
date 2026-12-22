//! Pruebas del evaluador: precedencia, funciones, errores, hojas, ciclos, mover filas y las
//! funciones de la planta con una planta de prueba.

use jiff::Timestamp;

use super::*;
use crate::id::ElementId;
use crate::plant::Plant;
use crate::project::Project;
use crate::readings::Readings;

fn calc(src: &str) -> Value {
    Evaluator::new(&NoEnv).formula(src, None)
}

fn num(src: &str) -> f64 {
    match calc(src) {
        Value::Num(v) => v,
        other => panic!("{src} dio {other:?}"),
    }
}

fn kind(v: &Value) -> Option<ErrorKind> {
    v.error().map(|e| e.kind)
}

#[test]
fn operators_follow_spreadsheet_precedence() {
    assert_eq!(num("=1+2*3"), 7.0);
    assert_eq!(num("=(1+2)*3"), 9.0);
    assert_eq!(num("=-2^2"), 4.0);
    assert_eq!(num("=2^3^2"), 64.0);
    assert_eq!(num("=50%*2"), 1.0);
    assert_eq!(num("=10/4"), 2.5);
    assert_eq!(num("1,5*2"), 3.0);
    assert_eq!(calc("=1<2"), Value::Bool(true));
    assert_eq!(calc("=\"B\">\"a\""), Value::Bool(true));
    assert_eq!(calc("=\"a\"&1,5"), Value::Text("a1,5".into()));
    assert_eq!(calc("=1+1=2"), Value::Bool(true));
}

#[test]
fn functions_in_both_languages() {
    assert_eq!(num("=SUMA(1;2;3)"), 6.0);
    assert_eq!(num("=SUM(1, 2, 3)"), 6.0);
    assert_eq!(num("=PROMEDIO(2;4)"), 3.0);
    assert_eq!(num("=MAX(1;9;3)-MIN(4;2)"), 7.0);
    assert_eq!(num("=CONTAR(1;\"x\";VERDADERO)"), 2.0);
    assert_eq!(num("=REDONDEAR(2,5)"), 3.0);
    assert_eq!(num("=ROUND(-2,5)"), -3.0);
    assert_eq!(num("=REDONDEAR(1234,5;-2)"), 1200.0);
    assert_eq!(num("=RAÍZ(16)+POTENCIA(2;3)"), 12.0);
    assert_eq!(num("=LOG(8;2)"), 3.0);
    assert_eq!(num("=RESIDUO(-1;3)"), 2.0);
    assert_eq!(num("=ENTERO(-2,5)"), -3.0);
    assert!((num("=DESVEST(2;4;4;4;5;5;7;9)") - 2.138_09).abs() < 1e-4);
    assert_eq!(num("=MEDIANA(1;3;2)"), 2.0);
    assert_eq!(num("=SI(1>0; 1; 1/0)"), 1.0);
    assert_eq!(num("=SI.ERROR(1/0; -1)"), -1.0);
    assert_eq!(calc("=Y(1;VERDADERO;NO(FALSO))"), Value::Bool(true));
    assert_eq!(calc("=O(0;FALSO)"), Value::Bool(false));
    assert!((num("=REYNOLDS(1;0,0229)") - 22_854.2).abs() < 0.1);
    assert!((num("=PRESION_VAPOR(100)") - 101_325.0).abs() < 2_000.0);
    assert_eq!(num("=AMPACIDAD(2,5)"), 27.0);
}

#[test]
fn errors_carry_their_code_and_reason() {
    for (src, k) in [
        ("=1/0", ErrorKind::Div0),
        ("=PROMEDIO()", ErrorKind::Div0),
        ("=FOO(1)", ErrorKind::Name),
        ("=nada+1", ErrorKind::Name),
        ("=RAIZ(-1)", ErrorKind::Num),
        ("=\"a\"+1", ErrorKind::Value),
        ("=SI(1)", ErrorKind::Value),
        ("=A1", ErrorKind::Ref),
        ("=#N/A+1", ErrorKind::NotAvailable),
        ("=1+", ErrorKind::Syntax),
        ("=TAG(\"TT-101\")", ErrorKind::NotAvailable),
    ] {
        assert_eq!(kind(&calc(src)), Some(k), "{src}");
    }
    let Value::Error(e) = calc("=SI(1)") else {
        panic!("error")
    };
    assert_eq!(e.message, "SI pide de 2 a 3 argumentos y recibió 1");
    assert_eq!(
        e.to_string(),
        "#VALUE!: SI pide de 2 a 3 argumentos y recibió 1"
    );
}

fn book() -> Project {
    let mut p = Project::new("libro");
    let mut h = Spreadsheet::new(ElementId::new("h-1"), "Hoja1");
    for (c, r, raw) in [
        (0, 0, "2"),
        (0, 1, "3"),
        (0, 2, "=SUMA(A1:A2)"),
        (1, 0, "=A3*x"),
        (2, 0, "=C2"),
        (2, 1, "=C1+1"),
        (3, 0, "=PERCENTIL(A1:A2; 0,5)"),
    ] {
        h.set(c, r, raw);
    }
    let mut h2 = Spreadsheet::new(ElementId::new("h-2"), "Costos y más");
    h2.set(0, 0, "=Hoja1!A3+1");
    h2.set(0, 1, "=Nada!A1");
    p.formulas.sheets = vec![h, h2];
    p.formulas.variables = vec![
        Formula::new(ElementId::new("v-1"), "x", "=10"),
        Formula::new(ElementId::new("v-2"), "total", "='Costos y más'!A1*x"),
    ];
    p
}

#[test]
fn sheets_variables_and_cycles() {
    let p = book();
    let r = Readings::new();
    let env = PlantEnv::of_project(&p, &r);
    let mut ev = Evaluator::new(&env);
    assert_eq!(ev.cell("Hoja1", 0, 2), Value::Num(5.0));
    assert_eq!(ev.cell("Hoja1", 1, 0), Value::Num(50.0));
    assert_eq!(ev.cell("Hoja1", 3, 0), Value::Num(2.5));
    assert_eq!(ev.cell("Costos y más", 0, 0), Value::Num(6.0));
    assert_eq!(ev.variable("TOTAL"), Value::Num(60.0));
    assert_eq!(ev.cell("Hoja1", 5, 5), Value::Empty);
    let Value::Error(e) = ev.cell("Hoja1", 2, 0) else {
        panic!("ciclo")
    };
    assert_eq!(e.kind, ErrorKind::Cycle);
    assert_eq!(
        e.message,
        "referencia circular: Hoja1!C1 → Hoja1!C2 → Hoja1!C1"
    );
    assert_eq!(kind(&ev.cell("Costos y más", 0, 1)), Some(ErrorKind::Ref));
    assert_eq!(kind(&ev.cell("Nada", 0, 0)), Some(ErrorKind::Ref));
}

#[test]
fn inserting_and_removing_rows_follows_references() {
    let mut p = book();
    let h1 = ElementId::new("h-1");
    assert!(p.formulas.shift(&h1, Axis::Rows, 0, 1).is_ok());
    let s = &p.formulas.sheets[0];
    assert_eq!(s.get(0, 3), Some("=SUMA(A2:A3)"));
    assert_eq!(s.get(1, 1), Some("=A4*x"));
    assert_eq!(p.formulas.sheets[1].get(0, 0), Some("=Hoja1!A4+1"));
    // Quitar la fila 2 (el 2 que movimos) encoge el rango; quitar la de la suma la rompe.
    assert!(p.formulas.shift(&h1, Axis::Rows, 1, -1).is_ok());
    assert_eq!(p.formulas.sheets[0].get(0, 2), Some("=SUMA(A2:A2)"));
    assert!(p.formulas.shift(&h1, Axis::Rows, 2, -1).is_ok());
    assert_eq!(p.formulas.sheets[1].get(0, 0), Some("=#REF!+1"));
    assert!(p.formulas.shift(&h1, Axis::Cols, 0, 1).is_ok());
    // La C2 que apuntaba a la fila borrada pasó a D2 con su #REF!.
    assert_eq!(p.formulas.sheets[0].get(3, 1), Some("=#REF!+1"));
}

#[test]
fn renaming_a_sheet_rewrites_who_points_at_it() {
    let mut p = book();
    assert!(
        p.formulas
            .rename_sheet(&ElementId::new("h-2"), "Hoja1")
            .is_err()
    );
    assert!(
        p.formulas
            .rename_sheet(&ElementId::new("h-2"), "Gastos")
            .is_ok()
    );
    assert_eq!(p.formulas.variables[1].expr, "=Gastos!A1*x");
    assert!(
        p.formulas
            .rename_sheet(&ElementId::new("h-1"), "Datos 1")
            .is_ok()
    );
    assert_eq!(p.formulas.sheets[1].get(0, 0), Some("='Datos 1'!A3+1"));
}

#[test]
fn plant_functions_read_readings_runs_stock_and_settings() {
    let mut p = crate::test_support::store_project();
    p.formulas.variables.push(Formula::new(
        ElementId::new("v-1"),
        "sobre",
        "=TAG(\"TT-101\")-60",
    ));
    let Ok(mut plant) = Plant::new(p, Timestamp::UNIX_EPOCH) else {
        panic!("planta")
    };
    let tt = ElementId::new("tt-101");
    for v in [60.0, 70.0] {
        plant.tick(
            1.0,
            Readings::from([(tt.clone(), v)]),
            Timestamp::UNIX_EPOCH,
        );
    }
    let n = |plant: &Plant, src: &str| match plant.evaluate(src) {
        Value::Num(v) => v,
        other => panic!("{src} dio {other:?}"),
    };
    assert_eq!(n(&plant, "=TAG(\"tt-101\")"), 70.0);
    assert_eq!(n(&plant, "=TAG(\"TT-101\"; \"promedio\")"), 65.0);
    assert_eq!(n(&plant, "=TAG(\"TT-101\"; \"min\")"), 60.0);
    assert_eq!(n(&plant, "=sobre*2"), 20.0);
    assert_eq!(n(&plant, "=PARAM(\"tiempo\")"), 2.0);
    assert_eq!(n(&plant, "=PARAM(\"ambiente\")"), 18.0);
    assert_eq!(n(&plant, "=EXISTENCIA(\"MALTA\")"), 0.0);
    crate::test_support::stock(&mut plant, "malta", 25.0, None, "PROV-1");
    assert_eq!(n(&plant, "=EXISTENCIA(\"Malta pale\")"), 25.0);
    assert_eq!(
        kind(&plant.evaluate("=TAG(\"XX-1\")")),
        Some(ErrorKind::Name)
    );
    assert_eq!(
        kind(&plant.evaluate("=KPI(\"rendimiento\")")),
        Some(ErrorKind::NotAvailable)
    );
    assert_eq!(
        kind(&plant.evaluate("=REPLICAS(\"nada\"; 1)")),
        Some(ErrorKind::Name)
    );
    assert_eq!(kind(&plant.evaluate("=PARAM(1)")), Some(ErrorKind::Name));
    plant.reset_stats();
    assert_eq!(
        kind(&plant.evaluate("=TAG(\"TT-101\";\"promedio\")")),
        Some(ErrorKind::NotAvailable)
    );
}
