//! Cartesian voxel-face traversal.
use aequitas::systems::si::quantities::{Dimensionless, Length};
/// Compute the distance from `pos` (inside voxel `(i, j, k)`) to the nearest
/// voxel-face boundary along direction `dir`, using the slab method.
///
/// ## Algorithm
///
/// For each axis a ∈ {x, y, z}:
///   - Low corner: `a0 = idx_a × da`.
///   - If `dir[a] > 0`: exit face at `a0 + da`, `t_a` = `(a0 + da − pos[a]) / dir[a]`.
///   - If `dir[a] < 0`: exit face at `a0`,        `t_a` = `(a0 − pos[a]) / dir[a]`.
///   - If `dir[a] ≈ 0`: `t_a` = ∞.
///
/// The photon exits the voxel at `t_min = min(t_x, t_y, t_z)`. A shallow
/// direction can reach a nearby face first. Only exactly zero components
/// are parallel to the corresponding faces. Ties select x before y before z.
///
/// ## Returns
///
/// `(dist, axis, next)`:
/// - `dist` — distance to the nearest voxel boundary (≥ 0).
/// - `axis` — index of the crossed axis, from x (0) through z (2).
/// - `next` — `Some((ni, nj, nk))` of the adjacent voxel, or `None` if the
///   adjacent voxel is outside the grid bounds.
///
/// ## Reference
///
/// Wang L, Jacques SL, Zheng L (1995). MCML §2.3.
/// Kay M, Kajiya J (1986). "Rendering complex scenes with memory-coherent
/// ray tracing." SIGGRAPH '86, §3.
#[expect(
    clippy::cast_precision_loss,
    reason = "Face positions are real coordinates; a binary64 grid requires distinguishable adjacent faces."
)]
pub fn next_face(
    pos: [Length; 3],
    dir: [Dimensionless; 3],
    [i, j, k]: [usize; 3],
    spacing: [Length; 3],
    [nx, ny, nz]: [usize; 3],
) -> (Length, usize, Option<(usize, usize, usize)>) {
    let [dx, dy, dz] = spacing.map(Length::into_base);
    let pos = pos.map(Length::into_base);
    let dir = dir.map(Dimensionless::into_base);

    // Low corners of the current voxel
    let x0 = i as f64 * dx;
    let y0 = j as f64 * dy;
    let z0 = k as f64 * dz;

    // Parametric distance to exit face on each axis; also record traversal direction
    let (tx, x_pos) = if dir[0] > 0.0 {
        (((x0 + dx) - pos[0]) / dir[0], true)
    } else if dir[0] < 0.0 {
        ((x0 - pos[0]) / dir[0], false)
    } else {
        (f64::INFINITY, true)
    };

    let (ty, y_pos) = if dir[1] > 0.0 {
        (((y0 + dy) - pos[1]) / dir[1], true)
    } else if dir[1] < 0.0 {
        ((y0 - pos[1]) / dir[1], false)
    } else {
        (f64::INFINITY, true)
    };

    let (tz, z_pos) = if dir[2] > 0.0 {
        (((z0 + dz) - pos[2]) / dir[2], true)
    } else if dir[2] < 0.0 {
        ((z0 - pos[2]) / dir[2], false)
    } else {
        (f64::INFINITY, true)
    };

    // Identify the first (minimum) boundary crossing
    let (t_min, axis, going_positive) = if tx <= ty && tx <= tz {
        (tx, 0usize, x_pos)
    } else if ty <= tz {
        (ty, 1usize, y_pos)
    } else {
        (tz, 2usize, z_pos)
    };

    // Compute the next voxel index along the crossing axis
    let next = match axis {
        0 => {
            if going_positive {
                let ni = i + 1;
                if ni < nx {
                    Some((ni, j, k))
                } else {
                    None
                }
            } else {
                i.checked_sub(1).map(|ni| (ni, j, k))
            }
        }
        1 => {
            if going_positive {
                let nj = j + 1;
                if nj < ny {
                    Some((i, nj, k))
                } else {
                    None
                }
            } else {
                j.checked_sub(1).map(|nj| (i, nj, k))
            }
        }
        _ => {
            if going_positive {
                let nk = k + 1;
                if nk < nz {
                    Some((i, j, nk))
                } else {
                    None
                }
            } else {
                k.checked_sub(1).map(|nk| (i, j, nk))
            }
        }
    };

    (Length::from_base(t_min.max(0.0)), axis, next)
}
