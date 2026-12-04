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

use aequitas::systems::si::{quantities::ReciprocalLength, units::PerCentimeter};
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
    /// Inclusive wavelength bounds of the table, in nanometres.
    #[must_use]
    pub const fn wavelength_bounds_nm(&self) -> (u16, u16) {
        WAVELENGTH_BOUNDS_NM
    }

    /// Molar extinction at `wavelength_nm`, linearly interpolated between the
    /// two bracketing samples, in M⁻¹·cm⁻¹.
    ///
    /// Interpolation is done in continuous wavelength. Quantising the query to
    /// the nearest tabulated nanometre first — as the integrator-side
    /// implementation did — discards sub-nanometre resolution, which matters
    /// near the steep Soret band below 600 nm where neighbouring samples
    /// differ by more than an order of magnitude.
    ///
    /// # Errors
    ///
    /// [`TransportError::WavelengthOutOfRange`] when `wavelength_nm` falls
    /// outside the table. The bounds are the measured range; extrapolating
    /// past them would return a number the source data does not support, so
    /// this rejects instead of clamping.
    pub fn molar_extinction<T: RealField>(&self, wavelength_nm: T) -> Result<T, TransportError<T>> {
        Ok(WavelengthBracket::new(wavelength_nm)?.evaluate(self.values))
    }
}

enum WavelengthBracket<T> {
    Knot(usize),
    Between { upper: usize, fraction: T },
}

impl<T: RealField> WavelengthBracket<T> {
    fn new(wavelength_nm: T) -> Result<Self, TransportError<T>> {
        let (low, high) = WAVELENGTH_BOUNDS_NM;
        let minimum = T::from_f64(f64::from(low));
        let maximum = T::from_f64(f64::from(high));
        if !(wavelength_nm >= minimum && wavelength_nm <= maximum) {
            return Err(TransportError::WavelengthOutOfRange {
                value: wavelength_nm,
                minimum,
                maximum,
            });
        }

        let upper =
            WAVELENGTHS_NM.partition_point(|&nm| T::from_f64(f64::from(nm)) < wavelength_nm);
        let sample = T::from_f64(f64::from(WAVELENGTHS_NM[upper]));
        if sample == wavelength_nm {
            return Ok(Self::Knot(upper));
        }
        // The bounded query either matched the first knot or has a lower neighbor.
        let lower = T::from_f64(f64::from(WAVELENGTHS_NM[upper - 1]));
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

/// Absorption coefficient of hemoglobin at `wavelength_nm`, from tetramer-molar
/// oxy and deoxy concentrations in mol/L.
///
/// Beer-Lambert, with the centimetre-based tabulation converted to SI:
///
/// ```text
/// mu_a [m^-1] = ln(10) * (eps_HbO2 * c_HbO2 + eps_Hb * c_Hb) [M^-1 cm^-1 * mol/L] * 100 [cm/m]
/// ```
///
/// # Errors
///
/// [`TransportError::WavelengthOutOfRange`] when the wavelength is outside the
/// tabulated range, and [`TransportError::InvalidValue`] when the resulting
/// coefficient is negative or non-finite — which a negative concentration
/// produces.
pub fn hemoglobin_absorption<T: RealField + UnitScalar>(
    wavelength_nm: T,
    oxy_molar: T,
    deoxy_molar: T,
) -> Result<InteractionCoefficient<T, Absorption>, TransportError<T>> {
    let oxy_molar =
        validation::finite_non_negative(ValueKind::ChromophoreConcentration, oxy_molar)?;
    let deoxy_molar =
        validation::finite_non_negative(ValueKind::ChromophoreConcentration, deoxy_molar)?;
    let bracket = WavelengthBracket::new(wavelength_nm)?;
    let oxy_epsilon = bracket.evaluate(OXYHEMOGLOBIN.values);
    let deoxy_epsilon = bracket.evaluate(DEOXYHEMOGLOBIN.values);
    let per_centimetre = oxy_epsilon * oxy_molar + deoxy_epsilon * deoxy_molar;
    let ln10 = T::from_f64(core::f64::consts::LN_10);
    InteractionCoefficient::new(ReciprocalLength::from_unit::<PerCentimeter>(
        ln10 * per_centimetre,
    ))
}

#[cfg(test)]
mod tests;
