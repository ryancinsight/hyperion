//! Analytic and statistical checks on optical interactions.
use aequitas::systems::si::quantities::{Dimensionless, Length};
use hyperion_photon_mc::{
    interfaces::{fresnel_reflectance, refract_direction, RefractivePair},
    photon::Photon,
    scatter::scatter_photon,
    PhotonStream, UniformStream,
};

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
}

impl UniformStream for StepStream {
    fn next_unit(&mut self) -> f64 {
        let word = self.current;
        self.current = self.current.wrapping_add(self.step);
        #[expect(
            clippy::cast_precision_loss,
            reason = "the selected 53 bits are exactly representable by f64"
        )]
        {
            ((word >> 11) as f64) * (1.0 / 9_007_199_254_740_992.0)
        }
    }
}

fn dim(value: f64) -> Dimensionless {
    Dimensionless::from_base(value)
}

fn pair(incident: f64, transmitted: f64) -> RefractivePair {
    RefractivePair {
        incident: dim(incident),
        transmitted: dim(transmitted),
    }
}

#[test]
fn fresnel_and_snell_match_normal_oblique_and_critical_cases() {
    // The nontrivial targets use the Fresnel and Snell formulas evaluated
    // independently with 80-digit arithmetic on the exact binary64 inputs.
    for (n1, n2, cosine, reflectance, transmitted_cosine) in [
        (1.0, 1.5, 1.0, 0.04, Some(1.0)),
        (
            1.0,
            1.5,
            0.866_025_403_784_438_6,
            0.041_522_625_975_821_55,
            Some(0.942_809_041_582_063_4),
        ),
        (
            1.5,
            1.0,
            0.745_356_002_5,
            0.998_935_899_515_792_9,
            Some(0.000_183_142_717_641_822_26),
        ),
        (1.5, 1.0, 0.745_355_982_5, 1.0, None),
    ] {
        let got = fresnel_reflectance(pair(n1, n2), dim(cosine)).into_base();
        assert!((got - reflectance).abs() < 2e-9, "{cosine}: {got}");
        let sine = ((1.0 - cosine) * (1.0 + cosine)).sqrt();
        let direction = refract_direction(
            [cosine, sine, 0.0].map(dim),
            [-1.0, 0.0, 0.0].map(dim),
            pair(n1, n2),
        )
        .map(|direction| direction.map(Dimensionless::into_base));
        match transmitted_cosine {
            Some(expected) => {
                let direction = direction.expect("transmitted below critical angle");
                assert!(
                    (direction[0] - expected).abs() < 2e-11,
                    "{cosine}: {direction:?}"
                );
                assert!((n2 * direction[1] - n1 * sine).abs() <= 4.0 * f64::EPSILON);
            }
            None => assert_eq!(direction, None),
        }
    }
}

#[test]
fn fresnel_depends_on_index_ratio_even_at_extreme_scales() {
    for scale in [1e-300, 1.0, 8e307] {
        let observed = fresnel_reflectance(pair(2.0 * scale, scale), dim(1.0)).into_base();
        assert!(
            (observed - 1.0 / 9.0).abs() <= 4.0 * f64::EPSILON,
            "{scale}: {observed}"
        );
    }
    assert_eq!(
        fresnel_reflectance(pair(1.0 + 1e-13, 1.0), dim(0.0))
            .into_base()
            .to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        refract_direction(
            [1.0, 0.0, 0.0].map(dim),
            [-1.0, 0.0, 0.0].map(dim),
            pair(1e300, 1e-300),
        )
        .map(|direction| direction.map(Dimensionless::into_base)),
        Some([1.0, 0.0, 0.0])
    );
}

fn photon() -> Photon {
    Photon {
        position: [Length::from_base(0.0); 3],
        direction: [1.0, 0.0, 0.0].map(Dimensionless::from_base),
        weight: Dimensionless::from_base(1.0),
    }
}

#[test]
fn hg_preserves_nonzero_near_isotropic_anisotropy() {
    for g in [-5e-7_f64, 5e-7] {
        let mut ray = photon();
        scatter_photon(
            &mut ray,
            Dimensionless::from_base(g),
            &mut StepStream::new(1 << 63, 0),
        );
        // At quantile 1/2 the HG inverse simplifies to (3g - g³)/2.
        let expected = g * (3.0 - g * g) / 2.0;
        assert!((ray.direction[0].into_base() - expected).abs() <= 4.0 * f64::EPSILON);
    }
}

#[test]
fn henye_greenstein_mean_cosine_matches_anisotropy() {
    const SAMPLES: u32 = 131_072;
    for (seed, g) in [(831, -0.8), (832, 0.0), (833, 0.8), (834, 0.98)] {
        let mut rng = PhotonStream::new(seed);
        let sum: f64 = (0..SAMPLES)
            .map(|_| {
                let mut ray = photon();
                scatter_photon(&mut ray, Dimensionless::from_base(g), &mut rng);
                ray.direction[0].into_base()
            })
            .sum();
        let mean = sum / f64::from(SAMPLES);
        assert!((mean - g).abs() < 0.018, "seed {seed}, g={g}, mean={mean}");
    }
}
