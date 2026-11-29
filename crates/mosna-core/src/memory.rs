//! An upper estimate of the memory a niche analysis will need, from the size
//! of the cohort and the settings alone — before anything is read.
//!
//! # How it is built
//!
//! The analysis runs in phases. The cohort's feature table (single precision)
//! and the cell ids are held from the aggregation to the end; each phase adds
//! its own working memory on top and gives it back when it ends. The peak is
//! therefore the table plus the largest phase, and that is what is reported,
//! with every phase beside it so the reason for the number can be read.
//!
//! Each phase is counted from the data structures the code allocates, sized
//! generously — every buffer that may exist at once is assumed to, edges are
//! counted at a Delaunay graph's three per cell, neighbour lists at their full
//! length — and the total is then raised by [`SAFETY_FACTOR`] plus
//! [`BASE_BYTES`] for the process itself and the allocator's slack. It is
//! meant to be exceeded rarely, not to be exact.

/// Applied to the peak: fragmentation, and what the counts below leave out.
pub const SAFETY_FACTOR: f64 = 1.25;
/// The process before it computes anything.
pub const BASE_BYTES: u64 = 512 * MIB;

const MIB: u64 = 1024 * 1024;
/// What a batched pass decodes at once (see `variable_features::BATCH_VALUES`).
const BATCH_VALUES: u64 = 32 * MIB;
/// Two ids per cell, each a `String` header and its text.
const ID_BYTES_PER_CELL: u64 = 2 * (24 + 32);
/// Delaunay: about three edges per cell.
const EDGES_PER_CELL: u64 = 3;
/// uwot's `n_trees`.
const ANNOY_TREES: u64 = 50;

/// The settings of one mode — the pooled cohort, or one sample at a time.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeInputs {
    /// `"Aggregated nodes"` or `"Per sample"`.
    pub name: String,
    /// The cells processed at once: the cohort, or the largest sample.
    pub cells: u64,
    /// Columns aggregated.
    pub aggregated_columns: u64,
    /// NAS features the Seurat mode keeps for `ScaleData` and the PCA, when
    /// its variable-feature selection keeps fewer than the table holds.
    pub variable_features: Option<u64>,
    pub reduction: Option<ReductionInputs>,
    pub clusterer: Clusterer,
    pub k_cluster: u64,
    pub n_clusters: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReductionInputs {
    pub seurat: bool,
    pub n_neighbors: u64,
    /// Components the Seurat mode computes (`npcs`, up to 50).
    pub n_pcs: u64,
    pub dims: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clusterer {
    Leiden,
    Gmm,
    Spectral,
}

/// What the cohort looks like on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct CohortInputs {
    /// The largest sample, in cells.
    pub largest_sample: u64,
    /// The widest nodes file, in columns — the label write-back rewrites it
    /// batch by batch.
    pub widest_file: u64,
    /// Statistics per column: 2 for mean and std.
    pub n_stats: u64,
    /// Columns read per sample to aggregate (phenotypes for a one-hot).
    pub columns_read: u64,
    pub cores: u64,
}

/// One line of the estimate.
#[derive(Debug, Clone, PartialEq)]
pub struct Phase {
    pub label: String,
    /// Working memory of the phase alone, on top of what is held throughout.
    pub transient: u64,
    /// Held throughout plus the phase.
    pub total: u64,
}

/// The estimate of one mode.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeEstimate {
    pub name: String,
    pub cells: u64,
    pub feature_columns: u64,
    /// The feature table and the ids, held from the aggregation to the end.
    pub resident: u64,
    pub phases: Vec<Phase>,
}

impl ModeEstimate {
    pub fn peak(&self) -> &Phase {
        self.phases
            .iter()
            .max_by_key(|p| p.total)
            .expect("every mode has phases")
    }
}

/// The estimate of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryEstimate {
    pub modes: Vec<ModeEstimate>,
    /// The largest phase of any mode, raised by the margins.
    pub upper_bound: u64,
}

/// Estimate the run. The modes run one after the other, so the run's peak is
/// the largest of theirs.
pub fn estimate(cohort: &CohortInputs, modes: &[ModeInputs]) -> MemoryEstimate {
    let modes: Vec<ModeEstimate> = modes.iter().map(|m| estimate_mode(cohort, m)).collect();
    let peak = modes.iter().map(|m| m.peak().total).max().unwrap_or(0);
    MemoryEstimate {
        upper_bound: (peak as f64 * SAFETY_FACTOR) as u64 + BASE_BYTES,
        modes,
    }
}

fn estimate_mode(cohort: &CohortInputs, mode: &ModeInputs) -> ModeEstimate {
    let n = mode.cells;
    let width = mode.aggregated_columns * cohort.n_stats;
    let table = n * width * 4;
    let ids = n * ID_BYTES_PER_CELL;
    let resident = table + ids;
    let mut phases = Vec::new();
    let mut push = |label: &str, transient: u64, held: u64| {
        phases.push(Phase {
            label: label.to_string(),
            transient,
            total: held + transient,
        })
    };

    // One sample at a time: its columns as Arrow holds them and, at worst, a
    // converted copy; its edges as read, as pairs and as adjacency; a
    // neighbourhood scratch per thread.
    let s = cohort.largest_sample;
    let columns = cohort.columns_read.max(mode.aggregated_columns);
    let aggregation =
        s * columns * 16 + s * EDGES_PER_CELL * (16 + 8 + 8) + s * 8 + s * 16 * cohort.cores;
    push("NAS aggregation (largest sample)", aggregation, resident);

    // Written and read back in batches.
    push(
        "Feature cache, batch by batch",
        // A batch is never larger than the table itself.
        3 * (BATCH_VALUES * 4).min(table + 4096),
        resident,
    );

    // What the clusterer receives, held from the reduction to the end.
    let (cluster_width, cluster_input) = match &mode.reduction {
        Some(r) => (r.dims, n * r.dims * 8 * 2),
        // Without a reduction the clusterers read the table in double.
        None => (width, n * width * 8),
    };

    if let Some(r) = &mode.reduction {
        let k = r.n_neighbors;
        let reduction = if r.seurat {
            // The selected features are copied out of the table; the PCA
            // then works on that copy alone.
            let (pca_width, selected) = match mode.variable_features {
                Some(kept) => (kept.min(width), n * kept.min(width) * 4),
                None => (width, 0),
            };
            let basis = r.n_pcs + 7;
            let irlba =
                4 * basis * (n + pca_width) * 8 + n.div_ceil(4096) * pca_width * 8 * 2 + selected;
            let pcs = n * r.n_pcs * 12;
            let forest = ANNOY_TREES * n * 16;
            let graph = n * k * 184;
            let layout = n * r.dims * 12 + n * 96;
            irlba.max(forest + graph) + pcs + layout
        } else {
            n * k * 200 + n * 256 + n * r.dims * 12
        };
        push(
            if r.seurat {
                "Reduction: ScaleData + PCA (irlba), RAnnoy, uwot"
            } else {
                "Reduction: umap-learn"
            },
            reduction + cluster_input,
            resident,
        );
    }

    let clustering = match mode.clusterer {
        Clusterer::Leiden => n * mode.k_cluster * 56 + n * cluster_width * 4 + n * 64,
        Clusterer::Gmm => n * mode.n_clusters * 24 + n * cluster_width * 8,
        Clusterer::Spectral => n * 400 + n * mode.n_clusters * 8 + n * cluster_width * 8,
    };
    push("Clustering", clustering + cluster_input, resident);

    // The labels are written back into each nodes file one batch at a time:
    // the batch as decoded, as encoded, and the column added to it.
    let file_batch =
        (BATCH_VALUES * 8).min(cohort.largest_sample * cohort.widest_file.max(1) * 8 + 4096);
    let write_back = 3 * file_batch + n * cluster_width * 16;
    push(
        "Labels written back, embedding saved",
        write_back + cluster_input,
        resident,
    );

    ModeEstimate {
        name: mode.name.clone(),
        cells: n,
        feature_columns: width,
        resident,
        phases,
    }
}

/// `bytes` for a person: `1.4 GB`, `620 MB`.
pub fn human(bytes: u64) -> String {
    let b = bytes as f64;
    const UNITS: [(&str, f64); 4] = [("TB", 1e12), ("GB", 1e9), ("MB", 1e6), ("kB", 1e3)];
    for (unit, size) in UNITS {
        if b >= size {
            return format!("{:.1} {unit}", b / size);
        }
    }
    format!("{bytes} B")
}

/// The memory this machine reports as available and in total, in bytes —
/// `MemAvailable` and `MemTotal` of `/proc/meminfo`. `None` where there is no
/// such file.
pub fn system_memory() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let field = |name: &str| {
        text.lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .map(|kib| kib * 1024)
    };
    Some((field("MemAvailable:")?, field("MemTotal:")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cohort(largest: u64) -> CohortInputs {
        CohortInputs {
            largest_sample: largest,
            widest_file: 20_010,
            n_stats: 2,
            columns_read: 2000,
            cores: 16,
        }
    }

    fn mode(cells: u64, columns: u64, seurat: bool) -> ModeInputs {
        ModeInputs {
            name: "Aggregated nodes".into(),
            cells,
            aggregated_columns: columns,
            variable_features: Some(2000),
            reduction: Some(ReductionInputs {
                seurat,
                n_neighbors: 30,
                n_pcs: 50,
                dims: 2,
            }),
            clusterer: Clusterer::Gmm,
            k_cluster: 20,
            n_clusters: 7,
        }
    }

    /// Three million cells, two thousand genes, two statistics: the table
    /// alone is 48 GB, and the estimate is above it with its margin.
    #[test]
    fn the_table_dominates_a_wide_cohort() {
        let e = estimate(&cohort(300_000), &[mode(3_000_000, 2000, true)]);
        let m = &e.modes[0];
        assert_eq!(m.feature_columns, 4000);
        assert!(m.resident >= 3_000_000 * 4000 * 4);
        assert!(e.upper_bound as f64 >= m.resident as f64 * SAFETY_FACTOR);
        assert!(e.upper_bound < 200_000_000_000, "{}", human(e.upper_bound));
    }

    #[test]
    fn the_run_peak_is_the_largest_mode() {
        let small = mode(10_000, 100, false);
        let large = ModeInputs {
            name: "Per sample".into(),
            ..mode(1_000_000, 100, false)
        };
        let both = estimate(&cohort(1_000_000), &[small.clone(), large.clone()]);
        let alone = estimate(&cohort(1_000_000), &[large]);
        assert_eq!(both.upper_bound, alone.upper_bound);
    }

    #[test]
    fn without_a_reduction_the_clusterer_reads_the_table_in_double() {
        let mut m = mode(100_000, 1000, false);
        m.reduction = None;
        let e = estimate(&cohort(100_000), &[m]);
        let clustering = e.modes[0]
            .phases
            .iter()
            .find(|p| p.label == "Clustering")
            .unwrap();
        assert!(clustering.transient >= 100_000 * 2000 * 8);
    }

    /// A sample with a column per gene is rewritten a batch at a time: the
    /// phase does not grow with the file.
    #[test]
    fn the_label_write_back_is_bounded_by_a_batch() {
        let small = estimate(&cohort(10_000), &[mode(10_000, 100, false)]);
        let mut wide = cohort(2_000_000);
        wide.widest_file = 40_000;
        let large = estimate(&wide, &[mode(10_000, 100, false)]);
        let phase = |e: &MemoryEstimate| {
            e.modes[0]
                .phases
                .iter()
                .find(|p| p.label.starts_with("Labels written back"))
                .unwrap()
                .transient
        };
        assert!(phase(&large) <= 3 * BATCH_VALUES * 8 + 10_000 * 2 * 16 * 2);
        assert!(phase(&large) >= phase(&small));
    }

    #[test]
    fn sizes_read_as_a_person_would_write_them() {
        assert_eq!(human(1_400_000_000), "1.4 GB");
        assert_eq!(human(620_000_000), "620.0 MB");
        assert_eq!(human(12), "12 B");
    }
}
