//! Setting the trailing-edge thickness.
//!
//! The gap change is split equally between the upper and lower surfaces and
//! applied along the existing gap direction, with each point's share set by a
//! weight `w(x̂)` of its chordwise position `x̂ = (x − x_LE) / (x_TE − x_LE)`.
//! The weight is 0 at the leading edge and 1 at the trailing edge. Two weights
//! are offered, chosen with [`TrailingEdgeBlend`]:
//!
//! - [`TrailingEdgeBlend::Linear`]: `w = x̂`, a thin wedge added over the whole
//!   chord. This is AeroSandbox's `Airfoil.set_TE_thickness` (MIT License,
//!   Copyright (c) 2019-2023 Peter Sharpe), ported from its source.
//! - [`TrailingEdgeBlend::Smooth`]: the change is confined to the last
//!   fraction `d` of the chord. With `ξ = (x̂ − (1 − d)) / d` clamped to
//!   0..=1, the weight is the quintic "smootherstep"
//!   `w = 6ξ⁵ − 15ξ⁴ + 10ξ³`. The weight and its first and second
//!   derivatives are zero where the blend starts, so the modified surface
//!   meets the untouched one with continuous slope and curvature: no kink or
//!   curvature jump that would show in a CAD spline or on a sanded part.
//!   Ahead of the blend region the airfoil is exactly unchanged. At the
//!   trailing edge the weight's slope is also zero, so the surfaces are
//!   shifted parallel there and the trailing-edge angle is preserved.
//!   This blend function is original to airfoilgeo. The idea of limiting the
//!   change to a blending distance follows the TGAP command documented in
//!   the XFOIL user guide (Mark Drela); no XFOIL code was used.
//!
//! In both cases:
//!
//! - The weights are normalized so each trailing-edge point moves by exactly
//!   half the gap change, so the new gap equals the requested thickness to
//!   rounding error.
//! - When the existing trailing edge is closed (no gap to take a direction
//!   from), it opens perpendicular to the bisector of the two trailing-edge
//!   panels. For a symmetric airfoil this is vertical, as in AeroSandbox.

use crate::{Airfoil, Error};

/// How a trailing-edge thickness change is blended into the airfoil.
/// See [`Airfoil::with_trailing_edge_thickness`].
///
/// ```
/// use airfoilgeo::TrailingEdgeBlend;
///
/// // A wedge over the whole chord, exactly as AeroSandbox does it.
/// let whole_chord = TrailingEdgeBlend::Linear;
/// // A smooth change over the last 20% of the chord only.
/// let aft_only = TrailingEdgeBlend::Smooth { distance: 0.2 };
/// # let _ = (whole_chord, aft_only);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrailingEdgeBlend {
    /// A thin wedge over the whole chord: each point moves in proportion to
    /// its chordwise position. Identical to AeroSandbox's `set_TE_thickness`.
    Linear,
    /// A smooth change confined to the last `distance` of the chord
    /// (a fraction, greater than 0 and at most 1). The blend meets the
    /// untouched surface with continuous slope and curvature, and everything
    /// ahead of it is left exactly as it was.
    Smooth {
        /// Length of the blend region as a fraction of chord, in (0, 1].
        distance: f64,
    },
}

impl TrailingEdgeBlend {
    /// Weight at chordwise position `xh` (0 at the LE, 1 at the TE).
    fn weight(self, xh: f64) -> f64 {
        match self {
            TrailingEdgeBlend::Linear => xh,
            TrailingEdgeBlend::Smooth { distance } => {
                let t = ((xh - (1.0 - distance)) / distance).clamp(0.0, 1.0);
                t * t * t * (t * (6.0 * t - 15.0) + 10.0)
            }
        }
    }
}

impl Airfoil {
    /// Returns a copy of the airfoil with the given trailing-edge thickness,
    /// blending the change into the surfaces ahead of the trailing edge.
    ///
    /// - `thickness`: the new gap between the two trailing-edge points, in the
    ///   same units as the coordinates (a fraction of chord for the usual
    ///   unit-chord files). Must be ≥ 0. Zero closes the trailing edge.
    /// - `blend`: how the change is spread over the airfoil; see
    ///   [`TrailingEdgeBlend`]. For a model you will build, a
    ///   [`Smooth`](TrailingEdgeBlend::Smooth) blend over the last 10–30% of
    ///   chord keeps the front of the airfoil exactly as designed.
    ///
    /// Each surface moves by half the gap change, along the existing gap
    /// direction. The leading-edge point never moves, and the point count
    /// and order are unchanged. See the module docs for the full method and
    /// its sources.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, TrailingEdgeBlend};
    ///
    /// let af = Airfoil::naca4("2412", 100)?;
    /// // 1% chord trailing edge, blended over the last 20% of the chord.
    /// let thick = af.with_trailing_edge_thickness(0.01, TrailingEdgeBlend::Smooth { distance: 0.2 })?;
    /// assert!((thick.trailing_edge_thickness() - 0.01).abs() < 1e-12);
    /// assert_eq!(thick.leading_edge(), af.leading_edge());
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidArgument`] if `thickness` is negative or not finite,
    /// or a smooth blend's `distance` is not in (0, 1].
    /// [`Error::InvalidGeometry`] if the trailing edge is not aft of the
    /// leading edge (for example, a single open curve rather than an airfoil).
    pub fn with_trailing_edge_thickness(
        &self,
        thickness: f64,
        blend: TrailingEdgeBlend,
    ) -> Result<Airfoil, Error> {
        if !thickness.is_finite() || thickness < 0.0 {
            return Err(Error::InvalidArgument(format!(
                "trailing-edge thickness must be a finite number ≥ 0, got {thickness}"
            )));
        }
        if let TrailingEdgeBlend::Smooth { distance } = blend {
            if !(distance > 0.0 && distance <= 1.0) {
                return Err(Error::InvalidArgument(format!(
                    "smooth blend distance must be greater than 0 and at most 1 \
                     (fraction of chord), got {distance}"
                )));
            }
        }

        let c = self.coordinates();
        let n = c.len();
        let first = c[0];
        let last = c[n - 1];
        let le = self.leading_edge_index();
        let le_x = c[le][0];
        let te_x = 0.5 * (first[0] + last[0]);
        let span = te_x - le_x;
        if span <= 0.0 || le == 0 || le == n - 1 {
            return Err(Error::InvalidGeometry(
                "trailing edge must be aft of the leading edge, with points on both surfaces"
                    .into(),
            ));
        }

        // Direction in which the upper trailing-edge point moves to open the gap.
        let gap = [first[0] - last[0], first[1] - last[1]];
        let current = gap[0].hypot(gap[1]);
        let dir = if current > 1e-12 * span {
            [gap[0] / current, gap[1] / current]
        } else {
            closed_te_opening_direction(c)
        };
        let half_change = 0.5 * (thickness - current);

        let weight = |x: f64| blend.weight((x - le_x) / span);
        // Normalize so each TE point moves exactly half the gap change.
        let w_upper_te = weight(first[0]);
        let w_lower_te = weight(last[0]);
        if w_upper_te <= 0.0 || w_lower_te <= 0.0 {
            return Err(Error::InvalidGeometry(
                "trailing-edge points lie outside the blend region".into(),
            ));
        }

        let mut out = c.to_vec();
        for (i, p) in out.iter_mut().enumerate() {
            if i < le {
                let w = weight(p[0]) / w_upper_te;
                *p = add(*p, half_change * w, dir);
            } else if i > le {
                let w = weight(p[0]) / w_lower_te;
                *p = add(*p, -half_change * w, dir);
            }
        }
        if thickness == 0.0 {
            out[n - 1] = out[0];
        }
        Airfoil::new(self.name(), out)
    }
}

fn add(p: [f64; 2], s: f64, d: [f64; 2]) -> [f64; 2] {
    [p[0] + s * d[0], p[1] + s * d[1]]
}

/// For a closed trailing edge: the unit normal to the bisector of the two
/// trailing-edge panels, pointing toward the upper surface.
fn closed_te_opening_direction(c: &[[f64; 2]]) -> [f64; 2] {
    let n = c.len();
    let unit = |a: [f64; 2], b: [f64; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        if l > 0.0 {
            [d[0] / l, d[1] / l]
        } else {
            [0.0, 0.0]
        }
    };
    // Both tangents point aft, toward the trailing edge.
    let tu = unit(c[1], c[0]);
    let tl = unit(c[n - 2], c[n - 1]);
    let b = [tu[0] + tl[0], tu[1] + tl[1]];
    let l = b[0].hypot(b[1]);
    if l > 1e-12 {
        // Rotate the bisector 90° counterclockwise: aft-pointing → upward.
        [-b[1] / l, b[0] / l]
    } else {
        [0.0, 1.0]
    }
}
