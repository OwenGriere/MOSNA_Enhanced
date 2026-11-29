//! Port of `neighbors.py::compute_spatial_omic_features_{single,all}_network(s)`.

use std::path::{Path, PathBuf};

use mosna_io::read::get_opener::{
    read_table, read_table_columns, table_columns, table_rows, Extension,
};
use mosna_io::read::read_parquet::{
    for_each_parquet_batch, read_parquet_column_names, read_parquet_rows,
};
use mosna_io::write::write_parquet::AtomicParquetWriter;
use mosna_io::{SampleId, Table};

use crate::error::{CoreError, Result};
use crate::nas::make_features_nas::{make_features_nas_into, nas_column_names};
use crate::nas::onehot::one_hot;

/// Everything the feature computation needs besides the sample to process.
#[derive(Debug, Clone)]
pub struct SofOptions {
    /// Directory holding the `nodes_*` and `edges_*` files.
    pub net_dir: PathBuf,
    pub extension: Extension,
    pub patient_column: String,
    pub sample_column: Option<String>,
    /// Column(s) aggregated over each neighbourhood.
    pub attributes_col: Vec<String>,
    /// Feature names in the output, fixed across the cohort.
    pub use_attributes: Vec<String>,
    /// One-hot encode `attributes_col[0]` before aggregating.
    pub make_onehot: bool,
    pub order: usize,
    pub stat_names: Vec<String>,
    pub var_sep: String,
    pub add_sample_info: bool,
    /// Where the time spent aggregating is added up, when someone is
    /// measuring it — the feature computation only, not the reading of the
    /// network files around it.
    pub compute_clock: Option<std::sync::Arc<crate::timing::ComputeClock>>,
}

impl SofOptions {
    fn sample_column(&self) -> Option<&str> {
        self.sample_column.as_deref()
    }
}

/// The aggregated feature table for one or many networks.
#[derive(Debug, Clone)]
pub struct VarAggreg {
    /// Names of the feature columns, e.g. `["cancer mean", "cancer std"]`.
    pub column_names: Vec<String>,
    /// Row-major features, `n_rows * column_names.len()`, in single precision:
    /// the one copy of the cohort table the analysis holds. Every consumer
    /// reads single precision — both UMAP modes, the leiden graph — so double
    /// would only double the largest allocation of the run.
    pub values: Vec<f32>,
    pub n_rows: usize,
    /// Patient id of each row.
    pub patients: Vec<String>,
    /// Sample id of each row, when the dataset has two levels.
    pub samples: Vec<Option<String>>,
}

impl VarAggreg {
    pub fn n_columns(&self) -> usize {
        self.column_names.len()
    }

    pub fn row(&self, i: usize) -> &[f32] {
        let w = self.n_columns();
        &self.values[i * w..(i + 1) * w]
    }

    /// The matrix handed to the dimensionality reduction and clustering: the
    /// aggregated features, and nothing else.
    ///
    /// # The ids are metadata, not variables
    ///
    /// The Python reference feeds them to the reducer. `aggregated_niches`
    /// calls `get_clusterer(data=var_aggreg.values, ...)`, and `var_aggreg`
    /// still carries the `patient` and `sample` columns that
    /// `compute_spatial_omic_features_*` appended for bookkeeping — so those two
    /// columns reach `UMAP.fit_transform` as ordinary numeric variables. They
    /// then dominate the distance, because a patient id runs 1, 2, 3, 4 while a
    /// neighbourhood composition runs 0 to 1: measured on a four-sample cohort,
    /// the resulting partition matches the sample of origin at ARI 0.64 and the
    /// planted niches at ARI 0.02.
    ///
    /// An identifier is not a measurement, so it is dropped here. The row order
    /// is what ties a feature vector back to its cell, and that order is
    /// preserved: [`VarAggreg::patients`] and [`VarAggreg::samples`] keep the
    /// pair for every row, [`VarAggreg::to_table`] writes them next to the
    /// features, and `merge_niche_pheno` walks the same index to put each label
    /// on the cell it came from.
    ///
    /// Dropping them also removes a failure mode: an id that is not a number —
    /// `P01`, a barcode — used to arrive as `NaN` in this matrix and take the
    /// whole analysis down with it.
    ///
    /// Borrowed rather than cloned: on a twelve-million-cell cohort the feature
    /// table is a gigabyte, and the reduction reads it without needing to own
    /// it. A caller that does need an owned copy — the unreduced path, which
    /// hands this matrix straight to the clusterer — takes one itself.
    pub fn clustering_matrix(&self) -> (&[f32], usize) {
        (&self.values, self.n_columns())
    }

    /// The `(patient, sample)` pair of each row, deduplicated in first-seen
    /// order — the equivalent of `var_aggreg[[id1, id2]].drop_duplicates()`.
    pub fn unique_sample_ids(&self) -> Vec<SampleId> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for i in 0..self.n_rows {
            let id = SampleId {
                patient: self.patients[i].clone(),
                sample: self.samples[i].clone(),
            };
            if seen.insert(id.clone()) {
                out.push(id);
            }
        }
        out
    }

    /// Convert to a table for caching as `var_aggreg.parquet`.
    pub fn to_table(&self, patient_column: &str, sample_column: Option<&str>) -> Result<Table> {
        let mut pairs: Vec<(String, arrow_array_ref::ArrayRef)> = Vec::new();
        let width = self.n_columns();
        for (col, name) in self.column_names.iter().enumerate() {
            let values: Vec<f32> = (0..self.n_rows)
                .map(|row| self.values[row * width + col])
                .collect();
            pairs.push((name.clone(), Table::f32_array(values)));
        }
        pairs.push((
            patient_column.to_string(),
            Table::string_array(self.patients.iter()),
        ));
        if let Some(sample_column) = sample_column {
            pairs.push((
                sample_column.to_string(),
                Table::string_array(self.samples.iter().map(|s| s.clone().unwrap_or_default())),
            ));
        }
        Table::from_columns(pairs).map_err(|e| CoreError::shape(e.to_string()))
    }

    /// Read back a cached `var_aggreg.parquet`.
    pub fn from_table(
        table: &Table,
        patient_column: &str,
        sample_column: Option<&str>,
    ) -> Result<Self> {
        let column_names: Vec<String> = table
            .column_names()
            .into_iter()
            .filter(|name| *name != patient_column && Some(*name) != sample_column)
            .map(str::to_string)
            .collect();

        let n_rows = table.n_rows();
        let width = column_names.len();
        let mut values = vec![0.0f32; n_rows * width];
        for (col, name) in column_names.iter().enumerate() {
            table.f32_column_into(name, |row, value| values[row * width + col] = value)?;
        }

        let patients = table.string_column(patient_column)?;
        let samples = match sample_column {
            Some(name) => table.opt_string_column(name)?,
            None => vec![None; n_rows],
        };

        Ok(Self {
            column_names,
            values,
            n_rows,
            patients,
            samples,
        })
    }
}

impl VarAggreg {
    /// Write the table as the `var_aggreg` cache, batches of
    /// [`cache_batch_rows`] rows, so no second copy of it is ever built — the whole-table
    /// [`Self::to_table`] would make one in Arrow's columnar layout.
    pub fn write_parquet_cache(
        &self,
        path: &Path,
        metadata: &[(String, String)],
        patient_column: &str,
        sample_column: Option<&str>,
    ) -> Result<()> {
        let rows = cache_batch_rows(self.n_columns());
        self.write_cache_in(path, metadata, patient_column, sample_column, rows)
    }

    fn write_cache_in(
        &self,
        path: &Path,
        metadata: &[(String, String)],
        patient_column: &str,
        sample_column: Option<&str>,
        batch: usize,
    ) -> Result<()> {
        let width = self.n_columns();
        let mut writer = AtomicParquetWriter::create(path, metadata)?;
        let mut start = 0;
        loop {
            let end = (start + batch).min(self.n_rows);
            let mut pairs: Vec<(String, arrow_array_ref::ArrayRef)> = Vec::with_capacity(width + 2);
            for (col, name) in self.column_names.iter().enumerate() {
                let values = (start..end).map(|row| self.values[row * width + col]);
                pairs.push((name.clone(), Table::f32_array(values)));
            }
            pairs.push((
                patient_column.to_string(),
                Table::string_array(self.patients[start..end].iter()),
            ));
            if let Some(sample_column) = sample_column {
                pairs.push((
                    sample_column.to_string(),
                    Table::string_array(
                        self.samples[start..end]
                            .iter()
                            .map(|s| s.clone().unwrap_or_default()),
                    ),
                ));
            }
            let batch = Table::from_columns(pairs).map_err(|e| CoreError::shape(e.to_string()))?;
            writer.write(&batch)?;
            start = end;
            if start >= self.n_rows {
                break;
            }
        }
        writer.finish()?;
        Ok(())
    }

    /// Read back a cache written by [`Self::write_parquet_cache`] — or by an
    /// earlier version, in double precision — batch by batch into a table
    /// sized from the footer, so the file is never held whole beside it.
    pub fn read_parquet_cache(
        path: &Path,
        patient_column: &str,
        sample_column: Option<&str>,
    ) -> Result<Self> {
        let width = read_parquet_column_names(path)?.len();
        Self::read_cache_in(path, patient_column, sample_column, cache_batch_rows(width))
    }

    fn read_cache_in(
        path: &Path,
        patient_column: &str,
        sample_column: Option<&str>,
        batch: usize,
    ) -> Result<Self> {
        let column_names: Vec<String> = read_parquet_column_names(path)?
            .into_iter()
            .filter(|name| name != patient_column && Some(name.as_str()) != sample_column)
            .collect();
        let n_rows = read_parquet_rows(path)?;
        let width = column_names.len();
        let mut values = vec![0.0f32; n_rows * width];
        let mut patients = Vec::with_capacity(n_rows);
        let mut samples = Vec::with_capacity(n_rows);
        let mut offset = 0usize;
        for_each_parquet_batch(path, None, batch, |batch| {
            let rows = batch.n_rows();
            if offset + rows > n_rows {
                return Err(mosna_io::IoError::invalid("more rows than the footer says"));
            }
            for (col, name) in column_names.iter().enumerate() {
                batch.f32_column_into(name, |row, value| {
                    values[(offset + row) * width + col] = value;
                })?;
            }
            patients.extend(batch.string_column(patient_column)?);
            match sample_column {
                Some(name) => samples.extend(batch.opt_string_column(name)?),
                None => samples.extend(std::iter::repeat_n(None, rows)),
            }
            offset += rows;
            Ok(())
        })?;
        if offset != n_rows {
            return Err(CoreError::shape(format!(
                "{} holds {offset} rows, its footer says {n_rows}",
                path.display()
            )));
        }
        Ok(Self {
            column_names,
            values,
            n_rows,
            patients,
            samples,
        })
    }
}

/// Rows per batch when the feature table is written to or read from its
/// cache: about [`crate::nas::variable_features::BATCH_VALUES`] values, so a
/// batch stays a few hundred megabytes however wide the table is.
pub fn cache_batch_rows(width: usize) -> usize {
    crate::nas::variable_features::batch_rows(width)
}

/// Compute the NAS features of one network.
pub fn compute_spatial_omic_features_single_network(
    options: &SofOptions,
    sample: &SampleId,
) -> Result<VarAggreg> {
    let column_names = nas_column_names(
        &options.use_attributes,
        &options.stat_names,
        &options.var_sep,
    );
    let n_obs = table_rows(nodes_path(options, sample), options.extension)?;
    let mut values = vec![0.0f32; n_obs * column_names.len()];
    compute_single_into(options, sample, n_obs, &mut values)?;
    Ok(VarAggreg {
        column_names,
        values,
        n_rows: n_obs,
        patients: vec![sample.patient.clone(); n_obs],
        samples: vec![sample.sample.clone(); n_obs],
    })
}

fn nodes_path(options: &SofOptions, sample: &SampleId) -> PathBuf {
    options.net_dir.join(sample.nodes_file_name(
        &options.patient_column,
        options.sample_column(),
        options.extension.as_str(),
    ))
}

/// One sample's features, written into its rows of the cohort table.
///
/// Only the columns aggregated are read from the nodes file, and a numeric
/// column already stored as doubles without nulls is aggregated from Arrow's
/// own buffer: the sample's attributes exist once, not twice.
fn compute_single_into(
    options: &SofOptions,
    sample: &SampleId,
    n_obs: usize,
    out: &mut [f32],
) -> Result<()> {
    let nodes_path = nodes_path(options, sample);
    let edges_path = options.net_dir.join(sample.edges_file_name(
        &options.patient_column,
        options.sample_column(),
        options.extension.as_str(),
    ));

    let wanted: Vec<String> = if options.make_onehot {
        vec![options.attributes_col.first().cloned().ok_or_else(|| {
            CoreError::invalid(
                "`attributes_col` has to be of length 1 to make dummy variables".to_string(),
            )
        })?]
    } else {
        // Python fills a missing attribute with zeros via `nodes[col] = 0`;
        // the column stays present and inert, so it is not read.
        let present: std::collections::HashSet<String> =
            table_columns(&nodes_path, options.extension)?
                .into_iter()
                .collect();
        options
            .use_attributes
            .iter()
            .filter(|name| present.contains(*name))
            .cloned()
            .collect()
    };
    let wanted_refs: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let nodes = read_table_columns(&nodes_path, options.extension, &wanted_refs)?;
    if nodes.n_rows() != n_obs {
        return Err(CoreError::shape(format!(
            "{} has {} rows, its footer said {n_obs}",
            nodes_path.display(),
            nodes.n_rows()
        )));
    }
    let edges = read_table(&edges_path, options.extension)?;
    let pairs = edges.edges()?;
    drop(edges);

    let mut compute = move || -> Result<()> {
        let owned: Vec<Vec<f64>>;
        let zeros = vec![0.0f64; n_obs];
        let columns: Vec<&[f64]> = if options.make_onehot {
            let labels = nodes.opt_string_column(&wanted[0])?;
            let n_var = options.use_attributes.len();
            let rows = one_hot(&labels, &options.use_attributes);
            owned = (0..n_var)
                .map(|v| (0..n_obs).map(|i| rows[i * n_var + v]).collect())
                .collect();
            owned.iter().map(Vec::as_slice).collect()
        } else {
            let mut converted: Vec<(usize, Vec<f64>)> = Vec::new();
            for (col, name) in options.use_attributes.iter().enumerate() {
                if let Some(array) = nodes.column(name) {
                    if borrowable(array).is_none() {
                        let values = nodes.f64_column(name)?;
                        if values.len() != n_obs {
                            return Err(CoreError::shape(format!(
                                "column `{name}` of {} has {} rows, expected {n_obs}",
                                nodes_path.display(),
                                values.len()
                            )));
                        }
                        converted.push((col, values));
                    }
                }
            }
            owned = converted.into_iter().map(|(_, v)| v).collect();
            let mut next_owned = owned.iter();
            options
                .use_attributes
                .iter()
                .map(|name| match nodes.column(name) {
                    Some(array) => match borrowable(array) {
                        Some(slice) => slice,
                        None => next_owned.next().expect("converted above").as_slice(),
                    },
                    None => zeros.as_slice(),
                })
                .collect()
        };
        make_features_nas_into(
            &columns,
            n_obs,
            &pairs,
            options.order,
            options.stat_names.len() > 1,
            out,
        );
        Ok(())
    };
    match &options.compute_clock {
        Some(clock) => clock.measure_for(sample, compute),
        None => compute(),
    }
}

/// A column's values as they sit in Arrow's buffer, when they are doubles
/// with no nulls; anything else has to be converted.
fn borrowable(array: &arrow_array_ref::ArrayRef) -> Option<&[f64]> {
    use arrow_array::Array;
    let doubles = array.as_any().downcast_ref::<arrow_array::Float64Array>()?;
    (doubles.null_count() == 0).then(|| doubles.values().as_ref())
}

/// Compute the NAS features of every network and stack them.
///
/// The Python runs one `joblib` worker per sample. This uses a rayon parallel
/// map over the same unit of work, so the per-sample cost is unchanged and the
/// results are concatenated in the deterministic order of `data_index` rather
/// than in completion order.
pub fn compute_spatial_omic_features_all_networks(
    options: &SofOptions,
    data_index: &[SampleId],
    progress: &(dyn Fn(usize, usize) + Sync),
) -> Result<VarAggreg> {
    if data_index.is_empty() {
        return Err(CoreError::invalid(format!(
            "no network files found in {}",
            options.net_dir.display()
        )));
    }

    // Sized from the footers before anything is computed: the cohort table is
    // allocated once, and each sample writes its own rows of it.
    let column_names = nas_column_names(
        &options.use_attributes,
        &options.stat_names,
        &options.var_sep,
    );
    let width = column_names.len();
    let rows: Vec<usize> = data_index
        .iter()
        .map(|sample| table_rows(nodes_path(options, sample), options.extension))
        .collect::<mosna_io::Result<_>>()?;
    let n_rows: usize = rows.iter().sum();
    let mut values = vec![0.0f32; n_rows * width];
    let mut patients = Vec::with_capacity(n_rows);
    let mut samples = Vec::with_capacity(n_rows);

    // One sample at a time, every core on its rows: only one sample's
    // attributes are ever in memory, where one per core used to be — the
    // difference between a sample's gene columns and sixteen of them.
    let total = data_index.len();
    let mut rest = values.as_mut_slice();
    for (done, (sample, &n_obs)) in data_index.iter().zip(&rows).enumerate() {
        let (mine, tail) = std::mem::take(&mut rest).split_at_mut(n_obs * width);
        rest = tail;
        compute_single_into(options, sample, n_obs, mine)?;
        patients.extend(std::iter::repeat_n(sample.patient.clone(), n_obs));
        samples.extend(std::iter::repeat_n(sample.sample.clone(), n_obs));
        progress(done + 1, total);
    }

    Ok(VarAggreg {
        column_names,
        values,
        n_rows,
        patients,
        samples,
    })
}

/// Re-export so the `to_table` signature does not leak an Arrow dependency
/// name into this module's public surface.
mod arrow_array_ref {
    pub use arrow_array::ArrayRef;
}

#[cfg(test)]
mod tests {
    use super::*;
    use mosna_io::write::write_parquet::write_parquet;

    fn options(dir: &Path) -> SofOptions {
        SofOptions {
            net_dir: dir.to_path_buf(),
            extension: Extension::Parquet,
            patient_column: "patient".into(),
            sample_column: Some("sample".into()),
            attributes_col: vec!["Cluster".into()],
            use_attributes: vec!["A".into(), "B".into()],
            make_onehot: true,
            order: 1,
            stat_names: vec!["mean".into(), "std".into()],
            var_sep: " ".into(),
            add_sample_info: true,
            compute_clock: None,
        }
    }

    /// Write a three-cell path network whose phenotypes are A, B, A.
    fn write_network(dir: &Path, patient: &str, sample: &str) {
        let nodes = Table::from_columns(vec![
            ("X".into(), Table::f64_array([0.0, 1.0, 2.0])),
            ("Y".into(), Table::f64_array([0.0, 0.0, 0.0])),
            ("Cluster".into(), Table::string_array(["A", "B", "A"])),
        ])
        .unwrap();
        let edges = Table::from_edges(&[(0, 1), (1, 2)]).unwrap();
        write_parquet(
            &nodes,
            dir.join(format!("nodes_patient-{patient}_sample-{sample}.parquet")),
        )
        .unwrap();
        write_parquet(
            &edges,
            dir.join(format!("edges_patient-{patient}_sample-{sample}.parquet")),
        )
        .unwrap();
    }

    fn aggreg(n_rows: usize) -> VarAggreg {
        VarAggreg {
            column_names: vec!["a mean".into(), "b mean".into()],
            values: (0..n_rows * 2).map(|i| i as f32 * 0.25).collect(),
            n_rows,
            patients: (0..n_rows).map(|i| format!("p{}", i % 3)).collect(),
            samples: (0..n_rows).map(|i| Some(format!("s{}", i % 2))).collect(),
        }
    }

    /// Written and read back over many batches, the table is the table: same
    /// values in the same rows, the ids with them, the metadata in the footer.
    #[test]
    fn the_cache_round_trips_across_batches() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("var_aggreg_1.parquet");
        let table = aggreg(1000);
        let meta = [("mosna.source".to_string(), "x".to_string())];
        table
            .write_cache_in(&path, &meta, "patient", Some("sample"), 64)
            .unwrap();
        let back = VarAggreg::read_cache_in(&path, "patient", Some("sample"), 37).unwrap();
        assert_eq!(back.column_names, table.column_names);
        assert_eq!(back.values, table.values);
        assert_eq!(back.patients, table.patients);
        assert_eq!(back.samples, table.samples);
        assert_eq!(
            mosna_io::read::read_parquet::read_parquet_key(&path, "mosna.source")
                .unwrap()
                .as_deref(),
            Some("x")
        );
        // The public pair agrees with it.
        let again = VarAggreg::read_parquet_cache(&path, "patient", Some("sample")).unwrap();
        assert_eq!(again.values, table.values);
    }

    /// A cache an earlier version wrote, in double precision and without a
    /// sample level, is still read.
    #[test]
    fn a_double_precision_cache_from_before_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.parquet");
        let old = Table::from_columns(vec![
            ("a mean".into(), Table::f64_array([0.5, 1.5, 2.5])),
            ("patient".into(), Table::string_array(["1", "1", "2"])),
        ])
        .unwrap();
        write_parquet(&old, &path).unwrap();
        let back = VarAggreg::read_parquet_cache(&path, "patient", None).unwrap();
        assert_eq!(back.values, vec![0.5f32, 1.5, 2.5]);
        assert_eq!(back.samples, vec![None, None, None]);
    }

    /// Numeric columns are aggregated whatever their storage: doubles read in
    /// place, integers converted, a column the sample lacks as zeros — the
    /// same numbers the row-major reference gives, narrowed.
    #[test]
    fn numeric_columns_are_aggregated_whatever_their_storage() {
        let dir = tempfile::tempdir().unwrap();
        let nodes = Table::from_columns(vec![
            ("d".into(), Table::f64_array([1.0, 4.0, 10.0])),
            ("i".into(), Table::i64_array([2, 0, 7])),
        ])
        .unwrap();
        write_parquet(&nodes, dir.path().join("nodes_patient-1_sample-1.parquet")).unwrap();
        write_parquet(
            &Table::from_edges(&[(0, 1), (1, 2)]).unwrap(),
            dir.path().join("edges_patient-1_sample-1.parquet"),
        )
        .unwrap();
        let mut opts = options(dir.path());
        opts.make_onehot = false;
        opts.attributes_col = vec!["d".into(), "missing".into(), "i".into()];
        opts.use_attributes = opts.attributes_col.clone();

        let got =
            compute_spatial_omic_features_single_network(&opts, &SampleId::with_sample("1", "1"))
                .unwrap();

        let x = [1.0, 0.0, 2.0, 4.0, 0.0, 0.0, 10.0, 0.0, 7.0];
        let reference = crate::nas::make_features_nas(
            &x,
            3,
            &[(0, 1), (1, 2)],
            1,
            &opts.use_attributes,
            &opts.stat_names,
            " ",
        );
        assert_eq!(got.column_names, reference.column_names);
        let narrowed: Vec<f32> = reference.values.iter().map(|&v| v as f32).collect();
        assert_eq!(got.values, narrowed);
    }

    #[test]
    fn one_hot_features_have_the_expected_columns_and_values() {
        let dir = tempfile::tempdir().unwrap();
        write_network(dir.path(), "1", "1");

        let aggreg = compute_spatial_omic_features_single_network(
            &options(dir.path()),
            &SampleId::with_sample("1", "1"),
        )
        .unwrap();

        assert_eq!(
            aggreg.column_names,
            vec!["A mean", "B mean", "A std", "B std"]
        );
        assert_eq!(aggreg.n_rows, 3);

        // Node 0 (A) neighbours node 1 (B): its window is {A, B}, so each
        // indicator averages 0.5.
        assert!((aggreg.row(0)[0] - 0.5).abs() < 1e-12);
        assert!((aggreg.row(0)[1] - 0.5).abs() < 1e-12);
        // Node 1 (B) sees {A, B, A}: two thirds A, one third B.
        assert!((aggreg.row(1)[0] - 2.0 / 3.0).abs() < 1e-12);
        assert!((aggreg.row(1)[1] - 1.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn every_row_carries_its_sample_identity() {
        let dir = tempfile::tempdir().unwrap();
        write_network(dir.path(), "7", "3");

        let aggreg = compute_spatial_omic_features_single_network(
            &options(dir.path()),
            &SampleId::with_sample("7", "3"),
        )
        .unwrap();
        assert!(aggreg.patients.iter().all(|p| p == "7"));
        assert!(aggreg.samples.iter().all(|s| s.as_deref() == Some("3")));
        assert_eq!(
            aggreg.unique_sample_ids(),
            vec![SampleId::with_sample("7", "3")]
        );
    }

    #[test]
    fn all_networks_stacks_in_data_index_order() {
        let dir = tempfile::tempdir().unwrap();
        write_network(dir.path(), "1", "1");
        write_network(dir.path(), "2", "1");

        let index = vec![
            SampleId::with_sample("1", "1"),
            SampleId::with_sample("2", "1"),
        ];
        let aggreg =
            compute_spatial_omic_features_all_networks(&options(dir.path()), &index, &|_, _| {})
                .unwrap();

        assert_eq!(aggreg.n_rows, 6);
        assert_eq!(&aggreg.patients[..3], &["1", "1", "1"]);
        assert_eq!(&aggreg.patients[3..], &["2", "2", "2"]);
    }

    #[test]
    fn a_phenotype_absent_from_a_sample_keeps_its_column() {
        let dir = tempfile::tempdir().unwrap();
        write_network(dir.path(), "1", "1");

        let mut opts = options(dir.path());
        // `C` never occurs in the data but is part of the cohort vocabulary.
        opts.use_attributes = vec!["A".into(), "B".into(), "C".into()];

        let aggreg =
            compute_spatial_omic_features_single_network(&opts, &SampleId::with_sample("1", "1"))
                .unwrap();
        assert_eq!(aggreg.n_columns(), 6);
        // The `C mean` column exists and is uniformly zero.
        for row in 0..aggreg.n_rows {
            assert_eq!(aggreg.row(row)[2], 0.0);
        }
    }

    #[test]
    fn the_feature_table_round_trips_through_parquet() {
        let dir = tempfile::tempdir().unwrap();
        write_network(dir.path(), "4", "2");
        let aggreg = compute_spatial_omic_features_single_network(
            &options(dir.path()),
            &SampleId::with_sample("4", "2"),
        )
        .unwrap();

        let table = aggreg.to_table("patient", Some("sample")).unwrap();
        let path = dir.path().join("var_aggreg.parquet");
        write_parquet(&table, &path).unwrap();

        let reloaded = mosna_io::read::read_parquet::read_parquet(&path).unwrap();
        let back = VarAggreg::from_table(&reloaded, "patient", Some("sample")).unwrap();

        assert_eq!(back.column_names, aggreg.column_names);
        assert_eq!(back.n_rows, aggreg.n_rows);
        assert_eq!(back.patients, aggreg.patients);
        for row in 0..aggreg.n_rows {
            for (a, b) in back.row(row).iter().zip(aggreg.row(row)) {
                assert!((a - b).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn the_clustering_matrix_holds_the_features_alone() {
        // The patient and sample ids are bookkeeping: they identify the row,
        // they are not variables to cluster on. See `clustering_matrix`.
        let aggreg = VarAggreg {
            column_names: vec!["A mean".into()],
            values: vec![0.5, 0.25],
            n_rows: 2,
            patients: vec!["1".into(), "2".into()],
            samples: vec![Some("3".into()), Some("4".into())],
        };
        let (matrix, width) = aggreg.clustering_matrix();
        assert_eq!(width, 1, "one column per feature, no id column");
        assert_eq!(matrix, vec![0.5, 0.25]);
    }

    /// An id that is not a number no longer reaches the clustering input, so it
    /// cannot poison it. It used to arrive as `NaN`.
    #[test]
    fn a_non_numeric_patient_id_does_not_reach_the_clustering_matrix() {
        let aggreg = VarAggreg {
            column_names: vec!["A mean".into()],
            values: vec![0.5, 0.25],
            n_rows: 2,
            patients: vec!["P01".into(), "barcode-7".into()],
            samples: vec![None, None],
        };
        let (matrix, width) = aggreg.clustering_matrix();
        assert_eq!(width, 1);
        assert!(matrix.iter().all(|v| v.is_finite()), "got {matrix:?}");
    }

    #[test]
    fn an_empty_data_index_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let err = compute_spatial_omic_features_all_networks(&options(dir.path()), &[], &|_, _| {})
            .unwrap_err();
        assert!(err.to_string().contains("no network files"));
    }
}
