//! Approximate nearest neighbours by a forest of random projection trees — a
//! port of Spotify's Annoy (`annoylib.h`), the index uwot builds when Seurat's
//! `RunUMAP` searches for neighbours.
//!
//! # The name
//!
//! `RAnnoy` is the Rust Annoy. It is **not** Seurat's `nn.method = "rann"`:
//! that option calls `RANN::nn2`, a wrapper of Arya and Mount's ANN library
//! (kd-trees, exact with `eps = 0`), and only in `FindNeighbors`. `RunUMAP`
//! never touches RANN: uwot reaches Annoy through RcppAnnoy, the C++
//! `annoylib.h` bound to R — compiled, not recoded in R — and that C++ is what
//! is ported here.
//!
//! # Why a port and not a crate
//!
//! The crates that carry the name either only *read* indices built by the C++
//! library (`annoy-rs`, `ru_annoy`), are an unfinished sketch (`annoy`), or
//! keep their trees in an LMDB database on disk (`arroy`). None builds an
//! in-memory forest the way Annoy does, so the algorithm is reproduced here,
//! step for step:
//!
//! * **Splits** — `two_means`: two centroids seeded on two random points and
//!   refined over 200 random draws, each weighted by the number of points it
//!   has absorbed; the split plane is their bisector. For the angular metric
//!   the centroids are kept on the unit sphere and the plane passes through the
//!   origin.
//! * **Degenerate splits** — up to three attempts at a plane leaving no more
//!   than 95 % of the points on one side, then a coin flip per point until
//!   neither side holds more than 99 %. A margin of exactly zero is also a coin
//!   flip. Identical rows, common in the NAS table, land here.
//! * **Leaves** — a node holding at most `K = f + 2` points is a leaf, `f`
//!   being the dimension: the number of indices that fit in the space Annoy
//!   reserves for a node's vector.
//! * **Search** — one priority queue across every tree, keyed by the smallest
//!   margin met on the way down; nodes are expanded until `search_k`
//!   candidates are collected. The candidates are deduplicated, their exact
//!   distances taken, and the `k` closest kept, ties to the smaller index.
//!
//! # Where this departs from Annoy
//!
//! The random numbers. Annoy draws from its own `Kiss64Random`, seeded once
//! per index; here each tree has its own seeded ChaCha stream, so the trees
//! are built in parallel and the forest is the same whatever the core count.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;

use crate::reduction::umap::metric::Metric;
use crate::reduction::umap::Scalar;

/// `two_means`' `iteration_steps`.
const TWO_MEANS_STEPS: usize = 200;

/// The distance a family of nodes is compared by, as Annoy names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    /// `AnnoyAngular` — what uwot builds for `metric = "cosine"`.
    Angular,
    /// `AnnoyEuclidean`.
    Euclidean,
    /// `AnnoyManhattan`.
    Manhattan,
}

impl Family {
    fn of(metric: Metric) -> Self {
        match metric {
            Metric::Cosine => Family::Angular,
            Metric::Euclidean => Family::Euclidean,
            Metric::Manhattan => Family::Manhattan,
        }
    }
}

/// A node of one tree.
enum Node {
    /// At most `K` points, listed.
    Leaf(Vec<u32>),
    /// A hyperplane `offset + normal . x`; `children[1]` holds the positive
    /// side. A child is a node id at or above `n_items`, or a point.
    Split {
        normal: Vec<Scalar>,
        offset: Scalar,
        children: [u32; 2],
    },
}

/// A built forest over a row-major matrix.
pub struct RAnnoy<'a> {
    data: &'a [Scalar],
    n_items: usize,
    f: usize,
    family: Family,
    /// `|x|^2` of every row, which Annoy keeps in an angular node's `norm`.
    squared_norms: Vec<Scalar>,
    /// Max points in a leaf.
    k_leaf: usize,
    /// Every tree's nodes, numbered globally from `n_items` up.
    nodes: Vec<Node>,
    roots: Vec<u32>,
}

impl<'a> RAnnoy<'a> {
    /// Build `n_trees` trees over `data`, `n_items` rows of `f` columns.
    pub fn build(
        data: &'a [Scalar],
        n_items: usize,
        f: usize,
        metric: Metric,
        n_trees: usize,
        seed: u64,
    ) -> Self {
        let family = Family::of(metric);
        let squared_norms: Vec<Scalar> = (0..n_items)
            .into_par_iter()
            .map(|i| dot(&data[i * f..(i + 1) * f], &data[i * f..(i + 1) * f]))
            .collect();
        let mut index = RAnnoy {
            data,
            n_items,
            f,
            family,
            squared_norms,
            k_leaf: f + 2,
            nodes: Vec::new(),
            roots: Vec::new(),
        };

        // Each tree in its own numbering, offset into the global one after.
        let trees: Vec<(Vec<Node>, u32)> = (0..n_trees)
            .into_par_iter()
            .map(|tree| {
                let mut rng = ChaCha8Rng::seed_from_u64(
                    seed ^ (tree as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
                );
                let mut nodes = Vec::new();
                let all: Vec<u32> = (0..n_items as u32).collect();
                let root = index.make_tree(&all, true, &mut rng, &mut nodes);
                (nodes, root)
            })
            .collect();

        for (nodes, root) in trees {
            let base = (index.n_items + index.nodes.len()) as u32;
            let shift = |child: u32| {
                if (child as usize) < index.n_items {
                    child
                } else {
                    child - index.n_items as u32 + base
                }
            };
            index.roots.push(shift(root));
            for node in nodes {
                index.nodes.push(match node {
                    Node::Split {
                        normal,
                        offset,
                        children,
                    } => Node::Split {
                        normal,
                        offset,
                        children: [shift(children[0]), shift(children[1])],
                    },
                    leaf => leaf,
                });
            }
        }
        index
    }

    fn row(&self, i: usize) -> &[Scalar] {
        &self.data[i * self.f..(i + 1) * self.f]
    }

    /// `_make_tree`. Returns the id of the node built — local to `nodes`,
    /// offset by `n_items` — or the point itself for a single point.
    fn make_tree(
        &self,
        indices: &[u32],
        is_root: bool,
        rng: &mut ChaCha8Rng,
        nodes: &mut Vec<Node>,
    ) -> u32 {
        if indices.len() == 1 && !is_root {
            return indices[0];
        }
        if indices.len() <= self.k_leaf
            && (!is_root || self.n_items <= self.k_leaf || indices.len() == 1)
        {
            nodes.push(Node::Leaf(indices.to_vec()));
            return (self.n_items + nodes.len() - 1) as u32;
        }

        let mut sides: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut plane = (vec![0.0 as Scalar; self.f], 0.0 as Scalar);
        for _attempt in 0..3 {
            sides[0].clear();
            sides[1].clear();
            plane = self.create_split(indices, rng);
            for &j in indices {
                let side = self.side(&plane.0, plane.1, self.row(j as usize), rng);
                sides[side as usize].push(j);
            }
            if split_imbalance(&sides[0], &sides[1]) < 0.95 {
                break;
            }
        }

        // No hyperplane: random sides, and a zero normal.
        while split_imbalance(&sides[0], &sides[1]) > 0.99 {
            sides[0].clear();
            sides[1].clear();
            plane.0.iter_mut().for_each(|v| *v = 0.0);
            for &j in indices {
                sides[rng.gen::<bool>() as usize].push(j);
            }
        }

        let flip = (sides[0].len() > sides[1].len()) as usize;
        let mut children = [0u32; 2];
        for side in 0..2 {
            let s = side ^ flip;
            children[s] = self.make_tree(&sides[s], false, rng, nodes);
        }
        nodes.push(Node::Split {
            normal: plane.0,
            offset: if self.family == Family::Angular {
                0.0
            } else {
                plane.1
            },
            children,
        });
        (self.n_items + nodes.len() - 1) as u32
    }

    /// `create_split`: the bisector of the two `two_means` centroids.
    fn create_split(&self, indices: &[u32], rng: &mut ChaCha8Rng) -> (Vec<Scalar>, Scalar) {
        let (p, q) = self.two_means(indices, rng);
        let mut normal: Vec<Scalar> = p.iter().zip(&q).map(|(a, b)| a - b).collect();
        normalize(&mut normal);
        let offset = match self.family {
            Family::Angular => 0.0,
            Family::Euclidean | Family::Manhattan => normal
                .iter()
                .zip(p.iter().zip(&q))
                .map(|(v, (a, b))| -v * (a + b) / 2.0)
                .sum(),
        };
        (normal, offset)
    }

    /// `two_means`.
    fn two_means(&self, indices: &[u32], rng: &mut ChaCha8Rng) -> (Vec<Scalar>, Vec<Scalar>) {
        let count = indices.len();
        let i = rng.gen_range(0..count);
        let mut j = rng.gen_range(0..count - 1);
        j += (j >= i) as usize;

        let cosine = self.family == Family::Angular;
        let mut p = self.row(indices[i] as usize).to_vec();
        let mut q = self.row(indices[j] as usize).to_vec();
        if cosine {
            normalize(&mut p);
            normalize(&mut q);
        }
        let mut p_norm = dot(&p, &p);
        let mut q_norm = dot(&q, &q);

        let (mut ic, mut jc) = (1.0 as Scalar, 1.0 as Scalar);
        for _ in 0..TWO_MEANS_STEPS {
            let k = indices[rng.gen_range(0..count)] as usize;
            let x = self.row(k);
            let x_norm = self.squared_norms[k];
            let di = ic * self.distance_raw(&p, p_norm, x, x_norm);
            let dj = jc * self.distance_raw(&q, q_norm, x, x_norm);
            let norm = if cosine { x_norm.sqrt() } else { 1.0 };
            if norm.is_nan() || norm <= 0.0 {
                continue;
            }
            if di < dj {
                update_mean(&mut p, x, norm, ic);
                p_norm = dot(&p, &p);
                ic += 1.0;
            } else if dj < di {
                update_mean(&mut q, x, norm, jc);
                q_norm = dot(&q, &q);
                jc += 1.0;
            }
        }
        (p, q)
    }

    /// `D::distance` on two vectors, before `normalized_distance`:
    /// `2 - 2 cos` for the angular metric, the squared distance for the
    /// Euclidean one, the L1 distance for Manhattan.
    fn distance_raw(&self, x: &[Scalar], x_norm: Scalar, y: &[Scalar], y_norm: Scalar) -> Scalar {
        match self.family {
            Family::Angular => {
                let ppqq = x_norm * y_norm;
                if ppqq > 0.0 {
                    2.0 - 2.0 * dot(x, y) / ppqq.sqrt()
                } else {
                    2.0
                }
            }
            Family::Euclidean => x.iter().zip(y).map(|(a, b)| (a - b) * (a - b)).sum(),
            Family::Manhattan => x.iter().zip(y).map(|(a, b)| (a - b).abs()).sum(),
        }
    }

    fn margin(&self, normal: &[Scalar], offset: Scalar, y: &[Scalar]) -> Scalar {
        offset + dot(normal, y)
    }

    /// `D::side`: the positive side, or a coin flip on the plane itself.
    fn side(&self, normal: &[Scalar], offset: Scalar, y: &[Scalar], rng: &mut ChaCha8Rng) -> bool {
        let margin = self.margin(normal, offset, y);
        if margin != 0.0 {
            margin > 0.0
        } else {
            rng.gen::<bool>()
        }
    }

    /// `get_nns_by_vector(row, k, search_k, include_distances = TRUE)` for row
    /// `query`, with the distance uwot reports: `1 - cos` for the angular
    /// metric (uwot's `0.5 * d^2` on Annoy's `sqrt(2 - 2 cos)`), the plain
    /// distance otherwise. Nearest first; ties to the smaller index.
    pub fn query(&self, query: usize, k: usize, search_k: usize) -> Vec<(u32, f64)> {
        let v = self.row(query);
        let v_norm = self.squared_norms[query];

        let mut queue: BinaryHeap<(Priority, u32)> = self
            .roots
            .iter()
            .map(|&root| (Priority(Scalar::INFINITY), root))
            .collect();
        let mut candidates: Vec<u32> = Vec::with_capacity(search_k + self.k_leaf);
        while candidates.len() < search_k {
            let Some((Priority(d), id)) = queue.pop() else {
                break;
            };
            if (id as usize) < self.n_items {
                candidates.push(id);
                continue;
            }
            match &self.nodes[id as usize - self.n_items] {
                Node::Leaf(items) => candidates.extend_from_slice(items),
                Node::Split {
                    normal,
                    offset,
                    children,
                } => {
                    let margin = self.margin(normal, *offset, v);
                    queue.push((Priority(d.min(margin)), children[1]));
                    queue.push((Priority(d.min(-margin)), children[0]));
                }
            }
        }

        candidates.sort_unstable();
        candidates.dedup();
        let mut scored: Vec<(Scalar, u32)> = candidates
            .into_iter()
            .map(|j| {
                let j_us = j as usize;
                (
                    self.distance_raw(v, v_norm, self.row(j_us), self.squared_norms[j_us]),
                    j,
                )
            })
            .collect();
        let take = k.min(scored.len());
        let by_distance =
            |a: &(Scalar, u32), b: &(Scalar, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if take < scored.len() && take > 0 {
            scored.select_nth_unstable_by(take - 1, by_distance);
        }
        scored.truncate(take);
        scored.sort_unstable_by(by_distance);

        scored
            .into_iter()
            .map(|(d, j)| {
                let d = d.max(0.0) as f64;
                let reported = match self.family {
                    // 0.5 * sqrt(max(d, 0))^2
                    Family::Angular => 0.5 * d,
                    Family::Euclidean => d.sqrt(),
                    Family::Manhattan => d,
                };
                (j, reported)
            })
            .collect()
    }
}

/// A max-heap key on a float, ordered totally.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Priority(Scalar);

impl Eq for Priority {}

impl PartialOrd for Priority {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Priority {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

fn dot(a: &[Scalar], b: &[Scalar]) -> Scalar {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// `Base::normalize`: left alone when the norm is zero.
fn normalize(v: &mut [Scalar]) {
    let norm = dot(v, v).sqrt();
    if norm > 0.0 {
        v.iter_mut().for_each(|x| *x /= norm);
    }
}

/// `Base::update_mean`.
fn update_mean(mean: &mut [Scalar], x: &[Scalar], norm: Scalar, c: Scalar) {
    for (m, &v) in mean.iter_mut().zip(x) {
        *m = (*m * c + v / norm) / (c + 1.0);
    }
}

/// `_split_imbalance`.
fn split_imbalance(left: &[u32], right: &[u32]) -> f64 {
    let (ls, rs) = (left.len() as f64, right.len() as f64);
    let f = ls / (ls + rs + 1e-9);
    f.max(1.0 - f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(n: usize) -> Vec<Scalar> {
        (0..n)
            .flat_map(|i| {
                [
                    (i % 10) as Scalar,
                    (i / 10) as Scalar,
                    ((i * 7) % 5) as Scalar,
                ]
            })
            .collect()
    }

    #[test]
    fn finds_the_exact_neighbours_when_the_search_is_wide() {
        let n = 200;
        let data = grid(n);
        for metric in [Metric::Euclidean, Metric::Manhattan, Metric::Cosine] {
            let index = RAnnoy::build(&data, n, 3, metric, 10, 7);
            for query in [0, 57, 199] {
                // A search wider than the cohort visits every point.
                let found = index.query(query, 5, 10 * n);
                let mut exact: Vec<(Scalar, u32)> = (0..n as u32)
                    .map(|j| {
                        let a = &data[query * 3..query * 3 + 3];
                        let b = &data[j as usize * 3..j as usize * 3 + 3];
                        (metric.distance(a, b), j)
                    })
                    .collect();
                exact.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                for (got, want) in found.iter().zip(&exact) {
                    assert!(
                        (got.1 as Scalar - want.0).abs() < 1e-4,
                        "{metric:?} {query}: {got:?} vs {want:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn identical_rows_do_not_stall_the_build() {
        let data = vec![1.0 as Scalar; 3 * 500];
        let index = RAnnoy::build(&data, 500, 3, Metric::Euclidean, 4, 1);
        let found = index.query(10, 30, 600);
        assert_eq!(found.len(), 30);
        assert!(found.iter().all(|&(_, d)| d == 0.0));
    }

    #[test]
    fn the_forest_does_not_depend_on_the_thread_count() {
        let n = 300;
        let data = grid(n);
        let one = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap();
        let a = one.install(|| RAnnoy::build(&data, n, 3, Metric::Cosine, 8, 3).query(5, 10, 160));
        let b = RAnnoy::build(&data, n, 3, Metric::Cosine, 8, 3).query(5, 10, 160);
        assert_eq!(a, b);
    }
}
