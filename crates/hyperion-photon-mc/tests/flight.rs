//! Exact ballistic paths isolate geometry and dielectric boundary decisions.
use hyperion_photon_mc::{photon::Photon, transport::*};
use rand::{rngs::StdRng, SeedableRng};
struct Layers {
    refracting: bool,
}
impl Medium for Layers {
    fn material(&self, cell: Cell) -> Option<Material> {
        Some(Material {
            absorption: 0.,
            extinction: 0.,
            anisotropy: 0.,
            index: if self.refracting && cell[0] == 0 {
                1.5
            } else {
                1.
            },
        })
    }
    fn exterior(&self, _: Cell, _: Option<Cell>, _: usize, _: bool) -> Boundary {
        Boundary::Open
    }
}
#[derive(Default)]
struct Paths(Vec<(Cell, f64)>);
impl Observer for Paths {
    fn segment(&mut self, c: Cell, _: Material, d: f64, _: f64) {
        self.0.push((c, d));
    }
    fn absorb(&mut self, _: Cell, _: f64) {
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
                spacing: [1., 10., 1.],
                shape: [2, 1, 1],
            },
            Photon {
                position: [0.75, 1., 0.5],
                direction,
                weight: 1.,
            },
            &Layers { refracting },
            &mut paths,
            Estimator::Analog,
            [10, 10],
            &mut StdRng::seed_from_u64(123),
        );
        assert_eq!(
            end,
            End::Escaped {
                axis: 0,
                positive: !refracting,
                weight: 1.
            }
        );
        assert_eq!(
            paths.0,
            vec![([0, 0, 0], 0.5), ([usize::from(!refracting), 0, 0], 2.)]
        );
    }
}

#[test]
fn exactly_forward_or_backward_scattering_preserves_unit_length() {
    let mut rng = StdRng::seed_from_u64(91);
    let mut p = Photon {
        position: [0.; 3],
        direction: [0., 1., 0.],
        weight: 1.,
    };
    hyperion_photon_mc::scatter::scatter_photon(&mut p, 1., &mut rng);
    assert_eq!(p.direction, [0., 1., 0.]);
    hyperion_photon_mc::scatter::scatter_photon(&mut p, -1., &mut rng);
    assert_eq!(p.direction, [0., -1., 0.]);
}
