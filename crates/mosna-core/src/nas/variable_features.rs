//! The most variable features of a cohort — a port of Seurat's
//! `FindVariableFeatures(selection.method = "vst")`. The Seurat mode runs it on
//! the NAS table, after the aggregation and before `ScaleData`, with
//! [`find_variable_features_in`]; [`find_variable_features`] reads the same
//! statistics from the nodes files, batch by batch.
//!
//! # Why
//!
//! Seurat never runs its PCA on a whole transcriptome: `ScaleData` and
//! `RunPCA` default to the ~2 000 variable features. Aggregating every gene
//! instead doubles tens of thousands of columns into the NAS table — the
//! largest allocation of the analysis by far — for components that the
//! variable genes already carry.
//!
//! # The method, as `vst` runs it
//!
//! 1. For every column, over every cell of the cohort: the mean and the
//!    variance (`n - 1`).
//! 2. On the columns with a positive variance, a loess of `log10(variance)` on
//!    `log10(mean)`, `span = 0.3`, degree 2; the expected variance is
//!    `10^fitted`.
//! 3. Each value standardised by that expectation, `(x - mean) / sqrt(expected)`,
//!    clipped from above at `sqrt(n_cells)`, and the variance of the result:
//!    `sum(z^2) / (n - 1)` (`SparseRowVarStd`).
//! 4. The `n_features` columns with the largest standardised variance, ties to
//!    the earlier column.
//!
//! Like Seurat, it is meant for counts: on data already log-normalised the
//! mean–variance trend it corrects is not the one it was designed for.
//!
//! # Memory
//!
//! Two passes over the nodes files, each read in batches of about
//! [`BATCH_VALUES`] values with only the candidate columns decoded: what is held is a few numbers per
//! column, whatever the size of the cohort.
//!
//! # Where this departs from Seurat
//!
//! R's `loess` defaults to `surface = "interpolate"`: it fits at the vertices
//! of a k-d tree and interpolates between them. The fit here is `surface =
//! "direct"`, the exact local regression at every point, which that
//! interpolation approximates. The ranking can differ at the margin of the
//! selection, between columns whose standardised variances are within that
//! approximation.

use std::path::{Path, PathBuf};

use mosna_io::read::get_opener::{for_each_batch, table_columns, Extension};
use mosna_io::SampleId;
use rayon::prelude::*;

use crate::error::Result;

/// Values decoded per batch, whatever the width: a few hundred megabytes.
pub const BATCH_VALUES: usize = 32 * 1024 * 1024;

/// Cells per batch for a table `width` columns wide.
pub fn batch_rows(width: usize) -> usize {
    (BATCH_VALUES / width.max(1)).clamp(256, 65_536)
}
/// `loess.span`.
pub const LOESS_SPAN: f64 = 0.3;

/// Where the nodes files are and how they are named.
#[derive(Debug, Clone)]
pub struct NodesFiles {
    pub net_dir: PathBuf,
    pub extension: Extension,
    pub patient_column: String,
    pub sample_column: Option<String>,
}

impl NodesFiles {
    fn path(&self, sample: &SampleId) -> PathBuf {
        self.net_dir.join(sample.nodes_file_name(
            &self.patient_column,
            self.sample_column.as_deref(),
            self.extension.as_str(),
        ))
    }
}

/// One column's statistics, Seurat's `hvf.info` row.
#[derive(Debug, Clone, PartialEq)]
pub struct VstRow {
    pub name: String,
    pub mean: f64,
    pub variance: f64,
    pub variance_expected: f64,
    pub variance_standardized: f64,
    /// 1-based rank among the selected, `None` when not selected.
    pub rank: Option<usize>,
}

/// The selection and the statistics behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct VariableFeatures {
    /// The selected columns, in the order the columns were given — so the NAS
    /// table keeps the order of `Column to aggregate`.
    pub selected: Vec<String>,
    /// Every candidate column, in the order given.
    pub rows: Vec<VstRow>,
    pub n_cells: usize,
}

/// Run `vst` over `samples` on `columns`, keeping `n_features`.
///
/// A column missing from a sample counts as zeros there, as the aggregation
/// fills it.
pub fn find_variable_features(
    files: &NodesFiles,
    samples: &[SampleId],
    columns: &[String],
    n_features: usize,
) -> Result<VariableFeatures> {
    vst(columns, n_features, |f| {
        for_each_sample_batch(files, samples, columns, f)
    })
}

/// Run `vst` over the columns of a row-major matrix, `n_rows` by
/// `columns.len()`, keeping `n_features`.
///
/// What the Seurat mode runs on the NAS table, after the aggregation and
/// before `ScaleData`: the matrix is already in memory, so each pass is one
/// batch.
pub fn find_variable_features_in(
    values: &[f32],
    n_rows: usize,
    columns: &[String],
    n_features: usize,
) -> Result<VariableFeatures> {
    let p = columns.len();
    vst(columns, n_features, |f| {
        f(n_rows, &|i, c| values[i * p + c] as f64)
    })
}

/// One pass over the data: `f` is handed each batch as a row count and an
/// accessor `read(row, column)`.
type Batch<'a> = dyn FnMut(usize, &(dyn Fn(usize, usize) -> f64 + Sync)) -> Result<()> + 'a;

/// The method itself, over any source that can be read twice in batches.
fn vst(
    columns: &[String],
    n_features: usize,
    mut pass: impl FnMut(&mut Batch<'_>) -> Result<()>,
) -> Result<VariableFeatures> {
    let p = columns.len();

    // Pass 1: counts, means and sums of squared deviations, merged batch by
    // batch (Chan et al.), which is the two-pass variance to rounding.
    let mut n_cells = 0usize;
    let mut mean = vec![0.0f64; p];
    let mut m2 = vec![0.0f64; p];
    pass(&mut |rows, read| {
        let (batch_mean, batch_m2) = batch_moments(rows, p, &read);
        let (na, nb) = (n_cells as f64, rows as f64);
        let n = na + nb;
        for c in 0..p {
            let delta = batch_mean[c] - mean[c];
            mean[c] += delta * nb / n;
            m2[c] += batch_m2[c] + delta * delta * na * nb / n;
        }
        n_cells += rows;
        Ok(())
    })?;
    let variance: Vec<f64> = m2
        .iter()
        .map(|&s| {
            if n_cells > 1 {
                s / (n_cells as f64 - 1.0)
            } else {
                0.0
            }
        })
        .collect();

    // The mean–variance trend, on the columns that vary.
    let varying: Vec<usize> = (0..p)
        .filter(|&c| variance[c] > 0.0 && mean[c] > 0.0)
        .collect();
    let mut expected = vec![0.0f64; p];
    if varying.len() > 3 {
        let x: Vec<f64> = varying.iter().map(|&c| mean[c].log10()).collect();
        let y: Vec<f64> = varying.iter().map(|&c| variance[c].log10()).collect();
        let fitted = loess_direct(&x, &y, LOESS_SPAN);
        for (&c, f) in varying.iter().zip(fitted) {
            expected[c] = 10f64.powf(f);
        }
    }

    // Pass 2: the variance of the clipped standardised values.
    let vmax = (n_cells as f64).sqrt();
    let inv_sd: Vec<f64> = expected
        .iter()
        .map(|&e| if e > 0.0 { 1.0 / e.sqrt() } else { 0.0 })
        .collect();
    let mut sum_sq = vec![0.0f64; p];
    pass(&mut |rows, read| {
        let partial: Vec<f64> = (0..p)
            .into_par_iter()
            .map(|c| {
                if inv_sd[c] == 0.0 {
                    return 0.0;
                }
                (0..rows)
                    .map(|i| {
                        let z = ((read(i, c) - mean[c]) * inv_sd[c]).min(vmax);
                        z * z
                    })
                    .sum::<f64>()
            })
            .collect();
        sum_sq.iter_mut().zip(partial).for_each(|(s, v)| *s += v);
        Ok(())
    })?;
    let standardized: Vec<f64> = sum_sq
        .iter()
        .map(|&s| {
            if n_cells > 1 {
                s / (n_cells as f64 - 1.0)
            } else {
                0.0
            }
        })
        .collect();

    // `head(order(variance.standardized, decreasing = TRUE), nfeatures)`.
    let mut order: Vec<usize> = (0..p).collect();
    order.sort_by(|&a, &b| standardized[b].total_cmp(&standardized[a]).then(a.cmp(&b)));
    let mut rank = vec![None; p];
    for (r, &c) in order.iter().take(n_features.min(p)).enumerate() {
        rank[c] = Some(r + 1);
    }

    let rows: Vec<VstRow> = (0..p)
        .map(|c| VstRow {
            name: columns[c].clone(),
            mean: mean[c],
            variance: variance[c],
            variance_expected: expected[c],
            variance_standardized: standardized[c],
            rank: rank[c],
        })
        .collect();
    let selected = rows
        .iter()
        .filter(|r| r.rank.is_some())
        .map(|r| r.name.clone())
        .collect();
    Ok(VariableFeatures {
        selected,
        rows,
        n_cells,
    })
}

/// Hand `f` every batch of every sample, as a row count and an accessor
/// `read(row, column)` over `columns` — zero where a sample lacks a column.
fn for_each_sample_batch(
    files: &NodesFiles,
    samples: &[SampleId],
    columns: &[String],
    f: &mut Batch<'_>,
) -> Result<()> {
    for sample in samples {
        let path = files.path(sample);
        let present: std::collections::HashSet<String> =
            table_columns(&path, files.extension)?.into_iter().collect();
        let wanted: Vec<&str> = columns
            .iter()
            .filter(|c| present.contains(*c))
            .map(String::as_str)
            .collect();
        let mut failure: Option<crate::error::CoreError> = None;
        read_batches(
            &path,
            files.extension,
            &wanted,
            batch_rows(columns.len()),
            |table| {
                let rows = table.n_rows();
                let mut data: Vec<Option<Vec<f64>>> = Vec::with_capacity(columns.len());
                for name in columns {
                    data.push(if present.contains(name) {
                        Some(table.f64_column(name)?)
                    } else {
                        None
                    });
                }
                let read = |i: usize, c: usize| data[c].as_ref().map_or(0.0, |col| col[i]);
                if let Err(e) = f(rows, &read) {
                    failure = Some(e);
                    return Err(mosna_io::IoError::invalid("variable features: stopped"));
                }
                Ok(())
            },
        )
        .map_err(|e| match failure.take() {
            Some(inner) => inner,
            None => e.into(),
        })?;
    }
    Ok(())
}

fn read_batches(
    path: &Path,
    extension: Extension,
    columns: &[&str],
    rows: usize,
    f: impl FnMut(&mosna_io::Table) -> mosna_io::Result<()>,
) -> mosna_io::Result<()> {
    for_each_batch(path, extension, columns, rows, f)
}

/// The mean and the sum of squared deviations of each column of a batch.
fn batch_moments(
    rows: usize,
    p: usize,
    read: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> (Vec<f64>, Vec<f64>) {
    (0..p)
        .into_par_iter()
        .map(|c| {
            let mean = (0..rows).map(|i| read(i, c)).sum::<f64>() / rows.max(1) as f64;
            let m2 = (0..rows).map(|i| (read(i, c) - mean).powi(2)).sum::<f64>();
            (mean, m2)
        })
        .unzip()
}

/// A loess of `y` on `x`, degree 2, tricube weights over the
/// `floor(span * n)` nearest points, evaluated at every `x` exactly — R's
/// `loess(y ~ x, span, degree = 2, surface = "direct")`.
pub fn loess_direct(x: &[f64], y: &[f64], span: f64) -> Vec<f64> {
    let n = x.len();
    let q = ((span * n as f64).floor() as usize).clamp(3.min(n), n);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| x[a].total_cmp(&x[b]));
    let xs: Vec<f64> = order.iter().map(|&i| x[i]).collect();
    let ys: Vec<f64> = order.iter().map(|&i| y[i]).collect();

    let fitted_sorted: Vec<f64> = (0..n)
        .into_par_iter()
        .map(|i| {
            let x0 = xs[i];
            // The q nearest form a window of the sorted points around i.
            let (mut lo, mut hi) = (i, i + 1);
            while hi - lo < q {
                let left = if lo > 0 {
                    x0 - xs[lo - 1]
                } else {
                    f64::INFINITY
                };
                let right = if hi < n { xs[hi] - x0 } else { f64::INFINITY };
                if left <= right {
                    lo -= 1;
                } else {
                    hi += 1;
                }
            }
            let h = (x0 - xs[lo]).max(xs[hi - 1] - x0);
            local_quadratic(&xs[lo..hi], &ys[lo..hi], x0, h)
        })
        .collect();

    let mut fitted = vec![0.0f64; n];
    for (pos, &i) in order.iter().enumerate() {
        fitted[i] = fitted_sorted[pos];
    }
    fitted
}

/// The weighted quadratic fit at `x0`, tricube weights of bandwidth `h`.
fn local_quadratic(x: &[f64], y: &[f64], x0: f64, h: f64) -> f64 {
    if h <= 0.0 {
        return y.iter().sum::<f64>() / y.len() as f64;
    }
    // Normal equations in u = (x - x0) / h, for conditioning.
    let mut s = [0.0f64; 5]; // sum w u^k, k = 0..4
    let mut t = [0.0f64; 3]; // sum w u^k y
    for (&xi, &yi) in x.iter().zip(y) {
        let u = (xi - x0) / h;
        let d = u.abs();
        if d >= 1.0 {
            continue;
        }
        let w = (1.0 - d * d * d).powi(3);
        let mut uk = w;
        for (k, sk) in s.iter_mut().enumerate() {
            *sk += uk;
            if k < 3 {
                t[k] += uk * yi;
            }
            uk *= u;
        }
    }
    let a = [[s[0], s[1], s[2]], [s[1], s[2], s[3]], [s[2], s[3], s[4]]];
    match solve3(a, t) {
        Some(beta) => beta[0],
        // Too few points with weight to fit a parabola: their weighted mean.
        None if s[0] > 0.0 => t[0] / s[0],
        None => y.iter().sum::<f64>() / y.len() as f64,
    }
}

/// `a x = b` by Gaussian elimination with partial pivoting.
fn solve3(mut a: [[f64; 3]; 3], mut b: [f64; 3]) -> Option<[f64; 3]> {
    let scale = a.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    if scale == 0.0 {
        return None;
    }
    for col in 0..3 {
        let pivot = (col..3).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[pivot][col].abs() <= 1e-12 * scale {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in col + 1..3 {
            let factor = a[row][col] / a[col][col];
            let pivot_row = a[col];
            for (cell, &above) in a[row].iter_mut().zip(&pivot_row).skip(col) {
                *cell -= factor * above;
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = [0.0f64; 3];
    for row in (0..3).rev() {
        let tail: f64 = (row + 1..3).map(|k| a[row][k] * x[k]).sum();
        x[row] = (b[row] - tail) / a[row][row];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mosna_io::write::write_parquet::write_parquet;
    use mosna_io::Table;

    #[test]
    fn loess_reproduces_a_parabola_exactly() {
        let x: Vec<f64> = (0..200).map(|i| i as f64 * 0.05).collect();
        let y: Vec<f64> = x.iter().map(|v| 1.0 + 2.0 * v - 0.3 * v * v).collect();
        let fitted = loess_direct(&x, &y, 0.3);
        for (f, t) in fitted.iter().zip(&y) {
            assert!((f - t).abs() < 1e-9, "{f} vs {t}");
        }
    }

    #[test]
    fn loess_smooths_noise_around_its_trend() {
        let x: Vec<f64> = (0..500).map(|i| i as f64 / 50.0).collect();
        let y: Vec<f64> = x
            .iter()
            .enumerate()
            .map(|(i, v)| v.sin() + if i % 2 == 0 { 0.1 } else { -0.1 })
            .collect();
        let fitted = loess_direct(&x, &y, 0.3);
        let err = x
            .iter()
            .zip(&fitted)
            .map(|(v, f)| (v.sin() - f).abs())
            .fold(0.0, f64::max);
        // A parabola over 30 % of a sine's range: some bias at the ends.
        assert!(err < 0.12, "{err}");
    }

    /// Columns whose spread exceeds what their mean predicts are chosen; the
    /// selection keeps the given order and a missing column counts as zeros.
    #[test]
    fn the_overdispersed_columns_are_selected() {
        let dir = tempfile::tempdir().unwrap();
        let n = 400;
        // 30 Poisson-like columns at varied means, and 3 overdispersed ones.
        let mut columns: Vec<(String, Vec<f64>)> = Vec::new();
        for g in 0..30 {
            let lambda = 0.5 + g as f64 * 0.4;
            let values = (0..n)
                .map(|i| {
                    let u = ((i * 7919 + g * 104_729) % 1000) as f64 / 1000.0;
                    (lambda + (u - 0.5) * 2.0 * lambda.sqrt()).max(0.0).round()
                })
                .collect();
            columns.push((format!("g{g}"), values));
        }
        for (k, name) in ["burst_a", "burst_b", "burst_c"].iter().enumerate() {
            let values = (0..n)
                .map(|i| if (i + k) % 20 == 0 { 60.0 } else { 1.0 })
                .collect();
            columns.push((name.to_string(), values));
        }
        let names: Vec<String> = columns.iter().map(|(n, _)| n.clone()).collect();
        let table = Table::from_f64_columns(columns).unwrap();
        write_parquet(&table, dir.path().join("nodes_patient-p1.parquet")).unwrap();

        let files = NodesFiles {
            net_dir: dir.path().to_path_buf(),
            extension: Extension::Parquet,
            patient_column: "patient".into(),
            sample_column: None,
        };
        let samples = [SampleId::patient_only("p1")];
        let mut asked = names.clone();
        asked.insert(5, "absent".to_string());
        let hvf = find_variable_features(&files, &samples, &asked, 3).unwrap();
        assert_eq!(hvf.n_cells, n);
        assert_eq!(hvf.selected, ["burst_a", "burst_b", "burst_c"]);
        let absent = hvf.rows.iter().find(|r| r.name == "absent").unwrap();
        assert_eq!((absent.mean, absent.variance), (0.0, 0.0));
    }

    /// The matrix variant ranks as the file one does: the NAS table of the
    /// Seurat mode is selected from in memory.
    #[test]
    fn a_matrix_is_ranked_in_memory() {
        let n = 400;
        let p = 33;
        let names: Vec<String> = (0..p).map(|g| format!("f{g}")).collect();
        let mut values = vec![0.0f32; n * p];
        for i in 0..n {
            for g in 0..30 {
                let lambda = 0.5 + g as f64 * 0.4;
                let u = ((i * 7919 + g * 104_729) % 1000) as f64 / 1000.0;
                values[i * p + g] =
                    (lambda + (u - 0.5) * 2.0 * lambda.sqrt()).max(0.0).round() as f32;
            }
            for k in 0..3 {
                values[i * p + 30 + k] = if (i + k) % 20 == 0 { 60.0 } else { 1.0 };
            }
        }
        let hvf = find_variable_features_in(&values, n, &names, 3).unwrap();
        assert_eq!(hvf.n_cells, n);
        assert_eq!(hvf.selected, ["f30", "f31", "f32"]);
    }
}
