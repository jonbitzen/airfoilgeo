use crate::Error;

/// A 2D airfoil described by a closed (or nearly closed) loop of points.
///
/// Points are stored in Selig order: trailing edge → upper surface → leading
/// edge → lower surface → trailing edge. See the crate docs.
///
/// ```
/// use airfoilgeo::{Airfoil, FileFormat, Spacing, TrailingEdgeBlend};
///
/// // Generate (or load) an airfoil, modify it, resample it, and save it.
/// let af = Airfoil::naca4("2412", 60)?;
/// let for_building = af
///     .with_trailing_edge_thickness(0.0025, TrailingEdgeBlend::Smooth { distance: 0.2 })?
///     .repanel(100, Spacing::Cosine)?;
/// let text = for_building.to_string_as(FileFormat::Selig);
/// assert!(text.starts_with("NACA 2412"));
/// # Ok::<(), airfoilgeo::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Airfoil {
    name: String,
    coordinates: Vec<[f64; 2]>,
}

impl Airfoil {
    /// Creates an airfoil from a name and Selig-ordered coordinates.
    ///
    /// Fails if there are fewer than 3 points or any value is not finite.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new("wedge", vec![[1.0, 0.0], [0.0, 0.0], [1.0, -0.1]])?;
    /// assert_eq!(af.len(), 3);
    /// assert!(Airfoil::new("too small", vec![[1.0, 0.0], [0.0, 0.0]]).is_err());
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn new(name: impl Into<String>, coordinates: Vec<[f64; 2]>) -> Result<Self, Error> {
        if coordinates.len() < 3 {
            return Err(Error::InvalidGeometry(format!(
                "need at least 3 points, got {}",
                coordinates.len()
            )));
        }
        if let Some(i) = coordinates
            .iter()
            .position(|p| !p[0].is_finite() || !p[1].is_finite())
        {
            return Err(Error::InvalidGeometry(format!(
                "point {i} is not finite: ({}, {})",
                coordinates[i][0], coordinates[i][1]
            )));
        }
        Ok(Self {
            name: name.into(),
            coordinates,
        })
    }

    /// The airfoil's name (the first line of its file, if it had one).
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.name(), "diamond");
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Renames the airfoil.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let mut af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// af.set_name("diamond, renamed");
    /// assert_eq!(af.name(), "diamond, renamed");
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// All points, in Selig order.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.coordinates()[0], [1.0, 0.0]); // upper trailing edge
    /// assert_eq!(af.coordinates()[2], [0.0, 0.0]); // leading edge
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn coordinates(&self) -> &[[f64; 2]] {
        &self.coordinates
    }

    /// Number of points.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.len(), 5);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn len(&self) -> usize {
        self.coordinates.len()
    }

    /// Always false: an `Airfoil` has at least 3 points.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert!(!af.is_empty());
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn is_empty(&self) -> bool {
        self.coordinates.is_empty()
    }

    /// The x values, in Selig order.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.x(), vec![1.0, 0.5, 0.0, 0.5, 1.0]);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn x(&self) -> Vec<f64> {
        self.coordinates.iter().map(|p| p[0]).collect()
    }

    /// The y values, in Selig order.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.y(), vec![0.0, 0.05, 0.0, -0.05, 0.0]);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn y(&self) -> Vec<f64> {
        self.coordinates.iter().map(|p| p[1]).collect()
    }

    /// Index of the leading-edge point: the point with the smallest x.
    ///
    /// Same definition as AeroSandbox's `Airfoil.LE_index()`.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.leading_edge_index(), 2);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn leading_edge_index(&self) -> usize {
        let mut best = 0;
        for (i, p) in self.coordinates.iter().enumerate() {
            if p[0] < self.coordinates[best][0] {
                best = i;
            }
        }
        best
    }

    /// The leading-edge point as `(x, y)`.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.leading_edge(), (0.0, 0.0));
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn leading_edge(&self) -> (f64, f64) {
        let p = self.coordinates[self.leading_edge_index()];
        (p[0], p[1])
    }

    /// Upper surface points, ordered from leading edge to trailing edge.
    /// Includes the leading-edge point.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.upper_surface(), vec![[0.0, 0.0], [0.5, 0.05], [1.0, 0.0]]);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn upper_surface(&self) -> Vec<[f64; 2]> {
        let le = self.leading_edge_index();
        self.coordinates[..=le].iter().rev().copied().collect()
    }

    /// Lower surface points, ordered from leading edge to trailing edge.
    /// Includes the leading-edge point.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.lower_surface(), vec![[0.0, 0.0], [0.5, -0.05], [1.0, 0.0]]);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn lower_surface(&self) -> Vec<[f64; 2]> {
        let le = self.leading_edge_index();
        self.coordinates[le..].to_vec()
    }

    /// Returns a copy with consecutive repeated points removed (each run of
    /// identical points becomes one point). The first and last points are
    /// kept even if they are equal, as they are for a closed trailing edge.
    ///
    /// Some database files repeat a point, often the leading edge, which
    /// stops [`Airfoil::repanel`] from fitting a spline. Apply this first.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "repeated nose",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// let clean = af.without_duplicate_points()?;
    /// assert_eq!(clean.len(), 5);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidGeometry`] if fewer than 3 points remain.
    pub fn without_duplicate_points(&self) -> Result<Airfoil, Error> {
        let mut pts: Vec<[f64; 2]> = Vec::with_capacity(self.coordinates.len());
        for p in &self.coordinates {
            if pts.last() != Some(p) {
                pts.push(*p);
            }
        }
        Airfoil::new(self.name.clone(), pts)
    }

    /// Distance between the first and last points (the trailing-edge gap).
    /// Zero for an airfoil with a sharp, closed trailing edge.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let sharp = Airfoil::new("sharp", vec![[1.0, 0.0], [0.0, 0.0], [1.0, 0.0]])?;
    /// assert_eq!(sharp.trailing_edge_thickness(), 0.0);
    /// let blunt = Airfoil::new("blunt", vec![[1.0, 0.01], [0.0, 0.0], [1.0, -0.01]])?;
    /// assert_eq!(blunt.trailing_edge_thickness(), 0.02);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn trailing_edge_thickness(&self) -> f64 {
        let a = self.coordinates[0];
        let b = self.coordinates[self.coordinates.len() - 1];
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    /// Upper-surface y at `x`, by linear interpolation between points.
    /// `None` if `x` is outside the surface's x range.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.upper_y_at(0.25), Some(0.025));
    /// assert_eq!(af.upper_y_at(1.5), None); // beyond the trailing edge
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn upper_y_at(&self, x: f64) -> Option<f64> {
        interp_surface(&self.upper_surface(), x)
    }

    /// Lower-surface y at `x`, by linear interpolation between points.
    /// `None` if `x` is outside the surface's x range.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// assert_eq!(af.lower_y_at(0.25), Some(-0.025));
    /// assert_eq!(af.lower_y_at(-0.1), None); // ahead of the leading edge
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn lower_y_at(&self, x: f64) -> Option<f64> {
        interp_surface(&self.lower_surface(), x)
    }

    /// Maximum vertical thickness (upper y − lower y), in the same units as
    /// the coordinates. Sampled at 1001 cosine-spaced stations between the
    /// leading edge and the shorter surface's trailing edge.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::new(
    ///     "diamond",
    ///     vec![[1.0, 0.0], [0.5, 0.05], [0.0, 0.0], [0.5, -0.05], [1.0, 0.0]],
    /// )?;
    /// // Thickest at x = 0.5: 0.05 above, 0.05 below.
    /// assert!((af.max_thickness() - 0.1).abs() < 1e-9);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn max_thickness(&self) -> f64 {
        let upper = self.upper_surface();
        let lower = self.lower_surface();
        let x0 = upper[0][0];
        let x1 = upper[upper.len() - 1][0].min(lower[lower.len() - 1][0]);
        let n = 1001;
        (0..n)
            .filter_map(|i| {
                let t = 0.5 * (1.0 - (std::f64::consts::PI * i as f64 / (n - 1) as f64).cos());
                let x = x0 + t * (x1 - x0);
                Some(interp_surface(&upper, x)? - interp_surface(&lower, x)?)
            })
            .fold(0.0, f64::max)
    }
}

/// Linear interpolation of y at `x` along a surface ordered LE → TE.
/// Uses the first segment whose x range contains `x`.
fn interp_surface(surface: &[[f64; 2]], x: f64) -> Option<f64> {
    for w in surface.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (lo, hi) = if a[0] <= b[0] {
            (a[0], b[0])
        } else {
            (b[0], a[0])
        };
        if x >= lo && x <= hi {
            if hi == lo {
                return Some(a[1]);
            }
            let t = (x - a[0]) / (b[0] - a[0]);
            return Some(a[1] + t * (b[1] - a[1]));
        }
    }
    None
}
