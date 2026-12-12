use airfoilgeo::Airfoil;

#[test]
fn naca0012_shape() {
    let af = Airfoil::naca4("0012", 200).unwrap();
    assert_eq!(af.name(), "NACA 0012");
    assert_eq!(af.len(), 399);
    assert_eq!(af.leading_edge(), (0.0, 0.0));
    // Max thickness 12% of chord, at about 30% chord.
    assert!(
        (af.max_thickness() - 0.12).abs() < 1e-3,
        "{}",
        af.max_thickness()
    );
    // Symmetric: upper and lower mirror each other.
    let up = af.upper_surface();
    let lo = af.lower_surface();
    for (u, l) in up.iter().zip(&lo) {
        assert!((u[0] - l[0]).abs() < 1e-12 && (u[1] + l[1]).abs() < 1e-12);
    }
    // Open TE with the -0.1015 coefficient: 2 * 5 * 0.12 * 0.0021 = 0.00252.
    assert!((af.trailing_edge_thickness() - 0.00252).abs() < 1e-9);
}

#[test]
fn naca2412_is_cambered() {
    let af = Airfoil::naca4("NACA 2412", 100).unwrap();
    let up = af.upper_y_at(0.4).unwrap();
    let lo = af.lower_y_at(0.4).unwrap();
    // Mean line at x = 0.4 is the max camber, 0.02.
    assert!(((up + lo) / 2.0 - 0.02).abs() < 2e-3);
    assert!(af.upper_y_at(1.5).is_none());
}

#[test]
fn naca_rejects_bad_input() {
    assert!(Airfoil::naca4("241", 100).is_err());
    assert!(Airfoil::naca4("24a2", 100).is_err());
    assert!(Airfoil::naca4("2400", 100).is_err());
    assert!(Airfoil::naca4("2412", 2).is_err());
}
