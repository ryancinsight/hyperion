//! Cartesian voxel-face traversal.
use aequitas::systems::si::quantities::{Dimensionless, Length};
use gaia_cartesian::{adjacent, first_crossing, AxisSpacing, WorldPosition};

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
    cell: [usize; 3],
    spacing: [Length; 3],
    shape: [usize; 3],
) -> (Length, usize, Option<(usize, usize, usize)>) {
    let direction = dir.map(Dimensionless::into_base);
    let hit = first_crossing(
        pos.map(WorldPosition::from_length),
        direction,
        cell,
        spacing.map(AxisSpacing::from_length),
    );
    let next =
        adjacent(cell, shape, hit.axis, direction[hit.axis] >= 0.0).map(|[x, y, z]| (x, y, z));
    (hit.distance, hit.axis, next)
}
