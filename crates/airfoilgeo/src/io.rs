//! Reading and writing Selig and Lednicer coordinate files.
//!
//! **Selig format**: a name line, then one `x y` pair per line, running from
//! the trailing edge over the upper surface to the leading edge and back
//! along the lower surface to the trailing edge.
//!
//! **Lednicer format**: a name line, a line giving the number of upper and
//! lower surface points (e.g. `17.  17.`), then the upper surface from
//! leading edge to trailing edge, then the lower surface from leading edge
//! to trailing edge. Blank lines usually separate the sections.
//!
//! The reader detects the format from the first numeric row: if both values
//! are greater than 1, it is a Lednicer point-count row; otherwise the file
//! is Selig. (Coordinates are expected to be normalized to unit chord, as in
//! the usual airfoil databases.)

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::{Airfoil, Error};

/// Coordinate file format.
///
/// ```
/// use airfoilgeo::{Airfoil, FileFormat};
///
/// let af = Airfoil::naca4("0012", 20)?;
/// let text = af.to_string_as(FileFormat::Lednicer);
/// let (back, format) = Airfoil::parse_with_format(&text)?;
/// assert_eq!(format, FileFormat::Lednicer);
/// assert_eq!(back.len(), af.len());
/// # Ok::<(), airfoilgeo::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileFormat {
    /// TE → upper → LE → lower → TE, one list.
    Selig,
    /// Point counts, then upper LE → TE, then lower LE → TE.
    Lednicer,
}

/// Number of decimal places written by default.
///
/// ```
/// use airfoilgeo::{Airfoil, FileFormat, DEFAULT_PRECISION};
///
/// assert_eq!(DEFAULT_PRECISION, 6);
/// let af = Airfoil::new("wedge", vec![[1.0, 0.0], [0.0, 0.0], [1.0, -0.1]])?;
/// let text = af.to_string_as(FileFormat::Selig);
/// assert_eq!(text.lines().nth(1), Some("  1.000000   0.000000"));
/// # Ok::<(), airfoilgeo::Error>(())
/// ```
pub const DEFAULT_PRECISION: usize = 6;

/// Parses one line as an `x y` pair. Accepts spaces, tabs and commas as
/// separators. Returns `None` unless the line holds exactly two numbers.
fn parse_pair(line: &str) -> Option<[f64; 2]> {
    let mut it = line
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty());
    let x = it.next()?.parse::<f64>().ok()?;
    let y = it.next()?.parse::<f64>().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some([x, y])
}

/// The result of parsing a coordinate file's text.
struct Parsed {
    /// The name line, if the file had one.
    name: Option<String>,
    /// The format the file was detected as.
    format: FileFormat,
    /// The points, converted to Selig order.
    points: Vec<[f64; 2]>,
}

/// Parses a whole file's text, detecting its format.
fn parse_text(text: &str) -> Result<Parsed, Error> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut name: Option<String> = None;
    let mut rows: Vec<(usize, [f64; 2])> = Vec::new();

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            // Comments are allowed before the coordinates (e.g. a license
            // line). Between coordinates they usually separate the elements
            // of a multi-element airfoil, which this reader does not support.
            if rows.is_empty() {
                continue;
            }
            return Err(Error::Parse {
                line: line_no,
                message: format!(
                    "comment {line:?} between coordinates; files with several elements \
                     (e.g. slat, main, flap) are not supported"
                ),
            });
        }
        match parse_pair(line) {
            Some(p) => rows.push((line_no, p)),
            None if name.is_none() && rows.is_empty() => name = Some(line.to_string()),
            None => {
                return Err(Error::Parse {
                    line: line_no,
                    message: format!("expected two numbers, found {line:?}"),
                })
            }
        }
    }

    let Some(&(first_line, first)) = rows.first() else {
        return Err(Error::Parse {
            line: 1,
            message: "no coordinate data found".into(),
        });
    };

    if first[0] > 1.0 && first[1] > 1.0 {
        // Lednicer: first row is the point counts.
        let count = |v: f64, which: &str| -> Result<usize, Error> {
            if v.fract() == 0.0 {
                Ok(v as usize)
            } else {
                Err(Error::Parse {
                    line: first_line,
                    message: format!("Lednicer {which} point count {v} is not a whole number"),
                })
            }
        };
        let n_upper = count(first[0], "upper")?;
        let n_lower = count(first[1], "lower")?;
        let data = &rows[1..];
        if n_upper < 2 || n_lower < 2 {
            return Err(Error::Parse {
                line: first_line,
                message: "Lednicer surfaces need at least 2 points each".into(),
            });
        }
        if data.len() != n_upper + n_lower {
            return Err(Error::Parse {
                line: first_line,
                message: format!(
                    "Lednicer header says {n_upper} upper + {n_lower} lower = {} points, file has {}",
                    n_upper + n_lower,
                    data.len()
                ),
            });
        }
        let upper: Vec<[f64; 2]> = data[..n_upper].iter().map(|r| r.1).collect();
        let lower: Vec<[f64; 2]> = data[n_upper..].iter().map(|r| r.1).collect();

        // Selig order: upper reversed (TE → LE), then lower (LE → TE),
        // skipping the lower LE point if it repeats the upper one.
        let mut pts: Vec<[f64; 2]> = upper.iter().rev().copied().collect();
        let skip = usize::from(lower.first() == upper.first());
        pts.extend_from_slice(&lower[skip..]);
        Ok(Parsed {
            name,
            format: FileFormat::Lednicer,
            points: pts,
        })
    } else {
        Ok(Parsed {
            name,
            format: FileFormat::Selig,
            points: rows.into_iter().map(|r| r.1).collect(),
        })
    }
}

impl Airfoil {
    /// Parses Selig or Lednicer text, detecting the format.
    ///
    /// If the text has no name line the airfoil's name is empty.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let text = "WEDGE\n1.0 0.0\n0.0 0.0\n1.0 -0.1\n";
    /// let af = Airfoil::parse(text)?;
    /// assert_eq!(af.name(), "WEDGE");
    /// assert_eq!(af.len(), 3);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn parse(text: &str) -> Result<Self, Error> {
        Self::parse_with_format(text).map(|(af, _)| af)
    }

    /// Like [`Airfoil::parse`], also returning the detected format.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, FileFormat};
    ///
    /// // Lednicer: point counts, then upper and lower surfaces from the leading edge.
    /// let text = "DEMO\n2. 2.\n\n0.0 0.0\n1.0 0.05\n\n0.0 0.0\n1.0 -0.05\n";
    /// let (af, format) = Airfoil::parse_with_format(text)?;
    /// assert_eq!(format, FileFormat::Lednicer);
    /// // Stored in Selig order, with the shared leading-edge point once.
    /// assert_eq!(af.coordinates(), &[[1.0, 0.05], [0.0, 0.0], [1.0, -0.05]]);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn parse_with_format(text: &str) -> Result<(Self, FileFormat), Error> {
        let parsed = parse_text(text)?;
        let airfoil = Airfoil::new(parsed.name.unwrap_or_default(), parsed.points)?;
        Ok((airfoil, parsed.format))
    }

    /// Loads a Selig or Lednicer file, detecting the format.
    ///
    /// If the file has no name line, the file name (without extension) is
    /// used as the airfoil's name.
    ///
    /// ```
    /// use airfoilgeo::Airfoil;
    ///
    /// let af = Airfoil::from_file("tests/data/sample_selig.dat")?;
    /// assert_eq!(af.name(), "SAMPLE TEST AIRFOIL");
    /// assert_eq!(af.len(), 9);
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref();
        let bytes = fs::read(path)?;
        // Many old .dat files are Latin-1; don't fail on stray bytes in the name.
        let text = String::from_utf8_lossy(&bytes);
        let parsed = parse_text(&text)?;
        let name = parsed.name.unwrap_or_else(|| {
            path.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        Airfoil::new(name, parsed.points)
    }

    /// Writes the airfoil in the given format with [`DEFAULT_PRECISION`]
    /// decimal places.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, FileFormat};
    ///
    /// let af = Airfoil::new("wedge", vec![[1.0, 0.0], [0.0, 0.0], [1.0, -0.1]])?;
    /// let mut out = Vec::new(); // any std::io::Write: a file, a socket, a buffer
    /// af.write(&mut out, FileFormat::Selig)?;
    /// assert!(String::from_utf8(out).unwrap().starts_with("wedge\n"));
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn write<W: Write>(&self, w: W, format: FileFormat) -> Result<(), Error> {
        self.write_with_precision(w, format, DEFAULT_PRECISION)
    }

    /// Writes the airfoil in the given format with `precision` decimal places.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, FileFormat};
    ///
    /// let af = Airfoil::new("wedge", vec![[1.0, 0.0], [0.0, 0.0], [1.0, -0.1]])?;
    /// let mut out = Vec::new();
    /// af.write_with_precision(&mut out, FileFormat::Selig, 3)?;
    /// let text = String::from_utf8(out).unwrap();
    /// assert_eq!(text.lines().nth(3), Some("  1.000  -0.100"));
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn write_with_precision<W: Write>(
        &self,
        mut w: W,
        format: FileFormat,
        precision: usize,
    ) -> Result<(), Error> {
        let width = precision + 4;
        let row = |w: &mut W, p: &[f64; 2]| -> std::io::Result<()> {
            writeln!(w, "{:>width$.precision$} {:>width$.precision$}", p[0], p[1])
        };
        writeln!(w, "{}", self.name())?;
        match format {
            FileFormat::Selig => {
                for p in self.coordinates() {
                    row(&mut w, p)?;
                }
            }
            FileFormat::Lednicer => {
                let upper = self.upper_surface();
                let lower = self.lower_surface();
                writeln!(w, "{:>8}. {:>8}.", upper.len(), lower.len())?;
                writeln!(w)?;
                for p in &upper {
                    row(&mut w, p)?;
                }
                writeln!(w)?;
                for p in &lower {
                    row(&mut w, p)?;
                }
            }
        }
        Ok(())
    }

    /// Returns the file text for the given format.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, FileFormat};
    ///
    /// let af = Airfoil::new("wedge", vec![[1.0, 0.0], [0.0, 0.0], [1.0, -0.1]])?;
    /// let text = af.to_string_as(FileFormat::Lednicer);
    /// assert_eq!(text.lines().nth(1), Some("       2.        2."));
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn to_string_as(&self, format: FileFormat) -> String {
        let mut buf = Vec::new();
        self.write(&mut buf, format)
            .expect("writing to a Vec cannot fail");
        String::from_utf8(buf).expect("output is UTF-8")
    }

    /// Saves the airfoil to a file in the given format.
    ///
    /// ```
    /// use airfoilgeo::{Airfoil, FileFormat};
    ///
    /// let af = Airfoil::naca4("2412", 50)?;
    /// let path = std::env::temp_dir().join("airfoilgeo_doc_naca2412.dat");
    /// af.to_file(&path, FileFormat::Selig)?;
    /// let back = Airfoil::from_file(&path)?;
    /// assert_eq!(back.len(), af.len());
    /// std::fs::remove_file(&path)?;
    /// # Ok::<(), airfoilgeo::Error>(())
    /// ```
    pub fn to_file(&self, path: impl AsRef<Path>, format: FileFormat) -> Result<(), Error> {
        let f = fs::File::create(path)?;
        let mut w = std::io::BufWriter::new(f);
        self.write(&mut w, format)?;
        w.flush()?;
        Ok(())
    }
}
