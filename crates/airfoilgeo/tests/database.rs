//! Loads every airfoil file in a folder, then applies the trailing-edge
//! thickness change and resampling to each. Skipped unless AIRFOIL_DB points to a folder:
//!
//! ```text
//! AIRFOIL_DB=path/to/coord_seligFmt cargo test -p airfoilgeo --test database -- --nocapture
//! ```

use airfoilgeo::{Airfoil, Spacing, TrailingEdgeBlend};

const BLEND: TrailingEdgeBlend = TrailingEdgeBlend::Smooth { distance: 0.2 };

/// Files in the UIUC database that are expected to be rejected: they are
/// not single-element airfoils.
const EXPECTED_FAILURES: &[&str] = &[
    "30p-30n.dat", // three elements (slat, main, flap) in one file
    "naca1.dat",   // NACA-1 engine cowl: a single open curve
];

#[test]
fn load_and_modify_every_file() {
    let Ok(dir) = std::env::var("AIRFOIL_DB") else {
        eprintln!("AIRFOIL_DB not set; skipping");
        return;
    };
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .expect("AIRFOIL_DB is not a readable folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    paths.sort();

    let mut load_failures = Vec::new();
    let mut te_failures = Vec::new();
    let mut resample_failures = Vec::new();
    let mut expected = 0;
    for path in &paths {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        if EXPECTED_FAILURES.contains(&file.as_ref()) {
            let ok = Airfoil::from_file(path)
                .and_then(|af| af.with_trailing_edge_thickness(0.005, BLEND))
                .is_ok();
            assert!(!ok, "{file} was expected to be rejected");
            expected += 1;
            continue;
        }
        let af = match Airfoil::from_file(path) {
            Ok(af) => af,
            Err(e) => {
                load_failures.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        match af.with_trailing_edge_thickness(0.005, BLEND) {
            Ok(out) if (out.trailing_edge_thickness() - 0.005).abs() < 1e-12 => {}
            Ok(out) => te_failures.push(format!(
                "{}: gap {} instead of 0.005",
                path.display(),
                out.trailing_edge_thickness()
            )),
            Err(e) => te_failures.push(format!("{}: {e}", path.display())),
        }
        // Three UIUC files repeat a point; resampling needs them removed.
        let resampled = af
            .without_duplicate_points()
            .and_then(|clean| clean.repanel(100, Spacing::Cosine));
        match resampled {
            Ok(out) if out.len() == 199 => {}
            Ok(out) => resample_failures.push(format!("{}: {} points", path.display(), out.len())),
            Err(e) => resample_failures.push(format!("{}: {e}", path.display())),
        }
    }
    eprintln!(
        "{} files ({} rejected as expected): {} failed to load, {} failed the trailing-edge change, {} failed resampling",
        paths.len(),
        expected,
        load_failures.len(),
        te_failures.len(),
        resample_failures.len()
    );
    for f in load_failures
        .iter()
        .chain(&te_failures)
        .chain(&resample_failures)
    {
        eprintln!("  {f}");
    }
    assert!(load_failures.is_empty() && te_failures.is_empty() && resample_failures.is_empty());
}
