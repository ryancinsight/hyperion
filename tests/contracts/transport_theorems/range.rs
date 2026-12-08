//! Failure contracts at degenerate and overflowing transport boundaries.

use crate::support::{anisotropy, coefficient};
use hyperion::{
    TransportError, TransportLaw,
    coefficient::{
        Absorption, EffectiveAttenuation, InteractionCoefficient, LinearAttenuation,
        OpticalCoefficients, ReducedScattering, Scattering,
    },
    transport::{DiffusionCoefficients, reduced_scattering},
};

#[test]
fn degenerate_and_overflowing_laws_report_the_exact_failure() {
    let zero_absorption = coefficient::<f64, Absorption>(0.0);
    let zero_reduced =
        hyperion::coefficient::InteractionCoefficient::<
            f64,
            hyperion::coefficient::ReducedScattering,
        >::new(aequitas::systems::si::quantities::ReciprocalLength::from_base(0.0))
        .expect("zero reduced scattering is physically valid");
    assert_eq!(
        DiffusionCoefficients::new(zero_absorption, zero_reduced),
        Err(TransportError::DegenerateTransport)
    );

    let largest = InteractionCoefficient::<f64, Scattering>::new(
        aequitas::systems::si::quantities::ReciprocalLength::from_base(f64::MAX),
    )
    .expect("the largest finite coefficient passes the input boundary");
    let largest_absorption = InteractionCoefficient::<f64, Absorption>::new(
        aequitas::systems::si::quantities::ReciprocalLength::from_base(f64::MAX),
    )
    .expect("the largest finite coefficient passes the input boundary");
    let total_error = OpticalCoefficients::new(largest_absorption, largest)
        .expect_err("summing two largest finite coefficients must overflow");
    match total_error {
        TransportError::DerivedNonFinite { law, value } => {
            assert_eq!(law, TransportLaw::TotalAttenuation);
            assert!(value.is_infinite() && value.is_sign_positive());
        }
        other => panic!("expected total-attenuation overflow, got {other:?}"),
    }

    let largest_absorption = InteractionCoefficient::<f64, Absorption>::new(
        aequitas::systems::si::quantities::ReciprocalLength::from_base(f64::MAX),
    )
    .expect("the largest finite coefficient passes the input boundary");
    let largest_reduced = InteractionCoefficient::<f64, ReducedScattering>::new(
        aequitas::systems::si::quantities::ReciprocalLength::from_base(f64::MAX),
    )
    .expect("the largest finite coefficient passes the input boundary");
    let transport_error = DiffusionCoefficients::new(largest_absorption, largest_reduced)
        .expect_err("summing two largest finite coefficients must overflow");
    match transport_error {
        TransportError::DerivedNonFinite { law, value } => {
            assert_eq!(law, TransportLaw::TransportCoefficient);
            assert!(value.is_infinite() && value.is_sign_positive());
        }
        other => panic!("expected transport-coefficient overflow, got {other:?}"),
    }

    let error = reduced_scattering(largest, anisotropy::<f64>(-1.0))
        .expect_err("doubling the largest finite coefficient must overflow");
    match error {
        TransportError::DerivedNonFinite { law, value } => {
            assert_eq!(law, TransportLaw::ReducedScattering);
            assert!(value.is_infinite() && value.is_sign_positive());
        }
        other => panic!("expected reduced-scattering overflow, got {other:?}"),
    }

    let no_half_value = coefficient::<f64, LinearAttenuation>(0.0)
        .half_value_layer()
        .expect("zero attenuation is a defined boundary case");
    assert_eq!(no_half_value, None);
    let no_penetration = coefficient::<f64, EffectiveAttenuation>(0.0)
        .penetration_depth()
        .expect("zero attenuation is a defined boundary case");
    assert_eq!(no_penetration, None);
}
