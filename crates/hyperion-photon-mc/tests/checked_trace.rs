//! Acceptance tests for checked tracing and incident-cell tally order.
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use hyperion_photon_mc::{photon::Photon, transport::*};
use rand::{rngs::mock::StepRng, RngCore};

struct Slab {
    cells: [Option<Material>; 3],
    boundary: Boundary,
}

impl Medium for Slab {
    fn material(&self, [x, _, _]: Cell) -> Option<Material> {
        self.cells[x]
    }

    fn exterior(&self, _: Cell, _: Option<Cell>, _: usize, _: bool) -> Boundary {
        self.boundary
    }
}

#[derive(Default)]
struct Tallies {
    segments: Vec<(Cell, Length, Dimensionless)>,
    absorbed: Vec<(Cell, Dimensionless)>,
}

impl Observer for Tallies {
    fn segment(&mut self, cell: Cell, _: Material, length: Length, weight: Dimensionless) {
        self.segments.push((cell, length, weight));
    }

    fn absorb(&mut self, cell: Cell, weight: Dimensionless) {
        self.absorbed.push((cell, weight));
    }
}

fn packet_and_grid() -> (Grid, Photon) {
    (
        Grid {
            shape: [3, 1, 1],
            spacing: [Length::from_base(1.0); 3],
        },
        Photon {
            position: [0.5; 3].map(Length::from_base),
            direction: [1.0, 0.0, 0.0].map(Dimensionless::from_base),
            weight: Dimensionless::from_base(1.0),
        },
    )
}

fn material(absorption: f64, extinction: f64, g: f64, index: f64) -> Material {
    Material {
        absorption: ReciprocalLength::from_base(absorption),
        extinction: ReciprocalLength::from_base(extinction),
        anisotropy: Dimensionless::from_base(g),
        index: Dimensionless::from_base(index),
    }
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
        let mut rng = StepRng::new(13, 7);
        assert_eq!(
            try_trace(
                invalid,
                ray.clone(),
                &medium,
                &mut tally,
                Estimator::Analog,
                [4, 4],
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
            [4, 4],
            &mut StepRng::new(13, 7)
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
    let mut rng = StepRng::new(13, 7);
    let mut run =
        |ray, mode, limits| try_trace(grid, ray, &medium, &mut tally, mode, limits, &mut rng);
    let mut invalid = ray.clone();
    invalid.position[0] = Length::from_base(f64::NAN);
    assert_eq!(
        run(invalid, Estimator::Analog, [1, 1]),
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
            run(invalid, Estimator::Analog, [1, 1]),
            Err(TraceError::Direction)
        );
    }
    for x in [1.0 - 4.0 * f64::EPSILON, 1.0 + 4.0 * f64::EPSILON] {
        let mut edge = ray.clone();
        edge.direction = [x, 0.0, 0.0].map(Dimensionless::from_base);
        assert_eq!(run(edge, Estimator::Analog, [0, 1]), Ok(End::StepLimit));
    }
    for weight in [-1.0, f64::INFINITY] {
        let mut invalid = ray.clone();
        invalid.weight = Dimensionless::from_base(weight);
        assert_eq!(
            run(invalid, Estimator::Analog, [1, 1]),
            Err(TraceError::Weight)
        );
    }
    for (threshold, survival) in [(f64::NAN, 1.0), (-1.0, 1.0), (0.0, 0.0), (0.0, 1.01)] {
        let mode = Estimator::Weighted {
            threshold: Dimensionless::from_base(threshold),
            survival: Dimensionless::from_base(survival),
        };
        assert_eq!(run(ray.clone(), mode, [1, 1]), Err(TraceError::Estimator));
    }
    for limits in [[0, 1], [1, 0]] {
        assert_eq!(
            run(ray.clone(), Estimator::Analog, limits),
            Ok(End::StepLimit)
        );
    }
    let mut exterior = ray;
    exterior.position[0] = Length::from_base(3.0);
    assert_eq!(run(exterior, Estimator::Analog, [1, 1]), Ok(End::Outside));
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
        material(0.0, 0.0, 1.1, 1.0),
        material(0.0, 0.0, 0.0, 0.0),
    ] {
        let medium = Slab {
            cells: [Some(invalid); 3],
            boundary: Boundary::Open,
        };
        let mut tally = Tallies::default();
        let mut rng = StepRng::new(13, 7);
        assert_eq!(
            try_trace(
                grid,
                ray.clone(),
                &medium,
                &mut tally,
                Estimator::Analog,
                [1, 1],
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
                [1, 1],
                &mut StepRng::new(1 << 63, 0)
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
        [1, 3],
        &mut StepRng::new(1 << 63, 0),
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
        let mut rng = StepRng::new(first, stride);
        let end = try_trace(
            grid,
            ray.clone(),
            &medium,
            &mut tally,
            Estimator::Analog,
            [1, 3],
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
            [1, 1],
            &mut StepRng::new(1 << 63, 0),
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
        [1, 4],
        &mut StepRng::new(1 << 63, 0),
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
        (0.5, Estimator::Analog, [4, 4]),
        (1.0, weighted, [4, 4]),
        (3.0, Estimator::Analog, [4, 4]),
        (0.5, weighted, [0, 4]),
        (f64::NAN, Estimator::Analog, [4, 4]),
    ] {
        let mut ray = ray.clone();
        ray.position[0] = Length::from_base(x);
        assert_eq!(prepared.locate(ray.position), grid.locate(ray.position));

        let mut one_shot_rng = StepRng::new(1 << 63, 31);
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
        [1, 2],
        &mut StepRng::new(1 << 63, 0),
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
