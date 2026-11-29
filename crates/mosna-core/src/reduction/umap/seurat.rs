//! UMAP as Seurat computes it: `ScaleData` → `RunPCA` → `RunUMAP` with its
//! default engine, uwot.
//!
//! # The chain reproduced
//!
//! 1. **`ScaleData`** — each feature centred on its mean and divided by its
//!    standard deviation (`n - 1`), then clipped *from above* at `scale.max =
//!    10`, as `FastDenseRowScale` does. A feature with no variance becomes 0.
//! 2. **`RunPCA`** — with `approx = TRUE`, a truncated SVD of the scaled
//!    matrix (`irlba`, no further centring) for `npcs = min(50, n_features -
//!    1)` components; the cell embeddings are `U D`, the scores.
//! 3. **`RunUMAP(dims = 1:n_pcs)`** — `uwot::umap` on those scores, with
//!    whatever `n_neighbors`, `metric` and `min_dist` the configuration gives
//!    (Seurat's own defaults being 30, `cosine` and 0.3):
//!    * neighbours: `FNN` (exact) below 4096 cells for the Euclidean metric,
//!      Annoy otherwise — 50 trees, `search_k = 2 * n_neighbors * 50`; see
//!      [`crate::reduction::umap::annoy`];
//!    * the fuzzy graph: uwot's `smooth_knn` — `rho` interpolated by
//!      `local_connectivity`, `sigma` by bisection to `log2(k)` over the
//!      neighbours other than the first, the best `sigma` kept when the
//!      bisection does not converge — then the fuzzy union, in double
//!      precision;
//!    * the start: the normalised-Laplacian eigenvectors scaled to a largest
//!      coordinate of 10 plus noise of standard deviation 1e-4 when the graph
//!      is connected; when it is not, uwot's `spca` fallback — the first
//!      principal components of the input, each scaled to a standard deviation
//!      of 1. Nothing is range-scaled to `[0, 10]`, unlike umap-learn;
//!    * the edges too weak to be sampled once are pruned *after* the start;
//!    * the layout: uwot's single-threaded stochastic gradient descent
//!      (`n_sgd_threads = 0`), edge by edge in column order, both ends of an
//!      edge moving in place, `d^2` floored at `FLT_EPSILON`, gradients clipped
//!      to ±4, `alpha` decaying linearly;
//!    * the result centred on the origin.
//!
//! # Where this departs from Seurat
//!
//! The random streams, which are R's and Annoy's there and this crate's seeded
//! ones here; and the SVD, which is solved exactly rather than by `irlba` —
//! the same components up to the sign `irlba` happens to return.

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Normal};
use rayon::prelude::*;

use crate::linalg::eigen::symmetric_eigen;
use crate::reduction::umap::annoy::Annoy;
use crate::reduction::umap::find_ab_params::find_ab_params;
use crate::reduction::umap::metric::Metric;
use crate::reduction::umap::optimize_layout::negative_sample;
use crate::reduction::umap::spectral_layout::{count_components, normalized_laplacian_layout};
use crate::reduction::umap::{Scalar, UmapParams};

/// `RunPCA`'s `npcs` default: at most this many components are computed.
pub const MAX_PCS: usize = 50;

/// `ScaleData`'s `scale.max`.
const SCALE_MAX: f64 = 10.0;

/// uwot's `n_trees`.
const N_TREES: usize = 50;

/// Below this many cells uwot searches exactly, for the Euclidean metric.
const FNN_MAX_ROWS: usize = 4096;

/// `smooth_knn`'s tolerance, iteration cap and `min_k_dist_scale`.
const SMOOTH_TOL: f64 = 1e-5;
const SMOOTH_ITER: usize = 64;
const MIN_K_DIST_SCALE: f64 = 1e-3;

/// The principal components `RunUMAP(dims = 1:n_pcs)` would be handed, row
/// major `n_rows x dims`, and `dims`.
///
/// `n_pcs` is clamped to what `RunPCA` computes: `min(50, n_features - 1)`,
/// and never more than the cells allow.
pub fn seurat_pca(
    data: &[Scalar],
    n_rows: usize,
    n_features: usize,
    n_pcs: usize,
) -> (Vec<f64>, usize) {
    let scaled = scale_data(data, n_rows, n_features);
    let npcs = MAX_PCS
        .min(n_features.saturating_sub(1))
        .min(n_rows.saturating_sub(1))
        .max(1)
        .min(n_features);
    let dims = n_pcs.clamp(1, npcs);
    (
        principal_scores(&scaled, n_rows, n_features, dims, false),
        dims,
    )
}

/// `ScaleData`: centre, scale by the sample standard deviation, clip at 10
/// from above; a constant feature is 0 throughout.
fn scale_data(data: &[Scalar], n_rows: usize, n_features: usize) -> Vec<f64> {
    let mut sum = vec![0.0f64; n_features];
    let mut sum_sq = vec![0.0f64; n_features];
    for row in data.chunks_exact(n_features) {
        for (f, &v) in row.iter().enumerate() {
            let v = v as f64;
            sum[f] += v;
            sum_sq[f] += v * v;
        }
    }
    let n = n_rows as f64;
    let mean: Vec<f64> = sum.iter().map(|s| s / n).collect();
    let inv_sigma: Vec<Option<f64>> = (0..n_features)
        .map(|f| {
            let numerator = sum_sq[f] - sum[f] * sum[f] / n;
            let sigma = (numerator / (n - 1.0)).sqrt();
            (sigma > 0.0 && sigma.is_finite()).then(|| 1.0 / sigma)
        })
        .collect();

    let mut scaled = vec![0.0f64; n_rows * n_features];
    scaled
        .par_chunks_mut(n_features)
        .zip(data.par_chunks(n_features))
        .for_each(|(out, row)| {
            for f in 0..n_features {
                out[f] = match inv_sigma[f] {
                    Some(inv) => ((row[f] as f64 - mean[f]) * inv).min(SCALE_MAX),
                    None => 0.0,
                };
            }
        });
    scaled
}

/// The scores on the `dims` leading principal axes of `x`, row-major.
///
/// With `center` false this is the truncated SVD `U D` of `x` itself, as
/// `RunPCA` takes it of data `ScaleData` already centred; with `center` true
/// the columns are centred first, as `prcomp` does for uwot's `pca_init`. The
/// axes are the eigenvectors of the `p x p` Gram matrix — `p` is the width of
/// the feature table, tens of columns — each signed so that its largest loading
/// is positive.
fn principal_scores(x: &[f64], n: usize, p: usize, dims: usize, center: bool) -> Vec<f64> {
    let mean: Vec<f64> = if center {
        let mut mean = vec![0.0f64; p];
        for row in x.chunks_exact(p) {
            for (m, v) in mean.iter_mut().zip(row) {
                *m += v;
            }
        }
        mean.iter_mut().for_each(|m| *m /= n as f64);
        mean
    } else {
        vec![0.0; p]
    };

    let gram = x
        .par_chunks(p)
        .fold(
            || vec![0.0f64; p * p],
            |mut acc, row| {
                for i in 0..p {
                    let di = row[i] - mean[i];
                    if di == 0.0 {
                        continue;
                    }
                    for j in i..p {
                        acc[i * p + j] += di * (row[j] - mean[j]);
                    }
                }
                acc
            },
        )
        .reduce(
            || vec![0.0f64; p * p],
            |mut a, b| {
                a.iter_mut().zip(&b).for_each(|(x, y)| *x += y);
                a
            },
        );
    let mut gram = gram;
    for i in 0..p {
        for j in 0..i {
            gram[i * p + j] = gram[j * p + i];
        }
    }

    let eigen = symmetric_eigen(&gram, p);
    // Ascending, so the leading axes are last.
    let axes: Vec<Vec<f64>> = (0..dims)
        .map(|c| {
            let k = p - 1 - c.min(p - 1);
            let mut axis: Vec<f64> = (0..p).map(|f| eigen.vectors[f * p + k]).collect();
            let pivot = axis
                .iter()
                .copied()
                .fold(0.0f64, |m, v| if v.abs() > m.abs() { v } else { m });
            if pivot < 0.0 {
                axis.iter_mut().for_each(|v| *v = -*v);
            }
            // A component beyond the rank of the data carries nothing.
            if eigen.values[k] <= 0.0 || c >= p {
                axis.iter_mut().for_each(|v| *v = 0.0);
            }
            axis
        })
        .collect();

    let mut scores = vec![0.0f64; n * dims];
    scores
        .par_chunks_mut(dims)
        .zip(x.par_chunks(p))
        .for_each(|(out, row)| {
            for (c, axis) in axes.iter().enumerate() {
                out[c] = row
                    .iter()
                    .zip(&mean)
                    .zip(axis)
                    .map(|((v, m), a)| (v - m) * a)
                    .sum();
            }
        });
    scores
}

/// The full Seurat chain on `data`, `n_rows x n_features`. The caller has
/// checked the shape, the finiteness and that there are at least three rows.
pub fn umap_seurat(
    data: &[Scalar],
    n_rows: usize,
    n_features: usize,
    params: &UmapParams,
) -> Vec<Scalar> {
    let dim = params.n_components;
    let (pcs, dims) = seurat_pca(data, n_rows, n_features, params.n_pcs);

    // uwot refuses more neighbours than cells; the list counts the cell itself.
    let k = params.n_neighbors.max(2).min(n_rows);
    let neighbours = if n_rows < FNN_MAX_ROWS && params.metric == Metric::Euclidean {
        exact_neighbours(&pcs, n_rows, dims, k)
    } else {
        // RcppAnnoy stores single precision.
        let narrowed: Vec<Scalar> = pcs.iter().map(|&v| v as Scalar).collect();
        let index = Annoy::build(&narrowed, n_rows, dims, params.metric, N_TREES, params.seed);
        let search_k = 2 * params.n_neighbors.max(2) * N_TREES;
        (0..n_rows)
            .into_par_iter()
            .map(|i| index.query(i, k, search_k))
            .collect()
    };

    let graph = fuzzy_graph(&neighbours, n_rows, params.local_connectivity);
    let n_epochs = params.epochs(n_rows);

    let mut embedding = initial_layout(&pcs, n_rows, dims, &graph, dim, params.seed);

    // `V@x[V@x < max(V@x) / n_epochs] <- 0`, after the start.
    let max_weight = graph.iter().map(|e| e.2).fold(0.0f64, f64::max);
    let floor = max_weight / n_epochs.max(1) as f64;
    let edges: Vec<(usize, usize, f64)> = graph.into_iter().filter(|e| e.2 >= floor).collect();

    let (a, b) = find_ab_params(params.spread, params.min_dist);
    sgd(
        &mut embedding,
        n_rows,
        dim,
        &edges,
        n_epochs,
        a as f32,
        b as f32,
        params.learning_rate as f32,
        params.negative_sample_rate,
        params.repulsion_strength as f32,
        params.seed,
    );

    // `scale(embedding, center = TRUE, scale = FALSE)`.
    for d in 0..dim {
        let mean = (0..n_rows)
            .map(|i| embedding[i * dim + d] as f64)
            .sum::<f64>()
            / n_rows as f64;
        for i in 0..n_rows {
            embedding[i * dim + d] = (embedding[i * dim + d] as f64 - mean) as Scalar;
        }
    }
    embedding
}

/// `FNN_nn(include_self = TRUE)`: the cell itself at distance 0, then its
/// `k - 1` nearest others, exactly, ties to the smaller index.
fn exact_neighbours(x: &[f64], n: usize, p: usize, k: usize) -> Vec<Vec<(u32, f64)>> {
    (0..n)
        .into_par_iter()
        .map(|i| {
            let xi = &x[i * p..(i + 1) * p];
            let mut others: Vec<(f64, u32)> = (0..n)
                .filter(|&j| j != i)
                .map(|j| {
                    let xj = &x[j * p..(j + 1) * p];
                    let d2: f64 = xi.iter().zip(xj).map(|(a, b)| (a - b) * (a - b)).sum();
                    (d2.sqrt(), j as u32)
                })
                .collect();
            let by = |a: &(f64, u32), b: &(f64, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
            let take = (k - 1).min(others.len());
            if take > 0 && take < others.len() {
                others.select_nth_unstable_by(take - 1, by);
            }
            others.truncate(take);
            others.sort_unstable_by(by);
            std::iter::once((i as u32, 0.0))
                .chain(others.into_iter().map(|(d, j)| (j, d)))
                .collect()
        })
        .collect()
}

/// uwot's `fuzzy_simplicial_set`: `smooth_knn` on each neighbour list, the
/// cell's own entry dropped, then the fuzzy union `P + P' - P o P'`. Each
/// undirected edge once, `(a, b, w)` with `a < b`, sorted.
fn fuzzy_graph(
    neighbours: &[Vec<(u32, f64)>],
    n_rows: usize,
    local_connectivity: f64,
) -> Vec<(usize, usize, f64)> {
    let all: Vec<f64> = neighbours
        .iter()
        .flat_map(|row| row.iter().map(|&(_, d)| d))
        .collect();
    let mean_distances = mean_average(&all);

    let weights: Vec<Vec<f64>> = neighbours
        .par_iter()
        .map(|row| {
            let distances: Vec<f64> = row.iter().map(|&(_, d)| d).collect();
            smooth_knn(&distances, local_connectivity, mean_distances)
        })
        .collect();

    // Directed entries, keyed by the unordered pair; `forward` says which way.
    let mut entries: Vec<(u32, u32, bool, f64)> = Vec::new();
    for (i, (row, w)) in neighbours.iter().zip(&weights).enumerate() {
        for (&(j, _), &weight) in row.iter().zip(w) {
            let j = j as usize;
            if j == i {
                continue;
            }
            let (a, b) = if i < j { (i, j) } else { (j, i) };
            entries.push((a as u32, b as u32, i < j, weight));
        }
    }
    entries.par_sort_unstable_by(|x, y| (x.0, x.1, x.2).cmp(&(y.0, y.1, y.2)));

    let mut graph = Vec::with_capacity(entries.len());
    let mut at = 0;
    while at < entries.len() {
        let (a, b) = (entries[at].0, entries[at].1);
        let (mut forward, mut backward) = (0.0f64, 0.0f64);
        while at < entries.len() && entries[at].0 == a && entries[at].1 == b {
            if entries[at].2 {
                forward = entries[at].3;
            } else {
                backward = entries[at].3;
            }
            at += 1;
        }
        let w = forward + backward - forward * backward;
        if w != 0.0 {
            graph.push((a as usize, b as usize, w));
        }
    }
    debug_assert!(graph.iter().all(|e| e.0 < n_rows && e.1 < n_rows));
    graph
}

/// uwot's running mean.
fn mean_average(v: &[f64]) -> f64 {
    let mut mean = 0.0f64;
    for (i, &x) in v.iter().enumerate() {
        mean += (x - mean) / (i + 1) as f64;
    }
    mean
}

/// uwot's `smooth_knn` for one cell, `skip_first = TRUE`, target `log2(k)`:
/// the membership strength of each listed neighbour, the first included.
fn smooth_knn(distances: &[f64], local_connectivity: f64, mean_distances: f64) -> Vec<f64> {
    let k = distances.len();
    if k == 0 {
        return Vec::new();
    }
    let target = (k as f64).log2();

    // `find_rho`, over the distances from the first positive one on.
    let nzero_begin = distances.iter().position(|&d| d > 0.0).unwrap_or(k);
    let nnzero = k - nzero_begin;
    let mut rho = 0.0;
    if nnzero as f64 >= local_connectivity {
        let index = local_connectivity.floor() as usize;
        let interpolation = local_connectivity - index as f64;
        if index > 0 {
            rho = distances[nzero_begin + index - 1];
            if interpolation >= SMOOTH_TOL {
                rho += interpolation * (distances[nzero_begin + index] - rho);
            }
        } else if nnzero > 0 {
            rho = interpolation * distances[nzero_begin];
        }
    } else if nnzero > 0 {
        rho = distances[k - 1];
    }

    // `find_sigma`, skipping the first neighbour.
    let mut sigma = 1.0f64;
    let mut sigma_best = sigma;
    let mut adiff_min = f64::MAX;
    let (mut lo, mut hi) = (0.0f64, f64::MAX);
    let mut converged = false;
    for _ in 0..SMOOTH_ITER {
        let val: f64 = distances[1..]
            .iter()
            .map(|&d| {
                let rj = d - rho;
                if rj <= 0.0 {
                    1.0
                } else {
                    (-rj / sigma).exp()
                }
            })
            .sum();
        let adiff = (val - target).abs();
        if adiff < SMOOTH_TOL {
            converged = true;
            break;
        }
        if adiff < adiff_min {
            adiff_min = adiff;
            sigma_best = sigma;
        }
        if val > target {
            hi = sigma;
            sigma = 0.5 * (lo + hi);
        } else {
            lo = sigma;
            if hi == f64::MAX {
                sigma *= 2.0;
            } else {
                sigma = 0.5 * (lo + hi);
            }
        }
    }
    if !converged {
        sigma = sigma_best;
    }
    sigma = if rho > 0.0 {
        sigma.max(MIN_K_DIST_SCALE * mean_average(distances))
    } else {
        sigma.max(MIN_K_DIST_SCALE * mean_distances)
    };

    distances
        .iter()
        .map(|&d| {
            let rj = d - rho;
            if rj <= 0.0 {
                1.0
            } else {
                (-rj / sigma).exp()
            }
        })
        .collect()
}

/// uwot's `init = "spectral"`, with its fallback to `spca` on a disconnected
/// graph, row-major `n_rows x dim`.
fn initial_layout(
    pcs: &[f64],
    n_rows: usize,
    dims: usize,
    graph: &[(usize, usize, f64)],
    dim: usize,
    seed: u64,
) -> Vec<Scalar> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6a09_e667_f3bc_c909);
    let edges: Vec<(usize, usize, Scalar)> =
        graph.iter().map(|&(a, b, w)| (a, b, w as Scalar)).collect();

    if count_components(n_rows, &edges) > 1 {
        // `init <- "spca"; init_sdev <- 1`: `pca_init` then `scale_coords`.
        let scores = principal_scores(pcs, n_rows, dims, dim, true);
        let mut layout = vec![0.0 as Scalar; n_rows * dim];
        for d in 0..dim {
            let column: Vec<f64> = (0..n_rows).map(|i| scores[i * dim + d]).collect();
            let mean = column.iter().sum::<f64>() / n_rows as f64;
            let sd = (column.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>()
                / (n_rows as f64 - 1.0))
                .sqrt();
            for i in 0..n_rows {
                layout[i * dim + d] = if sd > 0.0 {
                    ((column[i] - mean) / sd) as Scalar
                } else {
                    // A component the input does not have: uwot would stop on
                    // the NaN; a unit-variance draw keeps the axis usable.
                    Normal::new(0.0, 1.0).unwrap().sample(&mut rng) as Scalar
                };
            }
        }
        return layout;
    }

    match normalized_laplacian_layout(n_rows, &edges, dim, seed) {
        // `scale_and_jitter(coords, max_coord = 10, sd = 1e-4)`.
        Some(coords) => {
            let extent = coords.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let expansion = if extent > 0.0 { 10.0 / extent } else { 1.0 };
            let noise = Normal::new(0.0, 1e-4).unwrap();
            coords
                .into_iter()
                .map(|v| (v * expansion + noise.sample(&mut rng)) as Scalar)
                .collect()
        }
        // `rand_init`: uniform on [-10, 10].
        None => (0..n_rows * dim)
            .map(|_| rng.gen_range(-10.0..10.0) as Scalar)
            .collect(),
    }
}

/// uwot's `optimize_layout_umap` with `n_sgd_threads = 0`, `batch = FALSE`,
/// `move_other = TRUE`: one pass over the directed edges per epoch, in the
/// column order of the sparse graph, updating the layout in place.
#[allow(clippy::too_many_arguments)]
fn sgd(
    embedding: &mut [Scalar],
    n_rows: usize,
    dim: usize,
    graph: &[(usize, usize, f64)],
    n_epochs: usize,
    a: f32,
    b: f32,
    initial_alpha: f32,
    negative_sample_rate: usize,
    gamma: f32,
    seed: u64,
) {
    if graph.is_empty() || n_epochs == 0 {
        return;
    }
    // Both directions; `positive_head <- V@i`, `positive_tail` the column,
    // ordered by column then row.
    let mut edges: Vec<(u32, u32, f64)> = Vec::with_capacity(2 * graph.len());
    for &(i, j, w) in graph {
        edges.push((i as u32, j as u32, w));
        edges.push((j as u32, i as u32, w));
    }
    edges.par_sort_unstable_by(|x, y| (x.1, x.0).cmp(&(y.1, y.0)));

    // `make_epochs_per_sample`, in double, handed over as float.
    let max_weight = edges.iter().map(|e| e.2).fold(0.0f64, f64::max);
    let epochs_per_sample: Vec<f32> = edges
        .iter()
        .map(|e| {
            let n_samples = n_epochs as f64 * (e.2 / max_weight);
            if n_samples > 0.0 {
                (n_epochs as f64 / n_samples) as f32
            } else {
                -1.0
            }
        })
        .collect();
    let nsr = 1.0f32 / negative_sample_rate.max(1) as f32;
    let epochs_per_negative: Vec<f32> = epochs_per_sample.iter().map(|e| e * nsr).collect();
    let mut next_sample = epochs_per_sample.clone();
    let mut next_negative = epochs_per_negative.clone();

    let a_b_m2 = -2.0 * a * b;
    let gamma_b_2 = 2.0 * gamma * b;
    let mut alpha = initial_alpha;
    let mut disp = vec![0.0f32; dim];

    for epoch in 0..n_epochs {
        let now = epoch as f32;
        for (e, &(head, tail, _)) in edges.iter().enumerate() {
            if next_sample[e] > now {
                continue;
            }
            let dj = head as usize * dim;
            let dk = tail as usize * dim;

            // Attraction, both ends moving.
            let d2 = d2diff(embedding, dj, dk, dim, &mut disp);
            let pd2b = d2.powf(b);
            let coeff = (a_b_m2 * pd2b) / (d2 * (a * pd2b + 1.0));
            for d in 0..dim {
                let step = alpha * (coeff * disp[d]).clamp(-4.0, 4.0);
                embedding[dj + d] += step;
                embedding[dk + d] -= step;
            }

            // Repulsion of the head alone.
            let n_negative = ((now - next_negative[e]) / epochs_per_negative[e]) as usize;
            for draw in 0..n_negative {
                let other = negative_sample(seed, epoch, e, draw, n_rows) * dim;
                if other == dj {
                    continue;
                }
                let d2 = d2diff(embedding, dj, other, dim, &mut disp);
                let coeff = gamma_b_2 / ((0.001 + d2) * (a * d2.powf(b) + 1.0));
                for d in 0..dim {
                    embedding[dj + d] += alpha * (coeff * disp[d]).clamp(-4.0, 4.0);
                }
            }

            next_sample[e] += epochs_per_sample[e];
            next_negative[e] += n_negative as f32 * epochs_per_negative[e];
        }
        // `linear_decay(initial_alpha, epoch, n_epochs)`.
        alpha = (initial_alpha as f64 * (1.0 - (epoch as f32 / n_epochs as f32) as f64)) as f32;
    }
}

/// Squared distance, floored at `FLT_EPSILON`, with the displacement kept.
#[inline]
fn d2diff(x: &[Scalar], i: usize, j: usize, dim: usize, disp: &mut [f32]) -> f32 {
    let mut d2 = 0.0f32;
    for d in 0..dim {
        let diff = x[i + d] - x[j + d];
        disp[d] = diff;
        d2 += diff * diff;
    }
    d2.max(f32::EPSILON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_data_centres_scales_and_clips_from_above_only() {
        // One outlier far above, the rest at zero: its z-score exceeds 10.
        let n = 200;
        let mut data = vec![0.0 as Scalar; n * 2];
        data[0] = 1000.0;
        for i in 0..n {
            data[i * 2 + 1] = 3.0; // constant feature
        }
        let scaled = scale_data(&data, n, 2);
        assert_eq!(scaled[0], 10.0);
        assert!(scaled[2] < 0.0 && scaled[2] > -1.0);
        assert!((0..n).all(|i| scaled[i * 2 + 1] == 0.0));
    }

    #[test]
    fn the_pca_keeps_at_most_fifty_and_at_most_width_minus_one() {
        let data: Vec<Scalar> = (0..40 * 4).map(|i| ((i * 37) % 11) as Scalar).collect();
        let (_, dims) = seurat_pca(&data, 40, 4, 30);
        assert_eq!(dims, 3);
        let (scores, dims) = seurat_pca(&data, 40, 4, 2);
        assert_eq!(dims, 2);
        assert_eq!(scores.len(), 80);
    }

    #[test]
    fn pca_scores_are_centred_and_ordered_by_variance() {
        let n = 300;
        let data: Vec<Scalar> = (0..n)
            .flat_map(|i| {
                let t = i as Scalar / n as Scalar;
                [
                    t * 10.0,
                    t * 3.0 + ((i * 13) % 7) as Scalar * 0.1,
                    ((i * 29) % 5) as Scalar,
                ]
            })
            .collect();
        let (scores, dims) = seurat_pca(&data, n, 3, 2);
        let var = |c: usize| {
            let m = (0..n).map(|i| scores[i * dims + c]).sum::<f64>() / n as f64;
            assert!(m.abs() < 1e-9);
            (0..n)
                .map(|i| (scores[i * dims + c] - m).powi(2))
                .sum::<f64>()
        };
        assert!(var(0) >= var(1));
    }

    #[test]
    fn smooth_knn_reaches_its_target() {
        let distances = [0.0, 0.5, 0.7, 0.9, 1.2, 1.5, 2.0, 2.2];
        let w = smooth_knn(&distances, 1.0, 1.0);
        assert_eq!(w[0], 1.0);
        assert_eq!(w[1], 1.0); // rho is the first positive distance
        let sum: f64 = w[1..].iter().sum();
        assert!((sum - (8.0f64).log2()).abs() < 1e-4, "{sum}");
    }

    #[test]
    fn the_fuzzy_union_is_symmetric_and_drops_the_cell_itself() {
        let neighbours = vec![
            vec![(0, 0.0), (1, 1.0), (2, 2.0)],
            vec![(1, 0.0), (0, 1.0), (2, 1.5)],
            vec![(2, 0.0), (1, 1.5), (0, 2.0)],
        ];
        let graph = fuzzy_graph(&neighbours, 3, 1.0);
        assert!(graph.iter().all(|&(a, b, w)| a < b && w > 0.0 && w <= 1.0));
        assert_eq!(graph.len(), 3);
    }
}
