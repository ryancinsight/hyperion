//! Chromophore molar-extinction spectra and the absorption they imply.
//!
//! Hyperion owns optical coefficients, so the reference spectra that produce
//! them belong here rather than in an integrator's leaf crate (ADR 0001,
//! chromophore revision).
//!
//! Spectra are tabulated, not analytic: each is a `&'static` table of
//! molar extinction samples, read without allocating, which is
//! what lets this compile under `no_std`.

use aequitas::systems::si::{quantities::ReciprocalLength, units::PerCentimeter};
use eunomia::{RealField, UnitScalar};

use super::{Absorption, InteractionCoefficient};
use crate::{TransportError, ValueKind, validation};

// Prahl/OMLC, summary.html, columns Hb02 and Hb. Retain the original
// visible samples through the shared 650 nm boundary. In the near infrared
// keep every 2 nm sample, including the narrow deoxy peak near 760 nm.
const START: u16 = 650;
const END: u16 = 1000;
const STEP: u16 = 2;
type NearInfrared = [f64; ((END - START) / STEP + 1) as usize];

/// Oxyhemoglobin (`HbO₂`) molar extinction, M⁻¹·cm⁻¹ per hemoglobin molecule.
///
/// Scott Prahl's OMLC compilation presents these values in the
/// preformatted source table's `lambda`/`Hb02` columns using the 64,500 g/mol
/// molecular mass of hemoglobin ([source table][prahl]). A hemoglobin
/// molecule is the tetramer, so tetramer-molar concentrations pair with these
/// values directly; no additional per-heme-to-tetramer factor is applied.
/// The 650–1000 nm grid uses all 176 rows in that band.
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
    (START, OXYHEMOGLOBIN_NIR[0]),
];

const OXYHEMOGLOBIN_NIR: NearInfrared = [
    368.0, 356.8, 345.6, 335.2, 325.6, 319.6, 314.0, 308.4, 302.8, 298.0, 294.0, 290.0, 285.6,
    282.0, 279.2, 277.6, 276.0, 274.4, 272.8, 274.4, 276.0, 277.6, 279.2, 282.0, 286.0, 290.0,
    294.0, 298.0, 302.8, 308.4, 314.0, 319.6, 325.2, 332.0, 340.0, 348.0, 356.0, 364.0, 372.4,
    381.2, 390.0, 398.8, 407.6, 418.8, 432.4, 446.0, 459.6, 473.2, 487.6, 502.8, 518.0, 533.2,
    548.4, 562.0, 574.0, 586.0, 598.0, 610.0, 622.8, 636.4, 650.0, 663.6, 677.2, 689.2, 699.6,
    710.0, 720.4, 730.8, 740.0, 748.0, 756.0, 764.0, 772.0, 786.4, 807.2, 816.0, 828.0, 836.0,
    844.0, 856.0, 864.0, 872.0, 880.0, 887.2, 901.6, 916.0, 930.4, 944.8, 956.4, 965.2, 974.0,
    982.8, 991.6, 1001.2, 1011.6, 1022.0, 1032.4, 1042.8, 1050.0, 1054.0, 1058.0, 1062.0, 1066.0,
    1072.8, 1082.4, 1092.0, 1101.6, 1111.2, 1118.4, 1123.2, 1128.0, 1132.8, 1137.6, 1142.8, 1148.4,
    1154.0, 1159.6, 1165.2, 1170.0, 1174.0, 1178.0, 1182.0, 1186.0, 1190.0, 1194.0, 1198.0, 1202.0,
    1206.0, 1209.2, 1211.6, 1214.0, 1216.4, 1218.8, 1220.8, 1222.4, 1224.0, 1225.6, 1227.2, 1226.8,
    1224.4, 1222.0, 1219.6, 1217.2, 1215.6, 1214.8, 1214.0, 1213.2, 1212.4, 1210.4, 1207.2, 1204.0,
    1200.8, 1197.6, 1194.0, 1190.0, 1186.0, 1182.0, 1178.0, 1173.2, 1167.6, 1162.0, 1156.4, 1150.8,
    1144.0, 1136.0, 1128.0, 1120.0, 1112.0, 1102.4, 1091.2, 1080.0, 1068.8, 1057.6, 1046.4, 1035.2,
    1024.0,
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
    (START, DEOXYHEMOGLOBIN_NIR[0]),
];

const DEOXYHEMOGLOBIN_NIR: NearInfrared = [
    3750.12, 3642.64, 3535.16, 3427.68, 3320.2, 3226.56, 3140.28, 3053.96, 2967.68, 2881.4,
    2795.12, 2708.84, 2627.64, 2554.4, 2481.16, 2407.92, 2334.68, 2261.48, 2188.24, 2115.0,
    2051.96, 2000.48, 1949.04, 1897.56, 1846.08, 1794.28, 1741.0, 1687.76, 1634.48, 1583.52,
    1540.48, 1497.4, 1454.36, 1411.32, 1368.28, 1325.88, 1285.16, 1244.44, 1203.68, 1152.8, 1102.2,
    1102.2, 1102.2, 1101.76, 1100.48, 1115.88, 1161.64, 1207.4, 1266.04, 1333.24, 1405.24, 1515.32,
    1541.76, 1560.48, 1560.48, 1548.52, 1508.44, 1459.56, 1410.52, 1361.32, 1311.88, 1262.44,
    1213.0, 1163.56, 1114.8, 1075.44, 1036.08, 996.72, 957.36, 921.8, 890.8, 859.8, 828.8, 802.96,
    782.36, 761.72, 743.84, 737.08, 730.28, 723.52, 717.08, 711.84, 706.6, 701.32, 696.08, 693.76,
    693.6, 693.48, 693.32, 693.2, 693.04, 692.92, 692.76, 692.64, 692.48, 692.36, 692.2, 691.96,
    691.76, 691.52, 691.32, 691.08, 690.88, 690.64, 692.44, 694.32, 696.2, 698.04, 699.92, 701.8,
    705.84, 709.96, 714.08, 718.2, 722.32, 726.44, 729.84, 733.2, 736.6, 739.96, 743.6, 747.24,
    750.88, 754.52, 758.16, 761.84, 765.04, 767.44, 769.8, 772.16, 774.56, 776.92, 778.4, 778.04,
    777.72, 777.36, 777.04, 776.64, 772.36, 768.08, 763.84, 752.28, 737.56, 722.88, 708.16, 693.44,
    678.72, 660.52, 641.08, 621.64, 602.24, 583.4, 568.92, 554.48, 540.04, 525.56, 511.12, 495.36,
    473.32, 451.32, 429.32, 415.28, 402.28, 389.288, 374.944, 359.656, 344.372, 329.084, 313.796,
    298.508, 283.22, 267.932, 252.648, 237.36, 222.072, 206.784,
];

/// A tabulated molar-extinction spectrum, sampled in ascending wavelength.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtinctionSpectrum {
    samples: &'static [(u16, f64)],
    nir: &'static NearInfrared,
}

/// Oxyhemoglobin spectrum.
pub const OXYHEMOGLOBIN: ExtinctionSpectrum = ExtinctionSpectrum {
    samples: OXYHEMOGLOBIN_SAMPLES,
    nir: &OXYHEMOGLOBIN_NIR,
};

/// Deoxyhemoglobin spectrum.
pub const DEOXYHEMOGLOBIN: ExtinctionSpectrum = ExtinctionSpectrum {
    samples: DEOXYHEMOGLOBIN_SAMPLES,
    nir: &DEOXYHEMOGLOBIN_NIR,
};

impl ExtinctionSpectrum {
    /// Inclusive wavelength bounds of the table, in nanometres.
    #[must_use]
    pub const fn wavelength_bounds_nm(&self) -> (u16, u16) {
        // Both tables are non-empty consts; indexing is in bounds by
        // construction, and the samples are ascending.
        (self.samples[0].0, END)
    }

    // Precondition: wavelength_nm lies in [START, END]. Clamp only the
    // second index at the upper endpoint. A zero fraction returns the knot.
    #[inline]
    fn interpolate_nir<T: RealField>(&self, wavelength_nm: T) -> T {
        let position =
            (wavelength_nm - T::from_f64(f64::from(START))) / T::from_f64(f64::from(STEP));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "range check ensures a finite index in 0..=175"
        )]
        let lower = position.to_f64() as u16;
        let i = usize::from(lower);
        let left = T::from_f64(self.nir[i]);
        let right = T::from_f64(self.nir[(i + 1).min(self.nir.len() - 1)]);
        left + (position - T::from_f64(f64::from(lower))) * (right - left)
    }

    /// Natural absorption at one mole of haemoglobin tetramers per litre.
    ///
    /// Express the result in inverse metres for the numerical value in
    /// m⁻¹/M. Use [`Self::molar_extinction`] for decadic cm⁻¹/M.
    ///
    /// # Errors
    /// Rejects non-finite wavelengths or values outside the table.
    #[inline]
    pub fn absorption_at_one_molar<T: RealField + UnitScalar>(
        &self,
        wavelength_nm: T,
    ) -> Result<ReciprocalLength<T>, TransportError<T>> {
        // Linear interpolation between finite, positive knots is bounded.
        // Only the mixed law below accepts arbitrary user concentrations.
        Ok(natural_absorption(self.molar_extinction(wavelength_nm)?))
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
    #[inline]
    pub fn molar_extinction<T: RealField>(&self, wavelength_nm: T) -> Result<T, TransportError<T>> {
        if wavelength_nm >= T::from_f64(f64::from(START))
            && wavelength_nm <= T::from_f64(f64::from(END))
        {
            return Ok(self.interpolate_nir(wavelength_nm));
        }
        self.visible_extinction(wavelength_nm)
    }

    fn visible_extinction<T: RealField>(&self, wavelength_nm: T) -> Result<T, TransportError<T>> {
        let (low, high) = self.wavelength_bounds_nm();
        let minimum = T::from_f64(f64::from(low));
        let maximum = T::from_f64(f64::from(high));
        if !(wavelength_nm >= minimum && wavelength_nm <= maximum) {
            return Err(TransportError::WavelengthOutOfRange {
                value: wavelength_nm,
                minimum,
                maximum,
            });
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
    InteractionCoefficient::new(natural_absorption(per_centimetre))
}

fn natural_absorption<T: RealField + UnitScalar>(decadic_per_cm: T) -> ReciprocalLength<T> {
    let natural_per_cm = T::from_f64(core::f64::consts::LN_10) * decadic_per_cm;
    ReciprocalLength::from_unit::<PerCentimeter>(natural_per_cm)
}

#[cfg(test)]
mod tests;
