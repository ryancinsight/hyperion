use super::*;
use aequitas::systems::si::quantities::Dimensionless;

fn dim(value: f64) -> Dimensionless {
    Dimensionless::from_base(value)
}

fn pair(incident: f64, transmitted: f64) -> RefractivePair {
    RefractivePair {
        incident: dim(incident),
        transmitted: dim(transmitted),
    }
}

fn axes(value: [f64; 3]) -> [Dimensionless; 3] {
    value.map(dim)
}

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
fn axis_and_arbitrary_faces_share_the_sampled_outcome() {
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            let mut normal = [0.0; 3];
            normal[axis] = -sign;
            let mut direction = [0.0; 3];
            direction[axis] = 0.8 * sign;
            direction[(axis + 1) % 3] = 0.6;
            for (incident, transmitted) in [(1.0, 1.5), (1.7, 1.0), (1e300, 1e-300)] {
                for sample in [0, 1 << 63] {
                    let general_ray = direction;
                    let mut axis_ray = direction;
                    let mut general_rng = StepStream::new(sample, 7);
                    let mut axis_rng = StepStream::new(sample, 7);
                    let mut general_direction = axes(general_ray);
                    assert_eq!(
                        apply_fresnel(
                            &mut general_direction,
                            axes(normal),
                            pair(incident, transmitted),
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
                    let general_ray = general_direction.map(Dimensionless::into_base);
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
                    let pair = IndexRatio::new(n1, n2);
                    for draw in [0, 1 << 63, u64::MAX - 7] {
                        let mut actual_rng = StepStream::new(draw, 7);
                        let mut reference_rng = StepStream::new(draw, 7);
                        let mut actual = direction;
                        let mut tangent = direction;
                        tangent[axis] = 0.0;
                        let (expected, outcome) =
                            if reference_rng.next_unit() >= pair.reflectance(normal) {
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
    let r = fresnel_reflectance(pair(1.33, 1.5), dim(1.0)).into_base();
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
                fresnel_reflectance(pair(incident, transmitted), dim(1.0))
                    .into_base()
                    .to_bits(),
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
    let r = fresnel_reflectance(pair(1.0, 1.5), dim(0.0)).into_base();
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
    let r = fresnel_reflectance(pair(n1, n2), dim(cos_i)).into_base();
    assert!((r - 1.0).abs() < 1e-10, "TIR: expected R=1, got {r}");
}

/// Identical refractive indices → zero reflectance.
/// # Panics
/// - Panics if an internal precondition is violated.
///
#[test]
fn test_fresnel_identical_media() {
    let r = fresnel_reflectance(pair(1.4, 1.4), dim(0.5)).into_base();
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

    let refracted = refract_direction(axes(dir), axes(n_hat), pair(n1, n2))
        .expect("No TIR at 30°")
        .map(Dimensionless::into_base);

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
    let reflected = reflect_direction(axes(dir), axes(n_hat)).map(Dimensionless::into_base);

    // z-component should flip sign
    assert!((reflected[0] - dir[0]).abs() < 1e-10);
    assert!((reflected[1] - dir[1]).abs() < 1e-10);
    assert!((reflected[2] + dir[2]).abs() < 1e-10); // sign flipped
}

#[test]
fn named_indices_keep_the_sixty_degree_and_normal_results() {
    let cosine = dim(0.5);
    let into_glass = fresnel_reflectance(pair(1.0, 1.5), cosine).into_base();
    let into_air = fresnel_reflectance(pair(1.5, 1.0), cosine).into_base();
    assert!((into_glass - 0.089_186_712_802_212_81).abs() < 1e-15);
    assert_eq!(into_air.to_bits(), 1.0_f64.to_bits());

    let normal = fresnel_reflectance(pair(1.0, 1.5), dim(1.0)).into_base();
    let normal_swapped = fresnel_reflectance(pair(1.5, 1.0), dim(1.0)).into_base();
    assert_eq!(normal.to_bits(), normal_swapped.to_bits());
    let normal_formula = ((1.5_f64 - 1.0) / (1.5 + 1.0)).powi(2);
    assert!((normal - normal_formula).abs() <= 1e-15);

    let typed = fresnel_reflectance(pair(1.0, 1.5), cosine).into_base();
    let raw = fresnel_reflectance_raw(1.0, 1.5, 0.5);
    assert_eq!(typed.to_bits(), raw.to_bits());
}
