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
pub fn next_face(
    pos: [Length; 3],
    dir: [Dimensionless; 3],
    mut cell: [usize; 3],
    spacing: [Length; 3],
    shape: [usize; 3],
) -> (Length, usize, Option<(usize, usize, usize)>) {
    let spacing = spacing.map(Length::into_base);
    let pos = pos.map(Length::into_base);
    let dir = dir.map(Dimensionless::into_base);

    let distances = std::array::from_fn(|axis| {
        let component = dir[axis];
        if component == 0.0 {
            return f64::INFINITY;
        }
        let plane = cell[axis].saturating_add(usize::from(component > 0.0));
        (face_coordinate(plane, spacing[axis]) - pos[axis]) / component
    });
    let [tx, ty, tz] = distances;
    let axis = if tx <= ty && tx <= tz {
        0
    } else if ty <= tz {
        1
    } else {
        2
    };
    let next = if dir[axis] >= 0.0 {
        cell[axis]
            .checked_add(1)
            .filter(|&index| index < shape[axis])
    } else {
        cell[axis].checked_sub(1)
    };
    (
        Length::from_base(distances[axis].max(0.0)),
        axis,
        next.map(|index| {
            cell[axis] = index;
            let [x, y, z] = cell;
            (x, y, z)
        }),
    )
}
