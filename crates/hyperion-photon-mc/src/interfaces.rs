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

use rand::Rng;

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
/// Returns the power reflectance R ∈ [0, 1] for a photon travelling in a
/// medium with refractive index `n1` incident on an interface with a medium
/// with refractive index `n2`.
///
/// # Arguments
/// * `n1`        — Refractive index of the incident medium (positive and finite)
/// * `n2`        — Refractive index of the transmitted medium (positive and finite)
/// * `cos_theta_i` — cos θᵢ, where θᵢ is the angle of incidence measured from
///   the inward surface normal; must be in [0, 1]
///
/// # Returns
/// Power reflectance R ∈ [0, 1].  Returns 1.0 for total internal reflection.
#[must_use]
pub fn fresnel_reflectance(n1: f64, n2: f64, cos_theta_i: f64) -> f64 {
    RefractivePair::new(n1, n2).reflectance(cos_theta_i)
}

#[derive(Clone, Copy)]
struct RefractivePair {
    incident: f64,
    transmitted: f64,
    ratio: f64,
}

impl RefractivePair {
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
    fn samples_transmission<R: Rng>(self, cos_i: f64, rng: &mut R) -> bool {
        let reflectance = self.reflectance(cos_i);
        rng.gen::<f64>() >= reflectance
    }
}

#[inline]
fn polarization_power(incident: f64, transmitted: f64) -> f64 {
    ((incident - transmitted) / (incident + transmitted)).powi(2)
}

/// Reflect a photon direction about a surface normal.
///
/// The surface normal `n_hat` is assumed to point *into* the incident medium.
/// Returns the reflected direction (unit vector).
#[must_use]
pub fn reflect_direction(dir: [f64; 3], n_hat: [f64; 3]) -> [f64; 3] {
    reflected(dir, n_hat, dot(dir, n_hat))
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
pub fn refract_direction(dir: [f64; 3], n_hat: [f64; 3], n1: f64, n2: f64) -> Option<[f64; 3]> {
    let tangent = projected_tangent(dir, n_hat, dot(dir, n_hat));
    let (tangent, cos_t) = RefractivePair::new(n1, n2).transmit(tangent, squared_norm)?;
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
/// probability 1−R. Updates `direction` in-place.
///
/// # Arguments
/// * `direction` — Photon direction (modified in-place)
/// * `n_hat`     — Inward surface normal (pointing into incident medium)
/// * `n1`        — Refractive index of incident medium
/// * `n2`        — Refractive index of transmitted medium
/// * `rng`       — Random number generator
///
/// # Returns
/// [`InterfaceOutcome::Reflected`] or [`InterfaceOutcome::Transmitted`].
pub fn apply_fresnel<R: Rng>(
    direction: &mut [f64; 3],
    n_hat: [f64; 3],
    n1: f64,
    n2: f64,
    rng: &mut R,
) -> InterfaceOutcome {
    let projection = dot(*direction, n_hat);
    let pair = RefractivePair::new(n1, n2);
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
pub(crate) fn apply_axis_fresnel<R: Rng>(
    direction: &mut [f64; 3],
    axis: usize,
    n1: f64,
    n2: f64,
    rng: &mut R,
) -> InterfaceOutcome {
    let normal = direction[axis];
    let pair = RefractivePair::new(n1, n2);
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
    pair: RefractivePair,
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
mod tests {
    use super::*;

    #[test]
    fn axis_and_arbitrary_faces_share_the_sampled_outcome() {
        use rand::{rngs::mock::StepRng, RngCore};

        for axis in 0..3 {
            for sign in [-1.0, 1.0] {
                let mut normal = [0.0; 3];
                normal[axis] = -sign;
                let mut direction = [0.0; 3];
                direction[axis] = 0.8 * sign;
                direction[(axis + 1) % 3] = 0.6;
                for (incident, transmitted) in [(1.0, 1.5), (1.7, 1.0), (1e300, 1e-300)] {
                    for sample in [0, 1 << 63] {
                        let mut general_ray = direction;
                        let mut axis_ray = direction;
                        let mut general_rng = StepRng::new(sample, 7);
                        let mut axis_rng = StepRng::new(sample, 7);
                        assert_eq!(
                            apply_fresnel(
                                &mut general_ray,
                                normal,
                                incident,
                                transmitted,
                                &mut general_rng
                            ),
                            apply_axis_fresnel(
                                &mut axis_ray,
                                axis,
                                incident,
                                transmitted,
                                &mut axis_rng
                            ),
                        );
                        assert!(general_ray
                            .into_iter()
                            .zip(axis_ray)
                            .all(|(general, axial)| (general - axial).abs() <= f64::EPSILON));
                        assert_eq!(general_rng.next_u64(), sample + 7);
                        assert_eq!(axis_rng.next_u64(), sample + 7);
                    }
                }
            }
        }
    }

    #[test]
    fn cartesian_tangent_reduction_matches_the_full_projection_bits() {
        use rand::{rngs::mock::StepRng, RngCore};

        for axis in 0..3 {
            for sign in [-1.0, 1.0] {
                // Include an exact axis, a rounded unit normal with nonzero
                // tangents, and a ray near the critical angle for n1/n2=1.5.
                for [normal, tangent_a, tangent_b] in [
                    [1.0, -0.0, 0.0],
                    [1.0, f64::EPSILON, -f64::EPSILON],
                    [0.8, -0.36, 0.48],
                    [(5.0_f64 / 9.0).sqrt(), 0.4, -(8.0 / 15.0)],
                ] {
                    let mut direction = [0.0; 3];
                    direction[axis] = sign * normal;
                    direction[(axis + 1) % 3] = tangent_a;
                    direction[(axis + 2) % 3] = tangent_b;
                    for (n1, n2) in [(1.0, 1.5), (1.5, 1.0), (1e300, 1e-300), (1e-300, 1e300)] {
                        let pair = RefractivePair::new(n1, n2);
                        for draw in [0, 1 << 63, u64::MAX - 7] {
                            let mut actual_rng = StepRng::new(draw, 7);
                            let mut reference_rng = StepRng::new(draw, 7);
                            let mut actual = direction;
                            let mut tangent = direction;
                            tangent[axis] = 0.0;
                            let (expected, outcome) =
                                if reference_rng.gen::<f64>() >= pair.reflectance(normal) {
                                    pair.transmit(tangent, squared_norm)
                                } else {
                                    None
                                }
                                .map_or_else(
                                    || {
                                        let mut reflected = direction;
                                        reflected[axis] = -direction[axis];
                                        (reflected, InterfaceOutcome::Reflected)
                                    },
                                    |(mut transmitted, cos_t)| {
                                        transmitted[axis] = cos_t.copysign(direction[axis]);
                                        (transmitted, InterfaceOutcome::Transmitted)
                                    },
                                );
                            assert_eq!(
                                apply_axis_fresnel(&mut actual, axis, n1, n2, &mut actual_rng),
                                outcome
                            );
                            assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
                            assert_eq!(actual_rng.next_u64(), reference_rng.next_u64());
                        }
                    }
                }
            }
        }
    }

    /// Test Fresnel reflectance at normal incidence against the analytic formula:
    /// R₀ = [(n₁ − n₂)/(n₁ + n₂)]²
    /// # Panics
    /// - Panics if an internal precondition is violated.
    ///
    #[test]
    fn test_fresnel_normal_incidence() {
        // Water–glass: n₁=1.33, n₂=1.5 → R₀ = ((1.33-1.5)/(1.33+1.5))² ≈ 0.00359
        let r = fresnel_reflectance(1.33, 1.5, 1.0);
        let expected = ((1.33_f64 - 1.5_f64) / (1.33_f64 + 1.5_f64)).powi(2);
        assert!(
            (r - expected).abs() < 1e-10,
            "R₀ = {r:.6}, expected {expected:.6}"
        );
    }

    #[test]
    fn normal_incidence_matches_both_polarizations_at_index_extremes() {
        let indices = [f64::from_bits(1), 1.0, 1.0 + f64::EPSILON, 1.5, f64::MAX];
        for incident in indices {
            for transmitted in indices {
                let ratio = incident.min(transmitted) / incident.max(transmitted);
                let power = ((1.0 - ratio) / (1.0 + ratio)).powi(2);
                let expected = 0.5 * (power + power);
                assert_eq!(
                    fresnel_reflectance(incident, transmitted, 1.0).to_bits(),
                    expected.to_bits()
                );
            }
        }
    }

    /// At grazing incidence (cos θᵢ → 0) reflectance → 1 for any interface.
    /// # Panics
    /// - Panics if an internal precondition is violated.
    ///
    #[test]
    fn test_fresnel_grazing_incidence() {
        let r = fresnel_reflectance(1.0, 1.5, 0.0);
        assert!(
            (r - 1.0).abs() < 1e-6,
            "Grazing reflectance must be 1, got {r}"
        );
    }

    /// Total internal reflection: n₁ > n₂, sin θᵢ > n₂/n₁.
    /// # Panics
    /// - Panics if an internal precondition is violated.
    ///
    #[test]
    fn test_total_internal_reflection() {
        let n1 = 1.5;
        let n2 = 1.0;
        let critical_angle = f64::asin(n2 / n1); // ≈ 41.8°
                                                 // Incident angle = critical + 10° → TIR
        let theta_i = critical_angle + 0.174; // +10°
        let cos_i = theta_i.cos();
        let r = fresnel_reflectance(n1, n2, cos_i);
        assert!((r - 1.0).abs() < 1e-10, "TIR: expected R=1, got {r}");
    }

    /// Identical refractive indices → zero reflectance.
    /// # Panics
    /// - Panics if an internal precondition is violated.
    ///
    #[test]
    fn test_fresnel_identical_media() {
        let r = fresnel_reflectance(1.4, 1.4, 0.5);
        assert_eq!(r.to_bits(), 0.0_f64.to_bits(), "Same n → R must be 0");
    }

    /// Snell's law verification: refracted direction satisfies
    /// n₁ sin θᵢ = n₂ sin θₜ.
    /// # Panics
    /// - Panics if `No TIR at 30°`.
    ///
    #[test]
    fn test_snell_law_refraction() {
        let n1 = 1.0;
        let n2 = 1.4; // Air-to-dielectric normal-incidence test.

        // Incident direction at 30° from normal (into +z half-space)
        let theta_i = 30.0_f64.to_radians();
        let dir = [theta_i.sin(), 0.0, theta_i.cos()];
        let n_hat = [0.0, 0.0, -1.0]; // inward normal points back into the incident medium

        let refracted = refract_direction(dir, n_hat, n1, n2).expect("No TIR at 30°");

        // sin θₜ = (n₁/n₂) sin θᵢ
        let sin_theta_i = theta_i.sin();
        let sin_theta_t_expected = (n1 / n2) * sin_theta_i;

        // sin θₜ from the refracted direction's transverse component
        assert!(refracted[2] > 0.0);
        let sin_theta_t_actual = (refracted[0] * refracted[0] + refracted[1] * refracted[1]).sqrt();

        assert!(
            (sin_theta_t_actual - sin_theta_t_expected).abs() < 1e-10,
            "Snell's law violated: sin_t = {sin_theta_t_actual:.8}, expected {sin_theta_t_expected:.8}"
        );
    }

    /// Reflection: direction component along normal reverses.
    /// # Panics
    /// - Panics if an internal precondition is violated.
    ///
    #[test]
    fn test_reflect_direction() {
        let dir = [0.5_f64.sqrt(), 0.0, 0.5_f64.sqrt()]; // 45° to normal
        let n_hat = [0.0, 0.0, 1.0];
        let reflected = reflect_direction(dir, n_hat);

        // z-component should flip sign
        assert!((reflected[0] - dir[0]).abs() < 1e-10);
        assert!((reflected[1] - dir[1]).abs() < 1e-10);
        assert!((reflected[2] + dir[2]).abs() < 1e-10); // sign flipped
    }
}
