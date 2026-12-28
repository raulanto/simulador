use std::path::Path;

use super::*;

fn ok() -> Facts {
    Facts {
        windows_build: Some(22631),
        d3d_hardware: Some(true),
        d3d_software: Some(true),
        writable: Some(true),
        free_bytes: Some(50 * 1024 * 1024 * 1024),
    }
}

fn judged(f: Facts) -> Vec<Finding> {
    judge(&f, Path::new("C:/datos"))
}

#[test]
fn all_good_says_nothing() {
    assert!(judged(ok()).is_empty());
    // Sin poder medir nada (otro sistema), deja abrir.
    assert!(judged(Facts::default()).is_empty());
}

#[test]
fn an_old_windows_stops() {
    let f = judged(Facts {
        windows_build: Some(17763),
        ..ok()
    });
    assert_eq!(f.len(), 1);
    assert!(f[0].blocking);
    assert!(f[0].text.contains("1903"));
    assert!(
        judged(Facts {
            windows_build: Some(MIN_BUILD),
            ..ok()
        })
        .is_empty()
    );
}

#[test]
fn without_any_direct3d_it_stops_and_software_only_warns() {
    let none = judged(Facts {
        d3d_hardware: Some(false),
        d3d_software: Some(false),
        ..ok()
    });
    assert!(none.len() == 1 && none[0].blocking);
    let soft = judged(Facts {
        d3d_hardware: Some(false),
        ..ok()
    });
    assert!(soft.len() == 1 && !soft[0].blocking);
    assert!(soft[0].text.contains("software"));
    // Sin saber del hardware no se supone nada.
    assert!(
        judged(Facts {
            d3d_hardware: None,
            d3d_software: Some(false),
            ..ok()
        })
        .is_empty()
    );
}

#[test]
fn a_read_only_folder_or_little_space_only_warns() {
    let ro = judged(Facts {
        writable: Some(false),
        ..ok()
    });
    assert!(ro.len() == 1 && !ro[0].blocking);
    assert!(ro[0].text.contains("C:/datos"));
    let full = judged(Facts {
        free_bytes: Some(10 * 1024 * 1024),
        ..ok()
    });
    assert!(full.len() == 1 && !full[0].blocking);
    assert!(full[0].text.contains("10 MiB"));
    assert!(
        judged(Facts {
            free_bytes: Some(LOW_SPACE),
            ..ok()
        })
        .is_empty()
    );
}

#[test]
fn the_real_probe_leaves_no_file_behind() {
    let dir = std::env::temp_dir().join(format!("brew-preflight-{}", std::process::id()));
    let facts = probe::gather(&dir);
    assert_eq!(facts.writable, Some(true));
    assert_eq!(std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(99), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
