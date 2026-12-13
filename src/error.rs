//! Error type shared by the parser, the binning code and the CLI.

use std::fmt;
use std::io;
use std::num::ParseIntError;

/// Every failure mode the histogram pipeline can report.
#[derive(Debug)]
pub enum HistError {
    /// No integer tokens were found in the input.
    EmptyInput,
    /// The requested bin count was zero.
    ZeroBins,
    /// A token could not be read as a 64-bit signed integer.
    NonInteger { line: usize, source: ParseIntError },
    /// A bin width of zero or less was requested.
    InvalidWidth(i64),
    /// A numeric flag received a value that does not parse.
    InvalidNumber { flag: String, value: String },
    /// A flag that needs a value was given without one.
    MissingValue(String),
    /// No input path was supplied on the command line.
    MissingPath,
    /// An unrecognised flag was passed.
    UnknownFlag(String),
    /// Reading the input file failed.
    Io(io::Error),
}

impl fmt::Display for HistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HistError::EmptyInput => write!(f, "input contains no integers"),
            HistError::ZeroBins => write!(f, "bin count must be greater than zero"),
            HistError::NonInteger { line, source } => write!(f, "line {line}: {source}"),
            HistError::InvalidWidth(width) => {
                write!(f, "bin width must be positive, got {width}")
            }
            HistError::InvalidNumber { flag, value } => {
                write!(f, "{flag} expects a number, got {value:?}")
            }
            HistError::MissingValue(flag) => write!(f, "{flag} requires a value"),
            HistError::MissingPath => write!(f, "no input file given"),
            HistError::UnknownFlag(flag) => write!(f, "unknown flag {flag}"),
            HistError::Io(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for HistError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HistError::NonInteger { source, .. } => Some(source),
            HistError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for HistError {
    fn from(err: io::Error) -> Self {
        HistError::Io(err)
    }
}
