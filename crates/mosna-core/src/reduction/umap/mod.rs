//! UMAP — Uniform Manifold Approximation and Projection.
//!
//! Two flavours, chosen by [`Flavor`]: umap-learn, which replaces the call in
//! `mosna/clustering.py::get_reducer` and is described below, and Seurat's
//! `RunUMAP` through uwot, which has its own module, [`mod@seurat`].
//!
//! The umap-learn flavour has four stages:
//!
//! 1. [`fn@umap_neighbours`] — the `k` nearest neighbours of every point:
//!    [`fn@knn_graph`] computes them exactly while the input is small, and
//!    [`fn@nn_descent`] approximates them above the size at which umap-learn
//!    stops computing every distance.
//! 2. [`fn@smooth_knn_dist`] — a per-point bandwidth, so that neighbourhoods are
//!    comparable across regions of different density.
//! 3. [`fn@fuzzy_simplicial_set`] — a weighted, symmetrised graph.
//! 4. [`fn@optimize_layout`] — gradient descent placing the points in the
//!    low-dimensional space.
//!
//! # Relation to the Python
//!
//! `get_reducer` passes `random_state=None`, so umap-learn seeds itself from
//! the OS and parallelises its layout loop; two Python runs on identical input
//! give different embeddings, and therefore different niche labels. There is no
//! reference output to match. This implementation is deterministic instead:
//! same input and seed, same embedding, whatever the machine or thread count.

pub mod find_ab_params;
pub mod fuzzy_simplicial_set;
pub mod init_layout;
pub mod knn_graph;
pub mod metric;
pub mod nn_descent;
pub mod optimize_layout;
pub mod rannoy;
pub mod seurat;
pub mod smooth_knn_dist;
pub mod spectral_layout;

pub use find_ab_params::find_ab_params;
pub use fuzzy_simplicial_set::fuzzy_simplicial_set;
pub use init_layout::init_layout;
pub use knn_graph::{knn_graph, KnnGraph};
pub use metric::Metric;
pub use nn_descent::{cluster_neighbours, nn_descent, umap_neighbours};
pub use optimize_layout::{optimize_layout, LAYOUT_REVISION};
pub use smooth_knn_dist::smooth_knn_dist;
pub use spectral_layout::spectral_layout;

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Normal};

use crate::error::{CoreError, Result};

/// Which implementation of UMAP a run reproduces — the configuration's
/// `umap_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Flavor {
    /// umap-learn 0.5.12 as `mosna/clustering.py::get_reducer` calls it, with
    /// its own default start, `init='spectral'`, on the features themselves.
    #[default]
    UmapLearn,
    /// Seurat's `ScaleData` → `RunPCA` → `RunUMAP` with uwot, on the first
    /// `n_pcs` principal components. See [`mod@seurat`].
    Seurat,
}

/// Standard deviation of the noise `noisy_scale_coords` adds to the spectral
/// start: it separates points the start puts exactly on top of one another.
const INIT_NOISE: f64 = 1e-4;

/// The arithmetic the reduction runs in.
///
/// # Why single precision
///
/// umap-learn is `float32` from end to end, and this is the stage that mirrors
/// it: `check_array(X, dtype=np.float32)` on the input matrix, `rho` and
/// `sigma` as `np.zeros(..., dtype=np.float32)`, the fuzzy graph's weights as
/// `vals = np.zeros(knn_indices.size, dtype=np.float32)`, `knn_dists` cast
/// before use, and an embedding that stays `float32` throughout its gradient
/// descent. Running the port in `f64` did not merely differ from the reference
/// in its algorithms — it differed in its arithmetic, and it was the port that
/// was out of step.
///
/// Nothing is lost. The matrix this reduces is the NAS feature table: means and
/// standard deviations of one-hot indicators over a Delaunay neighbourhood of
/// six or seven cells, so values in `[0, 1]` carrying three significant decimal
/// digits. Single precision carries seven.
///
/// # What stays in double precision
///
/// The boundary is this module. The NAS features, the niche composition and
/// everything written to disk as a result remain `f64`: they are the analysis'
/// output, not coordinates on the way to a clustering. Two accumulators inside
/// the stage stay wide as well, each for a stated reason — the cohort-wide mean
/// in [`fn@smooth_knn_dist`] and the covariance in [`fn@init_layout`] — and
/// [`fn@find_ab_params`] is fitted in `f64` the way `scipy.optimize.curve_fit`
/// is.
pub type Scalar = f32;

/// Settings of a UMAP run.
///
/// Defaults match umap-learn's, so a configuration that does not mention a
/// parameter behaves the way the Python did.
#[derive(Debug, Clone, PartialEq)]
pub struct UmapParams {
    /// Dimensionality of the embedding.
    pub n_components: usize,
    /// Size of the local neighbourhood, the point itself included as in
    /// umap-learn; the balance between local and global structure.
    pub n_neighbors: usize,
    pub metric: Metric,
    /// How tightly points may pack together in the embedding.
    pub min_dist: f64,
    /// Scale of the embedded distances.
    pub spread: f64,
    /// Layout iterations. `0` selects umap-learn's rule: 500 for small inputs,
    /// 200 above ten thousand points.
    pub n_epochs: usize,
    pub learning_rate: f64,
    /// Negative samples drawn per positive one.
    pub negative_sample_rate: usize,
    /// Weight of the repulsive term.
    pub repulsion_strength: f64,
    /// Number of neighbours guaranteed a full-strength connection.
    pub local_connectivity: f64,
    /// Which implementation is reproduced.
    pub flavor: Flavor,
    /// Principal components the Seurat flavour reduces — `RunUMAP(dims =
    /// 1:n_pcs)`, clamped to what `RunPCA` computes. Unused by umap-learn.
    pub n_pcs: usize,
    /// Run the Seurat flavour's gradient descent on every thread of the pool,
    /// as uwot does with `n_sgd_threads > 1`: concurrent updates of a shared
    /// layout, so the embedding is no longer reproducible from run to run.
    /// Off, it stays on one thread, uwot's default. Unused by umap-learn,
    /// whose descent is parallel and reproducible anyway.
    pub parallel_sgd: bool,
    pub seed: u64,
}

impl Default for UmapParams {
    fn default() -> Self {
        Self {
            n_components: 2,
            n_neighbors: 15,
            metric: Metric::Euclidean,
            min_dist: 0.1,
            spread: 1.0,
            n_epochs: 0,
            learning_rate: 1.0,
            negative_sample_rate: 5,
            repulsion_strength: 1.0,
            local_connectivity: 1.0,
            flavor: Flavor::UmapLearn,
            n_pcs: 30,
            parallel_sgd: false,
            seed: 42,
        }
    }
}

impl UmapParams {
    /// Layout iterations for a dataset of `n_rows` points.
    pub(crate) fn epochs(&self, n_rows: usize) -> usize {
        if self.n_epochs > 0 {
            self.n_epochs
        } else if n_rows <= 10_000 {
            500
        } else {
            200
        }
    }
}

/// Embed `data` into `params.n_components` dimensions.
///
/// `data` is row-major, `n_rows` by `n_features`. The result is row-major,
/// `n_rows` by `n_components`.
///
/// Both are [`Scalar`]: this is where the caller's `f64` feature matrix is
/// narrowed and where its coordinates come back. The settings stay `f64`
/// because they come from the configuration file, and are narrowed at the one
/// place each is used.
pub fn umap(
    data: &[Scalar],
    n_rows: usize,
    n_features: usize,
    params: &UmapParams,
) -> Result<Vec<Scalar>> {
    if data.len() != n_rows * n_features {
        return Err(CoreError::shape(format!(
            "data has {} values, expected {n_rows} x {n_features}",
            data.len()
        )));
    }
    if params.n_components == 0 {
        return Err(CoreError::invalid("n_components must be at least 1"));
    }
    if !data.iter().all(|v| v.is_finite()) {
        return Err(CoreError::numeric(
            "umap",
            "the input contains a non-finite value",
        ));
    }

    // Below three points there is no neighbourhood structure to model: the
    // leading principal components are the answer, whichever the flavour.
    if n_rows < 3 {
        return Ok(init_layout(
            data,
            n_rows,
            n_features,
            params.n_components,
            params.seed,
        ));
    }

    if params.flavor == Flavor::Seurat {
        return Ok(seurat::umap_seurat(data, n_rows, n_features, params));
    }

    // `n_neighbors` counts the point itself, as umap-learn's neighbour lists
    // do: the search is for the `n_neighbors - 1` *other* points, and
    // `smooth_knn_dist` adds the point back where umap-learn counts it.
    let k = (params.n_neighbors.max(2) - 1).min(n_rows - 1);
    let graph = umap_neighbours(data, n_rows, n_features, k, params.metric, params.seed);
    let edges = fuzzy_simplicial_set(&graph, n_rows, params.local_connectivity as Scalar);
    let n_epochs = params.epochs(n_rows);

    // umap-learn's `init='spectral'`. `graph.data[graph.data <
    // graph.data.max() / n_epochs] = 0`: the edges too weak to be sampled once
    // are gone before umap-learn initialises, so they do not join components
    // either.
    let max_weight = edges.iter().map(|e| e.2).fold(0.0 as Scalar, Scalar::max);
    let floor = max_weight / n_epochs.max(1) as Scalar;
    let pruned: Vec<(usize, usize, Scalar)> =
        edges.iter().copied().filter(|e| e.2 >= floor).collect();
    let layout = spectral_layout(
        data,
        n_rows,
        n_features,
        &pruned,
        params.n_components,
        params.metric,
        params.seed,
    );
    let mut embedding = noisy_scale_coords(layout, params.seed);
    rescale_to_ten(&mut embedding, n_rows, params.n_components);

    // Fitted in `f64`, as `scipy.optimize.curve_fit` is, and applied in single
    // precision like the rest of the layout.
    let (a, b) = find_ab_params(params.spread, params.min_dist);
    let (a, b) = (a as Scalar, b as Scalar);

    optimize_layout(
        &mut embedding,
        n_rows,
        params.n_components,
        &edges,
        n_epochs,
        a,
        b,
        params.learning_rate as Scalar,
        params.negative_sample_rate,
        params.repulsion_strength as Scalar,
        params.seed,
    );

    Ok(embedding)
}

/// umap-learn's `noisy_scale_coords(coords, max_coord=10, noise=0.0001)`:
/// scaled so the largest coordinate is 10, then a little Gaussian noise.
fn noisy_scale_coords(coords: Vec<f64>, seed: u64) -> Vec<Scalar> {
    let extent = coords.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let expansion = if extent > 0.0 { 10.0 / extent } else { 1.0 };
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x2545_f491_4f6c_dd1d);
    let noise = Normal::new(0.0, INIT_NOISE).expect("a positive standard deviation");
    coords
        .into_iter()
        .map(|v| (v * expansion) as Scalar + noise.sample(&mut rng) as Scalar)
        .collect()
}

/// `10 * (embedding - min) / (max - min)`, column by column — what umap-learn
/// 0.5.12 does to every starting layout before optimising it. A column with
/// no spread is left at zero rather than divided by it.
fn rescale_to_ten(embedding: &mut [Scalar], n_rows: usize, n_components: usize) {
    for d in 0..n_components {
        let (mut lo, mut hi) = (Scalar::INFINITY, Scalar::NEG_INFINITY);
        for row in 0..n_rows {
            let v = embedding[row * n_components + d];
            lo = lo.min(v);
            hi = hi.max(v);
        }
        let span = hi - lo;
        for row in 0..n_rows {
            let v = &mut embedding[row * n_components + d];
            *v = if span > 0.0 {
                10.0 * (*v - lo) / span
            } else {
                0.0
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_mismatched_shape() {
        let err = umap(&[1.0, 2.0, 3.0], 2, 2, &UmapParams::default()).unwrap_err();
        assert!(err.to_string().contains("expected 2 x 2"));
    }

    #[test]
    fn rejects_non_finite_input() {
        let data = vec![1.0, Scalar::NAN, 3.0, 4.0];
        let err = umap(&data, 2, 2, &UmapParams::default()).unwrap_err();
        assert!(err.to_string().contains("non-finite"));
    }

    #[test]
    fn rejects_a_zero_dimensional_embedding() {
        let params = UmapParams {
            n_components: 0,
            ..Default::default()
        };
        assert!(umap(&[1.0, 2.0], 1, 2, &params).is_err());
    }

    #[test]
    fn the_epoch_schedule_follows_the_umap_learn_rule() {
        let auto = UmapParams::default();
        assert_eq!(auto.epochs(500), 500);
        assert_eq!(auto.epochs(50_000), 200);

        let explicit = UmapParams {
            n_epochs: 37,
            ..Default::default()
        };
        assert_eq!(explicit.epochs(50_000), 37);
    }

    /// Two blobs far apart in eight features, the second shifted on every axis.
    fn two_blobs(per_blob: usize) -> Vec<Scalar> {
        let mut rng = ChaCha8Rng::seed_from_u64(5);
        let noise = Normal::new(0.0, 0.3).unwrap();
        (0..2 * per_blob)
            .flat_map(|i| {
                let shift = if i < per_blob { 0.0 } else { 6.0 };
                (0..8)
                    .map(|f| shift * (1.0 + f as f64 / 8.0) + noise.sample(&mut rng))
                    .collect::<Vec<_>>()
            })
            .map(|v| v as Scalar)
            .collect()
    }

    fn mean_of(embedding: &[Scalar], rows: std::ops::Range<usize>) -> [f64; 2] {
        let n = rows.len() as f64;
        let mut m = [0.0; 2];
        for i in rows {
            m[0] += embedding[i * 2] as f64 / n;
            m[1] += embedding[i * 2 + 1] as f64 / n;
        }
        m
    }

    #[test]
    fn both_flavours_keep_two_blobs_apart_and_seurat_centres_the_result() {
        let per_blob = 150;
        let data = two_blobs(per_blob);
        for metric in [Metric::Euclidean, Metric::Cosine] {
            for flavor in [Flavor::UmapLearn, Flavor::Seurat] {
                let params = UmapParams {
                    flavor,
                    metric,
                    n_neighbors: 30,
                    min_dist: 0.3,
                    n_epochs: 100,
                    ..Default::default()
                };
                let embedding = umap(&data, 2 * per_blob, 8, &params).unwrap();
                assert!(embedding.iter().all(|v| v.is_finite()));
                let (a, b) = (
                    mean_of(&embedding, 0..per_blob),
                    mean_of(&embedding, per_blob..2 * per_blob),
                );
                let gap = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
                assert!(gap > 2.0, "{flavor:?} {metric:?}: blobs only {gap} apart");

                if flavor == Flavor::Seurat {
                    let centre = mean_of(&embedding, 0..2 * per_blob);
                    assert!(centre[0].abs() < 1e-3 && centre[1].abs() < 1e-3);
                    let again = umap(&data, 2 * per_blob, 8, &params).unwrap();
                    assert_eq!(embedding, again, "the Seurat flavour is deterministic");
                }
            }
        }
    }

    #[test]
    fn the_seurat_flavour_runs_through_annoy_above_the_exact_threshold() {
        // 4096 rows and more go to Annoy even for the Euclidean metric.
        let per_blob = 2100;
        let data = two_blobs(per_blob);
        let params = UmapParams {
            flavor: Flavor::Seurat,
            n_neighbors: 15,
            n_epochs: 30,
            n_pcs: 5,
            ..Default::default()
        };
        let embedding = umap(&data, 2 * per_blob, 8, &params).unwrap();
        let (a, b) = (
            mean_of(&embedding, 0..per_blob),
            mean_of(&embedding, per_blob..2 * per_blob),
        );
        assert!(((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() > 2.0);
    }

    /// Both modes, end to end: the thread count changes the time alone.
    #[test]
    fn neither_flavour_depends_on_the_thread_count() {
        let data = two_blobs(2500); // 5000 rows: the approximate searches
        for flavor in [Flavor::UmapLearn, Flavor::Seurat] {
            let params = UmapParams {
                flavor,
                n_epochs: 5,
                ..UmapParams::default()
            };
            let on = |threads: usize| {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .unwrap()
                    .install(|| umap(&data, 5000, 8, &params).unwrap())
            };
            assert_eq!(on(1), on(4), "{flavor:?}");
        }
    }

    #[test]
    fn n_neighbors_is_clamped_to_the_dataset() {
        // Four points, fifteen neighbours requested: must not panic.
        let data: Vec<Scalar> = (0..8).map(|i| i as Scalar).collect();
        let embedding = umap(&data, 4, 2, &UmapParams::default()).unwrap();
        assert_eq!(embedding.len(), 8);
        assert!(embedding.iter().all(|v| v.is_finite()));
    }
}
