//! Chromophore molar-extinction spectra and the absorption they imply.
//!
//! Hyperion owns optical coefficients, so the reference spectra that produce
//! them belong here rather than in an integrator's leaf crate (ADR 0001,
//! chromophore revision).
//!
//! Spectra are tabulated, not analytic: each is a `&'static` table of
//! molar extinction samples on a shared wavelength grid, read without allocating, which is
//! what lets this compile under `no_std`.

use core::fmt;

use aequitas::systems::si::{
    quantities::{Length, MolarConcentration, ReciprocalLength},
    units::{MolePerLiter, Nanometer, PerCentimeter},
};
use eunomia::{RealField, UnitScalar};

use super::{Absorption, InteractionCoefficient};
use crate::{TransportError, ValueKind, validation};

const WAVELENGTHS_NM: [u16; 24] = [
    450, 474, 500, 524, 532, 550, 574, 600, 624, 650, 674, 700, 724, 750, 774, 800, 824, 850, 874,
    900, 924, 950, 974, 1000,
];
const WAVELENGTH_BOUNDS_NM: (u16, u16) =
    (WAVELENGTHS_NM[0], WAVELENGTHS_NM[WAVELENGTHS_NM.len() - 1]);
type SpectrumValues = [f64; WAVELENGTHS_NM.len()];

/// Oxyhemoglobin (`HbO₂`) molar extinction, M⁻¹·cm⁻¹ per hemoglobin molecule.
///
/// Scott Prahl's 1999 OMLC compilation presents these values in the
/// preformatted source table's `lambda`/`Hb02` columns using the 64,500 g/mol
/// molecular mass of hemoglobin ([source table][prahl]). A hemoglobin
/// molecule is the tetramer, so tetramer-molar concentrations pair with these
/// values directly; no additional per-heme-to-tetramer factor is applied.
/// The page was retrieved on 2026-08-20.
///
/// [prahl]: https://omlc.org/spectra/hemoglobin/summary.html
const OXYHEMOGLOBIN_VALUES: SpectrumValues = [
    62_816.0, 30_113.6, 20_932.8, 29_269.2, 43_876.0, 43_016.0, 53_308.0, 3_200.0, 774.0, 368.0,
    285.6, 290.0, 364.0, 518.0, 677.2, 816.0, 944.8, 1_058.0, 1_137.6, 1_198.0, 1_227.2, 1_204.0,
    1_150.8, 1_024.0,
];

/// Deoxyhemoglobin (Hb) molar extinction, M⁻¹·cm⁻¹ per hemoglobin molecule.
/// These values are transcribed from the source table's `lambda`/`Hb` columns;
/// the source and molecular/tetramer normalization are those of
/// [`OXYHEMOGLOBIN_VALUES`].
const DEOXYHEMOGLOBIN_VALUES: SpectrumValues = [
    103_292.0, 15_048.4, 20_862.0, 34_397.6, 40_584.0, 53_412.0, 41_716.0, 14_677.2, 5_906.8,
    3_750.12, 2_627.64, 1_794.28, 1_244.44, 1_405.24, 1_213.0, 761.72, 693.48, 691.32, 714.08,
    761.84, 776.64, 602.24, 402.28, 206.784,
];

/// A tabulated molar-extinction spectrum, sampled in ascending wavelength.
#[derive(Clone, Copy, PartialEq)]
pub struct ExtinctionSpectrum {
    values: &'static SpectrumValues,
}

/// Oxyhemoglobin and deoxyhemoglobin tetramer concentrations.
///
/// The fields are named so the two concentrations cannot be exchanged by
/// argument position. Both are amount-of-substance concentrations; pass
/// mol/L through [`MolePerLiter`], not the mol/m³ canonical base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HemoglobinConcentrations<T> {
    /// Oxyhemoglobin (`HbO₂`) tetramer concentration.
    pub oxy: MolarConcentration<T>,
    /// Deoxyhemoglobin (Hb) tetramer concentration.
    pub deoxy: MolarConcentration<T>,
}

impl fmt::Debug for ExtinctionSpectrum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let samples = fmt::from_fn(|f| {
            f.debug_list()
                .entries(
                    WAVELENGTHS_NM
                        .iter()
                        .copied()
                        .zip(self.values.iter().copied()),
                )
                .finish()
        });
        f.debug_struct("ExtinctionSpectrum")
            .field("samples", &samples)
            .finish()
    }
}

/// Oxyhemoglobin spectrum.
pub const OXYHEMOGLOBIN: ExtinctionSpectrum = ExtinctionSpectrum {
    values: &OXYHEMOGLOBIN_VALUES,
};

/// Deoxyhemoglobin spectrum.
pub const DEOXYHEMOGLOBIN: ExtinctionSpectrum = ExtinctionSpectrum {
    values: &DEOXYHEMOGLOBIN_VALUES,
};

impl ExtinctionSpectrum {
    /// Inclusive wavelength bounds of the table.
    ///
    /// The bounds are the measured 450 nm and 1000 nm knots, as [`Length`].
    #[must_use]
    pub fn wavelength_bounds<T: RealField + UnitScalar>(&self) -> (Length<T>, Length<T>) {
        let (low, high) = WAVELENGTH_BOUNDS_NM;
        (
            length_nm(T::from_f64(f64::from(low))),
            length_nm(T::from_f64(f64::from(high))),
        )
    }

    /// Decadic molar extinction at `wavelength`, linearly interpolated between
    /// the two bracketing samples, in M⁻¹·cm⁻¹.
    ///
    /// Interpolation is done in continuous wavelength. Quantising the query to
    /// the nearest tabulated nanometre first — as the integrator-side
    /// implementation did — discards sub-nanometre resolution, which matters
    /// near the steep Soret band below 600 nm where neighbouring samples
    /// differ by more than an order of magnitude.
    ///
    /// A length equal to `Length::from_unit::<Nanometer>(knot)` for a tabulated
    /// knot returns that stored sample. The bracket itself runs on the
    /// nanometre scalar from one [`Length::in_unit`] conversion.
    ///
    /// # Errors
    ///
    /// [`TransportError::WavelengthOutOfRange`] when `wavelength` falls
    /// outside the table. The bounds are the measured range; extrapolating
    /// past them would return a number the source data does not support, so
    /// this rejects instead of clamping.
    ///
    /// TODO(aequitas#247): return a typed decadic molar attenuation coefficient
    /// (area per amount, M⁻¹·cm⁻¹) once Aequitas defines that quantity. Until
    /// then this scalar is decadic M⁻¹·cm⁻¹ and is not an absorption coefficient.
    pub fn molar_extinction<T: RealField + UnitScalar>(
        &self,
        wavelength: Length<T>,
    ) -> Result<T, TransportError<T>> {
        Ok(WavelengthBracket::new(wavelength)?.evaluate(self.values))
    }
}

enum WavelengthBracket<T> {
    Knot(usize),
    Between { upper: usize, fraction: T },
}

fn length_nm<T: RealField + UnitScalar>(nanometres: T) -> Length<T> {
    Length::from_unit::<Nanometer>(nanometres)
}

fn knot_nanometres<T: RealField>(nanometres: u16) -> T {
    T::from_f64(f64::from(nanometres))
}

impl<T: RealField + UnitScalar> WavelengthBracket<T> {
    fn new(wavelength: Length<T>) -> Result<Self, TransportError<T>> {
        let (low, high) = WAVELENGTH_BOUNDS_NM;
        let minimum = length_nm(knot_nanometres(low));
        let maximum = length_nm(knot_nanometres(high));
        let query = wavelength.into_base();
        let below = minimum.into_base();
        let above = maximum.into_base();
        // A NaN comparison is false, so reject non-finite queries explicitly.
        if !query.is_finite() || query < below || query > above {
            return Err(TransportError::WavelengthOutOfRange {
                value: wavelength,
                minimum,
                maximum,
            });
        }

        // Compare knots as the same `Nanometer` lengths callers construct.
        // `in_unit` is not a left inverse of `from_unit` at 500 nm, 974 nm and
        // 1000 nm in binary64, so those knots are recognized by their base.
        let upper = WAVELENGTHS_NM
            .partition_point(|&nm| length_nm(knot_nanometres::<T>(nm)).into_base() < query);
        if upper >= WAVELENGTHS_NM.len() {
            return Err(TransportError::WavelengthOutOfRange {
                value: wavelength,
                minimum,
                maximum,
            });
        }
        if length_nm(knot_nanometres::<T>(WAVELENGTHS_NM[upper])).into_base() == query {
            return Ok(Self::Knot(upper));
        }
        if upper == 0 {
            return Err(TransportError::WavelengthOutOfRange {
                value: wavelength,
                minimum,
                maximum,
            });
        }
        // One nanometre conversion for the bracket. The table stays in nm.
        let wavelength_nm = wavelength.in_unit::<Nanometer>();
        let sample: T = knot_nanometres(WAVELENGTHS_NM[upper]);
        let lower: T = knot_nanometres(WAVELENGTHS_NM[upper - 1]);
        Ok(Self::Between {
            upper,
            fraction: (wavelength_nm - lower) / (sample - lower),
        })
    }

    fn evaluate(&self, values: &SpectrumValues) -> T {
        match *self {
            Self::Knot(index) => T::from_f64(values[index]),
            Self::Between { upper, fraction } => {
                let lower = T::from_f64(values[upper - 1]);
                lower + fraction * (T::from_f64(values[upper]) - lower)
            }
        }
    }
}

/// Absorption coefficient of hemoglobin at `wavelength`, from the tetramer
/// concentrations in `concentrations`.
///
/// Beer-Lambert, with the centimetre-based tabulation converted to SI. Each
/// concentration is read once in mol/L (`MolePerLiter`); the centimetre factor
/// is [`PerCentimeter`]:
///
/// ```text
/// mu_a [m^-1] = ln(10) * (eps_HbO2 * c_HbO2 + eps_Hb * c_Hb) [M^-1 cm^-1 * mol/L] * 100 [cm/m]
/// ```
///
/// ```
/// use aequitas::systems::si::{
///     quantities::{Length, MolarConcentration},
///     units::{MolePerLiter, Nanometer, PerMeter},
/// };
/// use hyperion::coefficient::{HemoglobinConcentrations, hemoglobin_absorption};
///
/// let absorption = hemoglobin_absorption(
///     Length::from_unit::<Nanometer>(800.0_f64),
///     HemoglobinConcentrations {
///         oxy: MolarConcentration::from_unit::<MolePerLiter>(0.0),
///         deoxy: MolarConcentration::from_unit::<MolePerLiter>(1.0e-3),
///     },
/// )?;
/// let per_metre = absorption.in_unit::<PerMeter>();
/// let per_centimetre = core::f64::consts::LN_10 * (761.72_f64 * 1.0e-3);
/// let expected = per_centimetre * 100.0;
/// assert!((per_metre - expected).abs() <= 1e-9 * expected.abs().max(1.0));
/// # Ok::<(), hyperion::TransportError<f64>>(())
/// ```
///
/// ```compile_fail
/// use aequitas::systems::si::{
///     quantities::{Length, MolarConcentration},
///     units::{MolePerLiter, Nanometer},
/// };
/// use hyperion::coefficient::hemoglobin_absorption;
/// let wavelength = Length::from_unit::<Nanometer>(760.0_f64);
/// let oxy = MolarConcentration::from_unit::<MolePerLiter>(3.0e-4);
/// let deoxy = MolarConcentration::from_unit::<MolePerLiter>(7.0e-4);
/// // Oxy and deoxy are not positional scalars, and neither is a wavelength.
/// let _ = hemoglobin_absorption(wavelength, oxy, deoxy);
/// ```
///
/// # Errors
///
/// [`TransportError::WavelengthOutOfRange`] when the wavelength is outside the
/// tabulated range, and [`TransportError::InvalidValue`] when a concentration
/// is negative or non-finite.
pub fn hemoglobin_absorption<T: RealField + UnitScalar>(
    wavelength: Length<T>,
    concentrations: HemoglobinConcentrations<T>,
) -> Result<InteractionCoefficient<T, Absorption>, TransportError<T>> {
    let oxy_molar = validation::finite_non_negative(
        ValueKind::ChromophoreConcentration,
        concentrations.oxy.in_unit::<MolePerLiter>(),
    )?;
    let deoxy_molar = validation::finite_non_negative(
        ValueKind::ChromophoreConcentration,
        concentrations.deoxy.in_unit::<MolePerLiter>(),
    )?;
    let bracket = WavelengthBracket::new(wavelength)?;
    let oxy_epsilon = bracket.evaluate(OXYHEMOGLOBIN.values);
    let deoxy_epsilon = bracket.evaluate(DEOXYHEMOGLOBIN.values);
    let per_centimetre = oxy_epsilon * oxy_molar + deoxy_epsilon * deoxy_molar;
    // TODO(aequitas#246): decadic M⁻¹·cm⁻¹·mol/L to napierian per-centimetre
    // stays this scalar until Aequitas has a level-per-length quantity.
    // TODO(aequitas#247): `oxy_epsilon` and `deoxy_epsilon` are still bare
    // decadic M⁻¹·cm⁻¹ scalars.
    let ln10 = T::from_f64(core::f64::consts::LN_10);
    InteractionCoefficient::new(ReciprocalLength::from_unit::<PerCentimeter>(
        ln10 * per_centimetre,
    ))
}

#[cfg(test)]
mod tests;
