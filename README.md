# airfoilgeo

A Rust library for airfoil coordinate geometry: load airfoils from Selig and
Lednicer `.dat` files, modify their shape, resample their points, and save the
result. It is meant to be embedded in other tools, such as a CAD plugin for
model aircraft design, and is designed so that Python or C++ bindings can be
added later.

## Status

Early development.

- [x] Load Selig and Lednicer format files
- [x] Save Selig and Lednicer format files
- [x] Generate NACA 4-digit airfoils
- [x] Set trailing edge thickness, with blending (AeroSandbox linear wedge, or a smooth blend over the aft part of the chord)
- [x] Resample (repanel) coordinates: spline fit per surface, cosine or linear spacing
- [x] Viewer (`airfoilgeo-viewer`): open files, plot on a grid, overlay a second airfoil to compare

## Layout

| Crate | Purpose |
|---|---|
| `crates/airfoilgeo` | The core library. No GUI dependencies. |
| `crates/airfoilgeo-viewer` | Optional viewer for airfoil files. |

## Usage

```rust
use airfoilgeo::{Airfoil, FileFormat};

let af = Airfoil::from_file("clarky.dat")?;
println!("{} has {} points", af.name(), af.len());
af.to_file("clarky_copy.dat", FileFormat::Lednicer)?;
# Ok::<(), airfoilgeo::Error>(())
```

Coordinates are stored in Selig order, matching AeroSandbox: starting at the
trailing edge, running forward along the upper surface to the leading edge,
then back along the lower surface to the trailing edge.

## Attribution

airfoilgeo is based on the airfoil geometry code in
[AeroSandbox](https://github.com/peterdsharpe/AeroSandbox) by Peter Sharpe,
used under the MIT License. Algorithms ported from AeroSandbox are noted in
the source where they appear.

## License

MIT. See [LICENSE](LICENSE).
