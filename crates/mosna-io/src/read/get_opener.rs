//! Port of `package/utils/read_extension.py::get_opener`.

use std::path::Path;

use crate::error::{IoError, Result};
use crate::read::{read_csv, read_parquet};
use crate::table::Table;

/// The three table formats the application supports.
///
/// Mirrors the `if extension == "csv" / "parquet" / "tsv"` dispatch of
/// `get_opener`, with the difference that an unknown extension is reported as
/// an error instead of returning `None` and failing later with
/// `TypeError: 'NoneType' object is not callable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extension {
    Csv,
    Tsv,
    Parquet,
}

impl Extension {
    /// Parse an extension string as written in the configuration.
    pub fn parse(extension: &str) -> Result<Self> {
        match extension.trim().trim_start_matches('.') {
            "csv" => Ok(Extension::Csv),
            "tsv" => Ok(Extension::Tsv),
            "parquet" => Ok(Extension::Parquet),
            other => Err(IoError::UnsupportedExtension(other.to_string())),
        }
    }

    /// The extension as it appears in file names, without a dot.
    pub fn as_str(self) -> &'static str {
        match self {
            Extension::Csv => "csv",
            Extension::Tsv => "tsv",
            Extension::Parquet => "parquet",
        }
    }

    /// Field separator for the delimited formats.
    fn delimiter(self) -> u8 {
        match self {
            Extension::Tsv => b'\t',
            _ => b',',
        }
    }
}

/// Read a whole table, dispatching on the configured extension.
pub fn read_table(path: impl AsRef<Path>, extension: Extension) -> Result<Table> {
    match extension {
        Extension::Parquet => read_parquet::read_parquet(path),
        Extension::Csv | Extension::Tsv => read_csv::read_delimited(path, extension.delimiter()),
    }
}

/// The column names of a table, without reading its values.
///
/// Parquet answers from its footer and the delimited formats from their header
/// line, so asking which columns a sample has costs the same whatever its size.
pub fn table_columns(path: impl AsRef<Path>, extension: Extension) -> Result<Vec<String>> {
    match extension {
        Extension::Parquet => read_parquet::read_parquet_column_names(path),
        Extension::Csv | Extension::Tsv => {
            read_csv::read_delimited_headers(path, extension.delimiter())
        }
    }
}

/// How many rows a table holds.
///
/// Parquet answers from its footer, without decoding a single value. The
/// delimited formats have no such header, so they are read in full — the count
/// is exact either way, only the cost differs.
pub fn table_rows(path: impl AsRef<Path>, extension: Extension) -> Result<usize> {
    match extension {
        Extension::Parquet => read_parquet::read_parquet_rows(path),
        Extension::Csv | Extension::Tsv => {
            Ok(read_csv::read_delimited(path, extension.delimiter())?.n_rows())
        }
    }
}

/// Read only the named columns.
///
/// For parquet this pushes the projection into the reader, so unrelated columns
/// are never decoded — the equivalent of `pd.read_parquet(path, columns=[...])`
/// used by `find_all_pheno` and `merge_niche_pheno`. Delimited formats have to
/// be parsed in full either way.
pub fn read_table_columns(
    path: impl AsRef<Path>,
    extension: Extension,
    columns: &[&str],
) -> Result<Table> {
    match extension {
        Extension::Parquet => read_parquet::read_parquet_columns(path, columns),
        Extension::Csv | Extension::Tsv => read_csv::read_delimited(path, extension.delimiter()),
    }
}

/// Read `columns` batch by batch, dispatching on the extension.
///
/// Parquet is read `batch_rows` rows at a time with the projection pushed into
/// the reader. The delimited formats cannot be read by halves here: they are
/// parsed in full and handed over as one batch.
pub fn for_each_batch(
    path: impl AsRef<Path>,
    extension: Extension,
    columns: &[&str],
    batch_rows: usize,
    f: impl FnMut(&Table) -> Result<()>,
) -> Result<()> {
    match extension {
        Extension::Parquet => {
            read_parquet::for_each_parquet_batch(path, Some(columns), batch_rows, f)
        }
        Extension::Csv | Extension::Tsv => {
            let mut f = f;
            f(&read_csv::read_delimited(path, extension.delimiter())?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A delimited file cannot be read by halves: it comes as one batch.
    #[test]
    fn a_csv_is_one_batch() {
        let dir = tempfile::tempdir().unwrap();
        let csv = dir.path().join("nodes.csv");
        std::fs::write(&csv, "a,b\n1,2\n3,4\n5,6\n").unwrap();
        let mut sizes = Vec::new();
        for_each_batch(&csv, Extension::Csv, &["a"], 1, |batch| {
            sizes.push(batch.n_rows());
            Ok(())
        })
        .unwrap();
        assert_eq!(sizes, vec![3]);
    }

    #[test]
    fn known_extensions_parse() {
        assert_eq!(Extension::parse("csv").unwrap(), Extension::Csv);
        assert_eq!(Extension::parse("parquet").unwrap(), Extension::Parquet);
        assert_eq!(Extension::parse(".tsv").unwrap(), Extension::Tsv);
    }

    #[test]
    fn column_names_come_without_the_values() {
        let dir = tempfile::tempdir().unwrap();
        let csv = dir.path().join("nodes.csv");
        std::fs::write(&csv, "X,Y,Cluster\n0,1,a\n2,3,b\n").unwrap();
        assert_eq!(
            table_columns(&csv, Extension::Csv).unwrap(),
            ["X", "Y", "Cluster"]
        );

        let table = Table::from_columns(vec![
            ("X".into(), Table::f64_array([0.0, 1.0])),
            ("phenotype".into(), Table::string_array(["a", "b"])),
        ])
        .unwrap();
        let parquet = dir.path().join("nodes.parquet");
        crate::write::write_parquet::write_parquet(&table, &parquet).unwrap();
        assert_eq!(
            table_columns(&parquet, Extension::Parquet).unwrap(),
            ["X", "phenotype"]
        );
    }

    #[test]
    fn unknown_extension_is_an_error_not_a_silent_none() {
        let err = Extension::parse("xlsx").unwrap_err();
        assert!(err.to_string().contains("xlsx"));
    }
}
