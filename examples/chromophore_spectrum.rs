//! Evaluate a typed hemoglobin spectrum at a sub-nanometre wavelength.

#![expect(clippy::print_stdout, reason = "example stdout is the deliverable")]

use aequitas::systems::si::{
    quantities::{Length, MolarConcentration},
    units::{MolePerLiter, Nanometer, PerMeter},
};
use hyperion::coefficient::{HemoglobinConcentrations, OXYHEMOGLOBIN, hemoglobin_absorption};

fn main() -> Result<(), hyperion::TransportError<f64>> {
    let wavelength = Length::from_unit::<Nanometer>(812.5_f64);
    let wavelength_nm = wavelength.in_unit::<Nanometer>();
    let extinction = OXYHEMOGLOBIN.molar_extinction(wavelength)?;
    let concentration = MolarConcentration::from_unit::<MolePerLiter>(5.0e-4);
    let absorption = hemoglobin_absorption(
        wavelength,
        HemoglobinConcentrations {
            oxy: concentration,
            deoxy: concentration,
        },
    )?;

    println!("HbO₂ extinction at {wavelength_nm:.1} nm: {extinction:.3} M⁻¹·cm⁻¹");
    println!(
        "mixed hemoglobin absorption: {:.3} m⁻¹",
        absorption.in_unit::<PerMeter>()
    );
    Ok(())
}
