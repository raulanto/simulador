use super::*;
use crate::app::right::RightView;

/// Cada sección sale en una sola barra y ningún icono se repite entre las dos.
#[test]
fn every_option_once_and_no_icon_twice() {
    let mut placed: Vec<Side> = LEFT
        .iter()
        .chain(RIGHT_TABS.iter())
        .flat_map(|g| g.iter().copied())
        .collect();
    placed.push(Side::Help);
    assert_eq!(placed.len(), SECTIONS.len());
    for (side, id, ..) in SECTIONS {
        assert_eq!(placed.iter().filter(|s| **s == side).count(), 1, "{id}");
        assert_eq!(side_from_id(id), Some(side));
        assert!(RightView::from_id(id).is_none(), "{id} choca con un panel");
    }
    let icons: Vec<&str> = SECTIONS
        .iter()
        .map(|s| s.2.name())
        .chain(
            RightView::ALL
                .iter()
                .map(|v| super::super::right_bar::icon(*v).name()),
        )
        .collect();
    for (i, a) in icons.iter().enumerate() {
        assert!(!icons[i + 1..].contains(a), "icono repetido: {a}");
    }
}

#[test]
fn cada_pestana_de_modulo_sabe_su_modulo() {
    use crate::app::store_form::Sheet;
    use brew_core::modules::ModuleId;
    let of = module_of_sheet;
    assert_eq!(of(Sheet::Costs), Some(ModuleId::Costs));
    assert_eq!(of(Sheet::Transport), Some(ModuleId::Transport));
    assert_eq!(of(Sheet::Maintenance), Some(ModuleId::Manufacturing));
    assert_eq!(of(Sheet::LoadList), Some(ModuleId::Electrical));
    assert_eq!(of(Sheet::Settings), None);
}
