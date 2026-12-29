//! Acceptance tests for checked launch and grid validation: each error is
//! distinct and only the tallies before it are kept.
use aequitas::systems::si::quantities::{Dimensionless, Length};
use hyperion_photon_mc::{transport::*, UniformStream};

mod support;

use support::{material, packet_and_grid, Slab, Tallies};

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

fn budgets(collisions: usize, faces: usize) -> TraceLimits {
    TraceLimits { collisions, faces }
}

#[test]
fn invalid_grid_is_rejected_before_tracing() {
    let (grid, mut ray) = packet_and_grid();
    ray.position = [Length::from_base(0.0); 3];
    let medium = Slab {
        cells: [Some(material(0.0, 0.0, 0.0, 1.0)); 3],
        boundary: Boundary::Open,
    };
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MAX] {
        let mut invalid = grid;
        invalid.spacing[0] = Length::from_base(width);
        assert_eq!(invalid.locate(ray.position), None);
        assert!(matches!(invalid.prepare(), Err(TraceError::GridAxis(0))));
        let mut tally = Tallies::default();
        let mut rng = StepStream::new(13, 7);
        assert_eq!(
            try_trace(
                invalid,
                ray.clone(),
                &medium,
                &mut tally,
                Estimator::Analog,
                TraceLimits {
                    collisions: 4,
                    faces: 4
                },
                &mut rng
            ),
            Err(TraceError::GridAxis(0))
        );
        assert!(tally.segments.is_empty() && tally.absorbed.is_empty());
        assert_eq!(rng.next_u64(), 13);
    }
    let mut empty = grid;
    empty.shape[1] = 0;
    assert_eq!(
        try_trace(
            empty,
            ray,
            &medium,
            &mut Tallies::default(),
            Estimator::Analog,
            TraceLimits {
                collisions: 4,
                faces: 4
            },
            &mut StepStream::new(13, 7)
        ),
        Err(TraceError::GridAxis(1))
    );
}

#[test]
fn launch_errors_are_distinct_from_outside_and_zero_budget() {
    let (grid, ray) = packet_and_grid();
    let medium = Slab {
        cells: [Some(material(0.0, 0.0, 0.0, 1.0)); 3],
        boundary: Boundary::Open,
    };
    let mut tally = Tallies::default();
    let mut rng = StepStream::new(13, 7);
    let mut run =
        |ray, mode, limits| try_trace(grid, ray, &medium, &mut tally, mode, limits, &mut rng);
    let mut invalid = ray.clone();
    invalid.position[0] = Length::from_base(f64::NAN);
    assert_eq!(
        run(invalid, Estimator::Analog, budgets(1, 1)),
        Err(TraceError::Position)
    );
    for direction in [
        [0.0; 3],
        [2.0, 0.0, 0.0],
        [f64::MAX, 0.0, 0.0],
        [f64::INFINITY, 0.0, 0.0],
        [f64::NAN, 0.0, 0.0],
        [1.0 - 5.0 * f64::EPSILON, 0.0, 0.0],
        [1.0 + 5.0 * f64::EPSILON, 0.0, 0.0],
    ] {
        let mut invalid = ray.clone();
        invalid.direction = direction.map(Dimensionless::from_base);
        assert_eq!(
            run(invalid, Estimator::Analog, budgets(1, 1)),
            Err(TraceError::Direction)
        );
    }
    for x in [1.0 - 4.0 * f64::EPSILON, 1.0 + 4.0 * f64::EPSILON] {
        let mut edge = ray.clone();
        edge.direction = [x, 0.0, 0.0].map(Dimensionless::from_base);
        assert_eq!(
            run(edge, Estimator::Analog, budgets(0, 1)),
            Ok(End::StepLimit)
        );
    }
    for weight in [-1.0, f64::INFINITY] {
        let mut invalid = ray.clone();
        invalid.weight = Dimensionless::from_base(weight);
        assert_eq!(
            run(invalid, Estimator::Analog, budgets(1, 1)),
            Err(TraceError::Weight)
        );
    }
    for (threshold, survival) in [(f64::NAN, 1.0), (-1.0, 1.0), (0.0, 0.0), (0.0, 1.01)] {
        let mode = Estimator::Weighted {
            threshold: Dimensionless::from_base(threshold),
            survival: Dimensionless::from_base(survival),
        };
        assert_eq!(
            run(ray.clone(), mode, budgets(1, 1)),
            Err(TraceError::Estimator)
        );
    }
    for limits in [budgets(0, 1), budgets(1, 0)] {
        assert_eq!(
            run(ray.clone(), Estimator::Analog, limits),
            Ok(End::StepLimit)
        );
    }
    let mut exterior = ray;
    exterior.position[0] = Length::from_base(3.0);
    assert_eq!(
        run(exterior, Estimator::Analog, budgets(1, 1)),
        Ok(End::Outside)
    );
    assert!(tally.segments.is_empty() && tally.absorbed.is_empty());
    assert_eq!(rng.next_u64(), 13);
}

#[test]
fn invalid_visited_material_and_dielectric_preserve_only_preceding_tallies() {
    let (grid, ray) = packet_and_grid();
    let vacuum = material(0.0, 0.0, 0.0, 1.0);
    for invalid in [
        material(-1.0, 1.0, 0.0, 1.0),
        material(2.0, 1.0, 0.0, 1.0),
        material(0.0, f64::INFINITY, 0.0, 1.0),
        material(0.0, f64::NAN, 0.0, 1.0),
        material(0.0, -f64::from_bits(1), 0.0, 1.0),
        material(f64::INFINITY, f64::INFINITY, 0.0, 1.0),
        material(f64::NAN, 1.0, 0.0, 1.0),
        material(1.0_f64.next_up(), 1.0, 0.0, 1.0),
        material(0.0, 0.0, 1.1, 1.0),
        material(0.0, 0.0, 0.0, 0.0),
    ] {
        let medium = Slab {
            cells: [Some(invalid); 3],
            boundary: Boundary::Open,
        };
        let mut tally = Tallies::default();
        let mut rng = StepStream::new(13, 7);
        assert_eq!(
            try_trace(
                grid,
                ray.clone(),
                &medium,
                &mut tally,
                Estimator::Analog,
                TraceLimits {
                    collisions: 1,
                    faces: 1
                },
                &mut rng
            ),
            Err(TraceError::Material([0, 0, 0]))
        );
        assert!(tally.segments.is_empty() && tally.absorbed.is_empty());
        assert_eq!(rng.next_u64(), 13);
    }
    for (next, boundary, error) in [
        (
            Some(material(0.0, 0.0, 0.0, f64::NAN)),
            Boundary::Open,
            TraceError::Material([1, 0, 0]),
        ),
        (
            None,
            Boundary::Dielectric(Dimensionless::from_base(f64::NAN)),
            TraceError::Boundary {
                cell: [0, 0, 0],
                axis: 0,
            },
        ),
    ] {
        let medium = Slab {
            cells: [Some(vacuum), next, None],
            boundary,
        };
        let mut tally = Tallies::default();
        assert_eq!(
            try_trace(
                grid,
                ray.clone(),
                &medium,
                &mut tally,
                Estimator::Analog,
                TraceLimits {
                    collisions: 1,
                    faces: 1
                },
                &mut StepStream::new(1 << 63, 0)
            ),
            Err(error)
        );
        assert_eq!(
            tally.segments,
            vec![([0, 0, 0], Length::from_base(0.5), ray.weight)]
        );
        assert!(tally.absorbed.is_empty());
    }
}

#[test]
fn material_interval_preserves_inclusive_edges_and_signed_zero() {
    let (grid, ray) = packet_and_grid();
    let prepared = grid.prepare().expect("valid geometry");
    let subnormal = f64::from_bits(1);
    for (absorption, extinction) in [
        (0.0, -0.0),
        (-0.0, 0.0),
        (-0.0, subnormal),
        (subnormal, subnormal),
        (f64::MAX, f64::MAX),
    ] {
        let medium = Slab {
            cells: [Some(material(absorption, extinction, 0.0, 1.0)); 3],
            boundary: Boundary::Open,
        };
        let mut tally = Tallies::default();
        let mut rng = StepStream::new(13, 7);
        assert_eq!(
            prepared.try_trace(
                ray.clone(),
                &medium,
                &mut tally,
                Estimator::Analog,
                TraceLimits {
                    collisions: 0,
                    faces: 1
                },
                &mut rng,
            ),
            Ok(End::StepLimit)
        );
        assert!(tally.segments.is_empty() && tally.absorbed.is_empty());
        assert_eq!(rng.next_u64(), 13);
    }
}

#[test]
fn collision_and_face_budgets_are_not_interchangeable() {
    let (grid, ray) = packet_and_grid();
    let medium = Slab {
        cells: [Some(material(0.0, 0.0, 0.0, 1.0)); 3],
        boundary: Boundary::Open,
    };
    let run = |limits| {
        try_trace(
            grid,
            ray.clone(),
            &medium,
            &mut Tallies::default(),
            Estimator::Analog,
            limits,
            &mut StepStream::new(1, 0),
        )
    };
    assert_eq!(
        run(TraceLimits {
            collisions: 1,
            faces: 100,
        }),
        Ok(End::Escaped {
            axis: 0,
            positive: true,
            weight: ray.weight,
        })
    );
    assert_eq!(
        run(TraceLimits {
            collisions: 100,
            faces: 1,
        }),
        Ok(End::StepLimit)
    );
}
