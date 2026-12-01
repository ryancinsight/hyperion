//! Optical packet state.
use aequitas::systems::si::quantities::{Dimensionless, Length};
/// Optical packet with Aequitas position, direction cosines and relative weight.
/// A reciprocal-length coefficient cannot be passed as a coordinate.
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::{Dimensionless, ReciprocalLength};
/// use hyperion_photon_mc::photon::Photon;
/// let _ = Photon {
///     position: [ReciprocalLength::from_base(1.0); 3],
///     direction: [Dimensionless::from_base(1.0); 3],
///     weight: Dimensionless::from_base(1.0),
/// };
/// ```
#[derive(Clone, Debug)]
pub struct Photon {
    /// Physical position measured from the grid origin.
    pub position: [Length; 3],
    /// Unit direction cosines, in grid axis order.
    pub direction: [Dimensionless; 3],
    /// Surviving fraction of the source packet weight.
    pub weight: Dimensionless,
}

impl Photon {
    pub(crate) fn advance(&mut self, length: Length) {
        for (position, direction) in self.position.iter_mut().zip(self.direction) {
            *position += direction * length;
        }
    }
}
