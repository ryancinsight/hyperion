//! Opt-in release-mode packet throughput and per-history allocation measurement.
#![expect(
    clippy::print_stdout,
    reason = "the benchmark reports throughput and tally totals"
)]

use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use hyperion_photon_mc::{
    photon::Photon,
    transport::{
        try_trace, Boundary, Cell, End, Estimator, Grid, Material, Medium, Observer, TraceLimits,
    },
};
use mnemosyne::counting::{measure, AllocationDelta, CountingAllocator};
use rand::{rngs::StdRng, SeedableRng};
use std::{alloc::System, hint::black_box, time::Instant};

#[global_allocator]
static ALLOCATOR: CountingAllocator<System> = CountingAllocator::new(System);

const PACKETS: u32 = 200_000;
const SEED: u64 = 0x4859_5045_5249_4f4e;

struct Volume([Material; 2]);

impl Medium for Volume {
    fn material(&self, [x, y, z]: Cell) -> Option<Material> {
        Some(self.0[(x + y + z) % 2])
    }

    fn exterior(&self, _: Cell, _: Option<Cell>, _: usize, _: bool) -> Boundary {
        Boundary::Open
    }
}

#[derive(Default)]
struct Scores {
    track: f64,
    absorbed: f64,
    escaped: f64,
    truncated: u32,
}

impl Observer for Scores {
    fn segment(&mut self, _: Cell, _: Material, length: Length, weight: Dimensionless) {
        self.track += (length * weight).into_base();
    }

    fn absorb(&mut self, _: Cell, weight: Dimensionless) {
        self.absorbed += weight.into_base();
    }
}

fn material(absorption: f64, extinction: f64, g: f64, n: f64) -> Material {
    Material {
        absorption: ReciprocalLength::from_base(absorption),
        extinction: ReciprocalLength::from_base(extinction),
        anisotropy: Dimensionless::from_base(g),
        index: Dimensionless::from_base(n),
    }
}

fn run<const PREPARED: bool>(
    volume: &Volume,
    count: u32,
    grid: Grid,
    position: [f64; 3],
    direction: [f64; 3],
) -> Scores {
    let prepared = PREPARED.then(|| grid.prepare().expect("valid grid"));
    let ray = Photon {
        position: position.map(Length::from_base),
        direction: direction.map(Dimensionless::from_base),
        weight: Dimensionless::from_base(1.0),
    };
    let mode = Estimator::Weighted {
        threshold: Dimensionless::from_base(0.0),
        survival: Dimensionless::from_base(1.0),
    };
    let mut rng = StdRng::seed_from_u64(SEED);
    let mut scores = Scores::default();
    for _ in 0..count {
        let end = if let Some(grid) = &prepared {
            grid.try_trace(
                ray.clone(),
                volume,
                &mut scores,
                mode,
                TraceLimits {
                    collisions: 128,
                    faces: 128,
                },
                &mut rng,
            )
        } else {
            try_trace(
                grid,
                ray.clone(),
                volume,
                &mut scores,
                mode,
                TraceLimits {
                    collisions: 128,
                    faces: 128,
                },
                &mut rng,
            )
        };
        match end.expect("valid fixture") {
            End::Escaped { weight, .. } => scores.escaped += weight.into_base(),
            End::Absorbed => (),
            End::StepLimit => scores.truncated += 1,
            other => panic!("unexpected benchmark outcome {other:?}"),
        }
    }
    scores
}

#[test]
#[ignore = "run on a quiet host in release mode for matched-revision comparisons"]
fn packet_throughput_and_allocation() {
    report::<false>();
}

#[test]
#[ignore = "run on a quiet host in release mode for matched-revision comparisons"]
fn prepared_packet_throughput_and_allocation() {
    report::<true>();
}

fn report<const PREPARED: bool>() {
    let first = material(0.15, 1.20, 0.7, 1.33);
    let axial = [1.0, 0.0, 0.0];
    let lossless_layers = [material(0.0, 0.0, 0.0, 1.33), material(0.0, 0.0, 0.0, 1.48)];
    let scenarios = [
        (
            "homogeneous",
            Volume([first; 2]),
            [16, 8, 8],
            [0.125, 2.0, 2.0],
            axial,
        ),
        (
            "heterogeneous",
            Volume([first, material(0.40, 1.8, 0.85, 1.48)]),
            [16, 8, 8],
            [0.125, 2.0, 2.0],
            axial,
        ),
        (
            "ballistic",
            Volume([material(0.0, 0.0, 0.0, 1.0); 2]),
            [1; 3],
            [0.125; 3],
            axial,
        ),
        (
            "refracting",
            Volume(lossless_layers),
            [32, 16, 1],
            [0.125, 2.0, 0.125],
            [0.8, 0.6, 0.0],
        ),
        (
            "normal_refracting",
            Volume(lossless_layers),
            [32, 16, 1],
            [0.125, 2.0, 0.125],
            axial,
        ),
    ];
    for (name, volume, shape, position, direction) in scenarios {
        let grid = black_box(Grid {
            shape,
            spacing: [Length::from_base(0.5); 3],
        });
        black_box(run::<PREPARED>(&volume, 2_000, grid, position, direction));
        let ((scores, elapsed), allocations) = measure(|| {
            let start = Instant::now();
            let scores = black_box(run::<PREPARED>(&volume, PACKETS, grid, position, direction));
            (scores, start.elapsed().as_secs_f64())
        });
        assert_eq!(scores.truncated, 0);
        assert!(scores.track.is_finite() && scores.track > 0.0);
        assert!((scores.absorbed + scores.escaped - f64::from(PACKETS)).abs() < 1e-6);
        assert_eq!(allocations, AllocationDelta::default(), "{name}");
        println!(
            "{name} packets={} packets/s={:.0} absorption={:.9} escape={:.9} track={:.9} allocations=0",
            PACKETS,
            f64::from(PACKETS) / elapsed,
            scores.absorbed,
            scores.escaped,
            scores.track,
        );
    }
}
