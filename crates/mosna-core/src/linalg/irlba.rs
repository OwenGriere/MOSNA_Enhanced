//! The leading singular triplets of a large matrix — a port of the R package
//! `irlba` (Baglama and Reichel's augmented implicitly restarted Lanczos
//! bidiagonalization), what Seurat's `RunPCA(approx = TRUE)` calls.
//!
//! # Why
//!
//! A PCA through the `p x p` Gram matrix costs `p^2` memory and `p^3` time:
//! harmless for tens of features, out of reach for the NAS statistics of a
//! transcriptome, where two statistics per gene make tens of thousands of
//! columns. This solver never forms anything wider than a few dozen vectors:
//! it only multiplies the matrix, or its transpose, by a vector, so the
//! matrix need not even be stored — see [`Operator`].
//!
//! # The algorithm, as `irlba` runs it
//!
//! * a Lanczos bidiagonalization `A V = W B`, `A^T W = V B^T + F e^T`, over
//!   `work = nv + 7` vectors, every new vector fully re-orthogonalised against
//!   the earlier ones;
//! * the SVD of the small `B`; the residual of triplet `i` is
//!   `|F| * Bu[work - 1, i]`;
//! * converged when the first `nv` residuals are below `tol * Smax` *and* the
//!   first `nv` singular values moved by less than `tol` (relative) since the
//!   previous restart, `tol = 1e-5` as in `irlba`;
//! * otherwise a thick restart on the `k` best Ritz vectors, `k` growing with
//!   the number already converged and kept below `work - 3`, `F` becoming the
//!   next basis vector.
//!
//! # Where this departs from `irlba`
//!
//! The random start vector, which is R's `rnorm` there and a seeded stream
//! here; and the sign of each triplet, which `irlba` leaves to the start
//! vector and which is fixed here — the largest loading of each right vector
//! is positive — so the result does not depend on the seed beyond the
//! tolerance.

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, StandardNormal};
use rayon::prelude::*;

/// `irlba`'s `tol`, also its `svtol`.
pub const TOL: f64 = 1e-5;
/// `irlba`'s `maxit`.
pub const MAX_ITER: usize = 1000;
/// `irlba`'s `work = nv + 7`.
pub const EXTRA_WORK: usize = 7;

/// Entries per partial sum of a long dot product: the sums are taken in the
/// same order on any number of threads.
const BLOCK: usize = 4096;

/// A matrix seen only through its products with vectors.
pub trait Operator: Sync {
    fn rows(&self) -> usize;
    fn cols(&self) -> usize;
    /// `A x`, `x` of length `cols`.
    fn apply(&self, x: &[f64]) -> Vec<f64>;
    /// `A^T y`, `y` of length `rows`.
    fn apply_t(&self, y: &[f64]) -> Vec<f64>;
}

/// The `nv` leading singular triplets, largest first.
#[derive(Debug, Clone)]
pub struct Svd {
    /// Singular values.
    pub d: Vec<f64>,
    /// Left vectors, each of length `rows`.
    pub u: Vec<Vec<f64>>,
    /// Right vectors, each of length `cols`.
    pub v: Vec<Vec<f64>>,
    /// Restarts it took.
    pub iterations: usize,
    pub converged: bool,
}

/// The `nv` leading singular triplets of `a`.
///
/// `nv` must be below `min(rows, cols)`, as `irlba` requires; a matrix of
/// zeros gives zero values and zero vectors.
pub fn irlba(a: &dyn Operator, nv: usize, seed: u64) -> Svd {
    let (m, n) = (a.rows(), a.cols());
    let smallest = m.min(n);
    assert!(
        nv >= 1 && nv < smallest.max(2),
        "nv must be below min(rows, cols)"
    );
    let work = (nv + EXTRA_WORK).min(smallest);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);

    let mut v_basis: Vec<Vec<f64>> = Vec::with_capacity(work);
    let mut w_basis: Vec<Vec<f64>> = Vec::with_capacity(work);
    let mut b = vec![0.0f64; work * work];

    let mut start = random_vector(n, &mut rng);
    normalise(&mut start);
    v_basis.push(start);

    let mut k = nv;
    let mut j0 = 0usize;
    let mut s_max = 0.0f64;
    let mut last_sv: Option<Vec<f64>> = None;
    let mut iterations = 0usize;
    let mut converged = false;
    let (mut bu, mut bs, mut bv);
    let mut f: Vec<f64>;

    loop {
        // Lanczos steps from `j0` to `work - 1`.
        let mut j = j0;
        let mut w = a.apply(&v_basis[j]);
        if iterations > 0 {
            orthogonalise(&mut w, &w_basis[..j]);
        }
        let mut s = norm(&w);
        if s <= breakdown(s_max) {
            if iterations == 0 && j == 0 {
                // `A v` vanishes on a random `v`: `A` is zero.
                return zeros(m, n, nv);
            }
            w = random_orthogonal(m, &w_basis[..j], &mut rng);
            s = 0.0;
        } else {
            scale(&mut w, 1.0 / s);
        }
        w_basis.truncate(j);
        w_basis.push(w);
        b[j * work + j] = s;

        loop {
            f = a.apply_t(&w_basis[j]);
            axpy(&mut f, -s, &v_basis[j]);
            orthogonalise(&mut f, &v_basis[..=j]);
            if j + 1 >= work {
                break;
            }
            let r = norm(&f);
            let next_v = if r <= breakdown(s_max.max(s)) {
                random_orthogonal(n, &v_basis[..=j], &mut rng)
            } else {
                let mut v = f.clone();
                scale(&mut v, 1.0 / r);
                v
            };
            let r = if r <= breakdown(s_max.max(s)) { 0.0 } else { r };
            b[j * work + j + 1] = r;
            v_basis.truncate(j + 1);
            v_basis.push(next_v);

            let mut w = a.apply(&v_basis[j + 1]);
            axpy(&mut w, -r, &w_basis[j]);
            orthogonalise(&mut w, &w_basis[..=j]);
            s = norm(&w);
            if s <= breakdown(s_max.max(r)) {
                w = random_orthogonal(m, &w_basis[..=j], &mut rng);
                s = 0.0;
            } else {
                scale(&mut w, 1.0 / s);
            }
            w_basis.truncate(j + 1);
            w_basis.push(w);
            b[(j + 1) * work + j + 1] = s;
            j += 1;
        }

        let r_f = norm(&f);
        if r_f > 0.0 {
            scale(&mut f, 1.0 / r_f);
        }
        (bu, bs, bv) = small_svd(&b, work);
        s_max = s_max.max(bs[0]);
        let residuals: Vec<f64> = (0..work).map(|i| r_f * bu[(work - 1) * work + i]).collect();

        // `convtests`.
        let small = (0..nv)
            .filter(|&i| residuals[i].abs() < TOL * s_max)
            .count();
        let settled = last_sv.as_ref().map_or(0, |last| {
            (0..nv)
                .filter(|&i| bs[i] == 0.0 || (bs[i] - last[i]).abs() / bs[i] < TOL)
                .count()
        });
        // A basis as wide as the smaller side spans the whole space: the
        // first pass is already exact, to rounding.
        let exhausted = work == smallest || r_f <= breakdown(s_max);
        if (small == nv && settled == nv) || exhausted {
            converged = true;
            break;
        }
        last_sv = Some(bs.clone());
        iterations += 1;
        if iterations >= MAX_ITER {
            break;
        }
        k = k.max(nv + small);
        let ceiling = if work >= nv + 3 { work - 3 } else { work - 1 };
        k = k.min(ceiling).max(1);

        // Thick restart on the `k` best Ritz vectors.
        let new_v: Vec<Vec<f64>> = (0..k).map(|i| combine(&v_basis, &bv, work, i)).collect();
        let new_w: Vec<Vec<f64>> = (0..k).map(|i| combine(&w_basis, &bu, work, i)).collect();
        v_basis = new_v;
        v_basis.push(f.clone());
        w_basis = new_w;
        b.iter_mut().for_each(|x| *x = 0.0);
        for i in 0..k {
            b[i * work + i] = bs[i];
            b[i * work + k] = residuals[i];
        }
        j0 = k;
    }

    let mut d = Vec::with_capacity(nv);
    let mut u = Vec::with_capacity(nv);
    let mut v = Vec::with_capacity(nv);
    for (i, &value) in bs.iter().enumerate().take(nv) {
        let mut ui = combine(&w_basis, &bu, work, i);
        let mut vi = combine(&v_basis[..work], &bv, work, i);
        // The largest loading positive.
        let pivot = vi
            .iter()
            .copied()
            .fold(0.0f64, |m, x| if x.abs() > m.abs() { x } else { m });
        if pivot < 0.0 {
            scale(&mut ui, -1.0);
            scale(&mut vi, -1.0);
        }
        d.push(value);
        u.push(ui);
        v.push(vi);
    }
    Svd {
        d,
        u,
        v,
        iterations,
        converged,
    }
}

/// Below this a new Lanczos vector is taken as zero — an invariant subspace,
/// or a matrix of lower rank than the basis.
fn breakdown(scale: f64) -> f64 {
    f64::EPSILON.powf(2.0 / 3.0) * scale.max(f64::MIN_POSITIVE)
}

fn zeros(m: usize, n: usize, nv: usize) -> Svd {
    Svd {
        d: vec![0.0; nv],
        u: vec![vec![0.0; m]; nv],
        v: vec![vec![0.0; n]; nv],
        iterations: 0,
        converged: true,
    }
}

/// `sum_l basis[l] * coeffs[l, i]`, `coeffs` row-major `work x work`.
fn combine(basis: &[Vec<f64>], coeffs: &[f64], work: usize, i: usize) -> Vec<f64> {
    let len = basis[0].len();
    let mut out = vec![0.0f64; len];
    for (l, vector) in basis.iter().enumerate().take(work) {
        let c = coeffs[l * work + i];
        if c != 0.0 {
            axpy(&mut out, c, vector);
        }
    }
    out
}

fn random_vector(len: usize, rng: &mut ChaCha8Rng) -> Vec<f64> {
    (0..len).map(|_| StandardNormal.sample(rng)).collect()
}

/// A random unit vector orthogonal to `basis`, which replaces a vanished one.
fn random_orthogonal(len: usize, basis: &[Vec<f64>], rng: &mut ChaCha8Rng) -> Vec<f64> {
    let mut x = random_vector(len, rng);
    orthogonalise(&mut x, basis);
    normalise(&mut x);
    x
}

/// Classical Gram–Schmidt, twice — enough to keep the basis orthogonal to
/// working precision, as `irlba`'s full re-orthogonalisation does.
fn orthogonalise(x: &mut [f64], basis: &[Vec<f64>]) {
    for _ in 0..2 {
        let coeffs: Vec<f64> = basis.iter().map(|q| dot(q, x)).collect();
        for (q, c) in basis.iter().zip(coeffs) {
            axpy(x, -c, q);
        }
    }
}

/// A dot product summed block by block in a fixed order.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    if a.len() <= BLOCK {
        return a.iter().zip(b).map(|(x, y)| x * y).sum();
    }
    let partials: Vec<f64> = a
        .par_chunks(BLOCK)
        .zip(b.par_chunks(BLOCK))
        .map(|(x, y)| x.iter().zip(y).map(|(p, q)| p * q).sum())
        .collect();
    partials.iter().sum()
}

fn norm(x: &[f64]) -> f64 {
    dot(x, x).sqrt()
}

fn normalise(x: &mut [f64]) {
    let n = norm(x);
    if n > 0.0 {
        scale(x, 1.0 / n);
    }
}

fn scale(x: &mut [f64], c: f64) {
    if x.len() > BLOCK {
        x.par_iter_mut().for_each(|v| *v *= c);
    } else {
        x.iter_mut().for_each(|v| *v *= c);
    }
}

/// `y += c x`.
fn axpy(y: &mut [f64], c: f64, x: &[f64]) {
    if y.len() > BLOCK {
        y.par_iter_mut().zip(x).for_each(|(a, b)| *a += c * b);
    } else {
        y.iter_mut().zip(x).for_each(|(a, b)| *a += c * b);
    }
}

/// The SVD of a small square matrix by one-sided Jacobi rotations: `U`, the
/// values in decreasing order, `V`, all row-major `k x k`. Accurate to working
/// precision for the large values, which are the ones wanted here.
fn small_svd(b: &[f64], k: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    // Columns of `a` are rotated until mutually orthogonal; `v` follows.
    let mut a = b.to_vec();
    let mut v = vec![0.0f64; k * k];
    for i in 0..k {
        v[i * k + i] = 1.0;
    }
    for _sweep in 0..100 {
        let mut rotated = false;
        for p in 0..k {
            for q in p + 1..k {
                let (mut alpha, mut beta, mut gamma) = (0.0, 0.0, 0.0);
                for r in 0..k {
                    let (x, y) = (a[r * k + p], a[r * k + q]);
                    alpha += x * x;
                    beta += y * y;
                    gamma += x * y;
                }
                if gamma == 0.0 || gamma.abs() <= f64::EPSILON * (alpha * beta).sqrt() {
                    continue;
                }
                rotated = true;
                let zeta = (beta - alpha) / (2.0 * gamma);
                let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                for m in [&mut a, &mut v] {
                    for r in 0..k {
                        let (x, y) = (m[r * k + p], m[r * k + q]);
                        m[r * k + p] = c * x - s * y;
                        m[r * k + q] = s * x + c * y;
                    }
                }
            }
        }
        if !rotated {
            break;
        }
    }

    let values: Vec<f64> = (0..k)
        .map(|c| {
            (0..k)
                .map(|r| a[r * k + c] * a[r * k + c])
                .sum::<f64>()
                .sqrt()
        })
        .collect();
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&x, &y| values[y].total_cmp(&values[x]).then(x.cmp(&y)));

    let mut u_out = vec![0.0f64; k * k];
    let mut v_out = vec![0.0f64; k * k];
    let mut s_out = vec![0.0f64; k];
    for (to, &from) in order.iter().enumerate() {
        let sigma = values[from];
        s_out[to] = sigma;
        for r in 0..k {
            u_out[r * k + to] = if sigma > 0.0 {
                a[r * k + from] / sigma
            } else {
                0.0
            };
            v_out[r * k + to] = v[r * k + from];
        }
    }
    (u_out, s_out, v_out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::eigen::symmetric_eigen;

    /// A dense row-major matrix.
    struct Dense {
        data: Vec<f64>,
        m: usize,
        n: usize,
    }

    impl Operator for Dense {
        fn rows(&self) -> usize {
            self.m
        }
        fn cols(&self) -> usize {
            self.n
        }
        fn apply(&self, x: &[f64]) -> Vec<f64> {
            (0..self.m)
                .map(|i| (0..self.n).map(|j| self.data[i * self.n + j] * x[j]).sum())
                .collect()
        }
        fn apply_t(&self, y: &[f64]) -> Vec<f64> {
            (0..self.n)
                .map(|j| (0..self.m).map(|i| self.data[i * self.n + j] * y[i]).sum())
                .collect()
        }
    }

    fn matrix(m: usize, n: usize) -> Dense {
        // A few strong directions over a little noise.
        let data = (0..m * n)
            .map(|idx| {
                let (i, j) = ((idx / n) as f64, (idx % n) as f64);
                5.0 * (i * 0.013 + j * 0.07).sin()
                    + 3.0 * (i * 0.031).cos() * (j * 0.11).sin()
                    + 2.0 * ((i * 7.0 + j * 3.0) * 0.017).sin()
                    + 0.1 * ((idx * 2_654_435_761) % 1000) as f64 / 1000.0
            })
            .collect();
        Dense { data, m, n }
    }

    /// The singular values from the eigenvalues of `A^T A`, largest first.
    fn exact_values(a: &Dense) -> Vec<f64> {
        let n = a.n;
        let mut gram = vec![0.0f64; n * n];
        for i in 0..a.m {
            for p in 0..n {
                for q in 0..n {
                    gram[p * n + q] += a.data[i * n + p] * a.data[i * n + q];
                }
            }
        }
        let eigen = symmetric_eigen(&gram, n);
        let mut values: Vec<f64> = eigen.values.iter().map(|v| v.max(0.0).sqrt()).collect();
        values.sort_by(|x, y| y.total_cmp(x));
        values
    }

    #[test]
    fn finds_the_leading_singular_values() {
        let a = matrix(400, 60);
        let svd = irlba(&a, 10, 1);
        assert!(svd.converged);
        let exact = exact_values(&a);
        for i in 0..10 {
            assert!(
                (svd.d[i] - exact[i]).abs() <= 1e-6 * exact[0],
                "{i}: {} vs {}",
                svd.d[i],
                exact[i]
            );
        }
    }

    #[test]
    fn the_triplets_satisfy_a_v_equals_d_u() {
        let a = matrix(300, 40);
        let svd = irlba(&a, 5, 3);
        for i in 0..5 {
            let av = a.apply(&svd.v[i]);
            let err: f64 = av
                .iter()
                .zip(&svd.u[i])
                .map(|(x, u)| (x - svd.d[i] * u).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!(err <= 1e-4 * svd.d[0], "{i}: {err}");
        }
    }

    #[test]
    fn the_seed_does_not_change_the_answer_beyond_the_tolerance() {
        let a = matrix(300, 50);
        let one = irlba(&a, 8, 1);
        let two = irlba(&a, 8, 99);
        for i in 0..8 {
            assert!((one.d[i] - two.d[i]).abs() <= 1e-6 * one.d[0]);
            let cos: f64 = one.v[i].iter().zip(&two.v[i]).map(|(x, y)| x * y).sum();
            if one.d[i] - one.d.get(i + 1).copied().unwrap_or(0.0) > 1e-3 * one.d[0] {
                assert!(cos > 0.999, "{i}: {cos}");
            }
        }
    }

    #[test]
    fn a_rank_deficient_matrix_is_handled() {
        // Rank 2 in a 100 x 20 matrix, asked for 5 values.
        let data = (0..100 * 20)
            .map(|idx| {
                let (i, j) = ((idx / 20) as f64, (idx % 20) as f64);
                i * 0.1 * (j + 1.0) + (i * 0.3).sin() * (j * 0.5).cos()
            })
            .collect();
        let a = Dense {
            data,
            m: 100,
            n: 20,
        };
        let svd = irlba(&a, 5, 2);
        assert!(svd.d[0] > 0.0 && svd.d[1] > 0.0);
        assert!(
            svd.d[2..].iter().all(|&d| d <= 1e-6 * svd.d[0]),
            "{:?}",
            svd.d
        );
    }

    #[test]
    fn a_zero_matrix_gives_zeros() {
        let a = Dense {
            data: vec![0.0; 50 * 10],
            m: 50,
            n: 10,
        };
        let svd = irlba(&a, 3, 1);
        assert!(svd.d.iter().all(|&d| d == 0.0));
    }

    #[test]
    fn the_small_svd_reconstructs_its_matrix() {
        let k = 6;
        let b: Vec<f64> = (0..k * k).map(|i| ((i * 37) % 11) as f64 - 5.0).collect();
        let (u, s, v) = small_svd(&b, k);
        for r in 0..k {
            for c in 0..k {
                let x: f64 = (0..k).map(|l| u[r * k + l] * s[l] * v[c * k + l]).sum();
                assert!((x - b[r * k + c]).abs() < 1e-9);
            }
        }
        assert!(s.windows(2).all(|w| w[0] >= w[1]));
    }
}
