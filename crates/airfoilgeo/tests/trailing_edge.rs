use std::path::PathBuf;

use airfoilgeo::{Airfoil, Error, TrailingEdgeBlend};

const LINEAR: TrailingEdgeBlend = TrailingEdgeBlend::Linear;

fn smooth(distance: f64) -> TrailingEdgeBlend {
    TrailingEdgeBlend::Smooth { distance }
}

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

/// Direct transcription of AeroSandbox's `set_TE_thickness` (MIT License,
/// Copyright (c) 2019-2023 Peter Sharpe), used as a reference.
fn aerosandbox_set_te_thickness(af: &Airfoil, thickness: f64) -> Vec<[f64; 2]> {
    let c = af.coordinates();
    let n = c.len();
    let x_gap = c[0][0] - c[n - 1][0];
    let y_gap = c[0][1] - c[n - 1][1];
    let s_gap = x_gap.hypot(y_gap);
    let s_adj = (thickness - af.trailing_edge_thickness()) / 2.0;
    let (x_adj, y_adj) = if s_gap != 0.0 {
        (s_adj * x_gap / s_gap, s_adj * y_gap / s_gap)
    } else {
        (0.0, s_adj)
    };
    let le = af.leading_edge_index();
    let le_x = c[le][0];
    let te_x = (c[0][0] + c[n - 1][0]) / 2.0;
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(n);
    for p in &c[..=le] {
        let f = (p[0] - le_x) / (te_x - le_x);
        out.push([p[0] + x_adj * f, p[1] + y_adj * f]);
    }
    for p in &c[le + 1..] {
        let f = (p[0] - le_x) / (te_x - le_x);
        out.push([p[0] - x_adj * f, p[1] - y_adj * f]);
    }
    if thickness == 0.0 {
        out[n - 1] = out[0];
    }
    out
}

fn max_diff(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(p, q)| (p[0] - q[0]).abs().max((p[1] - q[1]).abs()))
        .fold(0.0, f64::max)
}

#[test]
fn linear_matches_aerosandbox() {
    // NACA 0012: both TE points at x = 1, so the methods coincide exactly.
    let af = Airfoil::naca4("0012", 120).unwrap();
    for t in [0.0, 0.001, 0.01, 0.03] {
        let ours = af.with_trailing_edge_thickness(t, LINEAR).unwrap();
        let reference = aerosandbox_set_te_thickness(&af, t);
        assert!(max_diff(ours.coordinates(), &reference) < 1e-15, "t = {t}");
    }
}

#[test]
fn linear_close_to_aerosandbox_for_cambered() {
    // NACA 2412: TE points differ in x by ~1.7e-4, so AeroSandbox misses
    // the target gap slightly and we normalize; the shapes agree closely.
    let af = Airfoil::naca4("2412", 120).unwrap();
    let ours = af.with_trailing_edge_thickness(0.01, LINEAR).unwrap();
    let reference = aerosandbox_set_te_thickness(&af, 0.01);
    assert!(max_diff(ours.coordinates(), &reference) < 1e-6);
}

#[test]
fn gap_is_exact() {
    let af = Airfoil::naca4("4415", 150).unwrap();
    let blends = [LINEAR, smooth(0.02), smooth(0.1), smooth(0.3), smooth(1.0)];
    for blend in blends {
        for t in [0.0, 0.0005, 0.005, 0.02] {
            let out = af.with_trailing_edge_thickness(t, blend).unwrap();
            assert!(
                (out.trailing_edge_thickness() - t).abs() < 1e-14,
                "{blend:?}, t = {t}: got {}",
                out.trailing_edge_thickness()
            );
        }
    }
}

#[test]
fn zero_closes_exactly() {
    let af = Airfoil::naca4("2412", 80).unwrap();
    for blend in [LINEAR, smooth(0.25)] {
        let c = af.with_trailing_edge_thickness(0.0, blend).unwrap();
        let c = c.coordinates();
        assert_eq!(c[0], c[c.len() - 1]);
    }
}

#[test]
fn keeps_point_count_and_leading_edge() {
    let af = Airfoil::naca4("2412", 80).unwrap();
    let out = af.with_trailing_edge_thickness(0.02, smooth(0.3)).unwrap();
    assert_eq!(out.len(), af.len());
    assert_eq!(out.leading_edge(), af.leading_edge());
    assert_eq!(out.name(), af.name());
}

#[test]
fn smooth_leaves_front_exactly_untouched() {
    let af = Airfoil::naca4("2412", 150).unwrap();
    let out = af.with_trailing_edge_thickness(0.02, smooth(0.25)).unwrap();
    let mut moved_any = false;
    for (p, q) in af.coordinates().iter().zip(out.coordinates()) {
        if p[0] <= 0.75 {
            assert_eq!(p, q, "point at x = {} moved", p[0]);
        } else if p != q {
            moved_any = true;
        }
    }
    assert!(moved_any);
}

/// Displacement of each upper-surface point, ordered LE → TE, with its x.
fn upper_displacements(before: &Airfoil, after: &Airfoil) -> Vec<(f64, f64)> {
    let le = before.leading_edge_index();
    (0..=le)
        .rev()
        .map(|i| {
            let (p, q) = (before.coordinates()[i], after.coordinates()[i]);
            (p[0], (p[0] - q[0]).hypot(p[1] - q[1]))
        })
        .collect()
}

#[test]
fn displacement_grows_toward_trailing_edge() {
    let af = Airfoil::naca4("0012", 150).unwrap();
    for blend in [LINEAR, smooth(0.2)] {
        let out = af.with_trailing_edge_thickness(0.02, blend).unwrap();
        let moved: Vec<f64> = upper_displacements(&af, &out)
            .into_iter()
            .map(|d| d.1)
            .collect();
        assert!(moved.windows(2).all(|w| w[1] >= w[0]), "{blend:?}");
        assert!((moved[moved.len() - 1] - (0.02 - 0.00252) / 2.0).abs() < 1e-12);
    }
}

#[test]
fn smooth_blend_has_no_kink() {
    // The slope of displacement vs x changes gradually: no jump in slope
    // where the blend starts. Compare neighbouring finite-difference slopes
    // on a finely, evenly spaced surface.
    let n = 2001;
    let mut pts: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let x = 1.0 - i as f64 / (n - 1) as f64;
            [x, 0.05 * (1.0 - x) * x.sqrt()]
        })
        .collect();
    let lower: Vec<[f64; 2]> = pts[..n - 1].iter().rev().map(|p| [p[0], -p[1]]).collect();
    pts.extend(lower);
    let af = Airfoil::new("test", pts).unwrap();
    let out = af.with_trailing_edge_thickness(0.02, smooth(0.3)).unwrap();
    let d = upper_displacements(&af, &out);
    let slopes: Vec<f64> = d
        .windows(2)
        .map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0))
        .collect();
    let max_slope = slopes.iter().cloned().fold(0.0, f64::max);
    let max_jump = slopes
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f64::max);
    // A kink would make one jump comparable to the slope itself.
    assert!(
        max_jump < 0.01 * max_slope,
        "jump {max_jump}, slope {max_slope}"
    );
}

#[test]
fn shorter_blend_changes_less_upstream() {
    // At 80% chord, a short blend moves the surface less than a long one.
    let af = Airfoil::naca4("2412", 150).unwrap();
    let t_at = |a: &Airfoil| a.upper_y_at(0.8).unwrap() - a.lower_y_at(0.8).unwrap();
    let base = t_at(&af);
    let short = t_at(&af.with_trailing_edge_thickness(0.02, smooth(0.3)).unwrap()) - base;
    let long = t_at(&af.with_trailing_edge_thickness(0.02, smooth(0.8)).unwrap()) - base;
    let linear = t_at(&af.with_trailing_edge_thickness(0.02, LINEAR).unwrap()) - base;
    assert!(short > 0.0 && long > short && linear > short);
}

#[test]
fn opens_closed_trailing_edge_perpendicular_to_bisector() {
    let af = Airfoil::from_file(data("sample_selig.dat")).unwrap();
    assert_eq!(af.trailing_edge_thickness(), 0.0);
    let out = af.with_trailing_edge_thickness(0.02, smooth(0.5)).unwrap();
    let c = out.coordinates();
    let n = c.len();
    assert!((out.trailing_edge_thickness() - 0.02).abs() < 1e-14);
    // Upper TE point ends up above the lower one.
    assert!(c[0][1] > c[n - 1][1]);
    // Gap direction is perpendicular to the bisector of the original TE panels.
    let o = af.coordinates();
    let unit = |a: [f64; 2], b: [f64; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        [d[0] / l, d[1] / l]
    };
    let tu = unit(o[1], o[0]);
    let tl = unit(o[n - 2], o[n - 1]);
    let bis = [tu[0] + tl[0], tu[1] + tl[1]];
    let gap = [c[0][0] - c[n - 1][0], c[0][1] - c[n - 1][1]];
    assert!((bis[0] * gap[0] + bis[1] * gap[1]).abs() < 1e-14);
}

#[test]
fn symmetric_closed_te_opens_vertically() {
    let af = Airfoil::new(
        "diamond",
        vec![
            [1.0, 0.0],
            [0.5, 0.05],
            [0.0, 0.0],
            [0.5, -0.05],
            [1.0, 0.0],
        ],
    )
    .unwrap();
    let out = af.with_trailing_edge_thickness(0.01, LINEAR).unwrap();
    let c = out.coordinates();
    assert!((c[0][0] - 1.0).abs() < 1e-15 && (c[0][1] - 0.005).abs() < 1e-15);
    assert!((c[4][0] - 1.0).abs() < 1e-15 && (c[4][1] + 0.005).abs() < 1e-15);
}

#[test]
fn rejects_bad_arguments() {
    let af = Airfoil::naca4("0012", 50).unwrap();
    let cases = [
        (-0.01, LINEAR),
        (f64::NAN, LINEAR),
        (0.01, smooth(0.0)),
        (0.01, smooth(-0.1)),
        (0.01, smooth(1.5)),
        (0.01, smooth(f64::NAN)),
    ];
    for (t, blend) in cases {
        assert!(
            matches!(
                af.with_trailing_edge_thickness(t, blend),
                Err(Error::InvalidArgument(_))
            ),
            "t = {t}, {blend:?}"
        );
    }
}
