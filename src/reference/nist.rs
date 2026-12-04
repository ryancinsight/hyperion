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
mod tests;
