//! Weight accounting and independent Beer–Lambert estimator oracles.
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use hyperion_photon_mc::{
    photon::Photon,
    transport::{
        try_trace, Boundary, Cell, End, Estimator, Grid, Material, Medium, Observer, TraceLimits,
    },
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

const HISTORIES: u32 = 131_072;

struct Layers {
    absorption_fraction: f64,
}

impl Medium for Layers {
    fn material(&self, cell: Cell) -> Option<Material> {
        let extinction = if cell[0] == 0 { 1.0 } else { 2.0 };
        Some(Material {
            absorption: ReciprocalLength::from_base(self.absorption_fraction * extinction),
            extinction: ReciprocalLength::from_base(extinction),
            // Deterministic forward scattering keeps the analytical path length.
            anisotropy: Dimensionless::from_base(1.0),
            index: Dimensionless::from_base(1.0),
        })
    }

    fn exterior(&self, _: Cell, _: Option<Cell>, _: usize, _: bool) -> Boundary {
        Boundary::Open
    }
}

#[derive(Default)]
struct History {
    absorbed: f64,
    last_incident: f64,
    last_loss: f64,
}

impl Observer for History {
    fn segment(&mut self, _: Cell, _: Material, _: Length, weight: Dimensionless) {
        self.last_incident = weight.into_base();
        self.last_loss = 0.0;
    }

    fn absorb(&mut self, _: Cell, weight: Dimensionless) {
        self.last_loss = weight.into_base();
        self.absorbed += self.last_loss;
    }
}

fn launch() -> (Grid, Photon) {
    (
        Grid {
            shape: [2, 1, 1],
            spacing: [Length::from_base(1.0); 3],
        },
        Photon {
            position: [0.0, 0.5, 0.5].map(Length::from_base),
            direction: [1.0, 0.0, 0.0].map(Dimensionless::from_base),
            weight: Dimensionless::from_base(1.0),
        },
    )
}

fn weighted(threshold: f64, survival: f64) -> Estimator {
    Estimator::Weighted {
        threshold: Dimensionless::from_base(threshold),
        survival: Dimensionless::from_base(survival),
    }
}

struct Estimates {
    absorbed: f64,
    escaped: f64,
    roulette: u32,
    truncated: u32,
}

fn estimate(seed: u64, medium: &Layers, estimator: Estimator, roulette: bool) -> Estimates {
    let mut rng = PhotonStream::new(seed);
    let (grid, source) = launch();
    let mut totals = Estimates {
        absorbed: 0.0,
        escaped: 0.0,
        roulette: 0,
        truncated: 0,
    };
    for _ in 0..HISTORIES {
        let mut tally = History::default();
        let end = try_trace(
            grid,
            source.clone(),
            medium,
            &mut tally,
            estimator,
            TraceLimits {
                collisions: 128,
                faces: 8,
            },
            &mut rng,
        )
        .expect("valid two-layer fixture");
        let (escaped, residual) = match end {
            End::Escaped {
                axis: 0,
                positive: true,
                weight,
            } => (weight.into_base(), 0.0),
            End::Absorbed => (0.0, 0.0),
            End::StepLimit => {
                totals.truncated += 1;
                (0.0, tally.last_incident - tally.last_loss)
            }
            End::Roulette if roulette => {
                totals.roulette += 1;
                (0.0, 0.0)
            }
            other => panic!("unexpected terminal state {other:?}"),
        };
        if !roulette {
            assert!((tally.absorbed + escaped + residual - 1.0).abs() <= 16.0 * f64::EPSILON);
        }
        totals.absorbed += tally.absorbed;
        totals.escaped += escaped;
    }
    totals.absorbed /= f64::from(HISTORIES);
    totals.escaped /= f64::from(HISTORIES);
    totals
}

fn assert_optical_depth(
    seed: u64,
    estimate: &Estimates,
    depth: f64,
    absorbed_bound: f64,
    escaped_bound: f64,
) {
    let transmission = (-depth).exp();
    assert_eq!(estimate.truncated, 0, "seed {seed}: step-limit tails");
    assert!(
        (estimate.absorbed - (1.0 - transmission)).abs() <= absorbed_bound,
        "seed {seed}: absorption {}; expected {}",
        estimate.absorbed,
        1.0 - transmission
    );
    assert!(
        (estimate.escaped - transmission).abs() <= escaped_bound,
        "seed {seed}: transmission {}; expected {transmission}",
        estimate.escaped
    );
}

#[test]
fn layered_analog_and_weighted_match_beer_lambert() {
    // Pure absorption first, then a forward-scattering slab. The latter keeps
    // optical depths 1 and 2 for collisions but uses 0.25 × (1 + 2) for absorption.
    for (fraction, depth, first_seed) in [(1.0, 3.0, 431), (0.25, 0.75, 433)] {
        let layers = Layers {
            absorption_fraction: fraction,
        };
        let analog = estimate(first_seed, &layers, Estimator::Analog, false);
        let implicit = estimate(first_seed + 1, &layers, weighted(0.0, 1.0), false);
        assert_optical_depth(first_seed, &analog, depth, 0.01, 0.01);
        assert_optical_depth(first_seed + 1, &implicit, depth, 0.01, 0.01);
        assert!((analog.absorbed - implicit.absorbed).abs() <= 0.02);
        assert!((analog.escaped - implicit.escaped).abs() <= 0.02);
    }
}

#[test]
fn roulette_preserves_ensemble_absorption_and_escape() {
    let layers = Layers {
        absorption_fraction: 0.25,
    };
    let reference = estimate(435, &layers, weighted(0.0, 1.0), false);
    let roulette = estimate(436, &layers, weighted(0.65, 0.5), true);
    assert!(
        roulette.roulette > HISTORIES / 10,
        "the trial must exercise termination"
    );
    assert_optical_depth(435, &reference, 0.75, 0.01, 0.01);
    assert_optical_depth(436, &roulette, 0.75, 0.033, 0.014);
    assert!((roulette.absorbed - reference.absorbed).abs() <= 0.043);
    assert!((roulette.escaped - reference.escaped).abs() <= 0.024);
}

#[test]
fn truncated_weight_is_accounted_for_separately() {
    let (grid, source) = launch();
    let layers = Layers {
        absorption_fraction: 0.25,
    };
    let mut tally = History::default();
    let end = try_trace(
        grid,
        source,
        &layers,
        &mut tally,
        weighted(0.0, 1.0),
        TraceLimits {
            collisions: 1,
            faces: 8,
        },
        &mut StepStream::new(1 << 63, 0),
    );
    assert_eq!(end, Ok(End::StepLimit));
    let residual = tally.last_incident - tally.last_loss;
    assert!((tally.absorbed - 0.25).abs() <= f64::EPSILON);
    assert!((residual - 0.75).abs() <= f64::EPSILON);
    assert!((tally.absorbed + residual - 1.0).abs() <= f64::EPSILON);
}
