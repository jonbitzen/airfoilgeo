//! Placeholder for the airfoilgeo viewer.
//!
//! The graphical viewer (browse to a file, plot it on a coordinate grid) is
//! not built yet. For now this prints a summary of an airfoil file so the
//! loader can be tried from the command line:
//!
//! ```text
//! cargo run -p airfoilgeo-viewer -- path/to/airfoil.dat
//! ```

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: airfoilgeo-viewer <airfoil.dat>");
        return ExitCode::FAILURE;
    };
    match airfoilgeo::Airfoil::from_file(&path) {
        Ok(af) => {
            let (le_x, le_y) = af.leading_edge();
            println!("name:              {}", af.name());
            println!("points:            {}", af.len());
            println!("leading edge:      ({le_x:.6}, {le_y:.6})");
            println!("max thickness:     {:.4}", af.max_thickness());
            println!("trailing edge gap: {:.6}", af.trailing_edge_thickness());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
