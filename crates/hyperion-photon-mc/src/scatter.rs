//! Direction sampling and Henyey–Greenstein scattering.
use crate::photon::Photon;
use aequitas::systems::si::quantities::Dimensionless;
use rand::Rng;
use std::f64::consts::TAU as TWO_PI;

/// Normalize vector
#[must_use]
pub fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = v[2].mul_add(v[2], v[0].mul_add(v[0], v[1] * v[1])).sqrt();
    if len < 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Cross product
#[must_use]
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1].mul_add(b[2], -(a[2] * b[1])),
        a[2].mul_add(b[0], -(a[0] * b[2])),
        a[0].mul_add(b[1], -(a[1] * b[0])),
    ]
}

/// Get perpendicular vector
#[must_use]
pub fn get_perpendicular(v: [f64; 3]) -> [f64; 3] {
    let abs_x = v[0].abs();
    let abs_y = v[1].abs();
    let abs_z = v[2].abs();

    if abs_x < abs_y && abs_x < abs_z {
        normalize(cross(v, [1.0, 0.0, 0.0]))
    } else if abs_y < abs_z {
        normalize(cross(v, [0.0, 1.0, 0.0]))
    } else {
        normalize(cross(v, [0.0, 0.0, 1.0]))
    }
}

/// Sample isotropic direction
pub fn sample_isotropic_direction<R: Rng>(rng: &mut R) -> [f64; 3] {
    let theta = TWO_PI * rng.gen::<f64>();
    let z = 2.0f64.mul_add(rng.gen::<f64>(), -1.0);
    let r = (1.0 - z * z).sqrt();
    [r * theta.cos(), r * theta.sin(), z]
}

/// Scatter photon using Henyey-Greenstein phase function
#[expect(
    clippy::float_cmp,
    reason = "Only the exact HG endpoints are point masses."
)]
pub fn scatter_photon<R: Rng>(photon: &mut Photon, anisotropy: Dimensionless, rng: &mut R) {
    let g = anisotropy.into_base();
    // At either endpoint HG is a point mass. Avoid the singular inverse CDF.
    if g == 1.0 {
        return;
    }
    if g == -1.0 {
        photon.direction = photon.direction.map(|v| -v);
        return;
    }
    // Sample scattering angle using Henyey-Greenstein
    let cos_theta = if g.abs() < 1e-6 {
        // Isotropic scattering
        2.0f64.mul_add(rng.gen::<f64>(), -1.0)
    } else {
        let xi = rng.gen::<f64>();
        let temp = g.mul_add(-g, 1.0) / (2.0 * g).mul_add(xi, 1.0 - g);
        (g.mul_add(g, 1.0) - temp * temp) / (2.0 * g)
    };

    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    let phi = TWO_PI * rng.gen::<f64>();

    // Get perpendicular basis
    let old_dir = photon.direction.map(Dimensionless::into_base);
    let perp1 = get_perpendicular(old_dir);
    let perp2 = cross(old_dir, perp1);

    // New direction in local coordinates
    let new_dir = [
        (sin_theta * phi.cos()).mul_add(perp1[0], sin_theta * phi.sin() * perp2[0])
            + cos_theta * old_dir[0],
        (sin_theta * phi.cos()).mul_add(perp1[1], sin_theta * phi.sin() * perp2[1])
            + cos_theta * old_dir[1],
        (sin_theta * phi.cos()).mul_add(perp1[2], sin_theta * phi.sin() * perp2[2])
            + cos_theta * old_dir[2],
    ];

    photon.direction = normalize(new_dir).map(Dimensionless::from_base);
}
