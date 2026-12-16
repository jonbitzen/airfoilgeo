//! Interpolating cubic splines with per-end boundary conditions.
//!
//! The spline is the unique piecewise cubic through the knots that is twice
//! continuously differentiable, with one boundary condition at each end.
//! This is the same spline as SciPy's `interpolate.CubicSpline` for the same
//! boundary conditions (the definition, not code, is shared). It is solved
//! for the second derivatives at the knots with the tridiagonal (Thomas)
//! algorithm.

/// Boundary condition at one end of a spline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EndCondition {
    /// Second derivative zero ("natural" end).
    Natural,
    /// First derivative fixed to the given value (per component).
    Slope([f64; 2]),
}

/// A cubic spline through 2D points, parameterized by a scalar `t`.
#[derive(Debug, Clone)]
pub(crate) struct CubicSpline2 {
    t: Vec<f64>,
    y: Vec<[f64; 2]>,
    /// Second derivatives at the knots.
    m: Vec<[f64; 2]>,
}

impl CubicSpline2 {
    /// Builds the spline. `t` must be strictly increasing and the same
    /// length as `y`, with at least 2 knots; the caller checks this.
    pub(crate) fn new(
        t: Vec<f64>,
        y: Vec<[f64; 2]>,
        start: EndCondition,
        end: EndCondition,
    ) -> Self {
        let n = t.len();
        debug_assert!(n >= 2 && y.len() == n);
        let h: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
        debug_assert!(h.iter().all(|&h| h > 0.0));

        // Tridiagonal system a[i] m[i-1] + b[i] m[i] + c[i] m[i+1] = d[i].
        let mut a = vec![0.0; n];
        let mut b = vec![0.0; n];
        let mut c = vec![0.0; n];
        let mut d = vec![[0.0; 2]; n];
        let slope = |i: usize, k: usize| (y[i + 1][k] - y[i][k]) / h[i];

        match start {
            EndCondition::Natural => b[0] = 1.0,
            EndCondition::Slope(s) => {
                b[0] = 2.0 * h[0];
                c[0] = h[0];
                for k in 0..2 {
                    d[0][k] = 6.0 * (slope(0, k) - s[k]);
                }
            }
        }
        for i in 1..n - 1 {
            a[i] = h[i - 1];
            b[i] = 2.0 * (h[i - 1] + h[i]);
            c[i] = h[i];
            for (k, dk) in d[i].iter_mut().enumerate() {
                *dk = 6.0 * (slope(i, k) - slope(i - 1, k));
            }
        }
        match end {
            EndCondition::Natural => b[n - 1] = 1.0,
            EndCondition::Slope(s) => {
                a[n - 1] = h[n - 2];
                b[n - 1] = 2.0 * h[n - 2];
                for k in 0..2 {
                    d[n - 1][k] = 6.0 * (s[k] - slope(n - 2, k));
                }
            }
        }

        // Thomas algorithm: forward sweep, then back substitution.
        for i in 1..n {
            let w = a[i] / b[i - 1];
            b[i] -= w * c[i - 1];
            for k in 0..2 {
                d[i][k] -= w * d[i - 1][k];
            }
        }
        let mut m = vec![[0.0; 2]; n];
        for k in 0..2 {
            m[n - 1][k] = d[n - 1][k] / b[n - 1];
        }
        for i in (0..n - 1).rev() {
            for k in 0..2 {
                m[i][k] = (d[i][k] - c[i] * m[i + 1][k]) / b[i];
            }
        }
        Self { t, y, m }
    }

    /// Index of the segment containing `t` (clamped to the knot range).
    fn segment(&self, t: f64) -> usize {
        let n = self.t.len();
        match self.t.partition_point(|&k| k <= t) {
            0 => 0,
            i if i >= n => n - 2,
            i => i - 1,
        }
    }

    /// Value at `t`.
    pub(crate) fn eval(&self, t: f64) -> [f64; 2] {
        let i = self.segment(t);
        let h = self.t[i + 1] - self.t[i];
        let a = (self.t[i + 1] - t) / h;
        let b = (t - self.t[i]) / h;
        let mut out = [0.0; 2];
        for (k, o) in out.iter_mut().enumerate() {
            *o = a * self.y[i][k]
                + b * self.y[i + 1][k]
                + ((a * a * a - a) * self.m[i][k] + (b * b * b - b) * self.m[i + 1][k]) * h * h
                    / 6.0;
        }
        out
    }

    /// First derivative at `t`.
    #[cfg(test)]
    pub(crate) fn deriv(&self, t: f64) -> [f64; 2] {
        let i = self.segment(t);
        let h = self.t[i + 1] - self.t[i];
        let a = (self.t[i + 1] - t) / h;
        let b = (t - self.t[i]) / h;
        let mut out = [0.0; 2];
        for (k, o) in out.iter_mut().enumerate() {
            *o = (self.y[i + 1][k] - self.y[i][k]) / h
                + (-(3.0 * a * a - 1.0) * self.m[i][k] + (3.0 * b * b - 1.0) * self.m[i + 1][k])
                    * h
                    / 6.0;
        }
        out
    }

    /// Second derivative at `t`.
    #[cfg(test)]
    pub(crate) fn second_deriv(&self, t: f64) -> [f64; 2] {
        let i = self.segment(t);
        let h = self.t[i + 1] - self.t[i];
        let a = (self.t[i + 1] - t) / h;
        let b = (t - self.t[i]) / h;
        [
            a * self.m[i][0] + b * self.m[i + 1][0],
            a * self.m[i][1] + b * self.m[i + 1][1],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn interpolates_knots() {
        let t = vec![0.0, 0.3, 0.5, 1.2, 2.0];
        let y = vec![[0.0, 1.0], [1.0, -2.0], [0.5, 0.5], [2.0, 3.0], [-1.0, 0.0]];
        let s = CubicSpline2::new(
            t.clone(),
            y.clone(),
            EndCondition::Natural,
            EndCondition::Slope([1.0, -1.0]),
        );
        for (ti, yi) in t.iter().zip(&y) {
            let p = s.eval(*ti);
            assert!(close(p[0], yi[0], 1e-14) && close(p[1], yi[1], 1e-14));
        }
    }

    #[test]
    fn meets_boundary_conditions() {
        let t = vec![0.0, 0.4, 0.9, 1.5];
        let y = vec![[1.0, 0.0], [0.6, 0.1], [0.2, 0.08], [0.0, 0.0]];
        let s = CubicSpline2::new(
            t,
            y,
            EndCondition::Natural,
            EndCondition::Slope([0.0, -1.0]),
        );
        let m0 = s.second_deriv(0.0);
        assert!(close(m0[0], 0.0, 1e-14) && close(m0[1], 0.0, 1e-14));
        let d1 = s.deriv(1.5);
        assert!(close(d1[0], 0.0, 1e-13) && close(d1[1], -1.0, 1e-13));
    }

    #[test]
    fn reproduces_matching_cubic_exactly() {
        // p(t) = t^3 - 3t + 2 (x) and -2t^3 + 0.5t (y) both have p''(0) = 0.
        // A natural-start, slope-end spline through samples of p, given p'(end),
        // must reproduce p exactly everywhere.
        let p = |t: f64| [t * t * t - 3.0 * t + 2.0, -2.0 * t * t * t + 0.5 * t];
        let dp = |t: f64| [3.0 * t * t - 3.0, -6.0 * t * t + 0.5];
        let t: Vec<f64> = vec![0.0, 0.1, 0.35, 0.6, 0.62, 1.0, 1.7];
        let y: Vec<[f64; 2]> = t.iter().map(|&t| p(t)).collect();
        let s = CubicSpline2::new(t, y, EndCondition::Natural, EndCondition::Slope(dp(1.7)));
        for i in 0..=170 {
            let x = i as f64 / 100.0;
            let (q, r) = (s.eval(x), p(x));
            assert!(
                close(q[0], r[0], 1e-12) && close(q[1], r[1], 1e-12),
                "t = {x}"
            );
        }
    }

    #[test]
    fn slope_start_natural_end_reproduces_cubic() {
        // p''(2) = 0 for p(t) = (t-2)^3 + t: natural end at t = 2.
        let p = |t: f64| [(t - 2.0).powi(3) + t, 3.0 * t];
        let dp = |t: f64| [3.0 * (t - 2.0).powi(2) + 1.0, 3.0];
        let t: Vec<f64> = vec![0.0, 0.5, 0.7, 1.4, 2.0];
        let y: Vec<[f64; 2]> = t.iter().map(|&t| p(t)).collect();
        let s = CubicSpline2::new(t, y, EndCondition::Slope(dp(0.0)), EndCondition::Natural);
        for i in 0..=200 {
            let x = i as f64 / 100.0;
            let (q, r) = (s.eval(x), p(x));
            assert!(
                close(q[0], r[0], 1e-12) && close(q[1], r[1], 1e-12),
                "t = {x}"
            );
        }
    }

    #[test]
    fn two_knots() {
        let s = CubicSpline2::new(
            vec![0.0, 1.0],
            vec![[0.0, 0.0], [1.0, 1.0]],
            EndCondition::Natural,
            EndCondition::Natural,
        );
        let p = s.eval(0.25);
        assert!(close(p[0], 0.25, 1e-15) && close(p[1], 0.25, 1e-15));
    }
}
