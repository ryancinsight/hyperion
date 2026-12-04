//! Optical depth carried between material boundaries.
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use rand::Rng;

// Resolved optical depths are nonnegative (including positive zero). A
// negative sign, including negative zero, marks the deferred uniform sample.
pub(super) struct FlightDepth(f64);

impl FlightDepth {
    #[inline]
    pub(super) fn launch<R: Rng>(rng: &mut R, extinction: ReciprocalLength) -> Self {
        // Keep the draw at launch so vacuum crossings preserve RNG ordering.
        let uniform = rng.gen::<f64>();
        if extinction.into_base() > 0.0 {
            Self(sampled_depth(uniform))
        } else {
            Self(-uniform)
        }
    }

    #[inline]
    fn remaining(&self) -> Dimensionless {
        if self.0.is_sign_negative() {
            Dimensionless::from_base(f64::INFINITY)
        } else {
            Dimensionless::from_base(self.0)
        }
    }

    #[inline]
    pub(super) fn collision_distance(
        &self,
        extinction: ReciprocalLength,
        face_depth: Dimensionless,
    ) -> Option<Length> {
        let remaining = self.remaining();
        // Equality belongs to the face, even when both depths are zero.
        (remaining < face_depth).then(|| remaining / extinction)
    }

    #[inline]
    pub(super) fn scatter<R: Rng>(&mut self, rng: &mut R) {
        self.0 = sampled_depth(rng.gen::<f64>());
    }

    #[inline]
    pub(super) fn cross_face(&mut self, depth: Dimensionless) {
        let depth = depth.into_base();
        // Deferred flights only cross vacuum faces, which contribute zero.
        if depth > 0.0 {
            self.0 = (self.0 - depth).max(0.0);
        }
    }

    #[inline]
    pub(super) fn enter(&mut self, extinction: ReciprocalLength) {
        if self.0.is_sign_negative() && extinction.into_base() > 0.0 {
            self.0 = sampled_depth(-self.0);
        }
    }
}

#[inline]
fn sampled_depth(uniform: f64) -> f64 {
    -(-uniform).ln_1p()
}

#[cfg(test)]
mod tests {
    use super::FlightDepth;
    use aequitas::systems::si::quantities::{Dimensionless, ReciprocalLength};
    use rand::{rngs::mock::StepRng, RngCore};

    #[test]
    fn vacuum_flight_retains_the_full_sample_in_one_scalar() {
        assert_eq!(size_of::<FlightDepth>(), size_of::<f64>());
        let vacuum = ReciprocalLength::from_base(-0.0);
        let matter = ReciprocalLength::from_base(1.0);
        for seed in [0, 1 << 11, 1 << 63, u64::MAX] {
            let mut vacuum_rng = StepRng::new(seed, 7);
            let mut matter_rng = StepRng::new(seed, 7);
            let mut deferred = FlightDepth::launch(&mut vacuum_rng, vacuum);
            let direct = FlightDepth::launch(&mut matter_rng, matter);
            deferred.cross_face(Dimensionless::from_base(-0.0));
            deferred.enter(vacuum);
            assert!(deferred.remaining().into_base().is_infinite());
            deferred.enter(matter);
            assert_eq!(
                deferred.remaining().into_base().to_bits(),
                direct.remaining().into_base().to_bits()
            );
            assert_eq!(vacuum_rng.next_u64(), matter_rng.next_u64());
            deferred.cross_face(direct.remaining());
            deferred.enter(matter);
            assert_eq!(deferred.remaining().into_base().to_bits(), 0);
        }
    }
}
