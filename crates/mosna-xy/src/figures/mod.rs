//! One specification builder per figure.
//!
//! Each of these turns what an analysis computed into the document the
//! renderer draws from. They are where the *decisions* live — which colour
//! map, what the title says, which pairs are shown, what a cell is normalised
//! against — because those are the things this project's tests already pin,
//! and because a charting library is a poor place to keep them.

pub mod abundance;
pub mod composition;
pub mod embedding;
pub mod heatmap;
pub mod histogram;
pub mod mean_std;
pub mod mixing_matrix;
pub mod network;
pub mod sensitivity;

/// Pixels each column of a labelled matrix gets, so a matrix of a hundred
/// columns is not pressed into the width that suits twenty.
pub const PIXELS_PER_COLUMN: usize = 50;
/// The row labels, a dendrogram and the colour bar beside the matrix.
pub const SIDE_PIXELS: usize = 900;
/// Widest a labelled matrix is drawn.
pub const MAX_MATRIX_WIDTH: usize = 7000;

/// A labelled matrix's width: room for each of its `columns`, never narrower
/// than `minimum` — the figure's width before it grew with its data — and never
/// wider than [`MAX_MATRIX_WIDTH`].
pub fn matrix_width(columns: usize, minimum: usize) -> usize {
    (SIDE_PIXELS + PIXELS_PER_COLUMN * columns).clamp(minimum, MAX_MATRIX_WIDTH.max(minimum))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The width follows the columns: a few keep the minimum, many get a
    /// column wide enough to read, up to a ceiling.
    #[test]
    fn a_matrix_widens_with_its_columns() {
        assert_eq!(matrix_width(10, 2400), 2400);
        assert!(matrix_width(60, 2400) > 2400);
        assert!(matrix_width(60, 2400) < matrix_width(80, 2400));
        assert_eq!(matrix_width(1000, 2400), MAX_MATRIX_WIDTH);
        assert_eq!(matrix_width(10, 2000), 2000);
    }
}
