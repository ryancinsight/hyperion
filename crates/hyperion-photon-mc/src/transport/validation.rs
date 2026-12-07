//! Validation at the checked tracing boundary.
use super::{Cell, Estimator, Material};
use crate::photon::Photon;
use aequitas::systems::si::quantities::Dimensionless;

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

#[inline]
pub(super) fn launch(ray: &Photon, estimator: Estimator) -> Result<(), TraceError> {
    const UNIT_TOLERANCE: f64 = 8.0 * f64::EPSILON;
    if !ray.has_finite_position() {
        return Err(TraceError::Position);
    }
    let [x, y, z] = ray.direction.map(Dimensionless::into_base);
    let norm_squared = x.mul_add(x, y.mul_add(y, z * z));
    if !(1.0 - UNIT_TOLERANCE..=1.0 + UNIT_TOLERANCE).contains(&norm_squared) {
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

#[inline]
pub(super) fn valid_material(material: &Material) -> bool {
    let absorption = material.absorption.into_base();
    let extinction = material.extinction.into_base();
    // A finite extinction bounds the whole admitted absorption interval,
    // so the interval alone also rejects NaN and infinities for absorption.
    extinction.is_finite()
        && (0.0..=extinction).contains(&absorption)
        && (-1.0..=1.0).contains(&material.anisotropy.into_base())
        && positive_finite(material.index.into_base())
}

pub(super) fn positive_finite(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn nonnegative_finite(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}
