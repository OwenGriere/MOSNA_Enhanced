//! Parquet reading, the equivalent of `pandas.read_parquet`.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use arrow_schema::Schema;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ProjectionMask;

use crate::error::{IoError, Result};
use crate::table::Table;

/// Read every column of a parquet file.
pub fn read_parquet(path: impl AsRef<Path>) -> Result<Table> {
    let path = path.as_ref();
    let builder = open(path)?;
    let schema = builder.schema().clone();
    collect(builder, schema, path)
}

/// How many rows a parquet file holds, without decoding any of them.
///
/// The count is in the file footer, which the reader parses to find the row
/// groups in the first place. Callers that only need to know how long a sample
/// is — to size or to split a vector spanning the cohort — pay a seek and a
/// footer parse instead of reading and decoding every column.
pub fn read_parquet_rows(path: impl AsRef<Path>) -> Result<usize> {
    let path = path.as_ref();
    Ok(open(path)?.metadata().file_metadata().num_rows() as usize)
}

/// The column names of a parquet file, read from its footer.
///
/// No column is decoded: a picker that only needs the names pays a seek and a
/// footer parse, not the read of a sample of a few hundred thousand cells.
pub fn read_parquet_column_names(path: impl AsRef<Path>) -> Result<Vec<String>> {
    let path = path.as_ref();
    Ok(open(path)?
        .schema()
        .fields()
        .iter()
        .map(|field| field.name().clone())
        .collect())
}

/// One key from a parquet file's footer, if it carries that key.
///
/// The companion of
/// [`fn@crate::write::write_parquet::write_parquet_with_metadata`]. Like the
/// row count, this is answered from the footer alone: no column is decoded, so
/// a reader deciding whether a cached file is the one it wants pays a seek
/// rather than a read.
pub fn read_parquet_key(path: impl AsRef<Path>, key: &str) -> Result<Option<String>> {
    let path = path.as_ref();
    let reader = open(path)?;
    let Some(pairs) = reader.metadata().file_metadata().key_value_metadata() else {
        return Ok(None);
    };
    Ok(pairs
        .iter()
        .find(|pair| pair.key == key)
        .and_then(|pair| pair.value.clone()))
}

/// Read only `columns`, pushing the projection into the parquet reader.
///
/// Missing columns are reported rather than silently skipped, so a typo in the
/// configuration surfaces here instead of as an empty result downstream.
pub fn read_parquet_columns(path: impl AsRef<Path>, columns: &[&str]) -> Result<Table> {
    let path = path.as_ref();
    let builder = open(path)?;
    let file_schema = builder.schema().clone();

    let mut indices = Vec::with_capacity(columns.len());
    for name in columns {
        let (idx, _) =
            file_schema
                .column_with_name(name)
                .ok_or_else(|| IoError::MissingColumn {
                    path: path.to_path_buf(),
                    column: (*name).to_string(),
                })?;
        indices.push(idx);
    }

    let mask = ProjectionMask::roots(builder.parquet_schema(), indices.iter().copied());
    let projected = Arc::new(file_schema.project(&indices)?);
    let builder = builder.with_projection(mask);
    collect(builder, projected, path)
}

/// Read `columns` — every column when `None` — `batch_rows` rows at a time,
/// handing each batch to `f` as a table of its own.
///
/// What a pass over a sample too large to hold at once needs: a nodes file
/// with a column per gene, or a cached feature table of millions of rows. At
/// most one batch is decoded at any time.
pub fn for_each_parquet_batch(
    path: impl AsRef<Path>,
    columns: Option<&[&str]>,
    batch_rows: usize,
    mut f: impl FnMut(&Table) -> Result<()>,
) -> Result<()> {
    let path = path.as_ref();
    let builder = open(path)?;
    let file_schema = builder.schema().clone();
    let (builder, schema) = match columns {
        None => (builder, file_schema),
        Some(columns) => {
            let mut indices = Vec::with_capacity(columns.len());
            for name in columns {
                let (idx, _) =
                    file_schema
                        .column_with_name(name)
                        .ok_or_else(|| IoError::MissingColumn {
                            path: path.to_path_buf(),
                            column: (*name).to_string(),
                        })?;
                indices.push(idx);
            }
            let mask = ProjectionMask::roots(builder.parquet_schema(), indices.iter().copied());
            let projected = Arc::new(file_schema.project(&indices)?);
            (builder.with_projection(mask), projected)
        }
    };
    let reader = builder
        .with_batch_size(batch_rows.max(1))
        .build()
        .map_err(|source| IoError::Parquet {
            path: path.to_path_buf(),
            source,
        })?;
    for batch in reader {
        let batch = batch.map_err(IoError::Arrow)?;
        let table = Table::from_batches(schema.clone(), &[batch])?.with_origin(path);
        f(&table)?;
    }
    Ok(())
}

fn open(path: &Path) -> Result<ParquetRecordBatchReaderBuilder<File>> {
    let file = File::open(path).map_err(|source| IoError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    ParquetRecordBatchReaderBuilder::try_new(file).map_err(|source| IoError::Parquet {
        path: path.to_path_buf(),
        source,
    })
}

fn collect(
    builder: ParquetRecordBatchReaderBuilder<File>,
    schema: Arc<Schema>,
    path: &Path,
) -> Result<Table> {
    let reader = builder.build().map_err(|source| IoError::Parquet {
        path: path.to_path_buf(),
        source,
    })?;
    let mut batches = Vec::new();
    for batch in reader {
        batches.push(batch.map_err(IoError::Arrow)?);
    }
    Ok(Table::from_batches(schema, &batches)?.with_origin(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write::write_parquet::write_parquet;

    #[test]
    fn batches_cover_the_file_in_order_with_the_projection() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nodes.parquet");
        let table = Table::from_columns(vec![
            ("a".into(), Table::f64_array((0..10).map(f64::from))),
            (
                "b".into(),
                Table::f64_array((0..10).map(|i| f64::from(i) * 2.0)),
            ),
        ])
        .unwrap();
        write_parquet(&table, &path).unwrap();

        let mut seen = Vec::new();
        for_each_parquet_batch(&path, Some(&["b"]), 4, |batch| {
            assert_eq!(batch.column_names(), vec!["b"]);
            assert!(batch.n_rows() <= 4);
            seen.extend(batch.f64_column("b")?);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            seen,
            (0..10).map(|i| f64::from(i) * 2.0).collect::<Vec<_>>()
        );
    }

    #[test]
    fn round_trips_a_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nodes.parquet");

        let table = Table::from_columns(vec![
            ("X_position".into(), Table::f64_array([1.0, 2.5, 4.0])),
            ("Y_position".into(), Table::f64_array([0.0, 1.5, 3.0])),
            ("Cluster".into(), Table::string_array(["A", "B", "A"])),
        ])
        .unwrap();
        write_parquet(&table, &path).unwrap();

        let loaded = read_parquet(&path).unwrap();
        assert_eq!(loaded.n_rows(), 3);
        assert_eq!(
            loaded.column_names(),
            vec!["X_position", "Y_position", "Cluster"]
        );
        assert_eq!(
            loaded.f64_column("X_position").unwrap(),
            vec![1.0, 2.5, 4.0]
        );
        assert_eq!(
            loaded.string_column("Cluster").unwrap(),
            vec!["A", "B", "A"]
        );
    }

    #[test]
    fn projection_reads_a_single_column() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nodes.parquet");
        let table = Table::from_columns(vec![
            ("x".into(), Table::f64_array([1.0, 2.0])),
            ("Cluster".into(), Table::string_array(["A", "B"])),
        ])
        .unwrap();
        write_parquet(&table, &path).unwrap();

        let projected = read_parquet_columns(&path, &["Cluster"]).unwrap();
        assert_eq!(projected.column_names(), vec!["Cluster"]);
        assert_eq!(projected.n_rows(), 2);
    }

    #[test]
    fn projecting_a_missing_column_names_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nodes.parquet");
        let table = Table::from_columns(vec![("x".into(), Table::f64_array([1.0]))]).unwrap();
        write_parquet(&table, &path).unwrap();

        let err = read_parquet_columns(&path, &["Cluster"]).unwrap_err();
        assert!(err.to_string().contains("Cluster"));
    }
}
