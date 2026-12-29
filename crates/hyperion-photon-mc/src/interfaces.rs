//! Fresnel reflection and refraction at optical interfaces
//!
//! Implements the Fresnel equations for unpolarised photon Monte Carlo transport
//! at planar boundaries between optical media of differing refractive index.
//! This is the critical physics that distinguishes MCML (Wang et al. 1995) from
//! a pure diffusion-approximation solver.
//!
//! ---
//!
//! ## Theorem — Fresnel Reflectance (Unpolarised Light)
//!
//! For a photon in medium n₁ incident on a planar interface at angle θᵢ
//! (measured from the surface normal), the power reflectance for unpolarised
//! light is the average of the TE (s-polarised) and TM (p-polarised) Fresnel
//! coefficients:
//!
//! ```text
//! R(θᵢ) = (R_s + R_p) / 2
//!
//! R_s = │ n₁ cos θᵢ − n₂ cos θₜ │²   (TE: E parallel to interface)
//!        ─────────────────────────────
//!        │ n₁ cos θᵢ + n₂ cos θₜ │
//!
//! R_p = │ n₁ cos θₜ − n₂ cos θᵢ │²   (TM: H parallel to interface)
//!        ─────────────────────────────
//!        │ n₁ cos θₜ + n₂ cos θᵢ │
//! ```
//!
//! The transmitted angle θₜ is given by Snell's law:
//!
//! ```text
//! n₁ sin θᵢ = n₂ sin θₜ
//! ```
//!
//! Total internal reflection (TIR) occurs when n₁ > n₂ and
//! sin θᵢ > n₂ / n₁; in that case R = 1 identically.
//!
//! ## Algorithm (per photon–interface interaction)
//!
//! 1. Compute cos θᵢ = |ŝ · n̂| where n̂ is the inward surface normal.
//! 2. Check TIR: if n₁ > n₂ and sin²θᵢ > (n₂/n₁)², return R = 1, reflect.
//! 3. Compute cos θₜ = √(1 − (n₁/n₂)² sin²θᵢ).
//! 4. Evaluate `R_s`, `R_p`; average → R.
//! 5. Sample ξ ~ U(0,1): if ξ < R, reflect; else refract.
//!    - Reflect: flip normal component of direction.
//!    - Refract: apply Snell's rotation (see [`refract_direction`]).
//!
//! ## References
//!
//! 1. Wang, L. V., Jacques, S. L., & Zheng, L. (1995). MCML—Monte Carlo
//!    modeling of light transport in multi-layered tissues. *Computer Methods
//!    and Programs in Biomedicine*, **47**(2), 131–146.
//!    <https://doi.org/10.1016/0169-2607(95)01640-F>
//!
//! 2. Born, M., & Wolf, E. (1999). *Principles of Optics* (7th ed.).
//!    Cambridge University Press. (Chapter 1.5: Boundary conditions and Fresnel formulae.)
//!
//! 3. Jacques, S. L. (1998). Light distributions from point, line, and plane
//!    sources for photochemical reactions and fluorescence in turbid biological
//!    tissues. *Photochemistry and Photobiology*, **67**(1), 23–32.

use crate::UniformStream;
use aequitas::systems::si::quantities::Dimensionless;

/// Incident and transmitted refractive indices.
///
/// The fields are named so the indices cannot be exchanged by argument
/// position. At 60° that swap turns a reflectance near 0.089 into total
/// internal reflection.
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::Dimensionless;
/// use hyperion_photon_mc::interfaces::{fresnel_reflectance, RefractivePair};
/// let air = Dimensionless::from_base(1.0);
/// let glass = Dimensionless::from_base(1.5);
/// let cosine = Dimensionless::from_base(0.5);
/// let _ = fresnel_reflectance(air, glass, cosine);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefractivePair {
    /// Refractive index of the medium the photon is travelling in.
    pub incident: Dimensionless,
    /// Refractive index of the medium beyond the interface.
    pub transmitted: Dimensionless,
}

/// Outcome of a photon–interface interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceOutcome {
    /// Photon reflected back into the incident medium.
    Reflected,
    /// Photon transmitted into the second medium (direction refracted by Snell's law).
    Transmitted,
}

/// Fresnel reflectance for unpolarised light.
///
/// Returns the power reflectance R ∈ [0, 1] for a photon travelling in
/// `indices.incident` and meeting `indices.transmitted`. `cos_theta_i` is
/// cos θᵢ measured from the inward surface normal and lies in [0, 1].
///
/// The value is 1 for total internal reflection. `Dimensionless` stores the
/// same binary64 scalar the reflectance kernel uses; the conversion is one
/// `into_base` per argument.
#[must_use]
pub fn fresnel_reflectance(indices: RefractivePair, cos_theta_i: Dimensionless) -> Dimensionless {
    Dimensionless::from_base(fresnel_reflectance_raw(
        indices.incident.into_base(),
        indices.transmitted.into_base(),
        cos_theta_i.into_base(),
    ))
}

/// Binary64 Fresnel reflectance shared with the packet loop.
pub(crate) fn fresnel_reflectance_raw(n1: f64, n2: f64, cos_theta_i: f64) -> f64 {
    IndexRatio::new(n1, n2).reflectance(cos_theta_i)
}

#[derive(Clone, Copy)]
struct IndexRatio {
    incident: f64,
    transmitted: f64,
    ratio: f64,
}

impl IndexRatio {
    #[inline]
    fn new(incident: f64, transmitted: f64) -> Self {
        Self {
            incident,
            transmitted,
            ratio: incident / transmitted,
        }
    }

    #[inline]
    #[expect(
        clippy::float_cmp,
        reason = "Only identical indices remove the interface at every angle."
    )]
    fn reflectance(self, cos_theta_i: f64) -> f64 {
        if self.incident == self.transmitted {
            return 0.0;
        }

        let cti = cos_theta_i.clamp(0.0, 1.0);
        if cti == 0.0 {
            return 1.0;
        }
        // At normal incidence the two polarizations have identical power.
        // Handle it before using the Snell ratio, which can overflow.
        if cti == 1.0 {
            let [n1, n2] = self.scaled_indices();
            return polarization_power(n1, n2);
        }
        let incident_sine_squared = (1.0 - cti) * (1.0 + cti);
        let transmitted_sine_squared = self.ratio * self.ratio * incident_sine_squared;
        if transmitted_sine_squared >= 1.0 {
            return 1.0;
        }
        let ctt = (1.0 - transmitted_sine_squared).sqrt();

        let [n1, n2] = self.scaled_indices();
        0.5 * (polarization_power(n1 * cti, n2 * ctt) + polarization_power(n1 * ctt, n2 * cti))
    }

    #[inline]
    fn scaled_indices(self) -> [f64; 2] {
        // Scale both admittances by the larger index before their sum.
        if self.incident < self.transmitted {
            [self.ratio, 1.0]
        } else {
            [1.0, self.transmitted / self.incident]
        }
    }

    #[inline]
    fn transmit<const N: usize>(
        self,
        tangent: [f64; N],
        squared_norm: impl FnOnce([f64; N]) -> f64,
    ) -> Option<([f64; N], f64)> {
        let tangent = if self.ratio.is_finite() {
            tangent.map(|component| component * self.ratio)
        } else {
            let inverse = self.transmitted / self.incident;
            tangent.map(|component| {
                if component == 0.0 {
                    component
                } else {
                    component / inverse
                }
            })
        };

        let sine_squared = squared_norm(tangent);
        (sine_squared < 1.0).then(|| (tangent, (1.0 - sine_squared).sqrt()))
    }

    #[inline]
    fn samples_transmission<R: UniformStream>(self, cos_i: f64, rng: &mut R) -> bool {
        let reflectance = self.reflectance(cos_i);
        rng.next_unit() >= reflectance
    }
}

#[inline]
fn polarization_power(incident: f64, transmitted: f64) -> f64 {
    ((incident - transmitted) / (incident + transmitted)).powi(2)
}

/// Reflect a photon direction about a surface normal.
///
/// The surface normal `n_hat` points *into* the incident medium. Direction
/// components are the same dimensionless cosines as [`crate::photon::Photon::direction`].
/// Returns the reflected direction.
#[must_use]
pub fn reflect_direction(dir: [Dimensionless; 3], n_hat: [Dimensionless; 3]) -> [Dimensionless; 3] {
    let dir = dir.map(Dimensionless::into_base);
    let n_hat = n_hat.map(Dimensionless::into_base);
    reflected(dir, n_hat, dot(dir, n_hat)).map(Dimensionless::from_base)
}

#[inline]
fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[2].mul_add(right[2], left[0].mul_add(right[0], left[1] * right[1]))
}

#[inline]
fn squared_norm(vector: [f64; 3]) -> f64 {
    dot(vector, vector)
}

#[inline]
fn reflected(dir: [f64; 3], normal: [f64; 3], projection: f64) -> [f64; 3] {
    std::array::from_fn(|axis| (2.0 * projection).mul_add(-normal[axis], dir[axis]))
}

/// Refract a photon direction by Snell's law.
///
/// ## Derivation
///
/// Given incident direction dᵢ (unit vector, pointing *into* the interface),
/// inward normal n̂ (pointing into the incident medium), and refractive index
/// ratio η = n₁/n₂:
///
/// ```text
/// dₜ = η·dᵢ + (η·cos θᵢ − cos θₜ)·n̂
/// ```
///
/// where cos θᵢ = −dᵢ·n̂ (positive when d points toward interface),
/// and cos θₜ = √(1 − η² sin²θᵢ).
///
/// **Reference**: Shirley, P. & Morley, R. K. (2003). *Realistic Ray Tracing*
/// (2nd ed.), AK Peters. Eq. (13.1).
///
/// # Returns
/// `None` if total internal reflection occurs; `Some(refracted_dir)` otherwise.
#[must_use]
pub fn refract_direction(
    dir: [Dimensionless; 3],
    n_hat: [Dimensionless; 3],
    indices: RefractivePair,
) -> Option<[Dimensionless; 3]> {
    refract_direction_raw(
        dir.map(Dimensionless::into_base),
        n_hat.map(Dimensionless::into_base),
        indices.incident.into_base(),
        indices.transmitted.into_base(),
    )
    .map(|direction| direction.map(Dimensionless::from_base))
}

/// Binary64 Snell refraction shared with callers that already hold raw cosines.
pub(crate) fn refract_direction_raw(
    dir: [f64; 3],
    n_hat: [f64; 3],
    n1: f64,
    n2: f64,
) -> Option<[f64; 3]> {
    let tangent = projected_tangent(dir, n_hat, dot(dir, n_hat));
    let (tangent, cos_t) = IndexRatio::new(n1, n2).transmit(tangent, squared_norm)?;
    Some(transmitted(tangent, n_hat, cos_t))
}

#[inline]
fn projected_tangent(dir: [f64; 3], normal: [f64; 3], projection: f64) -> [f64; 3] {
    std::array::from_fn(|axis| (-projection).mul_add(normal[axis], dir[axis]))
}

#[inline]
fn transmitted(tangent: [f64; 3], normal: [f64; 3], cos_t: f64) -> [f64; 3] {
    std::array::from_fn(|axis| (-cos_t).mul_add(normal[axis], tangent[axis]))
}

/// Apply Fresnel reflection or transmission at an optical interface.
///
/// Samples ξ ~ U(0,1) and reflects with probability R or transmits with
/// probability 1−R. Updates `direction` in-place. The normal points into the
/// incident medium.
///
/// # Returns
/// [`InterfaceOutcome::Reflected`] or [`InterfaceOutcome::Transmitted`].
pub fn apply_fresnel<R: UniformStream>(
    direction: &mut [Dimensionless; 3],
    n_hat: [Dimensionless; 3],
    indices: RefractivePair,
    rng: &mut R,
) -> InterfaceOutcome {
    let mut raw = direction.map(Dimensionless::into_base);
    let outcome = apply_fresnel_raw(
        &mut raw,
        n_hat.map(Dimensionless::into_base),
        indices.incident.into_base(),
        indices.transmitted.into_base(),
        rng,
    );
    *direction = raw.map(Dimensionless::from_base);
    outcome
}

fn apply_fresnel_raw<R: UniformStream>(
    direction: &mut [f64; 3],
    n_hat: [f64; 3],
    n1: f64,
    n2: f64,
    rng: &mut R,
) -> InterfaceOutcome {
    let projection = dot(*direction, n_hat);
    let pair = IndexRatio::new(n1, n2);
    if pair.samples_transmission(-projection, rng) {
        let tangent = projected_tangent(*direction, n_hat, projection);
        if let Some((tangent, cos_t)) = pair.transmit(tangent, squared_norm) {
            *direction = transmitted(tangent, n_hat, cos_t);
            return InterfaceOutcome::Transmitted;
        }
    }
    *direction = reflected(*direction, n_hat, projection);
    InterfaceOutcome::Reflected
}

// Cartesian voxel faces need only a signed normal component. Use the same
// reflectance and tangential Snell calculation as the arbitrary-normal API.
#[expect(
    clippy::float_cmp,
    reason = "Only an exact axis direction skips reconstruction."
)]
pub(crate) fn apply_axis_fresnel<R: UniformStream>(
    direction: &mut [f64; 3],
    axis: usize,
    n1: f64,
    n2: f64,
    rng: &mut R,
) -> InterfaceOutcome {
    let normal = direction[axis];
    let pair = IndexRatio::new(n1, n2);
    if pair.samples_transmission(normal.abs(), rng) {
        // An exactly axial ray keeps its direction on transmission. Test
        // both tangents because a near-axis ray can round its normal to one.
        if normal.abs() == 1.0
            && direction[(axis + 1) % 3] == 0.0
            && direction[(axis + 2) % 3] == 0.0
        {
            return InterfaceOutcome::Transmitted;
        }
        let transmitted = match axis {
            0 => transmit_axis::<0, 2, 1>(pair, direction, normal),
            1 => transmit_axis::<1, 2, 0>(pair, direction, normal),
            _ => transmit_axis::<2, 0, 1>(pair, direction, normal),
        };
        if transmitted {
            return InterfaceOutcome::Transmitted;
        }
    }
    direction[axis] = -normal;
    InterfaceOutcome::Reflected
}

#[inline]
fn transmit_axis<const AXIS: usize, const FUSED: usize, const OTHER: usize>(
    pair: IndexRatio,
    direction: &mut [f64; 3],
    normal: f64,
) -> bool {
    // Preserve the Cartesian reduction order of the full three-component dot.
    let tangent = [direction[FUSED], direction[OTHER]];
    let Some(([fused, other], cos_t)) = pair.transmit(tangent, |[fused, other]| {
        fused.mul_add(fused, other * other)
    }) else {
        return false;
    };
    direction[FUSED] = fused;
    direction[OTHER] = other;
    direction[AXIS] = cos_t.copysign(normal);
    true
}

// ── Unit tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests;
