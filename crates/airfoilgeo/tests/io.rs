use std::path::PathBuf;

use airfoilgeo::{Airfoil, Error, FileFormat};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

fn assert_close(a: &[[f64; 2]], b: &[[f64; 2]], tol: f64) {
    assert_eq!(a.len(), b.len(), "point counts differ");
    for (i, (p, q)) in a.iter().zip(b).enumerate() {
        assert!(
            (p[0] - q[0]).abs() <= tol && (p[1] - q[1]).abs() <= tol,
            "point {i} differs: {p:?} vs {q:?}"
        );
    }
}

#[test]
fn loads_selig() {
    let af = Airfoil::from_file(data("sample_selig.dat")).unwrap();
    assert_eq!(af.name(), "SAMPLE TEST AIRFOIL");
    assert_eq!(af.len(), 9);
    assert_eq!(af.coordinates()[0], [1.0, 0.0]);
    assert_eq!(af.leading_edge(), (0.0, 0.0));
    assert_eq!(af.leading_edge_index(), 4);
}

#[test]
fn lednicer_matches_selig() {
    let s = Airfoil::from_file(data("sample_selig.dat")).unwrap();
    let l = Airfoil::from_file(data("sample_lednicer.dat")).unwrap();
    assert_eq!(s, l);
}

#[test]
fn detects_format() {
    let text = std::fs::read_to_string(data("sample_lednicer.dat")).unwrap();
    let (_, fmt) = Airfoil::parse_with_format(&text).unwrap();
    assert_eq!(fmt, FileFormat::Lednicer);
    let text = std::fs::read_to_string(data("sample_selig.dat")).unwrap();
    let (_, fmt) = Airfoil::parse_with_format(&text).unwrap();
    assert_eq!(fmt, FileFormat::Selig);
}

#[test]
fn handles_crlf_tabs_and_no_trailing_newline() {
    let af = Airfoil::from_file(data("crlf_tabs.dat")).unwrap();
    assert_eq!(af.name(), "NACA 0012 (tabs, CRLF, no trailing newline)");
    assert_eq!(af.len(), 5);
    assert!((af.trailing_edge_thickness() - 0.00252).abs() < 1e-12);
}

#[test]
fn unnamed_file_uses_file_stem() {
    let af = Airfoil::from_file(data("unnamed.dat")).unwrap();
    assert_eq!(af.name(), "unnamed");
    assert_eq!(af.len(), 5);
}

#[test]
fn latin1_name_does_not_fail() {
    let af = Airfoil::from_file(data("latin1.dat")).unwrap();
    assert!(af.name().starts_with("Profil d"));
    assert_eq!(af.len(), 5);
}

#[test]
fn round_trips_both_formats() {
    let af = Airfoil::naca4("2412", 50).unwrap();
    for fmt in [FileFormat::Selig, FileFormat::Lednicer] {
        let text = af.to_string_as(fmt);
        let (back, detected) = Airfoil::parse_with_format(&text).unwrap();
        assert_eq!(detected, fmt);
        assert_eq!(back.name(), af.name());
        assert_close(back.coordinates(), af.coordinates(), 1e-6);
    }
}

#[test]
fn round_trips_through_files() {
    let dir = std::env::temp_dir().join(format!("airfoilgeo-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = Airfoil::from_file(data("sample_selig.dat")).unwrap();
    for (fmt, file) in [
        (FileFormat::Selig, "s.dat"),
        (FileFormat::Lednicer, "l.dat"),
    ] {
        let path = dir.join(file);
        src.to_file(&path, fmt).unwrap();
        assert_eq!(Airfoil::from_file(&path).unwrap(), src);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn write_with_precision() {
    let af = Airfoil::from_file(data("sample_selig.dat")).unwrap();
    let mut buf = Vec::new();
    af.write_with_precision(&mut buf, FileFormat::Selig, 3)
        .unwrap();
    let text = String::from_utf8(buf).unwrap();
    assert_eq!(text.lines().nth(1).unwrap(), "  1.000   0.000");
}

#[test]
fn rejects_bad_lednicer_count() {
    let text = "bad\n5. 4.\n0 0\n0.5 0.1\n1 0\n0 0\n0.5 -0.1\n1 0\n";
    assert!(matches!(
        Airfoil::parse(text),
        Err(Error::Parse { line: 2, .. })
    ));
}

#[test]
fn rejects_garbage_after_data() {
    let text = "name\n1 0\n0 0\nnot a number\n1 0\n";
    assert!(matches!(
        Airfoil::parse(text),
        Err(Error::Parse { line: 4, .. })
    ));
}

#[test]
fn rejects_empty_and_tiny() {
    assert!(matches!(Airfoil::parse(""), Err(Error::Parse { .. })));
    assert!(matches!(
        Airfoil::parse("name\n1 0\n0 0\n"),
        Err(Error::InvalidGeometry(_))
    ));
    assert!(matches!(
        Airfoil::parse("name\n1 0\nNaN 0\n1 0\n"),
        Err(Error::InvalidGeometry(_))
    ));
}

#[test]
fn missing_file_is_io_error() {
    assert!(matches!(
        Airfoil::from_file(data("nope.dat")),
        Err(Error::Io(_))
    ));
}

#[test]
fn skips_comments_before_coordinates() {
    let text = "S9104\n# Airfoil by Michael Selig / CC BY 4.0\n1 0\n0 0\n1 -0.01\n";
    let af = Airfoil::parse(text).unwrap();
    assert_eq!(af.name(), "S9104");
    assert_eq!(af.len(), 3);
}

#[test]
fn rejects_multi_element_files() {
    let text = "# Slat\n1 0\n0 0\n1 -0.01\n# Main Element\n1 0\n0 0\n1 -0.01\n";
    assert!(matches!(
        Airfoil::parse(text),
        Err(Error::Parse { line: 5, .. })
    ));
}
