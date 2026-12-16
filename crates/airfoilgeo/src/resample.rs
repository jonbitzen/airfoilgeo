//! Resampling (repaneling) airfoil coordinates.
//!
//! Ported from AeroSandbox's `Airfoil.repanel` (MIT License, Copyright (c)
//! 2019-2023 Peter Sharpe). Each surface is fitted with an interpolating
//! cubic spline parameterized by cumulative distance along its points:
//!
//! - upper surface, from trailing edge to leading edge: second derivative
//!   zero at the trailing edge, tangent `(0, −1)` at the leading edge;
//! - lower surface, from leading edge to trailing edge: tangent `(0, −1)` at
//!   the leading edge, second derivative zero at the trailing edge.
//!
//! The vertical leading-edge tangent makes the two surfaces join smoothly
//! at the nose. Each spline is then sampled at `n_points_per_side` points
//! spaced along its length, and the two surfaces share the leading-edge point.

use std::f64::consts::PI;

use crate::spline::{CubicSpline2, EndCondition};
use crate::{Airfoil, Error};

/// How resampled points are spaced along each surface.
/// See [`Airfoil::repanel`].
///
/// ```
/// use airfoilgeo::Spacing;
///
/// let usual = Spacing::Cosine; // dense at the nose and tail
/// let even = Spacing::Linear; // evenly spaced
/// # let _ = (usual, even);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spacing {
    /// Points bunched toward both ends of each surface (the leading and
    /// trailing edges), where curvature is highest. AeroSandbox's default,
    /// and the usual choice for analysis and for CAD splines.
    Cosine,
    /// Points evenly spaced along each surface.
    Linear,
}

impl Spacing {
    /// `n` values from `start` to `stop` inclusive, endpoints exact.
    fn values(self, start: f64, stop: f64, n: usize) -> Vec<f64> {
        let mut v: Vec<f64> = (0..n)
            .map(|i| {
                let f = i as f64 / (n - 1) as f64;
                match self {
                    Spacing::Linear => start + f * (stop - start),
                    // AeroSandbox's cosspace: mean + amp * cos(linspace(π, 0, n)).
                    Spacing::Cosine => {
                        0.5 * (start + stop) + 0.5 * (stop - start) * (PI * (1.0 - f)).cos()
                    }
                }
            })
            .collect();
        v[0] = start;
        v[n - 1] = stop;
        v
    }
}

impl Airfoil {
    /// Returns a copy of the airfoil with its points resampled: each surface
    /// is fitted with a smooth spline and given `n_points_per_side` new
    /// points (including the leading-edge point, which the surfaces share).
    /// The result has `2 * n_points_per_side - 1` points.
    ///
    /// Use it to clean up coordinates for a CAD spline or an analysis code:
    /// unevenly or sparsely spaced input becomes a consistent, smooth set of
    /// points. The trailing-edge and leading-edge points are kept exactly, so
    /// the trailing-edge thickness does not change.
    ///
    /// Same method and defaults as AeroSandbox's `Airfoil.repanel` (100
    /// points per side, cosine spacing). See the module docs for details.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, Spacing};
    ///
    /// let af = Airfoil::naca4("2412", 35)?;
    /// let fine = af.repanel(100, Spacing::Cosine)?;
    /// assert_eq!(fine.len(), 199);
    /// assert_eq!(fine.leading_edge(), af.leading_edge());
    /// assert_eq!(fine.trailing_edge_thickness(), af.trailing_edge_thickness());
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidArgument`] if `n_points_per_side` is less than 2.
    /// [`Error::InvalidGeometry`] if two consecutive points are identical
    /// (the message gives their positions; use
    /// [`Airfoil::without_duplicate_points`] first), or the leading-edge point is the
    /// first or last point so one surface is missing.
    pub fn repanel(&self, n_points_per_side: usize, spacing: Spacing) -> Result<Airfoil, Error> {
        if n_points_per_side < 2 {
            return Err(Error::InvalidArgument(format!(
                "n_points_per_side must be at least 2, got {n_points_per_side}"
            )));
        }
        let c = self.coordinates();
        let le = self.leading_edge_index();
        if le == 0 || le == c.len() - 1 {
            return Err(Error::InvalidGeometry(
                "the leading edge (smallest x) is an end point, so one surface has no points"
                    .into(),
            ));
        }
        if let Some(i) = c.windows(2).position(|w| w[0] == w[1]) {
            return Err(Error::InvalidGeometry(format!(
                "points {i} and {} are identical ({}, {}); remove repeated points first \
                 with Airfoil::without_duplicate_points",
                i + 1,
                c[i][0],
                c[i][1]
            )));
        }

        let leading_tangent = EndCondition::Slope([0.0, -1.0]);
        let upper = resample_side(
            &c[..=le],
            EndCondition::Natural,
            leading_tangent,
            n_points_per_side,
            spacing,
        );
        let lower = resample_side(
            &c[le..],
            leading_tangent,
            EndCondition::Natural,
            n_points_per_side,
            spacing,
        );

        let mut pts = upper;
        pts.extend_from_slice(&lower[1..]);
        Airfoil::new(self.name(), pts)
    }
}

/// Fits a spline through `side` by cumulative distance and samples it.
fn resample_side(
    side: &[[f64; 2]],
    start: EndCondition,
    end: EndCondition,
    n: usize,
    spacing: Spacing,
) -> Vec<[f64; 2]> {
    let mut s = Vec::with_capacity(side.len());
    let mut total = 0.0;
    s.push(0.0);
    for w in side.windows(2) {
        total += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        s.push(total);
    }
    let spline = CubicSpline2::new(s, side.to_vec(), start, end);
    let mut out: Vec<[f64; 2]> = spacing
        .values(0.0, total, n)
        .into_iter()
        .map(|t| spline.eval(t))
        .collect();
    // Keep the end points exactly.
    out[0] = side[0];
    out[n - 1] = side[side.len() - 1];
    out
}
