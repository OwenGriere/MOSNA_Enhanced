//! Port of `package/core/NAS/merge_niche_pheno.py::merge_niche_pheno`.

use std::path::Path;

use rayon::prelude::*;

use mosna_io::read::get_opener::{
    for_each_batch, read_table, read_table_columns, table_columns, table_rows, Extension,
};
use mosna_io::write::write_parquet::{write_parquet_atomic, AtomicParquetWriter};
use mosna_io::{SampleId, Table};

use crate::error::{CoreError, Result};

/// Write the niche label of every cell back into its nodes file.
///
/// `niches` is one label per cell, in the order the NAS feature table used —
/// the samples of `data_index` concatenated, each in file order. The vector is
/// split back across the samples and written as `column`, which is what lets
/// the network re-plot colour each cell by its niche.
///
/// The column is named after the run it came from — `niches_1-0-2` — rather
/// than `niches`, because a nodes file outlives the run that wrote into it: a
/// single name would mean every new set of settings silently replaced the
/// labels of the one before, and no two runs could be compared in the network
/// view.
///
/// The total length is checked against the cohort before anything is written:
/// a mismatch means the labels would be attributed to the wrong cells, and
/// nothing downstream could detect that.
pub fn merge_niche_pheno(
    net_dir: impl AsRef<Path>,
    data_index: &[SampleId],
    patient_column: &str,
    sample_column: Option<&str>,
    extension: Extension,
    column: &str,
    niches: &[u32],
) -> Result<()> {
    let net_dir = net_dir.as_ref();

    // First pass: how many cells each sample holds, from the file's own row
    // count rather than from its contents. This used to decode every column of
    // every file — the whole cohort read once, to learn only its shape.
    let paths: Vec<_> = data_index
        .iter()
        .map(|id| {
            net_dir.join(id.nodes_file_name(patient_column, sample_column, extension.as_str()))
        })
        .collect();
    let lengths: Vec<usize> = paths
        .par_iter()
        .map(|path| Ok(table_rows(path, extension)?))
        .collect::<Result<Vec<_>>>()?;

    let total: usize = lengths.iter().sum();
    if total != niches.len() {
        return Err(CoreError::shape(format!(
            "{} niche labels for {total} cells across {} sample(s)",
            niches.len(),
            data_index.len()
        )));
    }

    // Second pass: write each sample's slice back. The offsets are computed up
    // front so a file does not have to wait for the ones before it — each
    // sample owns a disjoint slice of the labels and a file of its own.
    let mut offsets = Vec::with_capacity(lengths.len());
    let mut running = 0usize;
    for length in &lengths {
        offsets.push(running);
        running += length;
    }

    // One file at a time, batch by batch: a nodes file with a column per gene
    // can be gigabytes, and they used to be read whole, every one of them at
    // once — one per core. Now at most one batch of one file is decoded, and
    // the file is rewritten as it is read.
    for ((path, &length), &offset) in paths.iter().zip(&lengths).zip(&offsets) {
        rewrite_with_column(path, extension, column, &niches[offset..offset + length])?;
    }
    Ok(())
}

/// Rewrite `path` with `labels` as `column`, added or replaced, batch by batch.
///
/// Always parquet: the network directory the pipelines write to is parquet,
/// and every later step reads it as such — which
/// `niche_cohort::require_writable_network` checks before any of this runs, so
/// a CSV directory is refused rather than overwritten with parquet bytes under
/// a `.csv` name.
///
/// Atomically, because these files are shared: another analysis, or the
/// interface's network view, may be reading this one right now, and a parquet
/// file is unreadable until its footer lands. The batches go to a scratch
/// file beside it, renamed over it once complete.
fn rewrite_with_column(
    path: &Path,
    extension: Extension,
    column: &str,
    labels: &[u32],
) -> Result<()> {
    let width = table_columns(path, extension)?.len() + 1;
    rewrite_in_batches(
        path,
        extension,
        column,
        labels,
        crate::nas::variable_features::batch_rows(width),
    )
}

/// [`rewrite_with_column`] with `rows` per batch.
fn rewrite_in_batches(
    path: &Path,
    extension: Extension,
    column: &str,
    labels: &[u32],
    rows: usize,
) -> Result<()> {
    let names = table_columns(path, extension)?;
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();

    let mut writer = AtomicParquetWriter::create(path, &[])?;
    let mut offset = 0usize;
    for_each_batch(path, extension, &refs, rows, |batch| {
        let n = batch.n_rows();
        let end = offset + n;
        if end > labels.len() {
            return Err(mosna_io::IoError::invalid(format!(
                "{} has more rows than its footer said",
                path.display()
            )));
        }
        let mut batch = batch.clone();
        batch.set_column(
            column,
            Table::u32_array(labels[offset..end].iter().copied()),
        )?;
        writer.write(&batch)?;
        offset = end;
        Ok(())
    })?;
    if offset != labels.len() {
        return Err(CoreError::shape(format!(
            "{} holds {offset} rows, {} labels were meant for it",
            path.display(),
            labels.len()
        )));
    }
    if offset == 0 {
        // No batch at all: an empty sample still gets its (empty) column.
        let mut table = read_table(path, extension)?;
        table.set_column(column, Table::u32_array(std::iter::empty()))?;
        write_parquet_atomic(&table, path)?;
        return Ok(());
    }
    writer.finish()?;
    Ok(())
}

/// Number of cells in each sample, without decoding the whole file.
///
/// Used by the pipelines to size the niche vector before clustering.
pub fn sample_lengths(
    net_dir: impl AsRef<Path>,
    data_index: &[SampleId],
    patient_column: &str,
    sample_column: Option<&str>,
    extension: Extension,
    any_column: &str,
) -> Result<Vec<usize>> {
    let net_dir = net_dir.as_ref();
    data_index
        .iter()
        .map(|id| {
            let path =
                net_dir.join(id.nodes_file_name(patient_column, sample_column, extension.as_str()));
            Ok(read_table_columns(&path, extension, &[any_column])?.n_rows())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mosna_testkit::fixtures::cohort;

    #[test]
    fn splits_the_labels_across_the_samples() {
        let fixture = cohort(2, 4, &["A", "B"]);
        let index = vec![
            SampleId::with_sample("1", "1"),
            SampleId::with_sample("2", "1"),
        ];
        let niches: Vec<u32> = vec![0, 0, 0, 0, 1, 1, 1, 1];

        merge_niche_pheno(
            fixture.dir(),
            &index,
            "patient",
            Some("sample"),
            Extension::Parquet,
            "niches_1-1-1",
            &niches,
        )
        .unwrap();

        for (position, id) in index.iter().enumerate() {
            let path = fixture
                .dir()
                .join(id.nodes_file_name("patient", Some("sample"), "parquet"));
            let table = read_table(&path, Extension::Parquet).unwrap();
            let written = table.f64_column("niches_1-1-1").unwrap();
            assert!(written.iter().all(|&v| v == position as f64));
        }
    }

    /// A file rewritten batch by batch is the file rewritten whole: every row,
    /// in order, every original column, and the labels where they belong —
    /// and writing the same run again replaces its column rather than adding
    /// a second one.
    #[test]
    fn a_file_larger_than_a_batch_is_rewritten_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let n = 2000;
        let mut columns = vec![(
            "cell".to_string(),
            Table::f64_array((0..n).map(|i| i as f64)),
        )];
        for c in 0..3 {
            columns.push((
                format!("g{c}"),
                Table::f64_array((0..n).map(move |i| (i * c) as f64)),
            ));
        }
        let path = dir.path().join("nodes_patient-1.parquet");
        mosna_io::write::write_parquet::write_parquet(
            &Table::from_columns(columns).unwrap(),
            &path,
        )
        .unwrap();

        // Eight batches of 256: the size a file with a column per gene gets.
        let labels: Vec<u32> = (0..n as u32).map(|i| i % 7).collect();
        for _ in 0..2 {
            rewrite_in_batches(&path, Extension::Parquet, "niches", &labels, 256).unwrap();
        }

        let back = read_table(&path, Extension::Parquet).unwrap();
        assert_eq!(back.n_rows(), n);
        assert_eq!(
            back.column_names(),
            vec!["cell", "g0", "g1", "g2", "niches"]
        );
        let cells = back.f64_column("cell").unwrap();
        assert!(cells.iter().enumerate().all(|(i, &v)| v == i as f64));
        let written = back.f64_column("niches").unwrap();
        assert!(written.iter().zip(&labels).all(|(&w, &l)| w == l as f64));
        // No scratch file is left beside it.
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    /// An empty sample still receives its column.
    #[test]
    fn an_empty_sample_gets_an_empty_column() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nodes_patient-1.parquet");
        let table = Table::from_columns(vec![("cell".into(), Table::f64_array([]))]).unwrap();
        mosna_io::write::write_parquet::write_parquet(&table, &path).unwrap();
        rewrite_with_column(&path, Extension::Parquet, "niches", &[]).unwrap();
        let back = read_table(&path, Extension::Parquet).unwrap();
        assert!(back.has_column("niches"));
        assert_eq!(back.n_rows(), 0);
    }

    #[test]
    fn the_original_columns_survive() {
        let fixture = cohort(1, 5, &["A"]);
        let index = vec![SampleId::with_sample("1", "1")];
        merge_niche_pheno(
            fixture.dir(),
            &index,
            "patient",
            Some("sample"),
            Extension::Parquet,
            "niches_1-1-1",
            &[0, 1, 2, 3, 4],
        )
        .unwrap();

        let table = read_table(
            fixture.dir().join("nodes_patient-1_sample-1.parquet"),
            Extension::Parquet,
        )
        .unwrap();
        assert_eq!(
            table.column_names(),
            vec!["X_position", "Y_position", "Cluster", "niches_1-1-1"]
        );
    }

    #[test]
    fn a_length_mismatch_is_refused_before_writing() {
        let fixture = cohort(1, 5, &["A"]);
        let index = vec![SampleId::with_sample("1", "1")];

        let err = merge_niche_pheno(
            fixture.dir(),
            &index,
            "patient",
            Some("sample"),
            Extension::Parquet,
            "niches_1-1-1",
            &[0, 1],
        )
        .unwrap_err();
        assert!(err.to_string().contains('2') && err.to_string().contains('5'));

        // Nothing was written.
        let table = read_table(
            fixture.dir().join("nodes_patient-1_sample-1.parquet"),
            Extension::Parquet,
        )
        .unwrap();
        assert!(!table.has_column("niches_1-1-1"));
    }

    #[test]
    fn sample_lengths_reports_the_row_counts() {
        let fixture = cohort(3, 7, &["A"]);
        let index = vec![
            SampleId::with_sample("1", "1"),
            SampleId::with_sample("2", "1"),
            SampleId::with_sample("3", "1"),
        ];
        let lengths = sample_lengths(
            fixture.dir(),
            &index,
            "patient",
            Some("sample"),
            Extension::Parquet,
            "Cluster",
        )
        .unwrap();
        assert_eq!(lengths, vec![7, 7, 7]);
    }
}
