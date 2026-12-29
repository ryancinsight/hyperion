//! A free flight consumes unit-exponential optical thickness across voxels.
//! At a face it retains tau - `mu_t` * distance, including in vacuum. A
//! reflected packet remains in the incident cell. An observer sees each
//! travelled segment exactly once, independently of the absorption estimator.
use crate::{
    interfaces::{apply_axis_fresnel, fresnel_reflectance_raw, InterfaceOutcome},
    photon::Photon,
    scatter::scatter_photon,
    UniformStream,
};
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use gaia_cartesian::{CartesianGrid, WorldPosition};

mod estimation;
mod flight;
mod geometry;
mod validation;
use estimation::CollisionEstimator;
use flight::FlightDepth;
pub use geometry::{Cell, Grid, PreparedGrid};
pub use validation::TraceError;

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
/// Collision and consecutive-face budgets for one packet history.
///
/// A zero field ends a valid occupied launch at [`End::StepLimit`] before
/// sampling or scoring. Naming the fields keeps a collision budget from being
/// passed as a face budget.
///
/// ```compile_fail
/// use hyperion_photon_mc::transport::TraceLimits;
/// fn accept(limits: TraceLimits) {
///     let _ = limits;
/// }
/// accept([4, 8]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceLimits {
    /// Maximum scattering collisions before [`End::StepLimit`].
    pub collisions: usize,
    /// Maximum consecutive face crossings before [`End::StepLimit`].
    pub faces: usize,
}

/// Track a packet whose inputs meet the transport contract.
///
/// # Panics
///
/// Panics on invalid inputs or an unrepresentable transport state. Use
/// [`try_trace`] to handle errors without panicking.
pub fn trace<R: UniformStream, M: Medium, O: Observer>(
    grid: Grid,
    ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: Estimator,
    limits: TraceLimits,
    rng: &mut R,
) -> End {
    try_trace(grid, ray, medium, observer, estimator, limits, rng)
        .unwrap_or_else(|error| panic!("{error}"))
}

/// Track one packet and return a typed error if transport cannot continue.
///
/// `limits` names the collision and consecutive-face budgets. A zero budget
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
pub fn try_trace<R: UniformStream, M: Medium, O: Observer>(
    grid: Grid,
    ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: Estimator,
    limits: TraceLimits,
    rng: &mut R,
) -> Result<End, TraceError> {
    grid.prepare()?
        .try_trace(ray, medium, observer, estimator, limits, rng)
}

impl PreparedGrid {
    /// Track a packet using the validated geometry of this grid.
    ///
    /// Reuse the grid for repeated launches. Each call still checks the
    /// packet, estimator and material. Face and collision budgets and
    /// observer ordering are the same as in [`try_trace`].
    ///
    /// # Errors
    ///
    /// See [`try_trace`] for packet, estimator, material, boundary and
    /// numerical errors. [`Grid::prepare`] checks the geometry independently.
    #[inline]
    pub fn try_trace<R: UniformStream, M: Medium, O: Observer>(
        &self,
        ray: Photon,
        medium: &M,
        observer: &mut O,
        estimator: Estimator,
        limits: TraceLimits,
        rng: &mut R,
    ) -> Result<End, TraceError> {
        validation::launch(&ray, estimator)?;
        let Some(cell) = self.locate(ray.position) else {
            return Ok(End::Outside);
        };
        let Some(material) = medium.material(cell) else {
            return Ok(End::Outside);
        };
        if !validation::valid_material(&material) {
            return Err(TraceError::Material(cell));
        }
        if limits.collisions == 0 || limits.faces == 0 {
            return Ok(End::StepLimit);
        }

        match estimator {
            Estimator::Analog => integrate(
                &self.grid,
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
                &self.grid,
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
}

#[expect(
    clippy::too_many_arguments,
    reason = "Trace inputs and the validated launch interact in one packet loop."
)]
#[inline]
fn integrate<R: UniformStream, M: Medium, O: Observer, E: CollisionEstimator>(
    grid: &CartesianGrid,
    mut ray: Photon,
    medium: &M,
    observer: &mut O,
    estimator: &E,
    limits: TraceLimits,
    rng: &mut R,
    (mut cell, mut mat): (Cell, Material),
) -> Result<End, TraceError> {
    let mut collisions = 0;
    let mut faces = 0;
    let mut depth = FlightDepth::launch(rng, mat.extinction);
    while collisions < limits.collisions && faces < limits.faces {
        let hit = grid.crossing(
            ray.position.map(WorldPosition::from_length),
            ray.direction.map(Dimensionless::into_base),
            cell,
        );
        let distance = hit.distance;
        let (face_depth, collision) = depth.to_face(mat.extinction, distance);
        let length = collision.unwrap_or(distance);
        let face = collision
            .is_none()
            .then_some((hit.axis, hit.coordinate.length()));
        if !ray.advance_checked(length, face) {
            return Err(TraceError::Numerical(cell));
        }
        observer.segment(cell, mat, length, ray.weight);
        if collision.is_some() {
            if let Some(end) = estimator.collide(&mut ray, cell, mat, observer, rng)? {
                return Ok(end);
            }
            scatter_photon(&mut ray, mat.anisotropy, rng);
            depth.scatter(rng);
            collisions += 1;
            faces = 0;
        } else {
            faces += 1;
            depth.cross_face(face_depth);
            let axis = hit.axis;
            let positive = ray.direction[axis].into_base() > 0.;
            let next = grid.adjacent(cell, axis, positive);
            if let Some((adj, other)) = next.and_then(|v| medium.material(v).map(|m| (v, m))) {
                if !validation::valid_material(&other) {
                    return Err(TraceError::Material(adj));
                }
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
                depth.enter(other.extinction);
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
                        let reflectance = fresnel_reflectance_raw(
                            mat.index.into_base(),
                            n.into_base(),
                            ray.direction[axis].into_base().abs(),
                        );
                        if !reflectance.is_finite() {
                            return Err(TraceError::Numerical(cell));
                        }
                        rng.next_unit() < reflectance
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
