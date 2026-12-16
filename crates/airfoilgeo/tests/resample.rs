use airfoilgeo::{Airfoil, Error, Spacing};

/// NACA 0012 half-thickness (original −0.1015 coefficient).
fn naca0012_yt(x: f64) -> f64 {
    0.6 * (0.2969 * x.sqrt() - 0.1260 * x - 0.3516 * x * x + 0.2843 * x.powi(3)
        - 0.1015 * x.powi(4))
}

fn arc_steps(pts: &[[f64; 2]]) -> Vec<f64> {
    pts.windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .collect()
}

#[test]
fn point_count_and_fixed_points() {
    let af = Airfoil::naca4("2412", 37).unwrap();
    for spacing in [Spacing::Cosine, Spacing::Linear] {
        let out = af.repanel(80, spacing).unwrap();
        assert_eq!(out.len(), 159);
        assert_eq!(out.name(), af.name());
        assert_eq!(out.leading_edge(), af.leading_edge());
        assert_eq!(out.leading_edge_index(), 79);
        assert_eq!(out.coordinates()[0], af.coordinates()[0]);
        assert_eq!(out.coordinates()[158], af.coordinates()[af.len() - 1]);
        assert_eq!(out.trailing_edge_thickness(), af.trailing_edge_thickness());
    }
}

#[test]
fn stays_on_the_true_shape() {
    // Resample a coarse NACA 0012 (40 points per side) to 200 per side; every
    // new point must lie close to the exact NACA 0012 surface.
    let coarse = Airfoil::naca4("0012", 40).unwrap();
    let fine = coarse.repanel(200, Spacing::Cosine).unwrap();
    let mut worst: f64 = 0.0;
    for p in fine.coordinates() {
        let x = p[0].clamp(0.0, 1.0);
        let err = (p[1].abs() - naca0012_yt(x)).abs();
        worst = worst.max(err);
    }
    assert!(worst < 2e-4, "worst deviation {worst} chord");
}

#[test]
fn cosine_bunches_points_at_the_ends() {
    let out = Airfoil::naca4("0012", 60)
        .unwrap()
        .repanel(50, Spacing::Cosine)
        .unwrap();
    let upper = out.upper_surface();
    let steps = arc_steps(&upper);
    let mid = steps[steps.len() / 2];
    assert!(steps[0] < 0.1 * mid && steps[steps.len() - 1] < 0.1 * mid);
}

#[test]
fn linear_spaces_points_evenly() {
    // Points are evenly spaced along the spline; straight-line distances
    // between them are slightly shorter where the surface curves sharply
    // (the nose), so allow 5%.
    let out = Airfoil::naca4("0012", 60)
        .unwrap()
        .repanel(50, Spacing::Linear)
        .unwrap();
    let steps = arc_steps(&out.upper_surface());
    let mean = steps.iter().sum::<f64>() / steps.len() as f64;
    for s in steps {
        assert!((s - mean).abs() < 0.05 * mean, "step {s}, mean {mean}");
    }
}

#[test]
fn repaneling_twice_keeps_the_shape() {
    // Points slide along the curve when resampled again, so compare the
    // surfaces themselves at fixed x, not point by point.
    let af = Airfoil::naca4("4415", 120).unwrap();
    // Many points, so linear interpolation between them (used by
    // upper_y_at) adds negligible error to the comparison.
    let once = af.repanel(600, Spacing::Cosine).unwrap();
    let twice = once.repanel(600, Spacing::Cosine).unwrap();
    let mut worst: f64 = 0.0;
    for i in 1..100 {
        let x = i as f64 / 100.0;
        worst = worst
            .max((once.upper_y_at(x).unwrap() - twice.upper_y_at(x).unwrap()).abs())
            .max((once.lower_y_at(x).unwrap() - twice.lower_y_at(x).unwrap()).abs());
    }
    assert!(worst < 2e-6, "worst {worst}");
}

#[test]
fn nose_is_smooth() {
    // At the leading edge the surface turns smoothly from upper to lower:
    // the panels either side of the nose are nearly in line.
    let out = Airfoil::naca4("0012", 50)
        .unwrap()
        .repanel(150, Spacing::Cosine)
        .unwrap();
    let c = out.coordinates();
    let le = out.leading_edge_index();
    let a = [c[le][0] - c[le - 1][0], c[le][1] - c[le - 1][1]];
    let b = [c[le + 1][0] - c[le][0], c[le + 1][1] - c[le][1]];
    let cos = (a[0] * b[0] + a[1] * b[1]) / (a[0].hypot(a[1]) * b[0].hypot(b[1]));
    let angle = cos.clamp(-1.0, 1.0).acos().to_degrees();
    assert!(angle < 5.0, "turn at nose {angle}°");
}

#[test]
fn rejects_duplicate_points() {
    let af = Airfoil::new(
        "dup",
        vec![
            [1.0, 0.0],
            [0.5, 0.05],
            [0.5, 0.05],
            [0.0, 0.0],
            [0.5, -0.05],
            [1.0, 0.0],
        ],
    )
    .unwrap();
    match af.repanel(20, Spacing::Cosine) {
        Err(Error::InvalidGeometry(m)) => assert!(m.contains("points 1 and 2"), "{m}"),
        other => panic!("expected InvalidGeometry, got {other:?}"),
    }
}

#[test]
fn rejects_too_few_points() {
    let af = Airfoil::naca4("0012", 20).unwrap();
    assert!(matches!(
        af.repanel(1, Spacing::Cosine),
        Err(Error::InvalidArgument(_))
    ));
}
