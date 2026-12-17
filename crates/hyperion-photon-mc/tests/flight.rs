//! Exact ballistic paths isolate geometry and dielectric boundary decisions.
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use hyperion_photon_mc::{photon::Photon, transport::*};
use rand::{rngs::StdRng, SeedableRng};
struct Layers {
    refracting: bool,
}
impl Medium for Layers {
    fn material(&self, cell: Cell) -> Option<Material> {
        Some(Material {
            absorption: ReciprocalLength::from_base(0.),
            extinction: ReciprocalLength::from_base(0.),
            anisotropy: Dimensionless::from_base(0.),
            index: Dimensionless::from_base(if self.refracting && cell[0] == 0 {
                1.5
            } else {
                1.
            }),
        })
    }
    fn exterior(&self, _: Cell, _: Option<Cell>, _: usize, _: bool) -> Boundary {
        Boundary::Open
    }
}
#[derive(Default)]
struct Paths(Vec<(Cell, f64)>);
impl Observer for Paths {
    fn segment(&mut self, c: Cell, _: Material, d: Length, _: Dimensionless) {
        self.0.push((c, d.into_base()));
    }
    fn absorb(&mut self, _: Cell, _: Dimensionless) {
        panic!("vacuum cannot absorb")
    }
}
#[test]
fn vacuum_follows_oblique_ray_and_reflection_retains_incident_voxel() {
    // Incidence cosine 0.5 at n=1.5 -> 1 is below the critical cosine.
    let direction = [0.5, 0.75_f64.sqrt(), 0.];
    for refracting in [false, true] {
        let mut paths = Paths::default();
        let end = trace(
            Grid {
                spacing: [1., 10., 1.].map(Length::from_base),
                shape: [2, 1, 1],
            },
            Photon {
                position: [0.75, 1., 0.5].map(Length::from_base),
                direction: direction.map(Dimensionless::from_base),
                weight: Dimensionless::from_base(1.),
            },
            &Layers { refracting },
            &mut paths,
            Estimator::Analog,
            TraceLimits {
                collisions: 10,
                faces: 10,
            },
            &mut StdRng::seed_from_u64(123),
        );
        assert_eq!(
            end,
            End::Escaped {
                axis: 0,
                positive: !refracting,
                weight: Dimensionless::from_base(1.)
            }
        );
        assert_eq!(
            paths.0,
            vec![([0, 0, 0], 0.5), ([usize::from(!refracting), 0, 0], 2.)]
        );
    }
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "The analytic fixture requires exact values in binary64."
)]
fn exactly_forward_or_backward_scattering_preserves_unit_length() {
    let mut rng = StdRng::seed_from_u64(91);
    let mut p = Photon {
        position: [Length::from_base(0.); 3],
        direction: [0., 1., 0.].map(Dimensionless::from_base),
        weight: Dimensionless::from_base(1.),
    };
    hyperion_photon_mc::scatter::scatter_photon(&mut p, Dimensionless::from_base(1.), &mut rng);
    assert_eq!(p.direction.map(Dimensionless::into_base), [0., 1., 0.]);
    hyperion_photon_mc::scatter::scatter_photon(&mut p, Dimensionless::from_base(-1.), &mut rng);
    assert_eq!(p.direction.map(Dimensionless::into_base), [0., -1., 0.]);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "The analytic fixture requires exact values in binary64."
)]
fn voxel_crossing_uses_the_same_length_scale_for_position_spacing_and_path() {
    use aequitas::systems::si::units::{Centimeter, Millimeter, PerCentimeter};
    use hyperion_photon_mc::grid::next_face;
    let position = [0.125, 0.125, 0.125].map(Length::from_unit::<Centimeter>);
    let spacing = [2.5, 2.5, 2.5].map(Length::from_unit::<Millimeter>);
    let direction = [0., 0., 1.].map(Dimensionless::from_base);
    let (path, axis, next) = next_face(position, direction, [0; 3], spacing, [2; 3]);
    assert_eq!(next, Some((0, 0, 1)));
    assert_eq!(axis, 2);
    assert_eq!(path.in_unit::<Millimeter>(), 1.25);
    let attenuation = ReciprocalLength::from_unit::<PerCentimeter>(8.);
    let tau: Dimensionless = attenuation * path;
    assert_eq!(tau.into_base(), 1.);
}

#[test]
fn valid_shallow_ray_crosses_the_thin_voxel_first() {
    use hyperion_photon_mc::grid::next_face;

    let spacing = [1.0, 1.0e-17, 1.0].map(Length::from_base);
    for (sign, start_y, cell_y, next_y) in [(1.0, 0.0, 0, 1), (-1.0, 1.5e-17, 1, 0)] {
        let direction = [1.0, sign * 1.0e-16, -0.0].map(Dimensionless::from_base);
        let (distance, axis, next) = next_face(
            [0.5, start_y, 0.5].map(Length::from_base),
            direction,
            [0, cell_y, 0],
            spacing,
            [2, 2, 1],
        );
        let expected_distance = if sign > 0.0 { 0.1 } else { 0.05 };
        assert_eq!((axis, next), (1, Some((0, next_y, 0))));
        assert!((distance.into_base() - expected_distance).abs() <= 4.0 * f64::EPSILON);
    }
}

#[test]
fn shallow_ballistic_packet_scores_both_thin_cells_before_escape() {
    let mut paths = Paths::default();
    let end = trace(
        Grid {
            spacing: [1.0, 1.0e-17, 1.0].map(Length::from_base),
            shape: [2, 2, 1],
        },
        Photon {
            position: [0.5, 0.0, 0.5].map(Length::from_base),
            direction: [1.0, 1.0e-16, 0.0].map(Dimensionless::from_base),
            weight: Dimensionless::from_base(1.0),
        },
        &Layers { refracting: false },
        &mut paths,
        Estimator::Analog,
        TraceLimits {
            collisions: 4,
            faces: 4,
        },
        &mut StdRng::seed_from_u64(123),
    );

    assert_eq!(
        end,
        End::Escaped {
            axis: 1,
            positive: true,
            weight: Dimensionless::from_base(1.0)
        }
    );
    let [(first_cell, first_distance), (second_cell, second_distance)] = paths.0.as_slice() else {
        panic!("expected two segments, got {:?}", paths.0);
    };
    assert_eq!((*first_cell, *second_cell), ([0, 0, 0], [0, 1, 0]));
    assert!((first_distance - 0.1).abs() <= 4.0 * f64::EPSILON);
    assert!((second_distance - 0.1).abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn face_start_and_tied_faces_keep_their_crossing_order() {
    use hyperion_photon_mc::grid::next_face;

    let spacing = [1.0; 3].map(Length::from_base);
    let (distance, axis, next) = next_face(
        [0.5, 1.0, 0.5].map(Length::from_base),
        [1.0, -f64::from_bits(1), -0.0].map(Dimensionless::from_base),
        [0, 1, 0],
        spacing,
        [2, 2, 1],
    );
    assert_eq!((axis, next), (1, Some((0, 0, 0))));
    assert_eq!(distance, Length::from_base(0.0));

    let component = core::f64::consts::FRAC_1_SQRT_2;
    let (distance, axis, next) = next_face(
        [0.5; 3].map(Length::from_base),
        [component, component, 0.0].map(Dimensionless::from_base),
        [0; 3],
        spacing,
        [2, 2, 1],
    );
    assert_eq!((axis, next), (0, Some((1, 0, 0))));
    assert!((distance.into_base() - component).abs() <= f64::EPSILON);
}
