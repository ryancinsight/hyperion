//! A free flight consumes unit-exponential optical thickness across voxels.
//! At a face it retains tau - `mu_t` * distance, including in vacuum. A
//! reflected packet remains in the incident cell. An observer sees each
//! travelled segment exactly once, independently of the absorption estimator.
use crate::{
    grid::{face_coordinate, next_face},
    interfaces::{apply_fresnel, fresnel_reflectance, InterfaceOutcome},
    photon::Photon,
    scatter::scatter_photon,
};
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use rand::Rng;

mod validation;
pub use validation::TraceError;
/// Voxel coordinates in x, y, z order.
pub type Cell = [usize; 3];
#[derive(Clone, Copy, Debug)]
/// Axis-aligned grid with its origin at the lower corner of cell zero.
pub struct Grid {
    /// Number of cells on each axis.
    pub shape: Cell,
    /// Physical voxel width on each axis.
    pub spacing: [Length; 3],
}
impl Grid {
    /// Return the containing cell on the half-open grid, or None for invalid
    /// geometry, nonfinite coordinates or an exterior point.
    #[must_use]
    pub fn locate(self, p: [Length; 3]) -> Option<Cell> {
        validation::grid(self).ok()?;
        self.locate_on_valid_grid(p)
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "The finite coordinate lies inside the validated cell-count bound."
    )]
    fn locate_on_valid_grid(self, p: [Length; 3]) -> Option<Cell> {
        let mut cell = [0; 3];
        for (axis, point) in p.into_iter().enumerate() {
            let width = self.spacing[axis].into_base();
            let last = self.shape[axis] - 1;
            let point = point.into_base();
            if !point.is_finite() || point < 0.0 || point >= face_coordinate(last + 1, width) {
                return None;
            }
            let estimate = ((point / width) as usize).min(last);
            // Division and multiplication may round to opposite sides of a face.
            cell[axis] = if point < face_coordinate(estimate, width) {
                estimate - 1
            } else if estimate < last && point >= face_coordinate(estimate + 1, width) {
                estimate + 1
            } else {
                estimate
            };
        }
        Some(cell)
    }
}
#[derive(Clone, Copy)]
/// Optical parameters uniform over one voxel.
pub struct Material {
    /// Absorption coefficient μa.
    pub absorption: ReciprocalLength,
    /// Total interaction coefficient μa + μs.
    pub extinction: ReciprocalLength,
    /// Mean scattering cosine g.
    pub anisotropy: Dimensionless,
    /// Refractive index.
    pub index: Dimensionless,
}
#[derive(Clone, Copy)]
/// Optical response when a ray leaves the modelled medium.
pub enum Boundary {
    /// Transmit without reflection.
    Open,
    /// Reflect specularly.
    Mirror,
    /// Use Fresnel reflection with the specified exterior refractive index.
    Dielectric(Dimensionless),
}
/// Voxel optics and the response of each exposed face.
pub trait Medium {
    /// Return the local material or None outside the participating medium.
    fn material(&self, cell: Cell) -> Option<Material>;
    /// Return the boundary law for this outward face crossing.
    fn exterior(&self, cell: Cell, next: Option<Cell>, axis: usize, positive: bool) -> Boundary;
}
/// Tallies scored while tracing an optical packet.
pub trait Observer {
    /// Score a path segment in its incident cell at its initial weight.
    fn segment(&mut self, cell: Cell, material: Material, length: Length, weight: Dimensionless);
    /// Score absorbed packet weight in the collision cell.
    fn absorb(&mut self, cell: Cell, weight: Dimensionless);
}
#[derive(Clone, Copy)]
/// Absorption sampling strategy.
pub enum Estimator {
    /// Terminate a packet with probability μa/μt at a collision.
    Analog,
    /// Score a fraction of the packet at every collision.
    Weighted {
        /// Apply roulette below this surviving weight.
        threshold: Dimensionless,
        /// Probability of surviving roulette, in (0, 1].
        survival: Dimensionless,
    },
}
#[derive(Debug, PartialEq)]
/// Terminal state of a traced packet.
pub enum End {
    /// The packet lost its remaining weight to absorption.
    Absorbed,
    /// The packet crossed an exterior face.
    Escaped {
        /// Grid axis normal to the exterior face.
        axis: usize,
        /// Whether the ray left through the positive face.
        positive: bool,
        /// Packet weight at escape.
        weight: Dimensionless,
    },
    /// Russian roulette terminated the packet.
    Roulette,
    /// The collision or consecutive-face limit was reached.
    StepLimit,
    /// The launch position lies outside the participating medium.
    Outside,
}
/// Track a packet whose inputs meet the transport contract.
///
/// # Panics
///
/// Panics on invalid inputs or an unrepresentable transport state. Use
/// [`try_trace`] to handle errors without panicking.
pub fn trace<R: Rng, M: Medium, O: Observer>(
    grid: Grid,
    ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: Estimator,
    limits: [usize; 2],
    rng: &mut R,
) -> End {
    try_trace(grid, ray, medium, observer, estimator, limits, rng)
        .unwrap_or_else(|error| panic!("{error}"))
}

/// Track one packet and return a typed error if transport cannot continue.
///
/// `limits` gives the collision and consecutive-face budgets. A zero budget
/// returns [`End::StepLimit`] for a valid occupied launch without sampling or
/// scoring. An unoccupied or exterior launch returns [`End::Outside`].
/// Scattering resets the face count. When the sampled optical depth equals
/// the optical depth to the next face, resolve the crossing first.
///
/// # Errors
///
/// Invalid launch inputs and initial material are rejected before sampling
/// or scoring. Later material, boundary or numerical errors leave preceding
/// incident-cell tallies intact.
pub fn try_trace<R: Rng, M: Medium, O: Observer>(
    grid: Grid,
    ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: Estimator,
    limits: [usize; 2],
    rng: &mut R,
) -> Result<End, TraceError> {
    validation::grid(grid)?;
    validation::launch(&ray, estimator)?;
    let Some(cell) = grid.locate_on_valid_grid(ray.position) else {
        return Ok(End::Outside);
    };
    let Some(material) = medium.material(cell) else {
        return Ok(End::Outside);
    };
    let material = validation::material(cell, material)?;
    if limits.contains(&0) {
        return Ok(End::StepLimit);
    }

    integrate(
        grid,
        ray,
        medium,
        observer,
        estimator,
        limits,
        rng,
        (cell, material),
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "Trace inputs and the validated launch interact in one packet loop."
)]
#[expect(
    clippy::too_many_lines,
    reason = "Keep sampling order and incident tallies visible within the packet loop."
)]
fn integrate<R: Rng, M: Medium, O: Observer>(
    grid: Grid,
    mut ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: Estimator,
    limits: [usize; 2],
    rng: &mut R,
    (mut cell, mut mat): (Cell, Material),
) -> Result<End, TraceError> {
    let mut collisions = 0;
    let mut faces = 0;
    let mut tau = Dimensionless::from_base(-(-rng.gen::<f64>()).ln_1p());
    while collisions < limits[0] && faces < limits[1] {
        let (face, axis, next) =
            next_face(ray.position, ray.direction, cell, grid.spacing, grid.shape);
        let collision = tau < mat.extinction * face;
        let length = if collision {
            tau / mat.extinction
        } else {
            face
        };
        if !length.into_base().is_finite() {
            return Err(TraceError::Numerical(cell));
        }
        ray.advance(length);
        if !collision {
            ray.position[axis] = Length::from_base(face_coordinate(
                cell[axis] + usize::from(ray.direction[axis].into_base() > 0.0),
                grid.spacing[axis].into_base(),
            ));
        }
        if !ray
            .position
            .iter()
            .all(|point| point.into_base().is_finite())
        {
            return Err(TraceError::Numerical(cell));
        }
        observer.segment(cell, mat, length, ray.weight);
        if collision {
            match estimator {
                Estimator::Analog => {
                    if Dimensionless::from_base(rng.gen::<f64>()) * mat.extinction < mat.absorption
                    {
                        observer.absorb(cell, ray.weight);
                        return Ok(End::Absorbed);
                    }
                }
                Estimator::Weighted {
                    threshold,
                    survival,
                } => {
                    let loss = ray.weight * (mat.absorption / mat.extinction);
                    ray.weight -= loss;
                    observer.absorb(cell, loss);
                    if ray.weight.into_base() == 0. {
                        return Ok(End::Absorbed);
                    }
                    if ray.weight < threshold {
                        if rng.gen::<f64>() >= survival.into_base() {
                            return Ok(End::Roulette);
                        }
                        ray.weight = ray.weight / survival;
                        if !ray.weight.into_base().is_finite() {
                            return Err(TraceError::Numerical(cell));
                        }
                    }
                }
            }
            scatter_photon(&mut ray, mat.anisotropy, rng);
            tau = Dimensionless::from_base(-(-rng.gen::<f64>()).ln_1p());
            collisions += 1;
            faces = 0;
        } else {
            faces += 1;
            tau = Dimensionless::from_base((tau - mat.extinction * face).into_base().max(0.));
            let positive = ray.direction[axis].into_base() > 0.;
            let next = next.map(|(i, j, k)| [i, j, k]);
            if let Some((adj, other)) = next.and_then(|v| medium.material(v).map(|m| (v, m))) {
                let other = validation::material(adj, other)?;
                if other.index != mat.index {
                    let mut normal = [0.; 3];
                    normal[axis] = if positive { -1. } else { 1. };
                    let mut direction = ray.direction.map(Dimensionless::into_base);
                    let outcome = apply_fresnel(
                        &mut direction,
                        normal,
                        mat.index.into_base(),
                        other.index.into_base(),
                        rng,
                    );
                    if direction.iter().any(|component| !component.is_finite()) {
                        return Err(TraceError::Numerical(cell));
                    }
                    ray.direction = direction.map(Dimensionless::from_base);
                    if matches!(outcome, InterfaceOutcome::Reflected) {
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
                        if !validation::positive_finite(n.into_base()) {
                            return Err(TraceError::Boundary { cell, axis });
                        }
                        let reflectance = fresnel_reflectance(
                            mat.index.into_base(),
                            n.into_base(),
                            ray.direction[axis].into_base().abs(),
                        );
                        if !reflectance.is_finite() {
                            return Err(TraceError::Numerical(cell));
                        }
                        rng.gen::<f64>() < reflectance
                    }
                };
                if !reflect {
                    return Ok(End::Escaped {
                        axis,
                        positive,
                        weight: ray.weight,
                    });
                }
                ray.direction[axis] = -ray.direction[axis];
            }
        }
    }
    Ok(End::StepLimit)
}
