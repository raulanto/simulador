//! Fórmulas como edición del proyecto (con deshacer y aunque corra una secuencia), y como
//! condición de etapa y variable de respuesta.

use super::run_tests::*;
use super::*;
use crate::command::EditCommand;
use crate::condition::Condition;
use crate::experiment::{Collector, Experiment, ResponseKind};
use crate::formula::{Axis, Formula, Spreadsheet, Value};
use crate::sequence::OnFail;
use crate::stage::StageRule;

fn edit(p: &mut Plant, c: EditCommand) -> Result<(), CommandError> {
    run(p, Command::Edit(c))
}

fn set(f: Formula) -> EditCommand {
    EditCommand::SetFormula {
        formula: Box::new(f),
    }
}

#[test]
fn variables_are_checked_saved_protected_and_undone() {
    let mut p = plant_with(vec![heat_sequence(OnFail::Stop)], vec![]);
    let objetivo = Formula::new(id("var-001"), "objetivo", "=65");
    let sobre = Formula::new(id("var-002"), "sobre", "=TAG(\"TT-101\")-objetivo");
    assert!(matches!(
        edit(&mut p, set(sobre.clone())),
        Err(CommandError::InvalidParameter(m)) if m.contains("no existe la variable «objetivo»")
    ));
    assert_eq!(edit(&mut p, set(objetivo.clone())), Ok(()));
    // Con una secuencia en marcha también se guardan.
    tick(&mut p, 70.0);
    start(&mut p);
    assert_eq!(edit(&mut p, set(sobre)), Ok(()));
    assert_eq!(p.evaluate("=sobre"), Value::Num(5.0));
    let ciclo = Formula::new(id("var-001"), "objetivo", "=sobre");
    assert!(matches!(
        edit(&mut p, set(ciclo)),
        Err(CommandError::InvalidParameter(m)) if m.contains("referencia circular")
    ));
    let quitar = EditCommand::RemoveFormula {
        formula_id: id("var-001"),
    };
    assert!(matches!(
        edit(&mut p, quitar),
        Err(CommandError::InvalidParameter(m)) if m.contains("variable «sobre»")
    ));
    let renombrar = Formula::new(id("var-001"), "meta", "=65");
    assert!(edit(&mut p, set(renombrar)).is_err());
    assert!(
        kinds(&p)
            .iter()
            .any(|k| matches!(k, EventKind::FormulasChanged { .. }))
    );
    assert_eq!(run(&mut p, Command::AbortSequence), Ok(()));
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(p.project.formulas.variables.len(), 1);
}

#[test]
fn sheets_take_cells_shifts_and_renames_with_undo() {
    let mut p = plant_with(vec![], vec![]);
    let hoja = id("hoja-001");
    let mut s = Spreadsheet::new(hoja.clone(), "Costos");
    assert_eq!(
        edit(
            &mut p,
            EditCommand::SetSpreadsheet {
                sheet: Box::new(s.clone())
            }
        ),
        Ok(())
    );
    let cells = vec![
        ("A1".to_string(), "2".to_string()),
        ("A2".into(), "=A1*TAG(\"TT-101\")".into()),
    ];
    assert_eq!(
        edit(
            &mut p,
            EditCommand::SetCells {
                sheet_id: hoja.clone(),
                cells
            }
        ),
        Ok(())
    );
    tick(&mut p, 10.0);
    let total = Formula::new(id("var-001"), "total", "=Costos!A2+1");
    assert_eq!(edit(&mut p, set(total)), Ok(()));
    assert_eq!(p.evaluate("=total"), Value::Num(21.0));
    let shift = EditCommand::ShiftSheet {
        sheet_id: hoja.clone(),
        axis: Axis::Rows,
        at: 0,
        count: 2,
    };
    assert_eq!(edit(&mut p, shift), Ok(()));
    assert_eq!(p.project.formulas.variables[0].expr, "=Costos!A4+1");
    assert_eq!(p.evaluate("=total"), Value::Num(21.0));
    s.name = "Gastos".into();
    assert_eq!(
        edit(&mut p, EditCommand::SetSpreadsheet { sheet: Box::new(s) }),
        Ok(())
    );
    assert_eq!(p.project.formulas.variables[0].expr, "=Gastos!A4+1");
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(p.project.formulas.variables[0].expr, "=Costos!A4+1");
    assert!(
        edit(
            &mut p,
            EditCommand::SetCells {
                sheet_id: hoja,
                cells: vec![("A0".into(), "1".into())]
            }
        )
        .is_err()
    );
}

#[test]
fn a_formula_moves_the_stage_and_measures_a_replica() {
    let rule = StageRule {
        stage: crate::stage::Stage(0),
        entry: vec![],
        exit: vec![Condition::Formula {
            expr: "=Y(TAG(\"TT-101\")>=meta; PARAM(\"tiempo_etapa\")>=2)".into(),
        }],
    };
    let mut p = plant_with(vec![], vec![rule]);
    let first = p.stage;
    assert_eq!(
        edit(&mut p, set(Formula::new(id("var-001"), "meta", "=65"))),
        Ok(())
    );
    tick(&mut p, 60.0);
    tick(&mut p, 60.0);
    assert_eq!(p.stage, first);
    let check = p.stage_checklist();
    assert!(
        matches!(&check[0].1, Err(m) if m.ends_with("es FALSO")),
        "{check:?}"
    );
    tick(&mut p, 70.0);
    assert_ne!(p.stage, first, "con la fórmula cumplida avanza");
    let mut e = Experiment::new(id("exp-001"), "Base");
    e.responses.push(ResponseKind::Formula {
        expr: "=TAG(\"TT-101\"; \"max\")*2".into(),
        label: "Doble del máximo".into(),
    });
    assert_eq!(Collector::new(&e).finish(&p).last(), Some(&Some(140.0)));
}
