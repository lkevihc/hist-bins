//! Core histogram construction for integer text input.
//!
//! Parsing, binning and rendering are kept separate so each stage can be
//! exercised in isolation without touching the filesystem.

use std::fmt::Write as _;

pub mod error;

pub use error::HistError;

/// A fixed-width histogram over a slice of integers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Histogram {
    bins: Vec<usize>,
    min: i64,
    max: i64,
    width: i64,
}

impl Histogram {
    /// Number of bins in the histogram.
    pub fn bin_count(&self) -> usize {
        self.bins.len()
    }

    /// Counts per bin, ordered from the lowest edge upwards.
    pub fn counts(&self) -> &[usize] {
        &self.bins
    }

    /// Smallest observed value.
    pub fn min(&self) -> i64 {
        self.min
    }

    /// Largest observed value.
    pub fn max(&self) -> i64 {
        self.max
    }

    /// Distance between consecutive bin edges.
    pub fn width(&self) -> i64 {
        self.width
    }

    /// Total number of observations across all bins.
    pub fn total(&self) -> usize {
        self.bins.iter().sum()
    }

    /// Inclusive lower edge of the bin at `index`.
    pub fn lower_edge(&self, index: usize) -> i64 {
        self.min + index as i64 * self.width
    }

    /// Exclusive upper edge of the bin at `index`.
    pub fn upper_edge(&self, index: usize) -> i64 {
        self.lower_edge(index) + self.width
    }
}

fn extent(values: &[i64]) -> Result<(i64, i64), HistError> {
    let first = *values.first().ok_or(HistError::EmptyInput)?;
    let mut min = first;
    let mut max = first;
    for &value in values {
        if value < min {
            min = value;
        }
        if value > max {
            max = value;
        }
    }
    Ok((min, max))
}

/// Smallest integer width that still covers the observed span in `bins` bins.
pub fn auto_width(values: &[i64], bins: usize) -> Result<i64, HistError> {
    if bins == 0 {
        return Err(HistError::ZeroBins);
    }
    let (min, max) = extent(values)?;
    let span = (max as i128 - min as i128) + 1;
    let width = (span + bins as i128 - 1) / bins as i128;
    Ok(width.max(1) as i64)
}

/// Build a histogram whose width is derived from the observed range.
pub fn build(values: &[i64], bins: usize) -> Result<Histogram, HistError> {
    let width = auto_width(values, bins)?;
    build_with_width(values, bins, width)
}

/// Build a histogram with an explicit bin width; the last bin absorbs the top.
pub fn build_with_width(values: &[i64], bins: usize, width: i64) -> Result<Histogram, HistError> {
    if bins == 0 {
        return Err(HistError::ZeroBins);
    }
    if width <= 0 {
        return Err(HistError::InvalidWidth(width));
    }
    let (min, max) = extent(values)?;
    let mut counts = vec![0usize; bins];
    for &value in values {
        let mut index = ((value as i128 - min as i128) / width as i128) as usize;
        if index >= bins {
            index = bins - 1;
        }
        counts[index] += 1;
    }
    Ok(Histogram {
        bins: counts,
        min,
        max,
        width,
    })
}

/// Parse integers separated by whitespace or commas.
///
/// Blank lines and lines starting with `#` are ignored, which makes the format
/// convenient for hand-written fixtures.
pub fn parse_numbers(text: &str) -> Result<Vec<i64>, HistError> {
    let mut values = Vec::new();
    for (offset, raw) in text.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        for token in trimmed.split(|c: char| c == ',' || c.is_whitespace()) {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            let value = token
                .parse::<i64>()
                .map_err(|source| HistError::NonInteger {
                    line: offset + 1,
                    source,
                })?;
            values.push(value);
        }
    }
    if values.is_empty() {
        return Err(HistError::EmptyInput);
    }
    Ok(values)
}

/// Render one labelled line per bin, scaling bars down when counts are large.
pub fn render(histogram: &Histogram) -> String {
    let label_width = histogram
        .bins
        .iter()
        .map(|count| count.to_string().len())
        .max()
        .unwrap_or(1);
    let peak = histogram.bins.iter().copied().max().unwrap_or(0);
    let scale = if peak > 60 { 60.0 / peak as f64 } else { 1.0 };
    let mut out = String::new();
    for (index, count) in histogram.bins.iter().enumerate() {
        let bar_len = (*count as f64 * scale).round() as usize;
        let bar: String = "#".repeat(bar_len);
        let _ = writeln!(
            out,
            "[{:>8}, {:>8}) {:>w$} {}",
            histogram.lower_edge(index),
            histogram.upper_edge(index),
            count,
            bar,
            w = label_width
        );
    }
    out
}
