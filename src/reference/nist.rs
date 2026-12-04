use aequitas::systems::si::{
    quantities::{AreaPerMass, Energy},
    units::{MegaElectronVolt, SquareCentimeterPerGram},
};
use eunomia::{FloatElement, RealField, UnitScalar};

use super::nist_data::{
    CORTICAL_BONE_TABLE, DRY_AIR_TABLE, KNOT_COUNT, LIQUID_WATER_TABLE, MAXIMUM_ENERGY_MEV,
    MINIMUM_ENERGY_MEV, NistTable, PHOTON_ENERGY_MEV,
};
use crate::{
    TransportError, TransportLaw, coefficient::MassAttenuation, quantity::PhotonEnergy, validation,
};

/// Bounded NIST photon mass-attenuation reference table.
///
/// The embedded values are the `mu/rho` column from NIST's
/// [X-Ray Mass Attenuation Coefficients](https://physics.nist.gov/PhysRefData/XrayMassCoef/)
/// tables over the shared 0.01–20 `MeV` range. The selected knots do not cross a
/// represented absorption edge.
///
/// Intervals use the log-log natural cubic-spline form described by the NIST
/// XCOM method. The published four-significant-digit output is an
/// interpolation aid, not an accuracy guarantee; the sparse embedded table
/// therefore makes no global error claim between knots. Natural endpoint
/// conditions are the explicit local boundary choice because the embedded
/// table does not publish endpoint slopes. Independent XCOM checks belong in
/// the contract suite rather than being converted into a fabricated runtime
/// tolerance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NistMassAttenuationTable {
    /// Dry air near sea level.
    DryAir,
    /// Liquid water.
    LiquidWater,
    /// Cortical bone from ICRU-44.
    CorticalBone,
}

impl NistMassAttenuationTable {
    /// Return the mass attenuation coefficient at `energy`.
    ///
    /// Exact knots bypass interpolation and convert the stored NIST value
    /// through Aequitas. Between adjacent knots this evaluates a natural
    /// cubic spline in log-energy/log-coefficient space using native `T`
    /// arithmetic. The spline curvature, the knot log-energies, and the knot
    /// energies are stored in the table, so a query performs no tridiagonal
    /// solve and no knot-energy conversion beyond the bracketing search.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::PhotonEnergyOutOfRange`] outside the inclusive
    /// 0.01–20 `MeV` interval and [`TransportError::DerivedNonFinite`] if
    /// interpolation produces a non-finite coefficient.
    pub fn at<T: RealField + UnitScalar>(
        self,
        energy: PhotonEnergy<T>,
    ) -> Result<MassAttenuation<T>, TransportError<T>> {
        let energy_mev = energy.in_unit::<MegaElectronVolt>();
        let energy_base = energy.into_quantity().into_base();
        let table = self.table();
        let minimum = <T as FloatElement>::from_f64(MINIMUM_ENERGY_MEV);
        let maximum = <T as FloatElement>::from_f64(MAXIMUM_ENERGY_MEV);
        let minimum_base: T = <T as FloatElement>::from_f64(table.knots[0]);
        let maximum_base: T = <T as FloatElement>::from_f64(table.knots[KNOT_COUNT - 1]);
        if energy_base < minimum_base || energy_base > maximum_base {
            return Err(TransportError::PhotonEnergyOutOfRange {
                value: energy_mev,
                minimum,
                maximum,
            });
        }

        let upper = upper_knot(energy_base);
        let value = if energy_base == knot_energy_base(PHOTON_ENERGY_MEV[upper]) {
            <T as FloatElement>::from_f64(table.coefficients[upper])
        } else {
            interpolate(energy_base, upper, table)
        };
        let finite = validation::derived_finite(TransportLaw::NistInterpolation, value)?;
        MassAttenuation::new(AreaPerMass::from_unit::<SquareCentimeterPerGram>(finite))
    }

    const fn table(self) -> &'static NistTable<KNOT_COUNT> {
        match self {
            Self::DryAir => &DRY_AIR_TABLE,
            Self::LiquidWater => &LIQUID_WATER_TABLE,
            Self::CorticalBone => &CORTICAL_BONE_TABLE,
        }
    }
}

/// Index of the first knot whose energy is at least `energy_base`.
///
/// Bounds checking guarantees `energy_base` lies inside the table, so this
/// binary search over the knot energies returns an index in `0..KNOT_COUNT`,
/// replacing the linear scan that converted a knot on every step. The probe
/// uses the same `T` conversion as the exact-knot bypass below, so the two
/// always agree on which knot lies at the query.
fn upper_knot<T: RealField + UnitScalar>(energy_base: T) -> usize {
    let mut low = 0;
    let mut high = KNOT_COUNT - 1;
    while low < high {
        let middle = low + (high - low) / 2;
        if knot_energy_base::<T>(PHOTON_ENERGY_MEV[middle]) < energy_base {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

/// Natural cubic-spline evaluation in log-energy/log-coefficient space.
///
/// The stored second derivatives remove the per-query solve; only the query
/// logarithm, two knot-coefficient logarithms, and the final exponentiation
/// remain transcendentals.
fn interpolate<T: RealField + UnitScalar>(
    energy_base: T,
    upper: usize,
    table: &NistTable<KNOT_COUNT>,
) -> T {
    let lower = upper - 1;
    let lower_energy = <T as FloatElement>::from_f64(table.ln_knots[lower]);
    let upper_energy = <T as FloatElement>::from_f64(table.ln_knots[upper]);
    let energy = energy_base.ln();
    let span = upper_energy - lower_energy;
    let lower_weight = (upper_energy - energy) / span;
    let upper_weight = (energy - lower_energy) / span;
    let lower_coefficient = <T as FloatElement>::from_f64(table.coefficients[lower]);
    let upper_coefficient = <T as FloatElement>::from_f64(table.coefficients[upper]);
    let lower_second = <T as FloatElement>::from_f64(table.second_derivatives[lower]);
    let upper_second = <T as FloatElement>::from_f64(table.second_derivatives[upper]);
    let three = T::ONE + T::ONE + T::ONE;
    let six = three + three;
    let curvature = ((lower_weight * lower_weight * lower_weight - lower_weight) * lower_second
        + (upper_weight * upper_weight * upper_weight - upper_weight) * upper_second)
        * span
        * span
        / six;
    (lower_weight * lower_coefficient.ln() + upper_weight * upper_coefficient.ln() + curvature)
        .exp()
}

fn knot_energy_base<T: RealField + UnitScalar>(energy_mev: f64) -> T {
    Energy::from_unit::<MegaElectronVolt>(<T as FloatElement>::from_f64(energy_mev)).into_base()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_every_knot_bypasses_interpolation<T: RealField + UnitScalar>(
        table: NistMassAttenuationTable,
    ) {
        for (&energy_mev, &coefficient) in PHOTON_ENERGY_MEV.iter().zip(&table.table().coefficients)
        {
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
                AreaPerMass::from_unit::<SquareCentimeterPerGram>(T::from_f64(coefficient))
                    .into_base();
            assert_eq!(actual, expected, "energy={energy_mev} MeV");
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
        }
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
        for table in [&DRY_AIR_TABLE, &LIQUID_WATER_TABLE, &CORTICAL_BONE_TABLE] {
            assert_eq!(
                table.ln_knots.map(f64::to_bits),
                table.knots.map(f64::ln).map(f64::to_bits),
                "stored log-knots must be the exact natural log of the stored knots"
            );
            assert_eq!(
                table.second_derivatives.map(f64::to_bits),
                recompute_second_derivatives(&table.knots, &table.coefficients).map(f64::to_bits),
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
            + (T::from_f64(upper_coefficient).ln() - T::from_f64(lower_coefficient).ln())
                * fraction)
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

    // Rounding counts of one query, each rounding of relative size at most the
    // unit roundoff `u` (round to nearest, ln and exp correctly rounded).
    /// `T` path: the MeV-to-joule factor conversion and the product.
    const T_ENERGY_ROUNDINGS: f64 = 2.0;
    /// Reference: the MeV-to-joule product.
    const REFERENCE_ENERGY_ROUNDINGS: f64 = 1.0;
    /// Each of the two weights is one rounded division (reference: the second
    /// is `1 - w`).
    const WEIGHT_ROUNDINGS: f64 = 1.0;
    /// The two coefficient conversions, weighted by `w_lo + w_hi = 1`.
    const COEFFICIENT_CONVERSION_WEIGHT: f64 = 1.0;
    /// One logarithm and one product per weighted knot term, both on terms of
    /// size at most `|y|`.
    const SUM_TERM_ROUNDINGS: f64 = 2.0;
    /// The two additions of the evaluation sum.
    const SUM_ADDITIONS: f64 = 2.0;
    /// `T` path curvature: 2 curvature conversions, 4 products and 2
    /// subtractions in the cubes, 2 products with the curvatures, 1 sum, 2
    /// products with the span and 1 division by 6.
    const T_CURVATURE_ROUNDINGS: f64 = 14.0;
    /// Reference curvature: the same without the 2 conversions.
    const REFERENCE_CURVATURE_ROUNDINGS: f64 = 12.0;
    /// The exponential of the `T` path.
    const EXPONENTIAL_ROUNDINGS: f64 = 1.0;
    /// The `T` result is multiplied by the cm^2/g factor and divided by it
    /// again by `in_unit`; the factor's conversion error cancels.
    const T_OUTPUT_ROUNDINGS: f64 = 2.0;
    /// The test's own logarithm of the result, in `f64`.
    const RESULT_LOGARITHM_ROUNDINGS: f64 = 1.0;
    /// Unit roundoff `u` is half the machine epsilon (round to nearest).
    const UNIT_ROUNDOFF_PER_EPSILON: f64 = 0.5;
    /// Maximum of `|3A^2 - 1| / 6` over `A` in `[0, 1]` (at `A` = 0 and 1 the
    /// value is 2 / 6), the curvature part of the slope in the query.
    const QUERY_CURVATURE_FACTOR: f64 = 1.0 / 3.0;

    /// Bound on `|ln mu_T - ln mu_reference|` in `ln(cm^2/g)` for the
    /// interval under test, from first-order propagation of every rounding.
    ///
    /// Notation: `h` is the span of the interval in log-energy, `y_lo, y_hi`
    /// the table log-coefficients, `M_lo, M_hi` the curvatures, `|x|` the
    /// largest magnitude of the two knot log-energies (also bounding the
    /// query's), `S` the spline, `A, B` the weights.
    ///
    /// Sensitivities, from `S = A y_lo + B y_hi + ((A^3 - A) M_lo + (B^3 - B)
    /// M_hi) h^2 / 6`:
    /// - query: `|S'| <= |dy| / h + h (|M_lo| + |M_hi|) / 3`;
    /// - knots: `dS/dx_lo + dS/dx_hi` carries the weights `A + B = 1` on
    ///   `|dy| / h`, and each curvature part is at most `h (|M_lo| + |M_hi|) /
    ///   2`, so together `|dy| / h + h (|M_lo| + |M_hi|)` times `|x| u`;
    /// - weights: `A` and `B` each rounded once perturb `A y_lo + B y_hi` by
    ///   at most `|y| u` and the cubic part by `h^2 (|M_lo| + |M_hi|) u / 3`.
    ///
    /// `T` path, in `u_T`: the query logarithm (`|x|`) and the energy
    /// conversions; the two knot conversions (`|x| u` each); weights; the
    /// weighted coefficient conversions, logarithms, products and additions;
    /// the curvature roundings, each on partial sums of size at most
    /// `h^2 (|M_lo| + |M_hi|) / 3`; the exponential; the two output scalings.
    /// Reference, in `u_f64`: the same without the knot, coefficient and
    /// curvature conversions and the exponential, plus the logarithm of the
    /// result, with `|y_lo|, |y_hi|` of the table logarithms.
    /// `|S| <= |y| + |cubic|` bounds every partial sum, `|cubic| <=
    /// 2 / (3 sqrt(3)) h^2 (|M_lo| + |M_hi|) / 6`. Terms of second order in
    /// the perturbations, of size about `max|M| (3 |x| u)^2 / 2` (3e-11 for
    /// `f32`, 2.5e-6 of that bound), are not carried.
    fn spline_error_bound<T: RealField>() -> f64 {
        let table = &LIQUID_WATER_TABLE;
        let (lower, upper) = (CURVED_INTERVAL, CURVED_INTERVAL + 1);
        let span = table.ln_knots[upper] - table.ln_knots[lower];
        let curvature_sum =
            table.second_derivatives[lower].abs() + table.second_derivatives[upper].abs();
        let step = (table.coefficients[upper].ln() - table.coefficients[lower].ln()).abs() / span;
        let query_slope = step + span * curvature_sum * QUERY_CURVATURE_FACTOR;
        let knot_slope = step + span * curvature_sum;
        let ln_energy = table.ln_knots[lower].abs().max(table.ln_knots[upper].abs());
        let y_magnitude = table.coefficients[lower]
            .ln()
            .abs()
            .max(table.coefficients[upper].ln().abs());
        let cubic_scale = span * span * curvature_sum / 3.0;
        let cubic_maximum = 2.0 / (3.0 * 3.0_f64.sqrt()) * cubic_scale / 2.0;
        let sum_magnitude = y_magnitude + cubic_maximum;
        let weights = WEIGHT_ROUNDINGS * (y_magnitude + cubic_scale);
        let knot_sum = SUM_TERM_ROUNDINGS * y_magnitude + SUM_ADDITIONS * sum_magnitude;

        let t_terms = query_slope * (ln_energy + T_ENERGY_ROUNDINGS)
            + knot_slope * ln_energy
            + weights
            + COEFFICIENT_CONVERSION_WEIGHT
            + knot_sum
            + T_CURVATURE_ROUNDINGS * cubic_scale
            + EXPONENTIAL_ROUNDINGS
            + T_OUTPUT_ROUNDINGS;
        let reference_terms = query_slope * (ln_energy + REFERENCE_ENERGY_ROUNDINGS)
            + weights
            + knot_sum
            + REFERENCE_CURVATURE_ROUNDINGS * cubic_scale
            + RESULT_LOGARITHM_ROUNDINGS * sum_magnitude;
        t_terms * T::EPSILON.to_f64() * UNIT_ROUNDOFF_PER_EPSILON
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
        let span = table.ln_knots[upper] - table.ln_knots[lower];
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
            let weight_lower = (table.ln_knots[upper] - ln_energy) / span;
            let weight_upper = 1.0 - weight_lower;
            let expected = weight_lower * y_lower
                + weight_upper * y_upper
                + ((weight_lower.powi(3) - weight_lower) * m_lower
                    + (weight_upper.powi(3) - weight_upper) * m_upper)
                    * span
                    * span
                    / 6.0;
            let actual = NistMassAttenuationTable::LiquidWater
                .at(
                    PhotonEnergy::new(Energy::from_unit::<MegaElectronVolt>(energy))
                        .expect("interval energy is finite and positive"),
                )
                .expect("interval energy lies inside the table")
                .in_unit::<SquareCentimeterPerGram>()
                .to_f64()
                .ln();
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
}
