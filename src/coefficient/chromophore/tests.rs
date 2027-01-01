//! Differential check against the independent Prahl/OMLC source table.
//!
//! The source table is available at
//! <https://omlc.org/spectra/hemoglobin/summary.html> (retrieved 2026-08-20).
//! Its preformatted `lambda`/`Hb02`/`Hb` columns report molar extinction per
//! hemoglobin molecule using 64,500 g/mol. The fixture below is independently
//! transcribed from those source rows rather than derived from the production
//! slices; the provider knots therefore must not carry a second factor of four.

extern crate std;

use super::{DEOXYHEMOGLOBIN, HemoglobinConcentrations, OXYHEMOGLOBIN, hemoglobin_absorption};
use crate::TransportError;
use aequitas::systems::si::{
    quantities::{Length, MolarConcentration, ReciprocalLength},
    units::{MolePerLiter, Nanometer, PerCentimeter, PerMeter},
};
use eunomia::{F32, F64, RealField, UnitScalar};

fn nanometres<T: RealField + UnitScalar>(value: T) -> Length<T> {
    Length::from_unit::<Nanometer>(value)
}

fn moles_per_litre<T: RealField + UnitScalar>(value: T) -> MolarConcentration<T> {
    MolarConcentration::from_unit::<MolePerLiter>(value)
}

fn concentrations<T: RealField + UnitScalar>(oxy: T, deoxy: T) -> HemoglobinConcentrations<T> {
    HemoglobinConcentrations {
        oxy: moles_per_litre(oxy),
        deoxy: moles_per_litre(deoxy),
    }
}

/// Nanometre scalar the bracket uses for `length`.
///
/// A length equal to a tabulated knot denotes that knot, even when
/// `in_unit::<Nanometer>` is one ulp away from the integer. Every other
/// length denotes the scalar `in_unit` returns, which is the historical
/// interpolation input when the round trip preserves `wavelength`.
fn denoted_nanometres<T: RealField + UnitScalar>(wavelength: T, lower: T, upper: T) -> T {
    let length = nanometres(wavelength);
    if length == nanometres(lower) {
        lower
    } else if length == nanometres(upper) {
        upper
    } else {
        length.in_unit::<Nanometer>()
    }
}

#[test]
fn shared_wavelength_grid_preserves_every_interval() {
    fn check<T: RealField + UnitScalar>() {
        for pair in PRAHL_OMLC_SOURCE_SAMPLES
            .windows(2)
            .filter(|pair| pair[1].0 <= 650)
        {
            let (left, low_oxy, low_deoxy) = pair[0];
            let (right, high_oxy, high_deoxy) = pair[1];
            let lower = T::from_f64(f64::from(left));
            let upper = T::from_f64(f64::from(right));
            for sample in [0.0, 0.125, 0.5, 0.875, 1.0] {
                let wavelength = T::from_f64(f64::from(left) + f64::from(right - left) * sample);
                let denoted = denoted_nanometres(wavelength, lower, upper);
                let expected = |lo, hi| {
                    if denoted == lower {
                        T::from_f64(lo)
                    } else if denoted == upper {
                        T::from_f64(hi)
                    } else {
                        let lo = T::from_f64(lo);
                        let fraction = (denoted - lower) / (upper - lower);
                        lo + fraction * (T::from_f64(hi) - lo)
                    }
                };
                let oxy = expected(low_oxy, high_oxy);
                let deoxy = expected(low_deoxy, high_deoxy);
                let length = nanometres(wavelength);
                assert_eq!(OXYHEMOGLOBIN.molar_extinction(length), Ok(oxy));
                assert_eq!(DEOXYHEMOGLOBIN.molar_extinction(length), Ok(deoxy));

                let [oxy_molar, deoxy_molar] = [1e-4, 2e-4]
                    .map(|value| moles_per_litre(T::from_f64(value)).in_unit::<MolePerLiter>());
                let expected = T::LN_10 * (oxy * oxy_molar + deoxy * deoxy_molar);
                let expected = ReciprocalLength::from_unit::<PerCentimeter>(expected);
                assert_eq!(
                    hemoglobin_absorption(
                        length,
                        concentrations(T::from_f64(1e-4), T::from_f64(2e-4)),
                    )
                    .expect("fixture is finite and in range")
                    .into_quantity(),
                    expected
                );
            }
        }
    }

    check::<f32>();
    check::<f64>();
    check::<F32>();
    check::<F64>();
}

/// (wavelength nm, `HbO2` epsilon, Hb epsilon) from independently reread OMLC rows.
const PRAHL_OMLC_SOURCE_SAMPLES: &[(u16, f64, f64)] = &[
    (450, 62_816.0, 103_292.0),
    (474, 30_113.6, 15_048.4),
    (500, 20_932.8, 20_862.0),
    (524, 29_269.2, 34_397.6),
    (532, 43_876.0, 40_584.0),
    (550, 43_016.0, 53_412.0),
    (574, 53_308.0, 41_716.0),
    (600, 3_200.0, 14_677.2),
    (624, 774.0, 5_906.8),
    (650, 368.0, 3_750.12),
    (674, 285.6, 2_627.64),
    (700, 290.0, 1_794.28),
    (724, 364.0, 1_244.44),
    (750, 518.0, 1_405.24),
    (774, 677.2, 1_213.0),
    (800, 816.0, 761.72),
    (824, 944.8, 693.48),
    (850, 1_058.0, 691.32),
    (874, 1_137.6, 714.08),
    (900, 1_198.0, 761.84),
    (924, 1_227.2, 776.64),
    (950, 1_204.0, 602.24),
    (974, 1_150.8, 402.28),
    (1000, 1_024.0, 206.784),
];

#[test]
// Exact equality is the property under test: a sample hit must return the
// stored value unchanged, with no arithmetic applied. A tolerance here would
// let a transcription error through, which is the only thing this guards.
#[expect(clippy::float_cmp, reason = "source knots must be bit-exact")]
fn every_tabulated_wavelength_matches_the_prahl_omlc_source() {
    for &(wavelength, oxy, deoxy) in PRAHL_OMLC_SOURCE_SAMPLES {
        let length = nanometres(f64::from(wavelength));
        let got_oxy = OXYHEMOGLOBIN
            .molar_extinction(length)
            .expect("tabulated wavelength is in range");
        let got_deoxy = DEOXYHEMOGLOBIN
            .molar_extinction(length)
            .expect("tabulated wavelength is in range");
        // Exact: a sample hit returns the stored value, it is not interpolated.
        assert_eq!(got_oxy, oxy, "HbO2 at {wavelength} nm");
        assert_eq!(got_deoxy, deoxy, "Hb at {wavelength} nm");
    }
}

#[test]
fn interpolation_is_linear_between_neighbouring_samples() {
    // Midpoint of the 812-814 nm interval on the 2 nm NIR grid (812 -> 872.0, 814 -> 880.0).
    let midpoint = 813.0_f64;
    let got = OXYHEMOGLOBIN
        .molar_extinction(nanometres(midpoint))
        .expect("inside the table");
    let expected = f64::midpoint(872.0, 880.0);
    assert!(
        (got - expected).abs() < 1e-9,
        "expected {expected}, got {got}"
    );
}

#[test]
fn nir_2nm_grid_captures_760nm_deoxy_peak_and_fractional_samples() {
    let check = |nm: f64, expected_oxy: f64, expected_deoxy: f64| {
        let got_oxy = OXYHEMOGLOBIN
            .molar_extinction(nanometres(nm))
            .expect("inside NIR 2 nm table");
        let got_deoxy = DEOXYHEMOGLOBIN
            .molar_extinction(nanometres(nm))
            .expect("inside NIR 2 nm table");
        assert!(
            (got_oxy - expected_oxy).abs() < 1e-9,
            "HbO2 at {nm} nm: expected {expected_oxy}, got {got_oxy}"
        );
        assert!(
            (got_deoxy - expected_deoxy).abs() < 1e-9,
            "Hb at {nm} nm: expected {expected_deoxy}, got {got_deoxy}"
        );
    };
    check(760.0, 586.0, 1_548.52);
    check(760.5, 589.0, 1_538.5);
    check(980.0, 1_128.0, 359.656);
}

#[test]
fn interpolation_is_monomorphized_for_f32_and_f64() {
    let f32_value = OXYHEMOGLOBIN
        .molar_extinction(nanometres(812.0_f32))
        .expect("f32 query is inside the table");
    let f64_value = OXYHEMOGLOBIN
        .molar_extinction(nanometres(812.0_f64))
        .expect("f64 query is inside the table");

    assert!(f32_value.is_finite());
    assert!(f64_value.is_finite());
    assert!((f64::from(f32_value) - f64_value).abs() < 0.01);
}

#[test]
fn negative_concentration_is_rejected_at_the_coefficient_boundary() {
    // Validate each concentration before combining it; a positive counterpart
    // must not mask an invalid negative input.
    let result = hemoglobin_absorption(nanometres(800.0), concentrations(-1.0e-3, 1.0e-3));
    assert!(matches!(
        result,
        Err(TransportError::InvalidValue {
            field: crate::ValueKind::ChromophoreConcentration,
            constraint: crate::ValueConstraint::FiniteNonNegative,
            ..
        })
    ));
}

#[test]
fn sub_nanometre_queries_are_not_quantised() {
    // The retired implementation rounded the query to whole nanometres before
    // interpolating, so these two would have returned the same value.
    let low = DEOXYHEMOGLOBIN
        .molar_extinction(nanometres(600.2))
        .expect("inside the table");
    let high = DEOXYHEMOGLOBIN
        .molar_extinction(nanometres(600.8))
        .expect("inside the table");
    assert!(
        low > high,
        "Hb falls steeply past 600 nm; {low} should exceed {high}"
    );
}

#[test]
fn wavelengths_outside_the_measured_range_are_rejected() {
    let (minimum, maximum) = OXYHEMOGLOBIN.wavelength_bounds::<f64>();
    assert_eq!(minimum, nanometres(450.0));
    assert_eq!(maximum, nanometres(1000.0));
    let below = nanometres(400.0);
    let rejected = OXYHEMOGLOBIN
        .molar_extinction(below)
        .expect_err("400 nm is below the table");
    assert_eq!(
        rejected,
        TransportError::WavelengthOutOfRange {
            value: below,
            minimum,
            maximum,
        }
    );
    let displayed = std::string::ToString::to_string(&rejected);
    assert!(displayed.contains("nm"), "{displayed}");
    let above = OXYHEMOGLOBIN.molar_extinction(nanometres(1100.0));
    assert!(matches!(
        above,
        Err(TransportError::WavelengthOutOfRange { .. })
    ));
}

#[test]
fn absorption_follows_beer_lambert_at_an_isosbestic_point() {
    // Near 800 nm the two curves nearly cross, so an even oxy/deoxy split
    // should land between the pure-oxy and pure-deoxy coefficients.
    let concentration = 1.0e-3_f64;
    let mixed = hemoglobin_absorption(
        nanometres(800.0),
        concentrations(concentration / 2.0, concentration / 2.0),
    )
    .expect("valid inputs");
    let oxy_only = hemoglobin_absorption(nanometres(800.0), concentrations(concentration, 0.0))
        .expect("valid inputs");
    let deoxy_only = hemoglobin_absorption(nanometres(800.0), concentrations(0.0, concentration))
        .expect("valid inputs");

    let mixed_value = mixed.in_unit::<aequitas::systems::si::units::PerMeter>();
    let oxy_value = oxy_only.in_unit::<aequitas::systems::si::units::PerMeter>();
    let deoxy_value = deoxy_only.in_unit::<aequitas::systems::si::units::PerMeter>();

    let (lower, upper) = if oxy_value <= deoxy_value {
        (oxy_value, deoxy_value)
    } else {
        (deoxy_value, oxy_value)
    };
    assert!(
        mixed_value >= lower && mixed_value <= upper,
        "mixed {mixed_value} outside [{lower}, {upper}]"
    );
}

/// Rounding steps on the longest chain from an input to the result in `T`.
///
/// For positive operands the relative error of a sum is that of its worse
/// branch plus one rounding, and the relative errors of the factors of a
/// product add, plus one rounding. A product term converts its extinction and
/// its concentration and multiplies (3); the sum adds one (4); the product
/// with the converted ln 10 adds that conversion and the multiplication (6);
/// the per-metre scaling by 100, exact in every format, adds one multiplication
/// (7).
const T_CHAIN_ROUNDINGS: f64 = 7.0;
/// Rounding of one extinction conversion; it drops out of the chain when both
/// extinctions convert exactly to `T`, as at 532 nm in `f32`.
const EXTINCTION_CONVERSION_ROUNDINGS: f64 = 1.0;
/// Rounding steps of the `f64` reference on the longest chain: a product (1)
/// and the sum (2), the ln 10 product (3) and the per-metre scaling (4); its
/// inputs are the exact `f64` values the `T` path converts.
const REFERENCE_CHAIN_ROUNDINGS: f64 = 4.0;
/// Unit roundoff `u` is half the machine epsilon (round to nearest).
const UNIT_ROUNDOFF_PER_EPSILON: f64 = 0.5;

/// Bound on `|prod(1 + d_i) - 1|` for `n` roundings with `|d_i| <= u`.
///
/// `(1 + u)^n <= exp(n u) <= 1 / (1 - n u)` for `n u < 1`, and
/// `(1 - u)^n >= 1 - n u`, so the product lies within `n u / (1 - n u)` of 1.
fn rounding_growth(roundings: f64, unit_roundoff: f64) -> f64 {
    roundings * unit_roundoff / (1.0 - roundings * unit_roundoff)
}

/// Compares `hemoglobin_absorption` with the `f64` evaluation of
/// `mu_a [m^-1] = ln(10) * (eps_HbO2 c_HbO2 + eps_Hb c_Hb) * 100`, in the
/// operation order of the implementation (`(ln 10 * sum) * 100`).
///
/// A `T` with the precision of `f64` performs the same IEEE operations on the
/// same operands, so the results are bit-identical and any other association
/// of the 100 factor fails. Otherwise, with `|theta_T| <= growth(n_T, u_T)` and
/// `|theta_ref| <= growth(4, u_f64)` the two results are `x (1 + theta)`, and
/// their relative difference is at most
/// `(growth_T + growth_ref) / (1 - growth_ref)`, where `n_T` is 7, or 6 when
/// both extinctions are exact in `T`.
fn assert_absorption_scales_by_ln10_and_centimetres<T: RealField + UnitScalar>() {
    let (wavelength, oxy_extinction, deoxy_extinction) = PRAHL_OMLC_SOURCE_SAMPLES[4];
    let (oxy_molar, deoxy_molar) = (1.0e-4_f64, 2.0e-4_f64);
    let got = hemoglobin_absorption(
        nanometres(T::from_f64(f64::from(wavelength))),
        concentrations(T::from_f64(oxy_molar), T::from_f64(deoxy_molar)),
    )
    .expect("tabulated wavelength and finite concentrations")
    .quantity()
    .into_base()
    .to_f64();
    // mu_a [m^-1] = ln(10) * (eps_HbO2 c_HbO2 + eps_Hb c_Hb) * 100 cm/m.
    let expected = core::f64::consts::LN_10
        * (oxy_extinction * oxy_molar + deoxy_extinction * deoxy_molar)
        * 100.0;
    let unit_roundoff = T::EPSILON.to_f64() * UNIT_ROUNDOFF_PER_EPSILON;
    let reference_roundoff = f64::EPSILON * UNIT_ROUNDOFF_PER_EPSILON;
    if unit_roundoff.to_bits() == reference_roundoff.to_bits() {
        assert_eq!(
            got.to_bits(),
            expected.to_bits(),
            "mu_a {got} differs from the same-order reference {expected}"
        );
        return;
    }
    let extinctions_exact = [oxy_extinction, deoxy_extinction]
        .into_iter()
        .all(|extinction| T::from_f64(extinction).to_f64().to_bits() == extinction.to_bits());
    let chain_roundings = if extinctions_exact {
        T_CHAIN_ROUNDINGS - EXTINCTION_CONVERSION_ROUNDINGS
    } else {
        T_CHAIN_ROUNDINGS
    };
    let growth_t = rounding_growth(chain_roundings, unit_roundoff);
    let growth_reference = rounding_growth(REFERENCE_CHAIN_ROUNDINGS, reference_roundoff);
    let bound = (growth_t + growth_reference) / (1.0 - growth_reference);
    let relative = ((got - expected) / expected).abs();
    assert!(
        relative <= bound,
        "mu_a {got} differs from {expected} by relative {relative}, bound {bound}"
    );
}

#[test]
fn absorption_scales_tetramer_molar_extinction_to_per_metre() {
    assert_absorption_scales_by_ln10_and_centimetres::<f32>();
    assert_absorption_scales_by_ln10_and_centimetres::<f64>();
    assert_absorption_scales_by_ln10_and_centimetres::<F32>();
    assert_absorption_scales_by_ln10_and_centimetres::<F64>();
}

/// Historical mol/L arithmetic at scalars that survive `from_unit`/`in_unit`.
///
/// 800 nm, 760 nm and these millimolar concentrations round-trip in binary64,
/// so the typed call is the same product the bare nanometre and mol/L API
/// evaluated. 1 mol/m³ is 1 mmol/L; passing that base is the same concentration
/// as `MolePerLiter(1e-3)`, not a 1000× absorption.
#[test]
fn typed_quantities_match_the_historical_molar_formula() {
    let wavelength = nanometres(800.0_f64);
    assert_eq!(
        wavelength.in_unit::<Nanometer>().to_bits(),
        800.0_f64.to_bits()
    );
    let deoxy = moles_per_litre(1.0e-3_f64);
    assert_eq!(
        deoxy.in_unit::<MolePerLiter>().to_bits(),
        1.0e-3_f64.to_bits()
    );
    let zero = moles_per_litre(0.0_f64);
    let typed = hemoglobin_absorption(wavelength, HemoglobinConcentrations { oxy: zero, deoxy })
        .expect("800 nm and 1 mmol/L are in domain");
    let per_centimetre = core::f64::consts::LN_10 * (761.72_f64 * 1.0e-3_f64);
    let expected = ReciprocalLength::from_unit::<PerCentimeter>(per_centimetre);
    assert_eq!(
        typed.into_quantity().into_base().to_bits(),
        expected.into_base().to_bits()
    );

    let from_si_base = MolarConcentration::from_base(deoxy.into_base());
    let same = hemoglobin_absorption(
        wavelength,
        HemoglobinConcentrations {
            oxy: zero,
            deoxy: from_si_base,
        },
    )
    .expect("the same concentration built from its SI base");
    assert_eq!(same.into_quantity(), typed.into_quantity());
    let per_cm = typed.in_unit::<PerCentimeter>();
    assert!(
        per_cm < 2.0,
        "mol/m³ must not be read as mol/L; got {per_cm} /cm"
    );

    let at_760 = nanometres(760.0_f64);
    assert_eq!(at_760.in_unit::<Nanometer>().to_bits(), 760.0_f64.to_bits());
    let oxy_mm = 3.0e-4_f64;
    let deoxy_mm = 7.0e-4_f64;
    assert_eq!(
        moles_per_litre(oxy_mm).in_unit::<MolePerLiter>().to_bits(),
        oxy_mm.to_bits()
    );
    assert_eq!(
        moles_per_litre(deoxy_mm)
            .in_unit::<MolePerLiter>()
            .to_bits(),
        deoxy_mm.to_bits()
    );
    let forward = hemoglobin_absorption(at_760, concentrations(oxy_mm, deoxy_mm))
        .expect("760 nm is inside the table")
        .in_unit::<PerMeter>();
    let swapped = hemoglobin_absorption(at_760, concentrations(deoxy_mm, oxy_mm))
        .expect("760 nm is inside the table")
        .in_unit::<PerMeter>();
    assert_ne!(forward.to_bits(), swapped.to_bits());
    let oxy_eps = OXYHEMOGLOBIN
        .molar_extinction(at_760)
        .expect("760 nm is inside the table");
    let deoxy_eps = DEOXYHEMOGLOBIN
        .molar_extinction(at_760)
        .expect("760 nm is inside the table");
    let historical = |oxy: f64, deoxy: f64| {
        ReciprocalLength::from_unit::<PerCentimeter>(
            core::f64::consts::LN_10 * (oxy_eps * oxy + deoxy_eps * deoxy),
        )
        .into_base()
    };
    assert_eq!(
        hemoglobin_absorption(at_760, concentrations(oxy_mm, deoxy_mm))
            .expect("760 nm is inside the table")
            .into_quantity()
            .into_base()
            .to_bits(),
        historical(oxy_mm, deoxy_mm).to_bits()
    );
    assert_eq!(
        hemoglobin_absorption(at_760, concentrations(deoxy_mm, oxy_mm))
            .expect("760 nm is inside the table")
            .into_quantity()
            .into_base()
            .to_bits(),
        historical(deoxy_mm, oxy_mm).to_bits()
    );
}
