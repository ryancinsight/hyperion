//! Optical depth carried between material boundaries.
use crate::UniformStream;
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};

// Resolved optical depths are nonnegative (including positive zero). A
// negative sign, including negative zero, marks the deferred uniform sample.
pub(super) struct FlightDepth(f64);

impl FlightDepth {
    #[inline]
    pub(super) fn launch<R: UniformStream>(rng: &mut R, extinction: ReciprocalLength) -> Self {
        // Keep the draw at launch so vacuum crossings preserve RNG ordering.
        let uniform = rng.next_unit();
        if extinction.into_base() > 0.0 {
            Self(sampled_depth(uniform))
        } else {
            Self(-uniform)
        }
    }

    #[inline]
    pub(super) fn to_face(
        &self,
        extinction: ReciprocalLength,
        distance: Length,
    ) -> (Dimensionless, Option<Length>) {
        // Vacuum consumes no depth, including when its extinction is -0.
        if extinction.into_base() == 0.0 {
            return (Dimensionless::from_base(0.0), None);
        }
        let face_depth = extinction * distance;
        // Entering matter has already resolved any deferred sample.
        // Equality belongs to the face, even when both depths are zero.
        let remaining = Dimensionless::from_base(self.0);
        let collision = (remaining < face_depth).then(|| remaining / extinction);
        (face_depth, collision)
    }

    #[inline]
    pub(super) fn scatter<R: UniformStream>(&mut self, rng: &mut R) {
        self.0 = sampled_depth(rng.next_unit());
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
    use crate::UniformStream;
    use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};

    struct StepStream {
        current: u64,
        step: u64,
    }

    impl StepStream {
        const fn new(initial: u64, step: u64) -> Self {
            Self {
                current: initial,
                step,
            }
        }

        fn next_u64(&mut self) -> u64 {
            let value = self.current;
            self.current = self.current.wrapping_add(self.step);
            value
        }
    }

    impl UniformStream for StepStream {
        fn next_unit(&mut self) -> f64 {
            let word = self.next_u64();
            #[expect(
                clippy::cast_precision_loss,
                reason = "the selected 53 bits are exactly representable by f64"
            )]
            {
                ((word >> 11) as f64) * (1.0 / 9_007_199_254_740_992.0)
            }
        }
    }

    #[test]
    fn vacuum_and_equal_depth_crossings_preserve_collision_order() {
        let vacuum = ReciprocalLength::from_base(-0.0);
        let matter = ReciprocalLength::from_base(1.0);
        let one_meter = Length::from_base(1.0);
        let mut flight = FlightDepth(1.0);
        let (vacuum_depth, collision) = flight.to_face(vacuum, one_meter);
        assert_eq!(vacuum_depth.into_base().to_bits(), 0);
        assert_eq!(collision, None);
        flight.cross_face(vacuum_depth);

        let (face_depth, collision) = flight.to_face(matter, one_meter);
        assert_eq!(face_depth.into_base().to_bits(), 1.0_f64.to_bits());
        assert_eq!(collision, None);
        flight.cross_face(face_depth);
        assert_eq!(flight.to_face(vacuum, one_meter).1, None);
        assert_eq!(flight.to_face(matter, Length::from_base(0.0)).1, None);
        let distance = flight
            .to_face(matter, one_meter)
            .1
            .expect("zero-depth collision");
        assert_eq!(distance.into_base().to_bits(), 0);
    }

    #[test]
    fn vacuum_flight_retains_the_full_sample_in_one_scalar() {
        assert_eq!(size_of::<FlightDepth>(), size_of::<f64>());
        let vacuum = ReciprocalLength::from_base(-0.0);
        let matter = ReciprocalLength::from_base(1.0);
        for seed in [0, 1 << 11, 1 << 63, u64::MAX] {
            let mut vacuum_rng = StepStream::new(seed, 7);
            let mut matter_rng = StepStream::new(seed, 7);
            let mut deferred = FlightDepth::launch(&mut vacuum_rng, vacuum);
            let direct = FlightDepth::launch(&mut matter_rng, matter);
            let (vacuum_depth, collision) = deferred.to_face(vacuum, Length::from_base(1.0));
            assert_eq!(collision, None);
            deferred.cross_face(vacuum_depth);
            deferred.enter(vacuum);
            assert!(deferred.0.is_sign_negative());
            deferred.enter(matter);
            assert_eq!(deferred.0.to_bits(), direct.0.to_bits());
            assert_eq!(vacuum_rng.next_u64(), matter_rng.next_u64());
            deferred.cross_face(Dimensionless::from_base(direct.0));
            deferred.enter(matter);
            assert_eq!(deferred.0.to_bits(), 0);
        }
    }
}
