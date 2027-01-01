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

const WAVELENGTHS_NM: [u16; 185] = [
    450, 474, 500, 524, 532, 550, 574, 600, 624, 650, 652, 654, 656, 658, 660, 662, 664, 666, 668,
    670, 672, 674, 676, 678, 680, 682, 684, 686, 688, 690, 692, 694, 696, 698, 700, 702, 704, 706,
    708, 710, 712, 714, 716, 718, 720, 722, 724, 726, 728, 730, 732, 734, 736, 738, 740, 742, 744,
    746, 748, 750, 752, 754, 756, 758, 760, 762, 764, 766, 768, 770, 772, 774, 776, 778, 780, 782,
    784, 786, 788, 790, 792, 794, 796, 798, 800, 802, 804, 806, 808, 810, 812, 814, 816, 818, 820,
    822, 824, 826, 828, 830, 832, 834, 836, 838, 840, 842, 844, 846, 848, 850, 852, 854, 856, 858,
    860, 862, 864, 866, 868, 870, 872, 874, 876, 878, 880, 882, 884, 886, 888, 890, 892, 894, 896,
    898, 900, 902, 904, 906, 908, 910, 912, 914, 916, 918, 920, 922, 924, 926, 928, 930, 932, 934,
    936, 938, 940, 942, 944, 946, 948, 950, 952, 954, 956, 958, 960, 962, 964, 966, 968, 970, 972,
    974, 976, 978, 980, 982, 984, 986, 988, 990, 992, 994, 996, 998, 1000,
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
/// The 650–1000 nm grid retains all 176 rows (2 nm step) in that band.
/// The page was retrieved on 2026-08-20.
///
/// [prahl]: https://omlc.org/spectra/hemoglobin/summary.html
const OXYHEMOGLOBIN_VALUES: SpectrumValues = [
    62_816.0, 30_113.6, 20_932.8, 29_269.2, 43_876.0, 43_016.0, 53_308.0, 3200.0, 774.0, 368.0,
    356.8, 345.6, 335.2, 325.6, 319.6, 314.0, 308.4, 302.8, 298.0, 294.0, 290.0, 285.6, 282.0,
    279.2, 277.6, 276.0, 274.4, 272.8, 274.4, 276.0, 277.6, 279.2, 282.0, 286.0, 290.0, 294.0,
    298.0, 302.8, 308.4, 314.0, 319.6, 325.2, 332.0, 340.0, 348.0, 356.0, 364.0, 372.4, 381.2,
    390.0, 398.8, 407.6, 418.8, 432.4, 446.0, 459.6, 473.2, 487.6, 502.8, 518.0, 533.2, 548.4,
    562.0, 574.0, 586.0, 598.0, 610.0, 622.8, 636.4, 650.0, 663.6, 677.2, 689.2, 699.6, 710.0,
    720.4, 730.8, 740.0, 748.0, 756.0, 764.0, 772.0, 786.4, 807.2, 816.0, 828.0, 836.0, 844.0,
    856.0, 864.0, 872.0, 880.0, 887.2, 901.6, 916.0, 930.4, 944.8, 956.4, 965.2, 974.0, 982.8,
    991.6, 1001.2, 1011.6, 1022.0, 1032.4, 1042.8, 1050.0, 1054.0, 1058.0, 1062.0, 1066.0, 1072.8,
    1082.4, 1092.0, 1101.6, 1111.2, 1118.4, 1123.2, 1128.0, 1132.8, 1137.6, 1142.8, 1148.4, 1154.0,
    1159.6, 1165.2, 1170.0, 1174.0, 1178.0, 1182.0, 1186.0, 1190.0, 1194.0, 1198.0, 1202.0, 1206.0,
    1209.2, 1211.6, 1214.0, 1216.4, 1218.8, 1220.8, 1222.4, 1224.0, 1225.6, 1227.2, 1226.8, 1224.4,
    1222.0, 1219.6, 1217.2, 1215.6, 1214.8, 1214.0, 1213.2, 1212.4, 1210.4, 1207.2, 1204.0, 1200.8,
    1197.6, 1194.0, 1190.0, 1186.0, 1182.0, 1178.0, 1173.2, 1167.6, 1162.0, 1156.4, 1150.8, 1144.0,
    1136.0, 1128.0, 1120.0, 1112.0, 1102.4, 1091.2, 1080.0, 1068.8, 1057.6, 1046.4, 1035.2, 1024.0,
];

/// Deoxyhemoglobin (Hb) molar extinction, M⁻¹·cm⁻¹ per hemoglobin molecule.
/// These values are transcribed from the source table's `lambda`/`Hb` columns;
/// the source and molecular/tetramer normalization are those of
/// [`OXYHEMOGLOBIN_VALUES`].
const DEOXYHEMOGLOBIN_VALUES: SpectrumValues = [
    103_292.0, 15_048.4, 20_862.0, 34_397.6, 40_584.0, 53_412.0, 41_716.0, 14_677.2, 5906.8,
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
    let ln10 = T::LN_10;
    InteractionCoefficient::new(ReciprocalLength::from_unit::<PerCentimeter>(
        ln10 * per_centimetre,
    ))
}

#[cfg(test)]
mod tests;
