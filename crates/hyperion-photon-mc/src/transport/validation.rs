//! Validation at the checked tracing boundary.
use super::{Cell, Estimator, Grid, Material};
use crate::photon::Photon;
use aequitas::systems::si::quantities::{Dimensionless, Length};

/// Invalid input or an unrepresentable state encountered during transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceError {
    /// An axis has zero cells, invalid spacing, or unrepresentable geometry.
    GridAxis(usize),
    /// A launch coordinate is nonfinite.
    Position,
    /// The launch direction is nonfinite or its squared norm differs from one
    /// by more than eight binary64 epsilons.
    Direction,
    /// The launch weight is negative or nonfinite.
    Weight,
    /// A roulette threshold or survival parameter is outside its domain.
    Estimator,
    /// A visited voxel has invalid optical coefficients, anisotropy or index.
    Material(Cell),
    /// The exterior refractive index at this face is invalid.
    Boundary {
        /// Incident voxel.
        cell: Cell,
        /// Face normal axis, in x, y, z order.
        axis: usize,
    },
    /// A derived path, direction, or weight could not be represented.
    Numerical(Cell),
}

impl core::fmt::Display for TraceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::GridAxis(axis) => write!(f, "invalid grid geometry on axis {axis}"),
            Self::Position => f.write_str("nonfinite launch position"),
            Self::Direction => f.write_str("launch direction must have unit norm"),
            Self::Weight => f.write_str("launch weight must be finite and nonnegative"),
            Self::Estimator => f.write_str("invalid roulette threshold or survival"),
            Self::Material(cell) => write!(f, "invalid optical material at {cell:?}"),
            Self::Boundary { cell, axis } => {
                write!(f, "invalid exterior index at {cell:?} on axis {axis}")
            }
            Self::Numerical(cell) => write!(f, "unrepresentable transport state at {cell:?}"),
        }
    }
}

impl std::error::Error for TraceError {}

#[expect(
    clippy::cast_precision_loss,
    reason = "The bound uses a binary64 cell-count limit with a representable value on either side."
)]
pub(super) fn grid_upper_bounds(grid: Grid) -> Result<[f64; 3], TraceError> {
    let mut upper = [0.0; 3];
    for (axis, (&count, spacing)) in grid.shape.iter().zip(grid.spacing).enumerate() {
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
    Ok(upper)
}

pub(super) fn launch(ray: &Photon, estimator: Estimator) -> Result<(), TraceError> {
    if !ray
        .position
        .iter()
        .all(|p: &Length| p.into_base().is_finite())
    {
        return Err(TraceError::Position);
    }
    let [x, y, z] = ray.direction.map(Dimensionless::into_base);
    let norm_squared = x.mul_add(x, y.mul_add(y, z * z));
    if !((norm_squared - 1.0).abs() <= 8.0 * f64::EPSILON && norm_squared.is_finite()) {
        return Err(TraceError::Direction);
    }
    if !nonnegative_finite(ray.weight.into_base()) {
        return Err(TraceError::Weight);
    }
    if let Estimator::Weighted {
        threshold,
        survival,
    } = estimator
    {
        let survival = survival.into_base();
        if !nonnegative_finite(threshold.into_base())
            || !positive_finite(survival)
            || survival > 1.0
        {
            return Err(TraceError::Estimator);
        }
    }
    Ok(())
}

pub(super) fn material(cell: Cell, material: Material) -> Result<Material, TraceError> {
    let absorption = material.absorption.into_base();
    let extinction = material.extinction.into_base();
    if nonnegative_finite(absorption)
        && extinction.is_finite()
        && absorption <= extinction
        && (-1.0..=1.0).contains(&material.anisotropy.into_base())
        && positive_finite(material.index.into_base())
    {
        return Ok(material);
    }
    Err(TraceError::Material(cell))
}

pub(super) fn positive_finite(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn nonnegative_finite(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}
