//! Cross-check the public absorption law against decadic transmission.

use hyperion::TransportError;
use hyperion::coefficient::{DEOXYHEMOGLOBIN, OXYHEMOGLOBIN, hemoglobin_absorption};

#[test]
fn decadic_transmission_matches_natural_absorption() {
    use aequitas::systems::si::units::PerMeter;

    // A 1 cm path through 1 mM tetramer gives decadic absorbance 0.816.
    let k = OXYHEMOGLOBIN
        .absorption_at_one_molar(800.0_f64)
        .expect("in range")
        .in_unit::<PerMeter>();
    let transmission = (-k * 0.001 * 0.01).exp();
    assert!((transmission - 10.0_f64.powf(-0.816)).abs() < 1e-14);

    // 760.5 nm is one quarter of the way from 760 to 762 nm.
    let mixed = hemoglobin_absorption(760.5_f64, 0.0014, 0.0006)
        .expect("valid mixture")
        .in_unit::<PerMeter>();
    let absorbance = 589.0 * 0.0014 + 1_538.5 * 0.0006;
    assert!(((-mixed * 0.01).exp() - 10.0_f64.powf(-absorbance)).abs() < 1e-14);
}

#[test]
fn natural_absorption_rejects_invalid_wavelengths() {
    for nm in [449.0, 1001.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            DEOXYHEMOGLOBIN.absorption_at_one_molar(nm),
            Err(TransportError::WavelengthOutOfRange { .. })
        ));
    }
}
