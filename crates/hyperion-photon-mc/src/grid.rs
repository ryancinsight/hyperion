//! Cartesian voxel-face traversal.
use aequitas::systems::si::quantities::{Dimensionless, Length};
#[expect(
    clippy::cast_precision_loss,
    reason = "Validated binary64 grids use at most 2^52 cells per axis."
)]
pub(crate) fn face_coordinate(index: usize, width: f64) -> f64 {
    index as f64 * width
}

/// Compute the distance from `pos` (inside voxel `(i, j, k)`) to the nearest
/// voxel-face boundary along direction `dir`, using the slab method.
///
/// ## Algorithm
///
/// For each axis a ∈ {x, y, z}:
///   - Low corner: `a0 = idx_a × da`.
///   - If `dir[a] > 0`: `t_a = ((idx_a + 1) × da − pos[a]) / dir[a]`.
///   - If `dir[a] < 0`: exit face at `a0`,        `t_a` = `(a0 − pos[a]) / dir[a]`.
///   - If `dir[a] = 0`: `t_a` = ∞.
///
/// The photon exits the voxel at `t_min = min(t_x, t_y, t_z)`. A shallow
/// direction can reach a nearby face first. Only exactly zero components
/// are parallel to the corresponding faces. Ties select x before y before z.
///
/// Supply finite positions inside the current voxel, finite unit directions,
/// valid cell indices, and positive finite spacings.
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
    clippy::must_use_candidate,
    reason = "Preserve the existing public warning contract."
)]
pub fn next_face(
    pos: [Length; 3],
    dir: [Dimensionless; 3],
    cell: [usize; 3],
    spacing: [Length; 3],
    shape: [usize; 3],
) -> (Length, usize, Option<(usize, usize, usize)>) {
    let hit = first_crossing(pos, dir, cell, spacing);
    let next = adjacent(cell, shape, hit.axis, dir[hit.axis].into_base() >= 0.0)
        .map(|[x, y, z]| (x, y, z));
    (hit.distance, hit.axis, next)
}

pub(crate) struct Crossing {
    pub(crate) distance: Length,
    pub(crate) coordinate: Length,
    pub(crate) axis: usize,
}

#[inline]
pub(crate) fn first_crossing(
    pos: [Length; 3],
    dir: [Dimensionless; 3],
    cell: [usize; 3],
    spacing: [Length; 3],
) -> Crossing {
    let candidates = std::array::from_fn(|axis| {
        let component = dir[axis].into_base();
        let plane = cell[axis].saturating_add(usize::from(component > 0.0));
        let coordinate = face_coordinate(plane, spacing[axis].into_base());
        let distance = if component == 0.0 {
            f64::INFINITY
        } else {
            (coordinate - pos[axis].into_base()) / component
        };
        (distance, coordinate)
    });
    let [(tx, x), (ty, y), (tz, z)] = candidates;
    let (distance, coordinate, axis) = if tx <= ty && tx <= tz {
        (tx, x, 0)
    } else if ty <= tz {
        (ty, y, 1)
    } else {
        (tz, z, 2)
    };
    Crossing {
        distance: Length::from_base(distance.max(0.0)),
        coordinate: Length::from_base(coordinate),
        axis,
    }
}

#[inline]
pub(crate) fn adjacent(
    mut cell: [usize; 3],
    shape: [usize; 3],
    axis: usize,
    positive: bool,
) -> Option<[usize; 3]> {
    cell[axis] = if positive {
        cell[axis]
            .checked_add(1)
            .filter(|&index| index < shape[axis])?
    } else {
        cell[axis].checked_sub(1)?
    };
    Some(cell)
}
