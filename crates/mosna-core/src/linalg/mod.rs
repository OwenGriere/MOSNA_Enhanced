//! Dense linear algebra used by the clustering and reduction routines.
//!
//! MOSNA needs three things numpy/scipy provide and which have no lightweight
//! Rust equivalent that avoids a LAPACK build dependency: a symmetric
//! eigensolver (spectral embedding and spectral clustering), a Cholesky
//! factorisation (Gaussian mixture covariances) and a k-means (spectral
//! clustering's final step, and the mixture initialisation).
//!
//! The matrices involved are small — the number of clusters or the embedding
//! dimensionality, never the number of cells — so straightforward dense
//! algorithms are the right choice. The one exception is the spectral
//! initialisation of UMAP, which needs a few eigenvectors of the cell graph
//! itself: [`mod@lobpcg`] computes those from matrix-vector products alone.
//! The other is the Seurat mode's PCA, whose feature table can be tens of
//! thousands of columns wide: [`mod@irlba`] finds its leading components the
//! same way.

pub mod cholesky;
pub mod eigen;
pub mod irlba;
pub mod kmeans;
pub mod lobpcg;

pub use cholesky::{cholesky, Cholesky};
pub use eigen::{symmetric_eigen, Eigen};
pub use kmeans::{kmeans, KMeansResult};
pub use lobpcg::{leading_eigenpairs, Leading};
