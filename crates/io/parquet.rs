use crate::errors::TemporalSeriesError;
use crate::series::TimeSeries;
use parquet::column::reader::ColumnReader;
use parquet::data_type::{DoubleType, Int64Type};
use parquet::file::properties::WriterProperties;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::file::writer::SerializedFileWriter;
use parquet::schema::parser::parse_message_type;
use std::fs::File;
use std::sync::Arc;

const SCHEMA: &str = "
message time_series {
    REQUIRED INT64 index;
    REQUIRED DOUBLE value;
}
";

fn map_parquet_err(e: parquet::errors::ParquetError) -> TemporalSeriesError {
    TemporalSeriesError::IoError(std::io::Error::new(
        std::io::ErrorKind::Other,
        e.to_string(),
    ))
}

/// Writes a [`TimeSeries`] to a Parquet file.
///
/// The file contains a single row group with two columns:
/// - `index` (INT64) — the timestamp index
/// - `value` (DOUBLE) — the observed values
///
/// The resulting file can be read back without data loss via [`read_parquet`].
///
/// # Feature
///
/// Requires the `parquet` feature flag.
///
/// # Errors
///
/// - [`TemporalSeriesError::IoError`] if the file cannot be created, written,
///   or if a Parquet serialization error occurs.
pub fn write_parquet(ts: &TimeSeries, path: &str) -> Result<(), TemporalSeriesError> {
    let schema = Arc::new(parse_message_type(SCHEMA).map_err(map_parquet_err)?);
    let props = Arc::new(WriterProperties::builder().build());
    let file = File::create(path)?;
    let mut writer =
        SerializedFileWriter::new(file, schema, props).map_err(map_parquet_err)?;

    let mut rg = writer.next_row_group().map_err(map_parquet_err)?;

    // index column (INT64)
    let mut col = rg.next_column().map_err(map_parquet_err)?.unwrap();
    col.typed::<Int64Type>()
        .write_batch(&ts.index, None, None)
        .map_err(map_parquet_err)?;
    col.close().map_err(map_parquet_err)?;

    // value column (DOUBLE)
    let mut col = rg.next_column().map_err(map_parquet_err)?.unwrap();
    col.typed::<DoubleType>()
        .write_batch(&ts.values, None, None)
        .map_err(map_parquet_err)?;
    col.close().map_err(map_parquet_err)?;

    rg.close().map_err(map_parquet_err)?;
    writer.close().map_err(map_parquet_err)?;
    Ok(())
}

/// Reads a Parquet file into a [`TimeSeries`].
///
/// Expects the file to follow the schema produced by [`write_parquet`]: two
/// columns named `index` (INT64) and `value` (DOUBLE). Multiple row groups
/// are supported and merged in order.
///
/// # Feature
///
/// Requires the `parquet` feature flag.
///
/// # Errors
///
/// - [`TemporalSeriesError::IoError`] if the file cannot be opened or if a
///   Parquet deserialization error occurs.
/// - [`TemporalSeriesError::ParseError`] if a column has an unexpected
///   physical type.
/// - [`TemporalSeriesError::LengthMismatch`] if the two columns have
///   different lengths.
pub fn read_parquet(path: &str) -> Result<TimeSeries, TemporalSeriesError> {
    let file = File::open(path)?;
    let reader = SerializedFileReader::new(file).map_err(map_parquet_err)?;

    let mut index: Vec<i64> = Vec::new();
    let mut values: Vec<f64> = Vec::new();

    for i in 0..reader.num_row_groups() {
        let rg = reader.get_row_group(i).map_err(map_parquet_err)?;
        let n = rg.metadata().num_rows() as usize;

        // Read index column (column 0 — INT64)
        match rg.get_column_reader(0).map_err(map_parquet_err)? {
            ColumnReader::Int64ColumnReader(mut typed) => {
                typed
                    .read_records(n, None, None, &mut index)
                    .map_err(map_parquet_err)?;
            }
            _ => {
                return Err(TemporalSeriesError::ParseError(
                    "column 0: expected INT64 (index)".into(),
                ))
            }
        }

        // Read value column (column 1 — DOUBLE)
        match rg.get_column_reader(1).map_err(map_parquet_err)? {
            ColumnReader::DoubleColumnReader(mut typed) => {
                typed
                    .read_records(n, None, None, &mut values)
                    .map_err(map_parquet_err)?;
            }
            _ => {
                return Err(TemporalSeriesError::ParseError(
                    "column 1: expected DOUBLE (value)".into(),
                ))
            }
        }
    }

    TimeSeries::new(index, values)
}
