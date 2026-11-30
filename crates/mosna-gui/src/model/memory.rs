//! The memory check shown before a niche analysis starts.
//!
//! The figures come from the nodes files' footers — how many cells each sample
//! holds, how many columns its file has — and from the settings, so the check
//! costs a few seeks per sample rather than a read of the cohort. They are
//! handed to [`mosna_core::memory::estimate`], which counts what each phase of
//! the analysis allocates and reports an upper bound.
//!
//! It runs on a thread of its own: a cohort of hundreds of samples is hundreds
//! of footers, and the interface should not stop drawing while they are read.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use mosna_config::model::assortativity::NetworkDirectory;
use mosna_config::model::niche::NicheAnalysisConfig;
use mosna_config::model::niche_params::{ClustererType, NicheParams, ReducerType, UmapMode};
use mosna_config::RawConfig;
use mosna_core::memory::{
    estimate, system_memory, Clusterer, CohortInputs, MemoryEstimate, ModeInputs, ReductionInputs,
};
use mosna_io::read::get_opener::{read_table_columns, table_columns, table_rows, Extension};

use crate::model::runner::Step;

/// What the check found.
#[derive(Debug, Clone)]
pub struct MemoryReport {
    pub estimate: MemoryEstimate,
    /// `(available, total)` on this machine, when it says.
    pub system: Option<(u64, u64)>,
    pub samples: usize,
    pub cells: u64,
    /// Set when the networks do not exist yet and the cells were counted in
    /// Tysserand's input instead.
    pub note: Option<String>,
}

impl MemoryReport {
    /// Whether the estimate is above what the machine has free.
    pub fn exceeds_available(&self) -> bool {
        self.system
            .is_some_and(|(available, _)| self.estimate.upper_bound > available)
    }
}

/// The dialog's state.
pub enum MemoryGate {
    Estimating {
        step: Step,
        result: Receiver<Result<MemoryReport, String>>,
    },
    Ready {
        step: Step,
        report: MemoryReport,
    },
    Failed {
        step: Step,
        error: String,
    },
}

impl MemoryGate {
    /// Start the check of `config` on a thread of its own.
    pub fn start(step: Step, config: RawConfig, working_dir: PathBuf) -> Self {
        let (send, result) = channel();
        std::thread::spawn(move || {
            let _ = send.send(gather(&config, &working_dir));
        });
        MemoryGate::Estimating { step, result }
    }

    pub fn step(&self) -> Step {
        match self {
            MemoryGate::Estimating { step, .. }
            | MemoryGate::Ready { step, .. }
            | MemoryGate::Failed { step, .. } => *step,
        }
    }

    /// Take the thread's answer when it has come.
    pub fn poll(&mut self) {
        if let MemoryGate::Estimating { step, result } = self {
            let step = *step;
            match result.try_recv() {
                Ok(Ok(report)) => *self = MemoryGate::Ready { step, report },
                Ok(Err(error)) => *self = MemoryGate::Failed { step, error },
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    *self = MemoryGate::Failed {
                        step,
                        error: "the estimate stopped before it finished".into(),
                    }
                }
            }
        }
    }
}

/// Count the cohort and estimate the run `config` describes.
pub fn gather(config: &RawConfig, working_dir: &Path) -> Result<MemoryReport, String> {
    let settings = NicheAnalysisConfig::from_raw(config).map_err(|e| e.to_string())?;
    let sample_column = settings.sample_column.as_deref();

    let (mut dir, mut extension) = match &settings.network_directory {
        NetworkDirectory::Default => (working_dir.join("temp/net_dir_mosna"), Extension::Parquet),
        NetworkDirectory::Custom(path) => (
            PathBuf::from(path),
            Extension::parse(&settings.extension).map_err(|e| e.to_string())?,
        ),
    };
    let mut files = mosna_io::find_sample(
        &dir,
        extension.as_str(),
        &settings.patient_column,
        sample_column,
    )
    .unwrap_or_default();
    let mut note = None;
    // Not built yet — a run queued behind Tysserand: the same cells are in
    // Tysserand's input.
    if files.is_empty() && matches!(settings.network_directory, NetworkDirectory::Default) {
        if let (Some(nodes), Some(ext)) = (
            config
                .get("Tysserand", "Nodes directory")
                .and_then(|v| v.as_str()),
            config
                .get("Tysserand", "Extension")
                .and_then(|v| v.as_str()),
        ) {
            let nodes = PathBuf::from(nodes);
            dir = if nodes.is_absolute() {
                nodes
            } else {
                working_dir.join(nodes)
            };
            extension = Extension::parse(ext).map_err(|e| e.to_string())?;
            files = mosna_io::find_sample(
                &dir,
                extension.as_str(),
                &settings.patient_column,
                sample_column,
            )
            .unwrap_or_default();
            note = Some(
                "The networks are not built yet: the cells were counted in Tysserand's nodes \
                 files."
                    .to_string(),
            );
        }
    }
    let files: Vec<PathBuf> = files
        .into_iter()
        .filter(|f| {
            f.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("nodes_"))
        })
        .collect();
    if files.is_empty() {
        return Err(format!("No nodes file was found in {}.", dir.display()));
    }

    let mut cells = 0u64;
    let mut largest = 0u64;
    let mut widest = 0u64;
    for file in &files {
        let rows = table_rows(file, extension).map_err(|e| e.to_string())? as u64;
        let width = table_columns(file, extension)
            .map_err(|e| e.to_string())?
            .len() as u64;
        cells += rows;
        largest = largest.max(rows);
        widest = widest.max(width);
    }

    let columns = settings.column_to_aggregate.to_vec();
    let onehot = settings.make_onehot();
    let phenotypes = if onehot {
        let column = columns.first().cloned().unwrap_or_default();
        let mut seen = HashSet::new();
        for file in &files {
            let table = read_table_columns(file, extension, &[column.as_str()])
                .map_err(|e| e.to_string())?;
            for value in table
                .opt_string_column(&column)
                .map_err(|e| e.to_string())?
            {
                seen.insert(value);
            }
        }
        seen.len() as u64
    } else {
        0
    };

    let mode = |name: &str, params: &NicheParams, mode_cells: u64| -> ModeInputs {
        let aggregated = if onehot {
            phenotypes
        } else {
            columns.len() as u64
        };
        let width = aggregated * params.n_statistics() as u64;
        let variable_features = params.variable_features_for(width as usize);
        let pca_width = variable_features.map_or(width, |k| k as u64);
        ModeInputs {
            name: name.to_string(),
            cells: mode_cells,
            aggregated_columns: aggregated,
            variable_features: variable_features.map(|k| k as u64),
            reduction: (params.reducer_type == ReducerType::Umap).then(|| ReductionInputs {
                seurat: params.umap_mode == UmapMode::Seurat,
                n_neighbors: params.n_neighbors as u64,
                n_pcs: 50.min(pca_width.saturating_sub(1)).max(1),
                dims: params.dim_clust as u64,
            }),
            clusterer: match params.clusterer_type {
                ClustererType::Gmm => Clusterer::Gmm,
                ClustererType::Spectral => Clusterer::Spectral,
                _ => Clusterer::Leiden,
            },
            k_cluster: params.k_cluster as u64,
            n_clusters: params.n_clusters as u64,
        }
    };
    let mut modes = Vec::new();
    if settings.processing_method.with_aggregation() {
        modes.push(mode("Aggregated nodes", &settings.aggregated, cells));
    }
    if settings.processing_method.per_sample() {
        modes.push(mode(
            "Per sample (largest sample)",
            &settings.per_sample,
            largest,
        ));
    }
    let n_stats = settings
        .aggregated
        .n_statistics()
        .max(settings.per_sample.n_statistics()) as u64;
    let columns_read = if onehot {
        phenotypes
    } else {
        modes
            .iter()
            .map(|m| m.aggregated_columns)
            .max()
            .unwrap_or(0)
    };
    let cohort = CohortInputs {
        largest_sample: largest,
        widest_file: widest,
        n_stats,
        columns_read,
        cores: std::thread::available_parallelism().map_or(1, |n| n.get()) as u64,
    };

    Ok(MemoryReport {
        estimate: estimate(&cohort, &modes),
        system: system_memory(),
        samples: files.len(),
        cells,
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mosna_io::Table;

    fn write_sample(dir: &Path, patient: u32, cells: usize, genes: usize) {
        let mut columns = vec![(
            "Cluster".to_string(),
            Table::string_array((0..cells).map(|i| if i % 2 == 0 { "A" } else { "B" })),
        )];
        for g in 0..genes {
            columns.push((
                format!("g{g}"),
                Table::f64_array((0..cells).map(|i| i as f64)),
            ));
        }
        let table = Table::from_columns(columns).unwrap();
        mosna_io::write::write_parquet::write_parquet(
            &table,
            dir.join(format!("nodes_patient-{patient}.parquet")),
        )
        .unwrap();
    }

    fn config(dir: &Path, aggregate: &str, extra: &str) -> RawConfig {
        RawConfig::from_yaml_str(&format!(
            "Niche Analysis:
  Network directory: {}
  Extension: parquet
  Patient column name: patient
  Processing method: Aggregated nodes
  Niches method: NAS
  Column to aggregate: {aggregate}
  Aggregated nodes:
    reducer_type: umap
    umap_mode: seurat
    n_neighbors: 30
    dim_clust: 2
    clusterer_type: gmm
    n_clusters: 5
    stat_names: [mean, std]
{extra}",
            dir.display()
        ))
        .unwrap()
    }

    #[test]
    fn the_cohort_is_counted_from_the_footers() {
        let dir = tempfile::tempdir().unwrap();
        write_sample(dir.path(), 1, 300, 6);
        write_sample(dir.path(), 2, 500, 6);
        let report = gather(
            &config(
                dir.path(),
                "[g0, g1, g2, g3, g4, g5]",
                "    select_nb_of_most_variable_features: 2\n",
            ),
            dir.path(),
        )
        .unwrap();
        assert_eq!((report.samples, report.cells), (2, 800));
        let mode = &report.estimate.modes[0];
        assert_eq!(
            mode.feature_columns, 12,
            "every gene aggregated, two statistics: the selection comes after"
        );
        assert!(mode.resident >= 800 * 12 * 4);
        assert!(report.estimate.upper_bound > mode.peak().total);
    }

    #[test]
    fn a_categorical_column_counts_its_phenotypes() {
        let dir = tempfile::tempdir().unwrap();
        write_sample(dir.path(), 1, 100, 0);
        let report = gather(&config(dir.path(), "Cluster", ""), dir.path()).unwrap();
        assert_eq!(
            report.estimate.modes[0].feature_columns, 4,
            "A and B, two statistics"
        );
    }

    #[test]
    fn no_nodes_file_is_an_error_that_says_where() {
        let dir = tempfile::tempdir().unwrap();
        let error = gather(&config(dir.path(), "Cluster", ""), dir.path()).unwrap_err();
        assert!(error.contains(&dir.path().display().to_string()), "{error}");
    }
}
