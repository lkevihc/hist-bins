//! Command line front end for the histogram library.

use std::env;
use std::fs;
use std::process::ExitCode;

use hist::{auto_width, build_with_width, parse_numbers, render, HistError};

const USAGE: &str = "usage: hist <file> [--bins N] [--width W]";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<ExitCode, HistError> {
    let mut path: Option<String> = None;
    let mut bins: usize = 10;
    let mut width: Option<i64> = None;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            "--bins" => {
                let raw = args
                    .get(index + 1)
                    .ok_or_else(|| HistError::MissingValue("--bins".into()))?;
                bins = raw.parse::<usize>().map_err(|_| HistError::InvalidNumber {
                    flag: "--bins".into(),
                    value: raw.clone(),
                })?;
                index += 2;
            }
            "--width" => {
                let raw = args
                    .get(index + 1)
                    .ok_or_else(|| HistError::MissingValue("--width".into()))?;
                width = Some(raw.parse::<i64>().map_err(|_| HistError::InvalidNumber {
                    flag: "--width".into(),
                    value: raw.clone(),
                })?);
                index += 2;
            }
            flag if flag.starts_with("--") => {
                return Err(HistError::UnknownFlag(flag.to_string()))
            }
            value => {
                path = Some(value.to_string());
                index += 1;
            }
        }
    }

    let path = path.ok_or(HistError::MissingPath)?;
    let text = fs::read_to_string(&path)?;
    let values = parse_numbers(&text)?;
    let resolved = match width {
        Some(width) => width,
        None => auto_width(&values, bins)?,
    };
    let histogram = build_with_width(&values, bins, resolved)?;
    print!("{}", render(&histogram));
    Ok(ExitCode::SUCCESS)
}
