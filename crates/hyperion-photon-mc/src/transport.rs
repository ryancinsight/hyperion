//! A free flight consumes unit-exponential optical thickness across voxels.
//! At a face it retains tau - mu_t * distance, including in vacuum. A
//! reflected packet remains in the incident cell. An observer sees each
//! travelled segment exactly once, independently of the absorption estimator.
use crate::{
    grid::next_face,
    interfaces::{apply_fresnel, fresnel_reflectance, InterfaceOutcome},
    photon::Photon,
    scatter::scatter_photon,
};
use rand::Rng;
pub type Cell = [usize; 3];
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub shape: Cell,
    pub spacing: [f64; 3],
}
impl Grid {
    pub fn locate(self, p: [f64; 3]) -> Option<Cell> {
        let q = std::array::from_fn(|a| (p[a] / self.spacing[a]).floor() as usize);
        (0..3)
            .all(|a| p[a].is_finite() && p[a] >= 0. && q[a] < self.shape[a])
            .then_some(q)
    }
}
#[derive(Clone, Copy)]
pub struct Material {
    pub absorption: f64,
    pub extinction: f64,
    pub anisotropy: f64,
    pub index: f64,
}
#[derive(Clone, Copy)]
pub enum Boundary {
    Open,
    Mirror,
    Dielectric(f64),
}
pub trait Medium {
    fn material(&self, cell: Cell) -> Option<Material>;
    fn exterior(&self, cell: Cell, next: Option<Cell>, axis: usize, positive: bool) -> Boundary;
}
pub trait Observer {
    fn segment(&mut self, cell: Cell, material: Material, length: f64, weight: f64);
    fn absorb(&mut self, cell: Cell, weight: f64);
}
#[derive(Clone, Copy)]
pub enum Estimator {
    Analog,
    Weighted { threshold: f64, survival: f64 },
}
#[derive(Debug, PartialEq)]
pub enum End {
    Absorbed,
    Escaped {
        axis: usize,
        positive: bool,
        weight: f64,
    },
    Roulette,
    StepLimit,
    Outside,
}
/// Track one packet with an externally supplied RNG. The collision limit is
/// applied after scattering. The optional face limit bounds closed, lossless
/// domains (e.g. a perfectly reflecting empty box).
pub fn trace<R: Rng, M: Medium, O: Observer>(
    grid: Grid,
    mut ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: Estimator,
    limits: [usize; 2],
    rng: &mut R,
) -> End {
    let Some(mut cell) = grid.locate(ray.position) else {
        return End::Outside;
    };
    let Some(mut mat) = medium.material(cell) else {
        return End::Outside;
    };
    let mut collisions = 0;
    let mut faces = 0;
    let mut tau = -(-rng.gen::<f64>()).ln_1p();
    while collisions < limits[0] && faces < limits[1] {
        let [i, j, k] = cell;
        let [x, y, z] = grid.spacing;
        let [nx, ny, nz] = grid.shape;
        let (face, axis, next) =
            next_face(ray.position, ray.direction, i, j, k, x, y, z, nx, ny, nz);
        let collision = tau < mat.extinction * face;
        let length = if collision {
            tau / mat.extinction
        } else {
            face
        };
        observer.segment(cell, mat, length, ray.weight);
        for a in 0..3 {
            ray.position[a] += ray.direction[a] * length;
        }
        if collision {
            match estimator {
                Estimator::Analog => {
                    if rng.gen::<f64>() * mat.extinction < mat.absorption {
                        observer.absorb(cell, ray.weight);
                        return End::Absorbed;
                    }
                }
                Estimator::Weighted {
                    threshold,
                    survival,
                } => {
                    let loss = ray.weight * (mat.absorption / mat.extinction);
                    ray.weight -= loss;
                    observer.absorb(cell, loss);
                    if ray.weight == 0. {
                        return End::Absorbed;
                    }
                    if ray.weight < threshold {
                        if rng.gen::<f64>() >= survival {
                            return End::Roulette;
                        }
                        ray.weight /= survival;
                    }
                }
            }
            scatter_photon(&mut ray, mat.anisotropy, rng);
            tau = -(-rng.gen::<f64>()).ln_1p();
            collisions += 1;
            faces = 0;
        } else {
            faces += 1;
            tau = (tau - mat.extinction * face).max(0.);
            let positive = ray.direction[axis] > 0.;
            let next = next.map(|(i, j, k)| [i, j, k]);
            if let Some((adj, other)) = next.and_then(|v| medium.material(v).map(|m| (v, m))) {
                if other.index != mat.index {
                    let mut normal = [0.; 3];
                    normal[axis] = if positive { -1. } else { 1. };
                    if matches!(
                        apply_fresnel(&mut ray.direction, normal, mat.index, other.index, rng),
                        InterfaceOutcome::Reflected
                    ) {
                        continue;
                    }
                }
                mat = other;
                cell = adj;
            } else {
                let reflect = match medium.exterior(cell, next, axis, positive) {
                    Boundary::Open => false,
                    Boundary::Mirror => true,
                    Boundary::Dielectric(n) => {
                        rng.gen::<f64>()
                            < fresnel_reflectance(mat.index, n, ray.direction[axis].abs())
                    }
                };
                if !reflect {
                    return End::Escaped {
                        axis,
                        positive,
                        weight: ray.weight,
                    };
                }
                ray.direction[axis] *= -1.;
            }
        }
    }
    End::StepLimit
}
