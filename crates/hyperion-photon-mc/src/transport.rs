//! A free flight consumes unit-exponential optical thickness across voxels.
//! At a face it retains tau - `mu_t` * distance, including in vacuum. A
//! reflected packet remains in the incident cell. An observer sees each
//! travelled segment exactly once, independently of the absorption estimator.
use crate::{
    grid::{adjacent, face_coordinate, first_crossing},
    interfaces::{apply_axis_fresnel, fresnel_reflectance, InterfaceOutcome},
    photon::Photon,
    scatter::scatter_photon,
};
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use rand::Rng;

mod estimation;
mod validation;
use estimation::CollisionEstimator;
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
        let upper = validation::grid_upper_bounds(self).ok()?;
        self.locate_on_valid_grid(p, upper)
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "The finite coordinate lies inside the validated cell-count bound."
    )]
    fn locate_on_valid_grid(self, p: [Length; 3], upper: [f64; 3]) -> Option<Cell> {
        let mut cell = [0; 3];
        for (axis, (point, bound)) in p.into_iter().zip(upper).enumerate() {
            let width = self.spacing[axis].into_base();
            let last = self.shape[axis] - 1;
            let point = point.into_base();
            if !(point >= 0.0 && point < bound) {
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
    let upper = validation::grid_upper_bounds(grid)?;
    validation::launch(&ray, estimator)?;
    let Some(cell) = grid.locate_on_valid_grid(ray.position, upper) else {
        return Ok(End::Outside);
    };
    let Some(material) = medium.material(cell) else {
        return Ok(End::Outside);
    };
    let material = validation::material(cell, material)?;
    if limits.contains(&0) {
        return Ok(End::StepLimit);
    }

    match estimator {
        Estimator::Analog => integrate(
            grid,
            ray,
            medium,
            observer,
            &estimation::Analog,
            limits,
            rng,
            (cell, material),
        ),
        Estimator::Weighted {
            threshold,
            survival,
        } => integrate(
            grid,
            ray,
            medium,
            observer,
            &estimation::Weighted {
                threshold,
                survival,
            },
            limits,
            rng,
            (cell, material),
        ),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Trace inputs and the validated launch interact in one packet loop."
)]
fn integrate<R: Rng, M: Medium, O: Observer, E: CollisionEstimator>(
    grid: Grid,
    mut ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: &E,
    limits: [usize; 2],
    rng: &mut R,
    (mut cell, mut mat): (Cell, Material),
) -> Result<End, TraceError> {
    let mut collisions = 0;
    let mut faces = 0;
    let mut tau = Dimensionless::from_base(-(-rng.gen::<f64>()).ln_1p());
    while collisions < limits[0] && faces < limits[1] {
        let hit = first_crossing(ray.position, ray.direction, cell, grid.spacing);
        let face_depth = mat.extinction * hit.distance;
        let collision = tau < face_depth;
        let length = if collision {
            tau / mat.extinction
        } else {
            hit.distance
        };
        if !length.into_base().is_finite() {
            return Err(TraceError::Numerical(cell));
        }
        ray.advance(length);
        if !collision {
            ray.position[hit.axis] = hit.coordinate;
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
            if let Some(end) = estimator.collide(&mut ray, cell, mat, observer, rng)? {
                return Ok(end);
            }
            scatter_photon(&mut ray, mat.anisotropy, rng);
            tau = Dimensionless::from_base(-(-rng.gen::<f64>()).ln_1p());
            collisions += 1;
            faces = 0;
        } else {
            faces += 1;
            tau = Dimensionless::from_base((tau - face_depth).into_base().max(0.));
            let axis = hit.axis;
            let positive = ray.direction[axis].into_base() > 0.;
            let next = adjacent(cell, grid.shape, axis, positive);
            if let Some((adj, other)) = next.and_then(|v| medium.material(v).map(|m| (v, m))) {
                let other = validation::material(adj, other)?;
                if other.index != mat.index {
                    let mut direction = ray.direction.map(Dimensionless::into_base);
                    let outcome = apply_axis_fresnel(
                        &mut direction,
                        axis,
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
