//! # airfoilgeo
//!
//! Airfoil coordinate geometry: load and save Selig and Lednicer `.dat` files,
//! modify airfoil shapes, and resample coordinates.
//!
//! Based on the airfoil geometry code in
//! [AeroSandbox](https://github.com/peterdsharpe/AeroSandbox) by Peter Sharpe
//! (MIT License).
//!
//! ## Coordinate convention
//!
//! An [`Airfoil`] stores its points in **Selig order**, the same as
//! AeroSandbox: starting at the trailing edge, running forward along the
//! upper surface to the leading edge, then back along the lower surface to
//! the trailing edge. Lednicer files are converted to this order on load.
//!
//! ## Example
//!
//! ```
//! use airfoilgeo::{Airfoil, FileFormat};
//!
//! let af = Airfoil::naca4("2412", 100)?;
//! let text = af.to_string_as(FileFormat::Selig);
//! let back = Airfoil::parse(&text)?;
//! assert_eq!(back.len(), af.len());
//! # Ok::<(), airfoilgeo::Error>(())
//! ```

#![warn(missing_docs)]

mod airfoil;
mod error;
mod io;
mod naca;
mod resample;
mod spline;
mod trailing_edge;

pub use airfoil::Airfoil;
pub use error::Error;
pub use io::{FileFormat, DEFAULT_PRECISION};
pub use resample::Spacing;
pub use trailing_edge::TrailingEdgeBlend;
