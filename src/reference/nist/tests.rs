use super::*;

fn assert_every_knot_bypasses_interpolation<T: RealField + UnitScalar>(
    table: NistMassAttenuationTable,
) {
    for (&energy_mev, &coefficient) in PHOTON_ENERGY_MEV.iter().zip(&table.table().coefficients) {
        let energy = PhotonEnergy::new(Energy::from_unit::<MegaElectronVolt>(T::from_f64(
            energy_mev,
        )))
        .expect("NIST knot energies are finite and positive");
        let actual = table
            .at(energy)
            .expect("NIST knot lies inside its own table")
            .into_quantity()
            .into_base();
        let expected =
            AreaPerMass::from_unit::<SquareCentimeterPerGram>(T::from_f64(coefficient)).into_base();
        assert_eq!(actual, expected, "energy={energy_mev} MeV");
        let prepared = PreparedNistEnergy::new(energy).expect("NIST knot is in range");
        let reused = prepared
            .at(table)
            .expect("NIST knot lies inside its own table")
            .into_quantity()
            .into_base();
        assert_eq!(reused, expected, "prepared energy={energy_mev} MeV");
    }
}

#[test]
fn every_embedded_knot_is_exact_for_every_supported_real_scalar() {
    for table in [
        NistMassAttenuationTable::DryAir,
        NistMassAttenuationTable::LiquidWater,
        NistMassAttenuationTable::CorticalBone,
    ] {
        assert_every_knot_bypasses_interpolation::<f32>(table);
        assert_every_knot_bypasses_interpolation::<f64>(table);
        assert_every_knot_bypasses_interpolation::<eunomia::F32>(table);
        assert_every_knot_bypasses_interpolation::<eunomia::F64>(table);
    }
}

#[test]
fn out_of_range_energy_reports_the_original_mev_bounds() {
    fn check<T: RealField + UnitScalar>() {
        for query in [0.009, 21.0] {
            let energy =
                PhotonEnergy::new(Energy::from_unit::<MegaElectronVolt>(T::from_f64(query)))
                    .expect("positive finite energy");
            let expected = TransportError::PhotonEnergyOutOfRange {
                value: energy.into_quantity(),
                minimum: Energy::from_unit::<MegaElectronVolt>(T::from_f64(0.01)),
                maximum: Energy::from_unit::<MegaElectronVolt>(T::from_f64(20.0)),
            };
            assert_eq!(
                PreparedNistEnergy::new(energy).expect_err("energy is outside the grid"),
                expected
            );
            for table in [
                NistMassAttenuationTable::DryAir,
                NistMassAttenuationTable::LiquidWater,
                NistMassAttenuationTable::CorticalBone,
            ] {
                assert_eq!(
                    table.at(energy).expect_err("energy is outside the table"),
                    expected
                );
            }
        }
    }

    check::<f32>();
    check::<f64>();
    check::<eunomia::F32>();
    check::<eunomia::F64>();
}

/// Fresh natural cubic-spline solve over the stored `knots` and
/// `coefficients`, in `f64` log space. Kept beside the stored table so a
/// knot or coefficient edit that outruns the pasted second derivatives is
/// caught instead of silently changing every off-knot value.
fn recompute_second_derivatives(
    knots: &[f64; KNOT_COUNT],
    coefficients: &[f64; KNOT_COUNT],
) -> [f64; KNOT_COUNT] {
    let ln_knots: [f64; KNOT_COUNT] = knots.map(f64::ln);
    let ln_coefficients: [f64; KNOT_COUNT] = coefficients.map(f64::ln);
    let mut second = [0.0_f64; KNOT_COUNT];
    let mut work = [0.0_f64; KNOT_COUNT];
    for index in 1..KNOT_COUNT - 1 {
        let left_span = ln_knots[index] - ln_knots[index - 1];
        let right_span = ln_knots[index + 1] - ln_knots[index];
        let total_span = ln_knots[index + 1] - ln_knots[index - 1];
        let sigma = left_span / total_span;
        let pivot = sigma * second[index - 1] + 2.0;
        second[index] = (sigma - 1.0) / pivot;
        let left_slope = (ln_coefficients[index] - ln_coefficients[index - 1]) / left_span;
        let right_slope = (ln_coefficients[index + 1] - ln_coefficients[index]) / right_span;
        work[index] =
            (6.0 * (right_slope - left_slope) / total_span - sigma * work[index - 1]) / pivot;
    }
    for index in (0..KNOT_COUNT - 1).rev() {
        second[index] = second[index] * second[index + 1] + work[index];
    }
    second
}

#[test]
fn stored_spline_data_matches_a_fresh_solve() {
    assert_eq!(
        LN_KNOTS.map(f64::to_bits),
        KNOTS_BASE_JOULE.map(f64::ln).map(f64::to_bits),
        "stored log-knots must be the exact natural log of the stored knots"
    );
    for table in [&DRY_AIR_TABLE, &LIQUID_WATER_TABLE, &CORTICAL_BONE_TABLE] {
        assert_eq!(
            table.second_derivatives.map(f64::to_bits),
            recompute_second_derivatives(&KNOTS_BASE_JOULE, &table.coefficients).map(f64::to_bits),
            "stored spline curvature must match a fresh solve of the stored table"
        );
    }
}

/// Off-knot outputs obtained from NIST XCOM 1.5 on 2026-08-14 via
/// <https://physics.nist.gov/cgi-bin/Xcom/xcom3_3> for liquid water (`H2O`).
///
/// XCOM reports four significant digits; its version history explicitly says
/// that the fourth digit aids interpolation and is not an accuracy claim.
/// The fixture therefore tests an independent method trend, not an invented
/// absolute tolerance. Each tuple is `(energy, XCOM total-with-coherent
/// coefficient)`; the bracketing knots and coefficients are read from the
/// shared table so a knot edit cannot leave a stale fixture bracket behind.
const XCOM_WATER_OFF_KNOTS: [(f64, f64); 10] = [
    (0.125, 0.1593),
    (0.175, 0.1432),
    (0.35, 0.1119),
    (0.7, 0.08362),
    (1.125, 0.06671),
    (1.75, 0.05310),
    (2.5, 0.04376),
    (3.5, 0.03654),
    (7.0, 0.02577),
    (12.5, 0.02051),
];

fn log_linear<T: RealField>(
    energy: f64,
    lower_energy: f64,
    lower_coefficient: f64,
    upper_energy: f64,
    upper_coefficient: f64,
) -> T {
    let energy = T::from_f64(energy).ln();
    let lower_energy = T::from_f64(lower_energy).ln();
    let upper_energy = T::from_f64(upper_energy).ln();
    let fraction = (energy - lower_energy) / (upper_energy - lower_energy);
    (T::from_f64(lower_coefficient).ln()
        + (T::from_f64(upper_coefficient).ln() - T::from_f64(lower_coefficient).ln()) * fraction)
        .exp()
}

fn assert_independent_xcom_trend<T: RealField + UnitScalar>() {
    let mut spline_maximum = T::ZERO;
    let mut log_linear_maximum = T::ZERO;
    for &(energy, reference) in &XCOM_WATER_OFF_KNOTS {
        let upper = PHOTON_ENERGY_MEV.partition_point(|&knot| knot <= energy);
        let lower = upper - 1;
        let actual = NistMassAttenuationTable::LiquidWater
            .at(
                PhotonEnergy::new(Energy::from_unit::<MegaElectronVolt>(T::from_f64(energy)))
                    .expect("XCOM fixture energy is finite and positive"),
            )
            .expect("XCOM fixture energy lies inside the table")
            .in_unit::<SquareCentimeterPerGram>();
        let expected = T::from_f64(reference);
        let linear = log_linear::<T>(
            energy,
            PHOTON_ENERGY_MEV[lower],
            LIQUID_WATER_TABLE.coefficients[lower],
            PHOTON_ENERGY_MEV[upper],
            LIQUID_WATER_TABLE.coefficients[upper],
        );
        let spline_error = (actual - expected).abs() / expected.abs();
        let linear_error = (linear - expected).abs() / expected.abs();
        if spline_error > spline_maximum {
            spline_maximum = spline_error;
        }
        if linear_error > log_linear_maximum {
            log_linear_maximum = linear_error;
        }
    }
    assert!(
        spline_maximum < log_linear_maximum,
        "XCOM trend did not improve: spline={spline_maximum:?}, log-linear={log_linear_maximum:?}"
    );
}

/// Interval of the liquid-water table whose end curvatures are both large.
const CURVED_INTERVAL: usize = 1;

// Error of one transcendental call, in ulps of its result, and the
// relative error an ulp stands for. A value at the bottom of its binade
// has an ulp of `2u`, so `k` ulps are a relative error of at most `2 k u`.
/// `libm` `log` and `exp` (`f64`, `F64`): "the error is always less than 1
/// ulp" (libm 0.2.16, `src/math/log.rs:52-54` and `exp.rs:58-60`).
const LIBM_F64_ULPS: f64 = 1.0;
/// `libm` `logf` and `expf` (`f32`, `F32`): libm documents no bound. The
/// assumption is the nearest-rounded result, within 0.5 ulp of exact,
/// displaced by the largest distance from the correctly rounded value
/// found in sweeps of the interval's 3,783,033 query energies and of
/// about 1.3e8 `expf` arguments (1 ulp); a sweep is evidence, not proof.
const LIBM_F32_ULPS: f64 = 1.5;
/// `f64::ln` in the reference: std documents no bound, so the weaker
/// documented `libm` bound stands in for it.
const STD_LN_ULPS: f64 = 1.0;
/// Relative error of a value per ulp, in unit roundoffs.
const ROUNDOFFS_PER_ULP: f64 = 2.0;

// Rounding counts of one query, each rounding of relative size at most the
// unit roundoff `u` (round to nearest). A conversion of a literal through
// `from_f64` rounds in `f32` and `F32` and is the identity in `f64` and
// `F64`, which therefore drop every conversion below.
/// The MeV-to-joule product, in both paths.
const ENERGY_PRODUCT_ROUNDINGS: f64 = 1.0;
/// `T` path: the MeV-to-joule factor conversion.
const ENERGY_FACTOR_CONVERSIONS: f64 = 1.0;
/// `T` path weights are independent divisions, each of relative size `u`.
const T_WEIGHT_ROUNDINGS: f64 = 1.0;
/// Reference weights are a division and `1 - w` on the rounded `w`, whose
/// error adds to that of the first.
const REFERENCE_WEIGHT_ROUNDINGS: f64 = 2.0;
/// The two coefficient conversions, weighted by `w_lo + w_hi = 1`.
const COEFFICIENT_CONVERSION_WEIGHT: f64 = 1.0;
/// One product per weighted knot term, on terms of size at most `|y|`.
const TERM_PRODUCT_ROUNDINGS: f64 = 1.0;
/// The two additions of the evaluation sum.
const SUM_ADDITIONS: f64 = 2.0;
/// Curvature roundings common to both paths: 4 cube products (reference:
/// two per `powi(3)`) and 2 subtractions in the cubes, 2 products with the
/// curvatures, 1 sum, 2 products with the span and 1 division by 6.
const CURVATURE_ROUNDINGS: f64 = 12.0;
/// `T` path: the two curvature conversions.
const CURVATURE_CONVERSIONS: f64 = 2.0;
/// The `T` result is multiplied by the cm^2/g factor and divided by it
/// again by `in_unit`; the factor's conversion error cancels.
const T_OUTPUT_ROUNDINGS: f64 = 2.0;
/// Unit roundoff `u` is half the machine epsilon (round to nearest).
const UNIT_ROUNDOFF_PER_EPSILON: f64 = 0.5;
/// Maximum of `|3A^2 - 1| / 6` over `A` in `[0, 1]` (1 / 3 at `A` = 1, 1 / 6
/// at `A` = 0), the curvature part of the slope in the query.
const QUERY_CURVATURE_FACTOR: f64 = 1.0 / 3.0;

/// Bound on `|ln mu_T - ln mu_reference|` in `ln(cm^2/g)` for the
/// interval under test, from first-order propagation of every rounding and
/// transcendental call error.
///
/// Notation: `h` is the span of the interval in log-energy, `y_lo, y_hi`
/// the table log-coefficients, `M_lo, M_hi` the curvatures, `|x|` the
/// largest magnitude of the two knot log-energies (also bounding the
/// query's), `S` the spline, `A, B` the weights, `u_T` and `u_f64` the
/// unit roundoffs, `k_T` and `k_ref` the transcendental error in
/// roundoffs (`2 *` the ulp counts above).
///
/// Sensitivities, from `S = A y_lo + B y_hi + ((A^3 - A) M_lo + (B^3 - B)
/// M_hi) h^2 / 6`:
/// - query: `|S'| <= |dy| / h + h (|M_lo| + |M_hi|) / 3`;
/// - knots: `dS/dx_lo + dS/dx_hi` carries the weights `A + B = 1` on
///   `|dy| / h`, and each curvature part is at most `h (|M_lo| + |M_hi|) /
///   2`, so together `|dy| / h + h (|M_lo| + |M_hi|)` times `|x| u`;
/// - weights: `A` and `B` each perturbed by at most `u` perturb `A y_lo +
///   B y_hi` by at most `|y| u` (independent divisions) or `2 |y| u`
///   (`B = 1 - A`) and the cubic part by at most `h^2 (|M_lo| + |M_hi|) u
///   / 3`.
///
/// Terms, each times its sensitivity. `T` path, in `u_T`: the query
/// logarithm (`k_T |x|`) and the energy product and factor conversion; the
/// two knot conversions (`|x|` each); the weights; the two coefficient
/// conversions, their two logarithms (`k_T |y|`) and products and the two
/// additions; the curvature roundings, each on intermediates of size at
/// most `h^2 (|M_lo| + |M_hi|) / 3`; the exponential (`k_T`); the two
/// output scalings. Reference, in `u_f64`: the query logarithm (`k_ref
/// |x|`) and energy product; the weights; the logarithms of the two table
/// coefficients (`k_ref |y|`), products and additions; the curvature
/// roundings; the logarithm of the result (`k_ref |S|`). There is no
/// energy-factor, knot, coefficient or curvature conversion, no
/// exponential and no output scaling in the reference. `|S| <= |y| +
/// |cubic|` bounds every partial sum, `|cubic| <= 2 / (3 sqrt(3)) h^2
/// (|M_lo| + |M_hi|) / 6`. Terms of second order in the perturbations,
/// about `max|M| delta^2 / 2` for a position perturbation `delta` of at
/// most `(k_T |x| + 2 + 2 |x|) u_T` (about 1e-10 for `f32`, 4e-6 of that
/// bound), are not carried.
fn spline_error_bound<T: RealField>() -> f64 {
    let table = &LIQUID_WATER_TABLE;
    let (lower, upper) = (CURVED_INTERVAL, CURVED_INTERVAL + 1);
    let span = LN_KNOTS[upper] - LN_KNOTS[lower];
    let curvature_sum =
        table.second_derivatives[lower].abs() + table.second_derivatives[upper].abs();
    let step = (table.coefficients[upper].ln() - table.coefficients[lower].ln()).abs() / span;
    let query_slope = step + span * curvature_sum * QUERY_CURVATURE_FACTOR;
    let knot_slope = step + span * curvature_sum;
    let ln_energy = LN_KNOTS[lower].abs().max(LN_KNOTS[upper].abs());
    let y_magnitude = table.coefficients[lower]
        .ln()
        .abs()
        .max(table.coefficients[upper].ln().abs());
    let cubic_scale = span * span * curvature_sum / 3.0;
    let cubic_maximum = 2.0 / (3.0 * 3.0_f64.sqrt()) * cubic_scale / 2.0;
    let sum_magnitude = y_magnitude + cubic_maximum;

    let epsilon = T::EPSILON.to_f64();
    let exact_conversions = epsilon.to_bits() == f64::EPSILON.to_bits();
    assert!(
        exact_conversions || epsilon.to_bits() == f64::from(f32::EPSILON).to_bits(),
        "invariant: the shipped scalar types are single or double precision"
    );
    let conversions = if exact_conversions { 0.0 } else { 1.0 };
    let libm_ulps = if exact_conversions {
        LIBM_F64_ULPS
    } else {
        LIBM_F32_ULPS
    };
    let call_t = libm_ulps * ROUNDOFFS_PER_ULP;
    let call_reference = STD_LN_ULPS * ROUNDOFFS_PER_ULP;

    let t_terms = query_slope
        * (call_t * ln_energy + ENERGY_PRODUCT_ROUNDINGS + conversions * ENERGY_FACTOR_CONVERSIONS)
        + conversions * knot_slope * ln_energy
        + T_WEIGHT_ROUNDINGS * y_magnitude
        + cubic_scale
        + conversions * COEFFICIENT_CONVERSION_WEIGHT
        + (call_t + TERM_PRODUCT_ROUNDINGS) * y_magnitude
        + SUM_ADDITIONS * sum_magnitude
        + (CURVATURE_ROUNDINGS + conversions * CURVATURE_CONVERSIONS) * cubic_scale
        + call_t
        + T_OUTPUT_ROUNDINGS;
    let reference_terms = query_slope * (call_reference * ln_energy + ENERGY_PRODUCT_ROUNDINGS)
        + REFERENCE_WEIGHT_ROUNDINGS * y_magnitude
        + cubic_scale
        + (call_reference + TERM_PRODUCT_ROUNDINGS) * y_magnitude
        + SUM_ADDITIONS * sum_magnitude
        + CURVATURE_ROUNDINGS * cubic_scale
        + call_reference * sum_magnitude;
    t_terms * epsilon * UNIT_ROUNDOFF_PER_EPSILON
        + reference_terms * f64::EPSILON * UNIT_ROUNDOFF_PER_EPSILON
}

/// Compares the query with the cubic whose second derivative is linear
/// between the stored end curvatures and which interpolates both knots.
///
/// With `A = (x_hi - x) / h` and `B = 1 - A`, that cubic is
/// `A y_lo + B y_hi + ((A^3 - A) M_lo + (B^3 - B) M_hi) h^2 / 6`: its
/// second derivative is `A M_lo + B M_hi` and the correction vanishes at
/// both knots. The reference evaluates it in `f64` from the table, in the
/// joule frame of the knots.
fn assert_spline_matches_the_cubic_through_the_stored_curvatures<T: RealField + UnitScalar>() {
    let table = &LIQUID_WATER_TABLE;
    let (lower, upper) = (CURVED_INTERVAL, CURVED_INTERVAL + 1);
    let span = LN_KNOTS[upper] - LN_KNOTS[lower];
    let (m_lower, m_upper) = (
        table.second_derivatives[lower],
        table.second_derivatives[upper],
    );
    let y_lower = table.coefficients[lower].ln();
    let y_upper = table.coefficients[upper].ln();
    let joule_per_mev = Energy::from_unit::<MegaElectronVolt>(1.0_f64).into_base();
    let bound = spline_error_bound::<T>();
    let ln_mev_lower = PHOTON_ENERGY_MEV[lower].ln();
    let ln_mev_upper = PHOTON_ENERGY_MEV[upper].ln();
    for fraction in [0.25_f64, 0.5, 0.75] {
        let energy_mev = (ln_mev_lower + fraction * (ln_mev_upper - ln_mev_lower)).exp();
        let energy = T::from_f64(energy_mev);
        let ln_energy = (energy.to_f64() * joule_per_mev).ln();
        let weight_lower = (LN_KNOTS[upper] - ln_energy) / span;
        let weight_upper = 1.0 - weight_lower;
        let expected = weight_lower * y_lower
            + weight_upper * y_upper
            + ((weight_lower.powi(3) - weight_lower) * m_lower
                + (weight_upper.powi(3) - weight_upper) * m_upper)
                * span
                * span
                / 6.0;
        let energy = PhotonEnergy::new(Energy::from_unit::<MegaElectronVolt>(energy))
            .expect("interval energy is finite and positive");
        let water = NistMassAttenuationTable::LiquidWater;
        let direct = water
            .at(energy)
            .expect("interval energy lies inside the table");
        let prepared =
            PreparedNistEnergy::new(energy).expect("interval energy lies inside the grid");
        assert_eq!(
            prepared.at(water),
            Ok(direct),
            "water at fraction {fraction}"
        );
        for material in [
            NistMassAttenuationTable::DryAir,
            NistMassAttenuationTable::CorticalBone,
        ] {
            assert_eq!(
                prepared.at(material),
                material.at(energy),
                "{material:?} at fraction {fraction}"
            );
        }
        let actual = direct.in_unit::<SquareCentimeterPerGram>().to_f64().ln();
        assert!(
            (actual - expected).abs() <= bound,
            "ln mu at fraction {fraction}: {actual} vs {expected}, bound {bound}"
        );
    }
}

#[test]
fn spline_curvature_term_matches_the_stored_second_derivatives() {
    assert_spline_matches_the_cubic_through_the_stored_curvatures::<f32>();
    assert_spline_matches_the_cubic_through_the_stored_curvatures::<f64>();
    assert_spline_matches_the_cubic_through_the_stored_curvatures::<eunomia::F32>();
    assert_spline_matches_the_cubic_through_the_stored_curvatures::<eunomia::F64>();
}

#[test]
fn natural_log_spline_tracks_independent_xcom_trend() {
    assert_independent_xcom_trend::<f32>();
    assert_independent_xcom_trend::<f64>();
}
