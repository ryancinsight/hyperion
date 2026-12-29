//! Direction sampling and Henyey–Greenstein scattering.
use crate::photon::Photon;
use crate::UniformStream;
use aequitas::systems::si::quantities::Dimensionless;
use eunomia::RealField;

/// Normalize a direction.
///
/// Inputs shorter than `1e-12` become `+z`. Components are dimensionless
/// direction cosines, matching [`Photon::direction`].
#[must_use]
pub fn normalize(v: [Dimensionless; 3]) -> [Dimensionless; 3] {
    normalize_raw(v.map(Dimensionless::into_base)).map(Dimensionless::from_base)
}

fn normalize_raw(v: [f64; 3]) -> [f64; 3] {
    let len = v[2].mul_add(v[2], v[0].mul_add(v[0], v[1] * v[1])).sqrt();
    if len < 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Cross product of two directions.
#[must_use]
pub fn cross(a: [Dimensionless; 3], b: [Dimensionless; 3]) -> [Dimensionless; 3] {
    cross_raw(
        a.map(Dimensionless::into_base),
        b.map(Dimensionless::into_base),
    )
    .map(Dimensionless::from_base)
}

fn cross_raw(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1].mul_add(b[2], -(a[2] * b[1])),
        a[2].mul_add(b[0], -(a[0] * b[2])),
        a[0].mul_add(b[1], -(a[1] * b[0])),
    ]
}

/// A unit vector perpendicular to `v`.
#[must_use]
pub fn get_perpendicular(v: [Dimensionless; 3]) -> [Dimensionless; 3] {
    get_perpendicular_raw(v.map(Dimensionless::into_base)).map(Dimensionless::from_base)
}

fn get_perpendicular_raw(v: [f64; 3]) -> [f64; 3] {
    let abs_x = v[0].abs();
    let abs_y = v[1].abs();
    let abs_z = v[2].abs();

    if abs_x < abs_y && abs_x < abs_z {
        perpendicular_to_axis::<0, 1, 2>(v)
    } else if abs_y < abs_z {
        perpendicular_to_axis::<1, 2, 0>(v)
    } else {
        perpendicular_to_axis::<2, 0, 1>(v)
    }
}

// A, B, C are cyclic axis indices. Products by 1.0 are exact. Keep the
// signed-zero terms so axis-aligned inputs follow the general cross product.
#[inline]
fn perpendicular_to_axis<const A: usize, const B: usize, const C: usize>(v: [f64; 3]) -> [f64; 3] {
    let axis_zero = v[A] * 0.0;
    let mut perpendicular = [0.0; 3];
    perpendicular[A] = v[B].mul_add(0.0, -(v[C] * 0.0));
    perpendicular[B] = v[C] - axis_zero;
    perpendicular[C] = axis_zero - v[B];
    normalize_raw(perpendicular)
}

/// Sample an isotropic direction.
///
/// The azimuth uses [`RealField::TAU`].
#[must_use]
pub fn sample_isotropic_direction<R: UniformStream>(rng: &mut R) -> [Dimensionless; 3] {
    sample_isotropic_direction_raw(rng).map(Dimensionless::from_base)
}

fn sample_isotropic_direction_raw<R: UniformStream>(rng: &mut R) -> [f64; 3] {
    let theta = <f64 as RealField>::TAU * rng.next_unit();
    let z = 2.0f64.mul_add(rng.next_unit(), -1.0);
    let r = (1.0 - z * z).sqrt();
    [r * theta.cos(), r * theta.sin(), z]
}

/// Scatter photon using Henyey-Greenstein phase function
#[expect(
    clippy::float_cmp,
    reason = "Only the exact HG endpoints are point masses."
)]
pub fn scatter_photon<R: UniformStream>(
    photon: &mut Photon,
    anisotropy: Dimensionless,
    rng: &mut R,
) {
    let g = anisotropy.into_base();
    // At either endpoint HG is a point mass. Avoid the singular inverse CDF.
    if g == 1.0 {
        return;
    }
    if g == -1.0 {
        photon.direction = photon.direction.map(|v| -v);
        return;
    }
    let cos_theta = if g.abs() < 1e-6 {
        let isotropic = 2.0f64.mul_add(rng.next_unit(), -1.0);
        if g == 0.0 {
            isotropic
        } else {
            near_isotropic_cosine(isotropic, g)
        }
    } else {
        let xi = rng.next_unit();
        let temp = g.mul_add(-g, 1.0) / (2.0 * g).mul_add(xi, 1.0 - g);
        (g.mul_add(g, 1.0) - temp * temp) / (2.0 * g)
    };

    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    let phi = <f64 as RealField>::TAU * rng.next_unit();

    // Get perpendicular basis
    let old_dir = photon.direction.map(Dimensionless::into_base);
    let perp1 = get_perpendicular_raw(old_dir);
    let perp2 = cross_raw(old_dir, perp1);

    // Rotate the same sampled azimuth into all three components.
    let azimuth = [sin_theta * phi.cos(), sin_theta * phi.sin()];
    let new_dir = std::array::from_fn(|axis| {
        azimuth[0].mul_add(perp1[axis], azimuth[1] * perp2[axis]) + cos_theta * old_dir[axis]
    });

    photon.direction = normalize_raw(new_dir).map(Dimensionless::from_base);
}

// Cancel g algebraically near zero. With a = 2ξ−1 the denominator is (1+ga)².
// Keep this uncommon branch out of the packet integration loop.
#[cold]
#[inline(never)]
fn near_isotropic_cosine(a: f64, g: f64) -> f64 {
    let g2 = g * g;
    let a2 = a * a;
    let numerator = a + 0.5 * g * (3.0 + a2) + g2 * a + 0.5 * g * g2 * (a2 - 1.0);
    numerator / g.mul_add(a, 1.0).powi(2)
}

#[cfg(test)]
mod tests {
    use super::{cross, get_perpendicular, normalize};
    use aequitas::systems::si::quantities::Dimensionless;

    fn dim(value: [f64; 3]) -> [Dimensionless; 3] {
        value.map(Dimensionless::from_base)
    }

    #[test]
    fn perpendicular_matches_general_cross_product_bits() {
        let samples = [
            -f64::MAX,
            -1.0,
            -0.25,
            -f64::MIN_POSITIVE,
            -0.0,
            0.0,
            f64::from_bits(1),
            0.25,
            1.0,
            f64::MAX,
        ];
        for x in samples {
            for y in samples {
                for z in samples {
                    let v = [x, y, z];
                    let axis = if x.abs() < y.abs() && x.abs() < z.abs() {
                        [1.0, 0.0, 0.0]
                    } else if y.abs() < z.abs() {
                        [0.0, 1.0, 0.0]
                    } else {
                        [0.0, 0.0, 1.0]
                    };
                    assert_eq!(
                        get_perpendicular(dim(v))
                            .map(Dimensionless::into_base)
                            .map(f64::to_bits),
                        normalize(cross(dim(v), dim(axis)))
                            .map(Dimensionless::into_base)
                            .map(f64::to_bits),
                        "{v:?}"
                    );
                }
            }
        }
    }
}
