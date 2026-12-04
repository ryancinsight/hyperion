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
    #[inline]
    pub(crate) fn has_finite_position(&self) -> bool {
        self.position
            .iter()
            .all(|point| point.into_base().is_finite())
    }

    #[inline]
    pub(crate) fn advance_checked(
        &mut self,
        length: Length,
        face: Option<(usize, Length)>,
    ) -> bool {
        if !length.into_base().is_finite() {
            return false;
        }
        for (position, direction) in self.position.iter_mut().zip(self.direction) {
            *position += direction * length;
        }
        if let Some((axis, coordinate)) = face {
            self.position[axis] = coordinate;
        }
        self.has_finite_position()
    }
}

#[cfg(test)]
mod tests {
    use super::Photon;
    use aequitas::systems::si::quantities::{Dimensionless, Length};

    #[test]
    fn checked_advance_validates_the_snapped_position() {
        let start = Photon {
            position: [f64::MAX / 2.0, 0.0, 0.0].map(Length::from_base),
            direction: [1.0, 0.0, 0.0].map(Dimensionless::from_base),
            weight: Dimensionless::from_base(1.0),
        };
        let length = Length::from_base(f64::MAX);

        let mut collision = start.clone();
        assert!(!collision.advance_checked(length, None));

        let mut crossing = start.clone();
        assert!(crossing.advance_checked(length, Some((0, length))));
        assert_eq!(crossing.position[0], length);

        let mut bad_snap = start.clone();
        assert!(!bad_snap.advance_checked(length, Some((1, length))));

        let mut invalid_length = start.clone();
        assert!(
            !invalid_length.advance_checked(Length::from_base(f64::INFINITY), Some((0, length)))
        );
        assert_eq!(invalid_length.position, start.position);
    }
}
