use std::fmt;

/// Errors returned by airfoilgeo.
///
/// ```
/// use airfoilgeo::{Airfoil, Error};
///
/// // The third line is not a coordinate pair.
/// match Airfoil::parse("my airfoil\n1.0 0.0\nnot numbers\n") {
///     Err(Error::Parse { line, message }) => {
///         assert_eq!(line, 3);
///         println!("line {line}: {message}");
///     }
///     other => panic!("unexpected result: {other:?}"),
/// }
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// Reading or writing a file failed.
    Io(std::io::Error),
    /// A coordinate file could not be understood.
    Parse {
        /// The line where the problem was found, counting from 1.
        line: usize,
        /// What was wrong with it.
        message: String,
    },
    /// The coordinates do not describe a usable airfoil.
    InvalidGeometry(String),
    /// An argument was out of range or malformed (e.g. a bad NACA designation).
    InvalidArgument(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {e}"),
            Error::Parse { line, message } => write!(f, "line {line}: {message}"),
            Error::InvalidGeometry(m) => write!(f, "invalid airfoil geometry: {m}"),
            Error::InvalidArgument(m) => write!(f, "invalid argument: {m}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
