use std::path::{Path, PathBuf};

use airfoilgeo::{Airfoil, FileFormat, Spacing, TrailingEdgeBlend};
use eframe::egui;
use egui::Color32;
use egui_plot::{Legend, Line, Plot, PlotPoints, Points};

const MAIN_COLOR: Color32 = Color32::from_rgb(70, 140, 230);
const COMPARE_COLOR: Color32 = Color32::from_rgb(230, 130, 50);
const MODIFIED_COLOR: Color32 = Color32::from_rgb(60, 180, 90);

/// Zoom per point of mouse-wheel scroll: one wheel notch (about 50 points)
/// zooms by roughly 10%.
const WHEEL_ZOOM_PER_POINT: f32 = 0.002;

/// Trailing-edge thickness controls. Thickness is entered in millimetres
/// for a chosen chord length, since that is how a builder thinks about it.
/// Resampling controls.
struct ResampleSettings {
    enabled: bool,
    points_per_side: usize,
    cosine: bool,
}

impl ResampleSettings {
    fn spacing(&self) -> Spacing {
        if self.cosine {
            Spacing::Cosine
        } else {
            Spacing::Linear
        }
    }
}

struct TeSettings {
    enabled: bool,
    chord_mm: f64,
    thickness_mm: f64,
    /// Smooth blend (true) or AeroSandbox's linear wedge (false).
    smooth: bool,
    blend_distance: f64,
}

impl TeSettings {
    fn thickness_fraction(&self) -> f64 {
        self.thickness_mm / self.chord_mm
    }

    fn blend(&self) -> TrailingEdgeBlend {
        if self.smooth {
            TrailingEdgeBlend::Smooth {
                distance: self.blend_distance,
            }
        } else {
            TrailingEdgeBlend::Linear
        }
    }

    fn blend_label(&self) -> String {
        if self.smooth {
            format!("smooth over {:.0}% chord", 100.0 * self.blend_distance)
        } else {
            "linear".to_string()
        }
    }
}

/// An airfoil loaded from a file.
struct Loaded {
    path: PathBuf,
    airfoil: Airfoil,
}

/// Which slot a file is loaded into.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Main,
    Compare,
}

pub struct ViewerApp {
    main: Option<Loaded>,
    compare: Option<Loaded>,
    show_points: bool,
    /// Last error, shown until the next successful load.
    error: Option<String>,
    /// Set when the plot should re-fit its view to the data.
    refit: bool,
    /// Folder of the last opened file, so the dialog starts there.
    last_dir: Option<PathBuf>,
    te: TeSettings,
    resample: ResampleSettings,
}

impl ViewerApp {
    pub fn new(args: &[String]) -> Self {
        let mut app = Self {
            main: None,
            compare: None,
            show_points: false,
            error: None,
            refit: true,
            last_dir: None,
            te: TeSettings {
                enabled: false,
                chord_mm: 200.0,
                thickness_mm: 0.5,
                smooth: true,
                blend_distance: 0.2,
            },
            resample: ResampleSettings {
                enabled: false,
                points_per_side: 100,
                cosine: true,
            },
        };
        if let Some(p) = args.first() {
            app.load(Path::new(p), Slot::Main);
        }
        if let Some(p) = args.get(1) {
            app.load(Path::new(p), Slot::Compare);
        }
        app
    }

    fn load(&mut self, path: &Path, slot: Slot) {
        match Airfoil::from_file(path) {
            Ok(airfoil) => {
                let loaded = Loaded {
                    path: path.to_path_buf(),
                    airfoil,
                };
                match slot {
                    Slot::Main => self.main = Some(loaded),
                    Slot::Compare => self.compare = Some(loaded),
                }
                self.last_dir = path.parent().map(Path::to_path_buf);
                self.error = None;
                self.refit = true;
            }
            Err(e) => self.error = Some(format!("{}: {e}", path.display())),
        }
    }

    fn pick_and_load(&mut self, slot: Slot) {
        let mut dialog = rfd::FileDialog::new()
            .add_filter("Airfoil coordinates", &["dat", "txt"])
            .add_filter("All files", &["*"]);
        if let Some(dir) = &self.last_dir {
            dialog = dialog.set_directory(dir);
        }
        if let Some(path) = dialog.pick_file() {
            self.load(&path, slot);
        }
    }

    /// The main airfoil with the trailing-edge settings applied, if enabled.
    /// The main airfoil with the enabled modifications applied: trailing-edge
    /// thickness first, then resampling, so the saved points describe the
    /// final shape.
    fn modified(&self) -> Option<Result<Airfoil, String>> {
        let main = self.main.as_ref()?;
        if !self.te.enabled && !self.resample.enabled {
            return None;
        }
        let mut notes = Vec::new();
        let result = (|| {
            let mut af = main.airfoil.clone();
            if self.te.enabled {
                af =
                    af.with_trailing_edge_thickness(self.te.thickness_fraction(), self.te.blend())?;
                notes.push(format!(
                    "TE {:.2} mm at {:.0} mm chord, {}",
                    self.te.thickness_mm,
                    self.te.chord_mm,
                    self.te.blend_label()
                ));
            }
            if self.resample.enabled {
                af = af
                    .without_duplicate_points()?
                    .repanel(self.resample.points_per_side, self.resample.spacing())?;
                notes.push(format!(
                    "{} points per side, {}",
                    self.resample.points_per_side,
                    if self.resample.cosine {
                        "cosine"
                    } else {
                        "linear"
                    }
                ));
            }
            af.set_name(format!("{} ({})", display_name(main), notes.join("; ")));
            Ok::<_, airfoilgeo::Error>(af)
        })();
        Some(result.map_err(|e| e.to_string()))
    }

    fn save_modified(&mut self, airfoil: &Airfoil, format: FileFormat) {
        let stem = self
            .main
            .as_ref()
            .and_then(|l| l.path.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "airfoil".into());
        let mut dialog = rfd::FileDialog::new()
            .add_filter("Airfoil coordinates", &["dat"])
            .set_file_name(format!("{stem}_te.dat"));
        if let Some(dir) = &self.last_dir {
            dialog = dialog.set_directory(dir);
        }
        if let Some(path) = dialog.save_file() {
            match airfoil.to_file(&path, format) {
                Ok(()) => self.error = None,
                Err(e) => self.error = Some(format!("{}: {e}", path.display())),
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if let Some(p) = dropped.first() {
            self.load(p, Slot::Main);
        }
        if let Some(p) = dropped.get(1) {
            self.load(p, Slot::Compare);
        }
    }

    fn menu_bar(&mut self, ui: &mut egui::Ui, modified: Option<&Airfoil>) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Open…").clicked() {
                    self.pick_and_load(Slot::Main);
                    ui.close();
                }
                if ui.button("Compare with…").clicked() {
                    self.pick_and_load(Slot::Compare);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.compare.is_some(),
                        egui::Button::new("Clear comparison"),
                    )
                    .clicked()
                {
                    self.compare = None;
                    ui.close();
                }
                ui.separator();
                for (label, format) in [
                    ("Save modified as Selig…", FileFormat::Selig),
                    ("Save modified as Lednicer…", FileFormat::Lednicer),
                ] {
                    if ui
                        .add_enabled(modified.is_some(), egui::Button::new(label))
                        .on_disabled_hover_text("Turn on a modification first")
                        .clicked()
                    {
                        if let Some(af) = modified {
                            self.save_modified(af, format);
                        }
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("Quit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("View", |ui| {
                ui.checkbox(&mut self.show_points, "Show points");
                if ui.button("Fit to data").clicked() {
                    self.refit = true;
                    ui.close();
                }
            });
        });
    }

    fn info_panel(&mut self, ui: &mut egui::Ui, modified: Option<&Result<Airfoil, String>>) {
        ui.heading("Airfoils");
        ui.add_space(4.0);
        match &self.main {
            Some(l) => airfoil_info(
                ui,
                "Main",
                MAIN_COLOR,
                &display_name(l),
                Some(&l.path),
                &l.airfoil,
            ),
            None => {
                ui.label("No airfoil loaded.");
                ui.label("Use File > Open, or drop a .dat file on the window.");
            }
        }
        if let Some(l) = &self.compare {
            ui.add_space(12.0);
            airfoil_info(
                ui,
                "Compare",
                COMPARE_COLOR,
                &display_name(l),
                Some(&l.path),
                &l.airfoil,
            );
        }
        if self.main.is_some() {
            ui.add_space(12.0);
            ui.separator();
            self.te_controls(ui);
            ui.add_space(8.0);
            self.resample_controls(ui);
            match modified {
                Some(Ok(af)) => {
                    ui.add_space(8.0);
                    airfoil_info(ui, "Modified", MODIFIED_COLOR, af.name(), None, af);
                }
                Some(Err(e)) => {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                None => {}
            }
        }
        if let Some(err) = &self.error {
            ui.add_space(12.0);
            ui.colored_label(ui.visuals().error_fg_color, err);
        }
    }

    fn resample_controls(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(
            &mut self.resample.enabled,
            egui::RichText::new("Resample").strong(),
        )
        .on_hover_text(
            "Fit each surface with a smooth spline and replace the points \
             (AeroSandbox's repanel). Repeated points are removed first.",
        );
        ui.add_enabled_ui(self.resample.enabled, |ui| {
            egui::Grid::new("resample_controls")
                .num_columns(2)
                .spacing([12.0, 4.0])
                .show(ui, |ui| {
                    ui.label("Points per side");
                    ui.add(
                        egui::DragValue::new(&mut self.resample.points_per_side)
                            .range(2..=2000)
                            .speed(1.0),
                    );
                    ui.end_row();
                    ui.label("Spacing").on_hover_text(
                        "Cosine: points bunched at the leading and trailing edges.\n\
                         Linear: evenly spaced along each surface.",
                    );
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.resample.cosine, true, "Cosine");
                        ui.radio_value(&mut self.resample.cosine, false, "Linear");
                    });
                    ui.end_row();
                });
        });
    }

    fn te_controls(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(
            &mut self.te.enabled,
            egui::RichText::new("Trailing-edge thickness").strong(),
        );
        ui.add_enabled_ui(self.te.enabled, |ui| {
            egui::Grid::new("te_controls")
                .num_columns(2)
                .spacing([12.0, 4.0])
                .show(ui, |ui| {
                    ui.label("Chord").on_hover_text(
                        "Chord length of the part you will build. Coordinates are assumed to be unit chord.",
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.te.chord_mm)
                            .range(1.0..=5000.0)
                            .speed(1.0)
                            .suffix(" mm"),
                    );
                    ui.end_row();
                    ui.label("TE thickness");
                    ui.add(
                        egui::DragValue::new(&mut self.te.thickness_mm)
                            .range(0.0..=50.0)
                            .speed(0.01)
                            .max_decimals(2)
                            .suffix(" mm"),
                    );
                    ui.end_row();
                    ui.label("");
                    ui.label(
                        egui::RichText::new(format!("{:.3}% of chord", 100.0 * self.te.thickness_fraction()))
                            .small()
                            .weak(),
                    );
                    ui.end_row();
                    ui.label("Blend").on_hover_text(
                        "Smooth: the change is confined to the last part of the chord and \
                         meets the rest of the airfoil with no kink; everything ahead of it \
                         is unchanged.\n\
                         Linear: a thin wedge over the whole chord (AeroSandbox's method).",
                    );
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.te.smooth, true, "Smooth");
                        ui.radio_value(&mut self.te.smooth, false, "Linear");
                    });
                    ui.end_row();
                    ui.label("Blend distance")
                        .on_hover_text("Length of the smooth blend region, as a fraction of chord.");
                    ui.add_enabled(
                        self.te.smooth,
                        egui::Slider::new(&mut self.te.blend_distance, 0.01..=1.0).step_by(0.01),
                    );
                    ui.end_row();
                });
        });
    }

    fn plot(&mut self, ui: &mut egui::Ui, modified: Option<&Airfoil>) {
        let mut plot = Plot::new("airfoil_plot")
            .data_aspect(1.0)
            .legend(Legend::default())
            .x_axis_label("x")
            .y_axis_label("y")
            // The wheel zooms (handled below) instead of panning; drag to pan.
            .allow_scroll(false);
        if self.refit {
            plot = plot.reset();
            self.refit = false;
        }
        let show_points = self.show_points;
        let main = self.main.as_ref();
        let compare = self.compare.as_ref();
        let series: Vec<(String, &Airfoil, Color32)> = [
            main.map(|l| (display_name(l), &l.airfoil, MAIN_COLOR)),
            compare.map(|l| (display_name(l), &l.airfoil, COMPARE_COLOR)),
            modified.map(|af| ("Modified".to_string(), af, MODIFIED_COLOR)),
        ]
        .into_iter()
        .flatten()
        .collect();
        let wheel = ui.input(|i| i.smooth_scroll_delta.y);
        plot.show(ui, |plot_ui| {
            if wheel != 0.0 && plot_ui.response().hovered() {
                let factor = (wheel * WHEEL_ZOOM_PER_POINT).exp();
                plot_ui.zoom_bounds_around_hovered(egui::Vec2::splat(factor));
            }
            for (name, af, color) in series {
                let pts: Vec<[f64; 2]> = af.coordinates().to_vec();
                plot_ui.line(
                    Line::new(name.clone(), PlotPoints::from(pts.clone()))
                        .color(color)
                        .width(1.5),
                );
                if show_points {
                    plot_ui.points(
                        Points::new(name, PlotPoints::from(pts))
                            .color(color)
                            .radius(2.5),
                    );
                }
            }
        });
    }
}

impl eframe::App for ViewerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_dropped_files(&ctx);

        let modified = self.modified();
        let modified_ok = modified.as_ref().and_then(|m| m.as_ref().ok());

        egui::Panel::top("menu").show(ui, |ui| self.menu_bar(ui, modified_ok));
        egui::Panel::left("info")
            .resizable(true)
            .default_size(280.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.info_panel(ui, modified.as_ref()))
            });
        egui::CentralPanel::default().show(ui, |ui| self.plot(ui, modified_ok));
    }
}

fn display_name(l: &Loaded) -> String {
    if l.airfoil.name().is_empty() {
        l.path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        l.airfoil.name().to_string()
    }
}

fn airfoil_info(
    ui: &mut egui::Ui,
    label: &str,
    color: Color32,
    name: &str,
    path: Option<&Path>,
    af: &Airfoil,
) {
    ui.colored_label(color, egui::RichText::new(label).strong());
    ui.label(egui::RichText::new(name).strong());
    if let Some(path) = path {
        ui.label(
            egui::RichText::new(path.display().to_string())
                .small()
                .weak(),
        );
    }
    let (le_x, le_y) = af.leading_edge();
    egui::Grid::new(format!("info_{label}"))
        .num_columns(2)
        .spacing([12.0, 2.0])
        .show(ui, |ui| {
            ui.label("Points");
            ui.label(af.len().to_string());
            ui.end_row();
            ui.label("Leading edge");
            ui.label(format!("({le_x:.5}, {le_y:.5})"));
            ui.end_row();
            ui.label("Max thickness");
            ui.label(format!("{:.4}", af.max_thickness()));
            ui.end_row();
            ui.label("TE gap");
            ui.label(format!("{:.5}", af.trailing_edge_thickness()));
            ui.end_row();
        });
}
