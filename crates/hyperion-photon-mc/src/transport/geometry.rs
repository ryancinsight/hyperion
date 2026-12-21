//! Immutable Cartesian geometry shared by packet launches and point location.
use super::TraceError;
use aequitas::systems::si::quantities::Length;
use gaia_cartesian::{AxisSpacing, CartesianGrid, WorldPosition};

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
    pub fn prepare(self) -> Result<PreparedGrid, TraceError> {
        let grid = CartesianGrid::try_new(self.shape, self.spacing.map(AxisSpacing::from_length))
            .map_err(|error| TraceError::GridAxis(error.axis))?;
        Ok(PreparedGrid { grid })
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
    pub(super) grid: CartesianGrid,
}

impl PreparedGrid {
    /// Return the containing cell, or None for an exterior or nonfinite point.
    #[must_use]
    pub fn locate(&self, p: [Length; 3]) -> Option<Cell> {
        self.grid.locate(p.map(WorldPosition::from_length))
    }
}
