//! NACA 4-digit airfoil generation.
//!
//! Ported from AeroSandbox's `get_NACA_coordinates`
//! (aerosandbox/geometry/airfoil/airfoil_families.py), MIT License,
//! Copyright (c) 2020 Peter Sharpe.

use std::f64::consts::PI;

use crate::{Airfoil, Error};

impl Airfoil {
    /// Generates a NACA 4-digit airfoil, e.g. `"2412"`, `"naca2412"` or
    /// `"NACA 0012"`, with `n_points_per_side` cosine-spaced points per
    /// surface (AeroSandbox's default is 200).
    ///
    /// Uses the original thickness coefficient (−0.1015), so the trailing
    /// edge is slightly open, as in AeroSandbox.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::naca4("NACA 2412", 100)?;
    /// assert_eq!(af.name(), "NACA 2412");
    /// assert_eq!(af.len(), 199); // 100 per side, sharing the leading-edge point
    /// assert!((af.max_thickness() - 0.12).abs() < 2e-3);
    /// assert!(Airfoil::naca4("23012", 100).is_err()); // only 4-digit sections
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn naca4(designation: &str, n_points_per_side: usize) -> Result<Self, Error> {
        let digits: String = designation
            .trim()
            .trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .trim()
            .to_string();
        if digits.len() != 4 || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(Error::InvalidArgument(format!(
                "{designation:?} is not a NACA 4-digit designation"
            )));
        }
        if n_points_per_side < 3 {
            return Err(Error::InvalidArgument(
                "n_points_per_side must be at least 3".into(),
            ));
        }
        let d: Vec<f64> = digits
            .chars()
            .map(|c| c.to_digit(10).unwrap() as f64)
            .collect();
        let m = d[0] / 100.0; // max camber
        let mut p = d[1] / 10.0; // location of max camber
        let t = (d[2] * 10.0 + d[3]) / 100.0; // thickness
        if t == 0.0 {
            return Err(Error::InvalidArgument("thickness must be nonzero".into()));
        }
        if p == 0.0 {
            p = 0.5; // avoid division by zero for symmetric sections, as AeroSandbox does
        }

        let n = n_points_per_side;
        let mut upper = Vec::with_capacity(n);
        let mut lower = Vec::with_capacity(n);
        for i in 0..n {
            // Cosine spacing from 0 to 1.
            let x = 0.5 * (1.0 - (PI * i as f64 / (n - 1) as f64).cos());
            let yt = 5.0
                * t
                * (0.2969 * x.sqrt() - 0.1260 * x - 0.3516 * x.powi(2) + 0.2843 * x.powi(3)
                    - 0.1015 * x.powi(4));
            let (yc, dyc) = if x <= p {
                (
                    m / (p * p) * (2.0 * p * x - x * x),
                    2.0 * m / (p * p) * (p - x),
                )
            } else {
                (
                    m / ((1.0 - p) * (1.0 - p)) * ((1.0 - 2.0 * p) + 2.0 * p * x - x * x),
                    2.0 * m / ((1.0 - p) * (1.0 - p)) * (p - x),
                )
            };
            let theta = dyc.atan();
            upper.push([x - yt * theta.sin(), yc + yt * theta.cos()]);
            lower.push([x + yt * theta.sin(), yc - yt * theta.cos()]);
        }

        // Selig order: upper TE → LE, then lower without the repeated LE point.
        let mut pts: Vec<[f64; 2]> = upper.into_iter().rev().collect();
        pts.extend(lower.into_iter().skip(1));
        Airfoil::new(format!("NACA {digits}"), pts)
    }
}
