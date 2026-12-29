//! Acceptance tests for checked tracing and incident-cell tally order.
use aequitas::systems::si::quantities::{Dimensionless, Length};
use hyperion_photon_mc::{transport::*, UniformStream};

mod support;

use support::{material, packet_and_grid, Slab, Tallies};

#[derive(Clone)]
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
fn residual_depth_crosses_a_vacuum_and_absorbs_in_the_third_cell() {
    let (grid, ray) = packet_and_grid();
    let depth = core::f64::consts::LN_2;
    let medium = Slab {
        cells: [
            Some(material(0.0, depth / 2.0, 0.0, 1.0)),
            Some(material(0.0, 0.0, 0.0, 1.0)),
            Some(material(depth, depth, 0.0, 1.0)),
        ],
        boundary: Boundary::Open,
    };
    let mut tally = Tallies::default();
    let end = try_trace(
        grid,
        ray,
        &medium,
        &mut tally,
        Estimator::Analog,
        TraceLimits {
            collisions: 1,
            faces: 3,
        },
        &mut StepStream::new(1 << 63, 0),
    );
    assert_eq!(end, Ok(End::Absorbed));
    assert_eq!(tally.segments.len(), 3);
    for (x, ((cell, length, weight), expected)) in
        tally.segments.iter().zip([0.5_f64, 1.0, 0.75]).enumerate()
    {
        assert_eq!(*cell, [x, 0, 0]);
        assert!((length.into_base() - expected).abs() <= 2.0 * f64::EPSILON);
        assert_eq!(*weight, Dimensionless::from_base(1.0));
    }
    assert_eq!(
        tally.absorbed,
        vec![([2, 0, 0], Dimensionless::from_base(1.0))]
    );
}

#[test]
fn vacuum_launch_preserves_the_first_depth_draw() {
    let (grid, ray) = packet_and_grid();
    let vacuum = material(0.0, -0.0, 0.0, 1.0);
    let first = 1_u64 << 63;
    let stride = 1_u64 << 59;
    for terminal_material in [vacuum, material(2.0, 2.0, 0.0, 1.0)] {
        let medium = Slab {
            cells: [Some(vacuum), Some(vacuum), Some(terminal_material)],
            boundary: Boundary::Open,
        };
        let mut tally = Tallies::default();
        let mut rng = StepStream::new(first, stride);
        let end = try_trace(
            grid,
            ray.clone(),
            &medium,
            &mut tally,
            Estimator::Analog,
            TraceLimits {
                collisions: 1,
                faces: 3,
            },
            &mut rng,
        )
        .expect("valid history");
        assert_eq!(
            tally.segments[0],
            ([0, 0, 0], Length::from_base(0.5), ray.weight)
        );
        assert_eq!(
            tally.segments[1],
            ([1, 0, 0], Length::from_base(1.0), ray.weight)
        );
        if terminal_material.extinction.into_base() > 0.0 {
            assert_eq!(end, End::Absorbed);
            let expected = std::f64::consts::LN_2 / 2.0;
            assert!((tally.segments[2].1.into_base() - expected).abs() <= f64::EPSILON);
            assert_eq!(tally.absorbed, vec![([2, 0, 0], ray.weight)]);
            assert_eq!(rng.next_u64(), first + 2 * stride);
        } else {
            assert_eq!(
                end,
                End::Escaped {
                    axis: 0,
                    positive: true,
                    weight: ray.weight
                }
            );
            assert_eq!(
                tally.segments[2],
                ([2, 0, 0], Length::from_base(1.0), ray.weight)
            );
            assert!(tally.absorbed.is_empty());
            assert_eq!(rng.next_u64(), first + stride);
        }
    }
}

#[test]
fn exterior_open_mirror_and_dielectric_keep_incident_tallies() {
    let (mut grid, ray) = packet_and_grid();
    grid.shape[0] = 1;
    let expected_escape = End::Escaped {
        axis: 0,
        positive: true,
        weight: ray.weight,
    };
    let expected_segment = ([0, 0, 0], Length::from_base(0.5), ray.weight);
    for (boundary, expected) in [
        (Boundary::Open, &expected_escape),
        (Boundary::Mirror, &End::StepLimit),
        (
            Boundary::Dielectric(Dimensionless::from_base(1.0)),
            &expected_escape,
        ),
    ] {
        let medium = Slab {
            cells: [Some(material(0.0, 0.0, 0.0, 1.5)); 3],
            boundary,
        };
        let mut tally = Tallies::default();
        let result = try_trace(
            grid,
            ray.clone(),
            &medium,
            &mut tally,
            Estimator::Analog,
            TraceLimits {
                collisions: 1,
                faces: 1,
            },
            &mut StepStream::new(1 << 63, 0),
        );
        assert_eq!(result.as_ref(), Ok(expected));
        assert_eq!(tally.segments, vec![expected_segment]);
        assert!(tally.absorbed.is_empty());
    }
}

#[test]
fn corner_crosses_axes_in_order_with_one_zero_length_tally() {
    let (mut grid, mut ray) = packet_and_grid();
    grid.shape = [2, 2, 1];
    let component = core::f64::consts::FRAC_1_SQRT_2;
    ray.direction = [component, component, 0.0].map(Dimensionless::from_base);
    let medium = Slab {
        cells: [Some(material(0.0, 0.0, 0.0, 1.0)); 3],
        boundary: Boundary::Open,
    };
    let mut tally = Tallies::default();
    let result = try_trace(
        grid,
        ray,
        &medium,
        &mut tally,
        Estimator::Analog,
        TraceLimits {
            collisions: 1,
            faces: 4,
        },
        &mut StepStream::new(1 << 63, 0),
    );
    assert!(matches!(
        result,
        Ok(End::Escaped {
            axis: 0,
            positive: true,
            ..
        })
    ));
    assert_eq!(tally.segments.len(), 3);
    assert_eq!(tally.segments[0].0, [0, 0, 0]);
    assert_eq!(
        tally.segments[1],
        (
            [1, 0, 0],
            Length::from_base(0.0),
            Dimensionless::from_base(1.0)
        )
    );
    assert_eq!(tally.segments[2].0, [1, 1, 0]);
    assert!((tally.segments[0].1.into_base() - component).abs() <= f64::EPSILON);
    assert!((tally.segments[2].1.into_base() - 2.0 * component).abs() <= 2.0 * f64::EPSILON);
}

#[test]
fn locating_and_crossing_use_the_same_rounded_face() {
    use hyperion_photon_mc::grid::next_face;

    let width = 0.1;
    let face = 43.0_f64 * width;
    let interior = face.next_down();
    let grid = Grid {
        shape: [44, 1, 1],
        spacing: [width, 1.0, 1.0].map(Length::from_base),
    };
    let position = [interior, 0.5, 0.5].map(Length::from_base);
    assert_eq!(grid.locate(position), Some([42, 0, 0]));
    assert_eq!(
        grid.locate([face, 0.5, 0.5].map(Length::from_base)),
        Some([43, 0, 0])
    );
    assert_eq!(
        grid.locate([44.0 * width, 0.5, 0.5].map(Length::from_base)),
        None
    );
    assert_eq!(
        next_face(
            position,
            [1.0, 0.0, 0.0].map(Dimensionless::from_base),
            [42, 0, 0],
            grid.spacing,
            grid.shape
        ),
        (Length::from_base(face - interior), 0, Some((43, 0, 0)))
    );
}

#[test]
fn prepared_grid_reuses_the_checked_trace_contract() {
    let (grid, ray) = packet_and_grid();
    let prepared = grid.prepare().expect("valid geometry");
    let medium = Slab {
        cells: [
            Some(material(0.0, 0.0, 0.0, 1.0)),
            Some(material(0.0, 0.0, 0.0, 1.5)),
            Some(material(1.0, 1.0, 0.0, 1.5)),
        ],
        boundary: Boundary::Open,
    };
    let weighted = Estimator::Weighted {
        threshold: Dimensionless::from_base(0.25),
        survival: Dimensionless::from_base(0.5),
    };
    for (x, mode, limits) in [
        (
            0.5,
            Estimator::Analog,
            TraceLimits {
                collisions: 4,
                faces: 4,
            },
        ),
        (
            1.0,
            weighted,
            TraceLimits {
                collisions: 4,
                faces: 4,
            },
        ),
        (
            3.0,
            Estimator::Analog,
            TraceLimits {
                collisions: 4,
                faces: 4,
            },
        ),
        (
            0.5,
            weighted,
            TraceLimits {
                collisions: 0,
                faces: 4,
            },
        ),
        (
            f64::NAN,
            Estimator::Analog,
            TraceLimits {
                collisions: 4,
                faces: 4,
            },
        ),
    ] {
        let mut ray = ray.clone();
        ray.position[0] = Length::from_base(x);
        assert_eq!(prepared.locate(ray.position), grid.locate(ray.position));

        let mut one_shot_rng = StepStream::new(1 << 63, 31);
        let mut prepared_rng = one_shot_rng.clone();
        let mut one_shot_tallies = Tallies::default();
        let mut prepared_tallies = Tallies::default();
        let expected = try_trace(
            grid,
            ray.clone(),
            &medium,
            &mut one_shot_tallies,
            mode,
            limits,
            &mut one_shot_rng,
        );
        let actual = prepared.try_trace(
            ray,
            &medium,
            &mut prepared_tallies,
            mode,
            limits,
            &mut prepared_rng,
        );
        assert_eq!(actual, expected);
        assert_eq!(prepared_tallies.segments, one_shot_tallies.segments);
        assert_eq!(prepared_tallies.absorbed, one_shot_tallies.absorbed);
        assert_eq!(prepared_rng.next_u64(), one_shot_rng.next_u64());
    }
}

#[test]
fn internal_refraction_obeys_snell_in_the_next_cell() {
    let (mut grid, mut ray) = packet_and_grid();
    grid.shape[0] = 2;
    grid.spacing[1] = Length::from_base(10.0);
    let incident_cos = 0.75_f64.sqrt();
    let transmitted_cos = (8.0_f64 / 9.0).sqrt();
    ray.direction = [incident_cos, 0.5, 0.0].map(Dimensionless::from_base);
    let medium = Slab {
        cells: [
            Some(material(0.0, 0.0, 0.0, 1.0)),
            Some(material(0.0, 0.0, 0.0, 1.5)),
            None,
        ],
        boundary: Boundary::Open,
    };
    let mut tally = Tallies::default();
    let result = try_trace(
        grid,
        ray,
        &medium,
        &mut tally,
        Estimator::Analog,
        TraceLimits {
            collisions: 1,
            faces: 2,
        },
        &mut StepStream::new(1 << 63, 0),
    );
    assert_eq!(
        result,
        Ok(End::Escaped {
            axis: 0,
            positive: true,
            weight: Dimensionless::from_base(1.0)
        })
    );
    assert_eq!(tally.segments.len(), 2);
    for (x, ((cell, length, weight), expected)) in tally
        .segments
        .iter()
        .zip([0.5 / incident_cos, 1.0 / transmitted_cos])
        .enumerate()
    {
        assert_eq!(*cell, [x, 0, 0]);
        assert!((length.into_base() - expected).abs() <= 4.0 * f64::EPSILON);
        assert_eq!(*weight, Dimensionless::from_base(1.0));
    }
}
