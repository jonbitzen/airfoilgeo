//! airfoilgeo viewer: open Selig or Lednicer airfoil files and view them on a
//! coordinate grid, optionally overlaid with a second airfoil for comparison.
//!
//! ```text
//! cargo run -p airfoilgeo-viewer                      # empty window, use File > Open
//! cargo run -p airfoilgeo-viewer -- a.dat             # open a.dat
//! cargo run -p airfoilgeo-viewer -- a.dat b.dat       # open a.dat, compare with b.dat
//! ```
//!
//! Files can also be dragged onto the window: the first goes in the main
//! slot, and a second one dropped at the same time becomes the comparison.

use eframe::egui;

mod app;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 2 || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!("usage: airfoilgeo-viewer [main.dat [compare.dat]]");
        std::process::exit(2);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("airfoilgeo viewer")
            .with_inner_size([1100.0, 650.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "airfoilgeo viewer",
        options,
        Box::new(move |_cc| Ok(Box::new(app::ViewerApp::new(&args)))),
    )
}
