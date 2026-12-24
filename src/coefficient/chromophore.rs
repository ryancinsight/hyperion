//! Chromophore molar-extinction spectra and the absorption they imply.
//!
//! Hyperion owns optical coefficients, so the reference spectra that produce
//! them belong here rather than in an integrator's leaf crate (ADR 0001,
//! chromophore revision).
//!
//! The visible band retains sparse source knots. From 650 nm onward the
//! original 2 nm grid supports direct indexing without allocation.

mod prahl;

use aequitas::systems::si::{quantities::ReciprocalLength, units::PerCentimeter};
use eunomia::{RealField, UnitScalar};

use super::{Absorption, InteractionCoefficient};
use crate::{TransportError, ValueKind, validation};

/// Oxyhemoglobin (`HbO₂`) molar extinction, M⁻¹·cm⁻¹ per hemoglobin molecule.
///
/// Scott Prahl's 1999 OMLC compilation presents these values in the
/// preformatted source table's `lambda`/`Hb02` columns using the 64,500 g/mol
/// molecular mass of hemoglobin ([source table][prahl]). A hemoglobin
/// molecule is the tetramer, so tetramer-molar concentrations pair with these
/// values directly; no additional per-heme-to-tetramer factor is applied.
/// The full 650–1000 nm table was checked on 2026-12-24.
///
/// [prahl]: https://omlc.org/spectra/hemoglobin/summary.html
const OXYHEMOGLOBIN_SAMPLES: &[(u16, f64)] = &[
    (450, 62_816.0),
    (474, 30_113.6),
    (500, 20_932.8),
    (524, 29_269.2),
    (532, 43_876.0),
    (550, 43_016.0),
    (574, 53_308.0),
    (600, 3_200.0),
    (624, 774.0),
    (650, prahl::OXY[0]),
];

/// Deoxyhemoglobin (Hb) molar extinction, M⁻¹·cm⁻¹ per hemoglobin molecule.
/// These values are transcribed from the source table's `lambda`/`Hb` columns;
/// the source and molecular/tetramer normalization are those of
/// [`OXYHEMOGLOBIN_SAMPLES`].
const DEOXYHEMOGLOBIN_SAMPLES: &[(u16, f64)] = &[
    (450, 103_292.0),
    (474, 15_048.4),
    (500, 20_862.0),
    (524, 34_397.6),
    (532, 40_584.0),
    (550, 53_412.0),
    (574, 41_716.0),
    (600, 14_677.2),
    (624, 5_906.8),
    (650, prahl::DEOXY[0]),
];

/// A tabulated molar-extinction spectrum, sampled in ascending wavelength.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtinctionSpectrum {
    samples: &'static [(u16, f64)],
    infrared: &'static [f64; 176],
}

/// Oxyhemoglobin spectrum.
pub const OXYHEMOGLOBIN: ExtinctionSpectrum = ExtinctionSpectrum {
    samples: OXYHEMOGLOBIN_SAMPLES,
    infrared: &prahl::OXY,
};

/// Deoxyhemoglobin spectrum.
pub const DEOXYHEMOGLOBIN: ExtinctionSpectrum = ExtinctionSpectrum {
    samples: DEOXYHEMOGLOBIN_SAMPLES,
    infrared: &prahl::DEOXY,
};

impl ExtinctionSpectrum {
    /// Inclusive wavelength bounds of the table, in nanometres.
    #[must_use]
    pub const fn wavelength_bounds_nm(&self) -> (u16, u16) {
        (self.samples[0].0, 1000)
    }

    /// Natural absorption coefficient at a tetramer concentration of 1 mol/L.
    ///
    /// Multiply its value in m⁻¹ by the concentration in mol/L to obtain
    /// the coefficient for exponential attenuation. The tabulated extinction
    /// uses base ten and centimetres.
    ///
    /// # Errors
    ///
    /// Returns the wavelength error from [`Self::molar_extinction`] or an
    /// invalid coefficient error if the result overflows the scalar type.
    pub fn absorption_at_one_molar<T: RealField + UnitScalar>(
        &self,
        wavelength_nm: T,
    ) -> Result<InteractionCoefficient<T, Absorption>, TransportError<T>> {
        natural_absorption(self.molar_extinction(wavelength_nm)?)
    }

    /// Decadic molar extinction at `wavelength_nm`, linearly interpolated between the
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
        let (low, high) = self.wavelength_bounds_nm();
        let nm = wavelength_nm.to_f64();
        if !(f64::from(low)..=f64::from(high)).contains(&nm) {
            return Err(TransportError::WavelengthOutOfRange {
                value: wavelength_nm,
                minimum: T::from_f64(f64::from(low)),
                maximum: T::from_f64(f64::from(high)),
            });
        }

        if nm >= 650.0 {
            return Ok(T::from_f64(self.infrared_value(nm)));
        }

        let mut previous = self.samples[0];
        for &(sample_nm, epsilon) in self.samples {
            let sample = T::from_f64(f64::from(sample_nm));
            if sample == wavelength_nm {
                return Ok(T::from_f64(epsilon));
            }
            if sample > wavelength_nm {
                let (lower_nm, lower_eps) = previous;
                let lower = T::from_f64(f64::from(lower_nm));
                let span = sample - lower;
                let t = (wavelength_nm - lower) / span;
                let lower_eps = T::from_f64(lower_eps);
                return Ok(lower_eps + t * (T::from_f64(epsilon) - lower_eps));
            }
            previous = (sample_nm, epsilon);
        }
        // The bounds check above guarantees a bracketing sample was found.
        Ok(T::from_f64(self.samples[self.samples.len() - 1].1))
    }

    // The caller checks the inclusive bounds. Interpolate in f64 so even a
    // representable query immediately below a knot keeps its fractional part.
    fn infrared_value(&self, nm: f64) -> f64 {
        let position = (nm - 650.0) * 0.5;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "floor of a finite grid coordinate in 0..=175"
        )]
        let lower = position as u16;
        let i = usize::from(lower);
        let left = self.infrared[i];
        if i == self.infrared.len() - 1 {
            return left;
        }
        left + (position - f64::from(lower)) * (self.infrared[i + 1] - left)
    }
}

fn natural_absorption<T: RealField + UnitScalar>(
    decadic_per_cm: T,
) -> Result<InteractionCoefficient<T, Absorption>, TransportError<T>> {
    InteractionCoefficient::new(ReciprocalLength::from_unit::<PerCentimeter>(
        T::from_f64(core::f64::consts::LN_10) * decadic_per_cm,
    ))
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
    let oxy_epsilon = OXYHEMOGLOBIN.molar_extinction(wavelength_nm)?;
    let deoxy_epsilon = DEOXYHEMOGLOBIN.molar_extinction(wavelength_nm)?;
    let per_centimetre = oxy_epsilon * oxy_molar + deoxy_epsilon * deoxy_molar;
    natural_absorption(per_centimetre)
}

#[cfg(test)]
mod tests;
