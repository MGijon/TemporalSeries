use crate::errors::TemporalSeriesError;
use crate::panel::Panel;
use crate::series::TimeSeries;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

/// Reads a CSV file into a [`TimeSeries`].
///
/// The file must have a header row followed by one row per observation.
/// Each row must contain exactly two comma-separated fields: `index` (`i64`)
/// and `value` (`f64`).
///
/// ```text
/// index,value
/// 1,100.0
/// 2,101.5
/// 3,98.0
/// ```
///
/// # Errors
///
/// - [`TemporalSeriesError::IoError`] if the file cannot be opened or read.
/// - [`TemporalSeriesError::ParseError`] if a row is malformed or a field
///   cannot be parsed.
pub fn read_csv(path: &str) -> Result<TimeSeries, TemporalSeriesError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    // skip header
    lines.next();

    let mut index = Vec::new();
    let mut values = Vec::new();

    for (line_no, line) in lines.enumerate() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.splitn(2, ',');

        let idx = parts
            .next()
            .ok_or_else(|| {
                TemporalSeriesError::ParseError(format!(
                    "line {}: missing index field",
                    line_no + 2
                ))
            })?
            .trim()
            .parse::<i64>()
            .map_err(|e| {
                TemporalSeriesError::ParseError(format!(
                    "line {}: invalid index — {}",
                    line_no + 2,
                    e
                ))
            })?;

        let val = parts
            .next()
            .ok_or_else(|| {
                TemporalSeriesError::ParseError(format!(
                    "line {}: missing value field",
                    line_no + 2
                ))
            })?
            .trim()
            .parse::<f64>()
            .map_err(|e| {
                TemporalSeriesError::ParseError(format!(
                    "line {}: invalid value — {}",
                    line_no + 2,
                    e
                ))
            })?;

        index.push(idx);
        values.push(val);
    }

    TimeSeries::new(index, values)
}

/// Reads a wide-format CSV file into a [`Panel`].
///
/// The first row must be a header with `index` as the first field, followed by
/// one symbol name per column. Each subsequent row contains the timestamp
/// followed by one `f64` value per symbol column.
///
/// ```text
/// index,AAPL,MSFT
/// 1,150.0,300.0
/// 2,152.0,305.0
/// 3,149.0,298.0
/// ```
///
/// Symbol order in the resulting [`Panel`] matches the column order in the
/// file. Blank lines between data rows are silently skipped.
///
/// # Errors
///
/// - [`TemporalSeriesError::IoError`] if the file cannot be opened or read.
/// - [`TemporalSeriesError::ParseError`] if the file is empty, the header has
///   no symbol columns, a row has the wrong number of fields, or any field
///   cannot be parsed as the expected type.
pub fn read_panel_csv(path: &str) -> Result<Panel, TemporalSeriesError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    let header = lines
        .next()
        .ok_or_else(|| TemporalSeriesError::ParseError("empty file: missing header".into()))??;

    let mut header_parts = header.split(',');
    header_parts.next(); // skip "index" label
    let symbols: Vec<String> = header_parts.map(|s| s.trim().to_string()).collect();
    let n_cols = symbols.len();

    if n_cols == 0 {
        return Err(TemporalSeriesError::ParseError(
            "header has no symbol columns".into(),
        ));
    }

    let mut index: Vec<i64> = Vec::new();
    let mut values: Vec<Vec<f64>> = vec![Vec::new(); n_cols];

    for (line_no, line) in lines.enumerate() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() != n_cols + 1 {
            return Err(TemporalSeriesError::ParseError(format!(
                "line {}: expected {} fields, found {}",
                line_no + 2,
                n_cols + 1,
                parts.len()
            )));
        }

        let idx = parts[0].trim().parse::<i64>().map_err(|e| {
            TemporalSeriesError::ParseError(format!(
                "line {}: invalid index — {}",
                line_no + 2,
                e
            ))
        })?;
        index.push(idx);

        for col in 0..n_cols {
            let val = parts[col + 1].trim().parse::<f64>().map_err(|e| {
                TemporalSeriesError::ParseError(format!(
                    "line {}: invalid value for column '{}' — {}",
                    line_no + 2,
                    symbols[col],
                    e
                ))
            })?;
            values[col].push(val);
        }
    }

    Panel::new(index, symbols, values)
}

/// Writes a [`Panel`] to a wide-format CSV file.
///
/// The first row is `index` followed by the symbol names. Each subsequent row
/// contains the timestamp followed by the value of each symbol at that
/// timestamp, in the same column order as [`Panel::symbols`].
///
/// ```text
/// index,AAPL,MSFT
/// 1,150.0,300.0
/// 2,152.0,305.0
/// 3,149.0,298.0
/// ```
///
/// The written file can be read back with [`read_panel_csv`] without any loss
/// of data for all `f64` values that have an exact decimal representation.
///
/// # Errors
///
/// Returns [`TemporalSeriesError::IoError`] if the file cannot be created or
/// written.
pub fn write_panel_csv(panel: &Panel, path: &str) -> Result<(), TemporalSeriesError> {
    let mut file = File::create(path)?;
    let symbols = panel.symbols();

    write!(file, "index")?;
    for sym in symbols {
        write!(file, ",{sym}")?;
    }
    writeln!(file)?;

    let col_series: Vec<_> = symbols
        .iter()
        .map(|s| panel.get_series(s).unwrap())
        .collect();

    for (row, &ts) in panel.index().iter().enumerate() {
        write!(file, "{ts}")?;
        for col in &col_series {
            write!(file, ",{}", col.values[row])?;
        }
        writeln!(file)?;
    }

    Ok(())
}

/// Writes a [`TimeSeries`] to a CSV file.
///
/// The output has a header row (`index,value`) followed by one row per
/// observation.
///
/// ```text
/// index,value
/// 1,100.0
/// 2,101.5
/// 3,98.0
/// ```
///
/// # Errors
///
/// Returns [`TemporalSeriesError::IoError`] if the file cannot be created
/// or written.
pub fn write_csv(ts: &TimeSeries, path: &str) -> Result<(), TemporalSeriesError> {
    let mut file = File::create(path)?;

    writeln!(file, "index,value")?;

    for (idx, val) in ts.index.iter().zip(ts.values.iter()) {
        writeln!(file, "{},{}", idx, val)?;
    }

    Ok(())
}
