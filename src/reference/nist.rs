use aequitas::systems::si::{
    quantities::{AreaPerMass, Energy},
    units::{MegaElectronVolt, SquareCentimeterPerGram},
};
use eunomia::{FloatElement, RealField, UnitScalar};

use super::nist_data::{
    CORTICAL_BONE_TABLE, DRY_AIR_TABLE, KNOT_COUNT, KNOTS_BASE_JOULE, LIQUID_WATER_TABLE, LN_KNOTS,
    MAXIMUM_ENERGY_MEV, MINIMUM_ENERGY_MEV, NistTable, PHOTON_ENERGY_MEV,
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
    /// arithmetic. Each material stores its spline curvature and uses the
    /// shared energy grid. A query performs no tridiagonal solve.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::PhotonEnergyOutOfRange`] outside the inclusive
    /// 0.01–20 `MeV` interval and [`TransportError::DerivedNonFinite`] if
    /// interpolation produces a non-finite coefficient.
    #[inline]
    pub fn at<T: RealField + UnitScalar>(
        self,
        energy: PhotonEnergy<T>,
    ) -> Result<MassAttenuation<T>, TransportError<T>> {
        let table = self.table();
        let value = with_energy(
            energy,
            |index| table.coefficient(index),
            |upper, weights, span| interpolate(upper, weights, span, table),
        )?;
        checked_mass_attenuation(value)
    }

    const fn table(self) -> &'static NistTable<KNOT_COUNT> {
        match self {
            Self::DryAir => &DRY_AIR_TABLE,
            Self::LiquidWater => &LIQUID_WATER_TABLE,
            Self::CorticalBone => &CORTICAL_BONE_TABLE,
        }
    }
}

/// One photon energy prepared for repeated queries against the embedded NIST tables.
///
/// The tables share an energy grid. Preparing once resolves the bracket and,
/// between knots, evaluates the two native-precision interpolation weights.
/// A prepared value owns no table or heap storage.
///
/// ```
/// use aequitas::systems::si::{quantities::Energy, units::MegaElectronVolt};
/// use hyperion::{quantity::PhotonEnergy, reference::{NistMassAttenuationTable, PreparedNistEnergy}};
///
/// let energy = PhotonEnergy::new(Energy::from_unit::<MegaElectronVolt>(1.1_f64))?;
/// let query = PreparedNistEnergy::new(energy)?;
/// let water = query.at(NistMassAttenuationTable::LiquidWater)?;
/// let bone = query.at(NistMassAttenuationTable::CorticalBone)?;
/// # let _ = (water, bone);
/// # Ok::<(), hyperion::TransportError<f64>>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct PreparedNistEnergy<T> {
    bracket: Bracket<T>,
}

#[derive(Clone, Copy, Debug)]
enum Bracket<T> {
    Knot(u8),
    Between { upper: u8, weights: Weights<T> },
}

#[derive(Clone, Copy, Debug)]
struct Weights<T> {
    lower: T,
    upper: T,
}

impl<T: RealField + UnitScalar> PreparedNistEnergy<T> {
    /// Prepare an energy on the inclusive 0.01–20 `MeV` grid shared by the NIST tables.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::PhotonEnergyOutOfRange`] outside the inclusive range.
    #[inline]
    pub fn new(energy: PhotonEnergy<T>) -> Result<Self, TransportError<T>> {
        let bracket = with_energy(
            energy,
            |index| Bracket::Knot(compact_index(index)),
            |upper, weights, _| Bracket::Between {
                upper: compact_index(upper),
                weights,
            },
        )?;
        Ok(Self { bracket })
    }

    /// Evaluate one material's mass attenuation at the prepared energy.
    ///
    /// Returns the same result as [`NistMassAttenuationTable::at`].
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::DerivedNonFinite`] for a non-finite interpolant
    /// or [`TransportError::InvalidValue`] if conversion does not yield a
    /// finite, non-negative coefficient.
    #[inline]
    pub fn at(
        &self,
        material: NistMassAttenuationTable,
    ) -> Result<MassAttenuation<T>, TransportError<T>> {
        let table = material.table();
        let value = match self.bracket {
            Bracket::Knot(index) => table.coefficient(usize::from(index)),
            Bracket::Between { upper, weights } => {
                let upper = usize::from(upper);
                let [lower_energy, upper_energy] = log_knot_bounds::<T>(upper);
                let span = upper_energy - lower_energy;
                interpolate(upper, weights, span, table)
            }
        };
        checked_mass_attenuation(value)
    }
}

fn compact_index(index: usize) -> u8 {
    u8::try_from(index).expect("NIST knot index fits in u8")
}

/// Share grid admission and bracket calculation. The one-shot query
/// evaluates immediately, and preparation stores only the reusable weights.
#[inline]
fn with_energy<T: RealField + UnitScalar, Output>(
    energy: PhotonEnergy<T>,
    at_knot: impl FnOnce(usize) -> Output,
    between: impl FnOnce(usize, Weights<T>, T) -> Output,
) -> Result<Output, TransportError<T>> {
    let energy_base = energy.into_quantity().into_base();
    let minimum_base: T = <T as FloatElement>::from_f64(KNOTS_BASE_JOULE[0]);
    let maximum_base: T = <T as FloatElement>::from_f64(KNOTS_BASE_JOULE[KNOT_COUNT - 1]);
    if energy_base < minimum_base || energy_base > maximum_base {
        return Err(TransportError::PhotonEnergyOutOfRange {
            value: energy.into_quantity(),
            minimum: Energy::from_unit::<MegaElectronVolt>(<T as FloatElement>::from_f64(
                MINIMUM_ENERGY_MEV,
            )),
            maximum: Energy::from_unit::<MegaElectronVolt>(<T as FloatElement>::from_f64(
                MAXIMUM_ENERGY_MEV,
            )),
        });
    }

    let upper = upper_knot(energy_base);
    if energy_base == knot_energy_base(PHOTON_ENERGY_MEV[upper]) {
        return Ok(at_knot(upper));
    }
    let [lower_energy, upper_energy] = log_knot_bounds::<T>(upper);
    let energy = energy_base.ln();
    let span = upper_energy - lower_energy;
    let weights = Weights {
        lower: (upper_energy - energy) / span,
        upper: (energy - lower_energy) / span,
    };
    Ok(between(upper, weights, span))
}

#[inline]
fn checked_mass_attenuation<T: RealField + UnitScalar>(
    value: T,
) -> Result<MassAttenuation<T>, TransportError<T>> {
    let finite = validation::derived_finite(TransportLaw::NistInterpolation, value)?;
    MassAttenuation::new(AreaPerMass::from_unit::<SquareCentimeterPerGram>(finite))
}

/// Index of the first knot at or above `energy_base`.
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
/// Both query paths supply the native weights and log-energy span.
#[inline]
fn interpolate<T: RealField>(
    upper: usize,
    weights: Weights<T>,
    span: T,
    table: &NistTable<KNOT_COUNT>,
) -> T {
    let lower = upper - 1;
    let Weights {
        lower: lower_weight,
        upper: upper_weight,
    } = weights;
    let lower_coefficient: T = table.coefficient(lower);
    let upper_coefficient: T = table.coefficient(upper);
    let lower_second = <T as FloatElement>::from_f64(table.second_derivatives[lower]);
    let upper_second = <T as FloatElement>::from_f64(table.second_derivatives[upper]);
    let six = T::from_count(6);
    let curvature = ((lower_weight * lower_weight * lower_weight - lower_weight) * lower_second
        + (upper_weight * upper_weight * upper_weight - upper_weight) * upper_second)
        * span
        * span
        / six;
    (lower_weight * lower_coefficient.ln() + upper_weight * upper_coefficient.ln() + curvature)
        .exp()
}

#[inline]
fn log_knot_bounds<T: RealField>(upper: usize) -> [T; 2] {
    [LN_KNOTS[upper - 1], LN_KNOTS[upper]].map(<T as FloatElement>::from_f64)
}

impl NistTable<KNOT_COUNT> {
    #[inline]
    fn coefficient<T: FloatElement>(&self, index: usize) -> T {
        <T as FloatElement>::from_f64(self.coefficients[index])
    }
}

fn knot_energy_base<T: RealField + UnitScalar>(energy_mev: f64) -> T {
    Energy::from_unit::<MegaElectronVolt>(<T as FloatElement>::from_f64(energy_mev)).into_base()
}

#[cfg(test)]
mod tests;
