//! Optical depth carried between material boundaries.
use aequitas::systems::si::quantities::{Dimensionless, ReciprocalLength};
use rand::Rng;

pub(super) struct FlightDepth {
    launch_sample: f64,
    pub(super) remaining: Dimensionless,
}

impl FlightDepth {
    #[inline]
    pub(super) fn launch<R: Rng>(rng: &mut R, extinction: ReciprocalLength) -> Self {
        // Draw at launch even for a vacuum history. A uniform draw in [0, 1)
        // has finite optical depth, so infinity marks a deferred logarithm.
        let launch_sample = rng.gen::<f64>();
        let remaining = if extinction.into_base() > 0.0 {
            sampled_depth(launch_sample)
        } else {
            Dimensionless::from_base(f64::INFINITY)
        };
        Self {
            launch_sample,
            remaining,
        }
    }

    #[inline]
    pub(super) fn scatter<R: Rng>(&mut self, rng: &mut R) {
        self.remaining = sampled_depth(rng.gen::<f64>());
    }

    #[inline]
    pub(super) fn cross_face(&mut self, depth: Dimensionless) {
        self.remaining = Dimensionless::from_base((self.remaining - depth).into_base().max(0.0));
    }

    #[inline]
    pub(super) fn enter(&mut self, extinction: ReciprocalLength) {
        if self.remaining.into_base().is_infinite() && extinction.into_base() > 0.0 {
            self.remaining = sampled_depth(self.launch_sample);
        }
    }
}

#[inline]
fn sampled_depth(uniform: f64) -> Dimensionless {
    Dimensionless::from_base(-(-uniform).ln_1p())
}
