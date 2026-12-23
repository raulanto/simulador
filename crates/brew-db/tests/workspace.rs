//! El espacio de trabajo en SQLite: siembra, plantillas, ida y vuelta con `.brew.json`,
//! bitácora de solo agregar y una planta de otro tipo que simula.

use brew_core::{Command, ElementId, Plant, RunStatus, UserId};
use brew_db::{DbError, Workspace};
use jiff::Timestamp;

const T0: Timestamp = Timestamp::UNIX_EPOCH;

fn ws() -> Workspace {
    Workspace::in_memory().unwrap_or_else(|e| panic!("la base no abre: {e}"))
}

#[test]
fn first_start_seeds_templates_and_the_brewery() -> Result<(), DbError> {
    let ws = ws();
    let ids: Vec<String> = ws.templates()?.into_iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 5, "{ids:?}");
    let projects = ws.projects(false)?;
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].template.as_deref(), Some("cerveceria-herms"));
    // La cervecería de la base es la plantilla del repositorio, idéntica salvo el nombre.
    let mut file = brew_store::load(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../projects/plantilla-herms.brew.json"
    ))?;
    file.name = "Cervecería casera HERMS".into();
    assert_eq!(ws.load(&projects[0].id)?, file);
    Ok(())
}

#[test]
fn projects_round_trip_through_the_base_and_the_file() -> Result<(), DbError> {
    let mut ws = ws();
    let id = ws.create_from_template("vacio", "Mi planta")?;
    assert_eq!(id, "mi-planta");
    let mut p = ws.load(&id)?;
    assert!(p.equipment.is_empty() && p.catalog.len() == 10);
    p.inventory.suppliers.clear();
    p.name = "Mi planta piloto".into();
    ws.save(&id, &p)?;
    assert_eq!(ws.load(&id)?, p);
    let path = std::env::temp_dir().join(format!("brew-db-{}.brew.json", std::process::id()));
    ws.export(&id, &path)?;
    let back = ws.import(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(ws.load(&back?)?, p);
    // Un proyecto inválido no se guarda y lo anterior queda intacto.
    let mut bad = p.clone();
    bad.catalog[0].prefix = String::new();
    assert!(ws.save(&id, &bad).is_err());
    assert_eq!(ws.load(&id)?, p);
    let copy = ws.duplicate(&id)?;
    ws.set_archived(&copy, true)?;
    assert!(ws.projects(false)?.iter().all(|r| r.id != copy));
    assert!(
        ws.projects(true)?
            .iter()
            .any(|r| r.id == copy && r.archived)
    );
    Ok(())
}

#[test]
fn a_project_saved_as_template_starts_clean() -> Result<(), DbError> {
    let ws = ws();
    let brewery = ws.projects(false)?[0].id.clone();
    let p = ws.load(&brewery)?;
    let id = ws.save_as_template(&p, "Mi cervecería", "Cervecería", "con mis ajustes")?;
    let (row, t) = ws.template(&id)?;
    assert!(!row.builtin);
    assert_eq!(
        (t.equipment.len(), t.catalog.len()),
        (p.equipment.len(), p.catalog.len())
    );
    assert!(t.batches.is_empty() && t.inventory.movements().is_empty());
    let new = ws.create_from_template(&id, "Segunda cervecería")?;
    assert_eq!(ws.load(&new)?.sequences, p.sequences);
    Ok(())
}

#[test]
fn the_event_log_only_grows() -> Result<(), DbError> {
    let mut ws = ws();
    let id = ws.projects(false)?[0].id.clone();
    let mut plant = Plant::new(ws.load(&id)?, T0).unwrap_or_else(|e| panic!("{e}"));
    let tank = ElementId::new("xv-100");
    let on = Command::TurnOn {
        equipment_id: tank.clone(),
    };
    plant
        .execute(on, UserId("supervisor".into()), T0)
        .map_err(|e| e.to_string())
        .ok();
    let events = plant.log().all().to_vec();
    assert!(!events.is_empty());
    assert_eq!(ws.append_events(&id, &events)?, events.len());
    let first = ws.messages_of(&id, &tank)?;
    assert!(!first.is_empty());
    // Una segunda sesión agrega detrás de la primera, aunque su `seq` empiece otra vez.
    ws.append_events(&id, &events)?;
    assert_eq!(ws.messages_of(&id, &tank)?.len(), 2 * first.len());
    Ok(())
}

#[test]
fn water_plant_with_its_own_catalog_simulates() -> Result<(), DbError> {
    let ws = ws();
    let id = ws.create_from_template("agua-simple", "Agua")?;
    let project = ws.load(&id)?;
    assert!(project.catalog.iter().any(|t| t.prefix == "TC"));
    let mut driver = brew_io::SimDriver::new(&project, 7, 1.0);
    let mut plant = Plant::new(project, T0).unwrap_or_else(|e| panic!("{e}"));
    let seq = ElementId::new("sq-llenado");
    let start = Command::StartSequence { sequence_id: seq };
    plant
        .execute(start, UserId("supervisor".into()), T0)
        .map_err(|e| panic!("{e}"))
        .ok();
    for _ in 0..2000 {
        driver.mirror(&plant.project);
        let readings = driver.step();
        plant.tick(1.0, readings, T0);
    }
    let level = plant
        .readings()
        .get(&ElementId::new("lt-102"))
        .copied()
        .unwrap_or(0.0);
    assert!(level >= 19.0, "el tanque de cloración tiene {level} L");
    assert_eq!(plant.run().map(|r| r.status), Some(RunStatus::Finished));
    Ok(())
}

#[test]
fn rename_and_protected_delete() -> Result<(), DbError> {
    let mut ws = ws();
    let brewery = ws.projects(false)?[0].clone();
    assert_eq!(
        brewery.summary.equipment,
        ws.load(&brewery.id)?.equipment.len()
    );
    assert!(
        ws.delete(&brewery.id, "cerveceria").is_err(),
        "pide el nombre exacto"
    );
    assert_eq!(ws.projects(true)?.len(), 1);
    let id = ws.create_from_template("vacio", "Prueba")?;
    let mut plant = Plant::new(ws.load(&id)?, T0).unwrap_or_else(|e| panic!("{e}"));
    plant
        .execute(Command::ResetEmergency, UserId("admin".into()), T0)
        .ok();
    let events = plant.log().all().to_vec();
    ws.append_events(&id, &events)?;
    ws.rename(&id, "Prueba renombrada")?;
    assert_eq!(ws.load(&id)?.name, "Prueba renombrada");
    assert!(ws.rename(&id, " ").is_err());
    ws.delete(&id, "Prueba renombrada")?;
    assert!(ws.load(&id).is_err());
    assert!(ws.messages_of(&id, &ElementId::new("planta"))?.is_empty());
    assert_eq!(ws.load(&brewery.id)?.name, brewery.name);
    Ok(())
}

#[test]
fn the_wizard_builds_from_each_template_with_its_copy_options() -> Result<(), DbError> {
    use brew_core::setup::{NewProject, Parts};
    let ws = ws();
    for t in ws.templates()? {
        let (_, template) = ws.template(&t.id)?;
        let mut np = NewProject {
            name: format!("Desde {}", t.name),
            template: t.id.clone(),
            roles: template.roles.clone(),
            users: template.users.clone(),
            ..Default::default()
        };
        np.settings.general.industry = "Pruebas".into();
        let full = ws.create_project(&np)?;
        let p = ws.load(&full)?;
        assert_eq!(
            (p.equipment.len(), p.sequences.len()),
            (template.equipment.len(), template.sequences.len())
        );
        np.name = format!("Solo catálogo de {}", t.name);
        np.parts = Parts {
            plan: false,
            materials: false,
            ..Default::default()
        };
        let bare = ws.load(&ws.create_project(&np)?)?;
        assert!(bare.equipment.is_empty() && bare.inventory.materials.is_empty());
        assert_eq!(bare.catalog.len(), template.catalog.len());
    }
    let kinds: Vec<String> = ws.projects(false)?.into_iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds.iter().filter(|k| *k == "Pruebas").count(),
        2 * brew_db::BUILTIN.len()
    );
    Ok(())
}
