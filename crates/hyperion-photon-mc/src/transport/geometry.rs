//! Immutable Cartesian geometry shared by packet launches and point location.
use super::{validation::positive_finite, TraceError};
use crate::grid::face_coordinate;
use aequitas::systems::si::quantities::Length;

/// Voxel coordinates in x, y, z order.
pub type Cell = [usize; 3];
#[derive(Clone, Copy, Debug)]
/// Axis-aligned grid with its origin at the lower corner of cell zero.
pub struct Grid {
    /// Number of cells on each axis.
    pub shape: Cell,
    /// Physical voxel width on each axis.
    pub spacing: [Length; 3],
}
impl Grid {
    /// Validate the geometry and cache its outer face coordinates.
    ///
    /// Prepare once and reuse the result to locate points or trace multiple
    /// packets through the same grid.
    ///
    /// # Errors
    ///
    /// Returns [`TraceError::GridAxis`] for the first invalid axis.
    #[expect(
        clippy::cast_precision_loss,
        reason = "The bound uses a binary64 cell-count limit with a representable value on either side."
    )]
    pub fn prepare(self) -> Result<PreparedGrid, TraceError> {
        let mut upper = [0.0; 3];
        for (axis, (&count, spacing)) in self.shape.iter().zip(self.spacing).enumerate() {
            let width = spacing.into_base();
            let count = count as f64;
            let bound = count * width;
            // Keep at least one bit of precision between consecutive face positions.
            if count == 0.0
                || count > 4_503_599_627_370_496.0
                || !positive_finite(width)
                || !bound.is_finite()
            {
                return Err(TraceError::GridAxis(axis));
            }
            upper[axis] = bound;
        }
        Ok(PreparedGrid { grid: self, upper })
    }

    /// Return the containing cell on the half-open grid, or None for invalid
    /// geometry, nonfinite coordinates or an exterior point.
    #[must_use]
    pub fn locate(self, p: [Length; 3]) -> Option<Cell> {
        self.prepare().ok()?.locate(p)
    }
}

/// Validated geometry for repeated point location and packet tracing.
///
/// Construct with [`Grid::prepare`]. The grid stores three rounded outer
/// bounds inline and can be shared across workers. Sources, optical materials,
/// RNG streams and tallies belong to the caller.
#[derive(Debug)]
pub struct PreparedGrid {
    pub(super) grid: Grid,
    upper: [f64; 3],
}

impl PreparedGrid {
    /// Return the containing cell, or None for an exterior or nonfinite point.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "The finite coordinate lies inside the validated cell-count bound."
    )]
    pub fn locate(&self, p: [Length; 3]) -> Option<Cell> {
        let mut cell = [0; 3];
        for (axis, (point, bound)) in p.into_iter().zip(self.upper).enumerate() {
            let width = self.grid.spacing[axis].into_base();
            let last = self.grid.shape[axis] - 1;
            let point = point.into_base();
            if !(point >= 0.0 && point < bound) {
                return None;
            }
            let estimate = ((point / width) as usize).min(last);
            // Division and multiplication may round to opposite sides of a face.
            cell[axis] = if point < face_coordinate(estimate, width) {
                estimate - 1
            } else if estimate < last && point >= face_coordinate(estimate + 1, width) {
                estimate + 1
            } else {
                estimate
            };
        }
        Some(cell)
    }
}
