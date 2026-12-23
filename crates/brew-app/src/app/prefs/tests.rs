use super::*;

#[test]
fn defaults_and_damaged_values_fall_back() {
    assert_eq!(Prefs::load(None, None), Prefs::default());
    assert_eq!(Prefs::load(Some("no es json"), None), Prefs::default());
    let p = Prefs::load(
        Some(r#"{"theme":"morado","scale":"999","threads":"-3","jellyfish":false}"#),
        None,
    );
    assert_eq!(p.theme, "claro");
    assert_eq!(p.scale, "100");
    assert_eq!(p.threads, "0");
    // Lo válido se conserva.
    assert!(!p.jellyfish);
}

#[test]
fn the_welcome_setting_keeps_its_old_value_when_moved() {
    // Antes vivía en el estado de la app; sin la clave nueva se toma de ahí.
    assert!(!Prefs::load(None, Some(false)).show_splash);
    // Ya guardado aparte, manda lo nuevo.
    assert!(Prefs::load(Some(r#"{"show_splash":true}"#), Some(false)).show_splash);
}

#[test]
fn set_checks_the_options_and_the_type() {
    let mut p = Prefs::default();
    assert!(p.set("tema", Value::Text("oscuro".into())).is_ok());
    assert_eq!(p.theme, "oscuro");
    assert!(p.set("tema", Value::Text("morado".into())).is_err());
    assert!(p.set("tema", Value::Bool(true)).is_err());
    assert!(p.set("medusas", Value::Text("si".into())).is_err());
    assert!(p.set("nada", Value::Bool(true)).is_err());
    assert_eq!(p.theme, "oscuro");
}

#[test]
fn reset_by_setting_and_by_category() {
    let mut p = Prefs::default();
    let _ = p.set("contraste", Value::Bool(true));
    let _ = p.set("hilos", Value::Text("4".into()));
    let _ = p.set("tema", Value::Text("oscuro".into()));
    assert_eq!(p.advanced_changed(), 2);
    assert_eq!(p.thread_limit(), Some(4));
    p.reset("contraste");
    assert!(p.is_default("contraste"));
    p.reset_category(Category::Appearance);
    assert_eq!(p.theme, "claro");
    assert_eq!(p.threads, "4");
    assert_eq!(p.advanced_changed(), 1);
}

#[test]
fn search_ignores_case_and_accents() {
    let ids = |q: &str| search(q).iter().map(|d| d.id).collect::<Vec<_>>();
    assert_eq!(ids("TEMA"), vec!["tema"]);
    assert!(ids("animacion").contains(&"movimiento"));
    assert!(ids("respaldar").contains(&"base"));
    assert_eq!(search("").len(), DEFS.len());
    assert!(search("zzz").is_empty());
}

#[test]
fn every_setting_is_complete() {
    let d = Prefs::default();
    for def in DEFS {
        assert_eq!(
            DEFS.iter().filter(|o| o.id == def.id).count(),
            1,
            "{}",
            def.id
        );
        match def.kind {
            // Lo guardado tiene valor y su predeterminado es una opción válida.
            Kind::Toggle => assert!(matches!(d.get(def.id), Some(Value::Bool(_))), "{}", def.id),
            Kind::Choice(opts) => {
                assert!(opts.len() >= 2, "{}", def.id);
                let Some(Value::Text(v)) = d.get(def.id) else {
                    panic!("{}", def.id)
                };
                assert!(opts.iter().any(|(k, _)| *k == v), "{}", def.id);
            }
            Kind::Info => assert!(d.get(def.id).is_none(), "{}", def.id),
        }
    }
    // Y lo que la vista pinta a mano por id es exactamente lo de información.
    let info: Vec<_> = DEFS
        .iter()
        .filter(|d| d.kind == Kind::Info)
        .map(|d| d.id)
        .collect();
    assert_eq!(info, crate::views::prefs::INFO);
}
