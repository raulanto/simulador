//! Arma el proyecto nuevo: la plantilla, menos las partes que no se copian, con el nombre, la
//! configuración, los roles y los usuarios elegidos. El resultado se valida entero.

use super::NewProject;
use crate::error::ProjectError;
use crate::materials::Inventory;
use crate::project::Project;

/// Si quitar una parte deja referencias rotas (una secuencia que recibe un material que ya no
/// está), devuelve el error de validación para que el asistente lo muestre.
pub fn build(np: &NewProject, template: &Project) -> Result<Project, ProjectError> {
    let mut p = template.clone();
    let parts = np.parts;
    p.name = np.name.trim().to_string();
    p.settings = np.settings.clone();
    p.batches.clear();
    if !parts.plan {
        // Sin equipos no quedan sensores, tuberías ni nada que los use.
        p.equipment.clear();
        p.sensors.clear();
        p.connections.clear();
        p.interlocks.clear();
        p.sequences.clear();
        // Las reglas de etapa leen sensores del plano.
        p.stages.clear();
    }
    if !parts.interlocks {
        p.interlocks.clear();
    }
    if !parts.sequences {
        p.sequences.clear();
    }
    if !parts.recipes || !parts.materials {
        p.recipes.clear();
    }
    if !parts.materials || !parts.suppliers {
        // Clases y almacenes son estructura: se quedan siempre.
        let mut store = Inventory::default();
        store.warehouses = std::mem::take(&mut p.inventory.warehouses);
        store.classes = std::mem::take(&mut p.inventory.classes);
        if parts.suppliers {
            store.suppliers = std::mem::take(&mut p.inventory.suppliers);
        }
        if parts.materials {
            store.materials = std::mem::take(&mut p.inventory.materials);
            for m in &mut store.materials {
                m.supplier_id = None;
            }
        }
        p.inventory = store;
    }
    let used: Vec<_> = p
        .equipment
        .iter()
        .filter_map(|e| p.component_of(e).map(|t| t.id.clone()))
        .collect();
    let base = crate::catalog::base_catalog();
    p.catalog.retain(|t| {
        let own = parts.catalog || base.iter().any(|b| b.id == t.id);
        used.contains(&t.id) || own && !np.skip_types.contains(&t.id)
    });
    if let Some(m) = &np.modules {
        p.modules = Some(crate::modules::closure(m));
    }
    p.roles = np.roles.clone();
    p.users = np.users.clone();
    p.validate()?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::setup::{Parts, Step};

    fn brewery_like() -> Project {
        let mut p = crate::test_support::project();
        p.roles = crate::auth::default_roles();
        p.users = crate::auth::default_users();
        p
    }

    fn choices(template: &Project) -> NewProject {
        NewProject {
            name: "Nueva".into(),
            template: "x".into(),
            roles: template.roles.clone(),
            users: template.users.clone(),
            ..Default::default()
        }
    }

    #[test]
    fn copying_everything_keeps_the_template_but_its_name_and_settings() {
        let t = brewery_like();
        let p = build(&choices(&t), &t).unwrap_or_else(|e| panic!("{e}"));
        let mut same = t.clone();
        same.name = "Nueva".into();
        assert_eq!(p, same);
    }

    #[test]
    fn leaving_out_the_plan_drops_what_hangs_from_it_and_unused_types() {
        let t = brewery_like();
        let mut np = choices(&t);
        np.parts = Parts {
            plan: false,
            ..Default::default()
        };
        np.skip_types = vec![crate::catalog::base_id(crate::EquipmentKind::Pump)];
        let p = build(&np, &t).unwrap_or_else(|e| panic!("{e}"));
        assert!(p.equipment.is_empty() && p.sensors.is_empty() && p.sequences.is_empty());
        assert_eq!(p.catalog.len(), t.catalog.len() - 1);
        // Con el plano, un tipo en uso se queda aunque se haya desmarcado.
        np.parts.plan = true;
        let kept = build(&np, &t).map(|p| p.catalog.len());
        let pump_used = t
            .equipment
            .iter()
            .any(|e| e.kind == crate::EquipmentKind::Pump);
        assert_eq!(kept.ok(), Some(t.catalog.len() - usize::from(!pump_used)));
    }

    #[test]
    fn each_step_reports_its_own_fields() {
        let t = brewery_like();
        let mut np = choices(&t);
        np.name = " ".into();
        np.settings.store.warehouse.clear();
        assert_eq!(np.problems(Step::General).len(), 1);
        assert_eq!(np.problems(Step::Plan), vec![]);
        assert_eq!(np.problems(Step::Store)[0].0, "almacen");
        np.users.retain(|u| u.role.0 != "administrador");
        assert!(
            !np.problems(Step::Users).is_empty(),
            "nadie gestiona usuarios"
        );
        assert_eq!(np.problems(Step::Summary).len(), 3);
    }

    #[test]
    fn the_wizard_sets_the_chosen_modules_with_their_dependencies() {
        use crate::modules::{ModuleId, ModuleSet, Preset};
        let t = brewery_like();
        let mut np = choices(&t);
        np.modules = Some(ModuleSet::from([ModuleId::Transport]));
        let p = build(&np, &t).unwrap_or_else(|e| panic!("{e}"));
        let on = p.modules.unwrap_or_default();
        assert!(on.contains(&ModuleId::Supply) && on.contains(&ModuleId::Drawing));
        np.modules = Some(Preset::Basic.modules());
        assert!(np.problems(Step::Modules).is_empty());
        np.modules = Some(ModuleSet::from([ModuleId::Alarms]));
        assert!(
            !np.problems(Step::Modules).is_empty(),
            "alarmas sin sensores"
        );
    }
}
