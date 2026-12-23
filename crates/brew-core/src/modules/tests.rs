use super::*;
use ModuleId as M;

#[test]
fn registry_in_order() {
    for (i, d) in MODULES.iter().enumerate() {
        assert_eq!(d.id as usize, i, "{:?} fuera de lugar", d.id);
    }
}

#[test]
fn no_hay_ciclos_ni_dependencias_del_nucleo() {
    // DFS con marcas: un módulo en la pila que se vuelve a ver es un ciclo.
    fn visit(m: ModuleId, stack: &mut Vec<ModuleId>, done: &mut ModuleSet) {
        assert!(!stack.contains(&m), "ciclo: {stack:?} → {m:?}");
        if done.contains(&m) {
            return;
        }
        stack.push(m);
        for r in def(m).requires.iter().chain(def(m).uses) {
            visit(*r, stack, done);
        }
        stack.pop();
        done.insert(m);
    }
    let mut done = ModuleSet::new();
    for m in ModuleId::all() {
        visit(m, &mut Vec::new(), &mut done);
        if m.is_core() {
            assert!(def(m).requires.is_empty());
        }
    }
}

#[test]
fn no_se_activa_sin_sus_dependencias() {
    let base = closure(&ModuleSet::new());
    assert_eq!(
        needed_for(&base, M::Packaging),
        vec![M::Equipment, M::Materials, M::Simulation, M::Manufacturing]
    );
    let on = enable(&base, M::Transport);
    assert!(on.contains(&M::Supply) && on.contains(&M::Materials));
    assert!(problems(&on).is_empty());
    let mut bad = on.clone();
    bad.remove(&M::Supply);
    assert!(problems(&bad).iter().any(|p| p.contains("Inventario")));
}

#[test]
fn apagar_en_cascada_avisa_quien_cae() {
    let all = Preset::All.modules();
    assert_eq!(
        dependents_of(&all, M::Materials),
        vec![M::Packaging, M::Supply, M::Transport]
    );
    let off = disable(&all, M::Materials);
    assert!(!off.contains(&M::Transport) && off.contains(&M::Manufacturing));
    assert!(problems(&off).is_empty());
    assert_eq!(disable(&all, M::Drawing), all, "el núcleo no se apaga");
}

#[test]
fn los_presets_son_validos() {
    for p in Preset::ALL {
        let s = p.modules();
        assert!(problems(&s).is_empty(), "{p:?}");
    }
    assert!(!Preset::Basic.modules().contains(&M::Materials));
    assert!(!Preset::Services.modules().contains(&M::Equipment));
    assert!(Preset::Manufacturing.modules().contains(&M::Packaging));
    assert_eq!(Preset::All.modules().len(), MODULES.len());
}

#[test]
fn sin_lista_todo_esta_encendido() {
    assert!(is_on(None, M::Transport));
    let s = Preset::Basic.modules();
    assert!(!is_on(Some(&s), M::Transport));
    assert!(is_on(Some(&s), M::Users));
}

#[test]
fn detecta_lo_que_usa_un_proyecto() {
    let p = crate::test_support::project();
    let found = detect(&p);
    assert!(found.contains(&M::Equipment) && found.contains(&M::Simulation));
    assert!(!found.contains(&M::Transport) && !found.contains(&M::Packaging));
    assert!(problems(&found).is_empty());
}
