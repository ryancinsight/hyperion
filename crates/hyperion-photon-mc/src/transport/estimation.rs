//! Statically dispatched collision estimators.
use super::{Cell, End, Material, Observer, TraceError};
use crate::photon::Photon;
use aequitas::systems::si::quantities::Dimensionless;
use rand::Rng;

pub(super) trait CollisionEstimator {
    fn collide<R: Rng, O: Observer>(
        &self,
        ray: &mut Photon,
        cell: Cell,
        material: Material,
        observer: &mut O,
        rng: &mut R,
    ) -> Result<Option<End>, TraceError>;
}

pub(super) struct Analog;

impl CollisionEstimator for Analog {
    #[inline]
    fn collide<R: Rng, O: Observer>(
        &self,
        ray: &mut Photon,
        cell: Cell,
        material: Material,
        observer: &mut O,
        rng: &mut R,
    ) -> Result<Option<End>, TraceError> {
        if Dimensionless::from_base(rng.gen::<f64>()) * material.extinction < material.absorption {
            observer.absorb(cell, ray.weight);
            return Ok(Some(End::Absorbed));
        }
        Ok(None)
    }
}

pub(super) struct Weighted {
    pub(super) threshold: Dimensionless,
    pub(super) survival: Dimensionless,
}

impl CollisionEstimator for Weighted {
    #[inline]
    fn collide<R: Rng, O: Observer>(
        &self,
        ray: &mut Photon,
        cell: Cell,
        material: Material,
        observer: &mut O,
        rng: &mut R,
    ) -> Result<Option<End>, TraceError> {
        let loss = ray.weight * (material.absorption / material.extinction);
        ray.weight -= loss;
        observer.absorb(cell, loss);
        if ray.weight.into_base() == 0.0 {
            return Ok(Some(End::Absorbed));
        }
        if ray.weight < self.threshold {
            if rng.gen::<f64>() >= self.survival.into_base() {
                return Ok(Some(End::Roulette));
            }
            ray.weight = ray.weight / self.survival;
            if !ray.weight.into_base().is_finite() {
                return Err(TraceError::Numerical(cell));
            }
        }
        Ok(None)
    }
}
