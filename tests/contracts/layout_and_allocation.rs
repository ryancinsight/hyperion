//! Representation and allocation invariants.
//!
//! Allocation windows count allocations made by the measuring thread only. A
//! process-wide counter is invalid here: libtest runs each test body on a
//! spawned thread while its main thread keeps inserting the running test into
//! its bookkeeping collections, so a process-wide window can absorb those
//! allocations and fail for reasons unrelated to the code under measurement.

use core::mem::{align_of, size_of};
use std::alloc::System;

use crate::support::{coefficient, fluence, path};
use aequitas::systems::si::quantities::{
    AreaPerMass, Dimensionless, Energy, EnergyPerArea, Length, ReciprocalLength,
};
use hyperion::{
    coefficient::{Absorption, EffectiveAttenuation, InteractionCoefficient, MassAttenuation},
    quantity::{
        Anisotropy, EnergyFluence, OpticalDepth, PathLength, PhotonEnergy, SingleScatteringAlbedo,
        Transmission, TransportAlbedo,
    },
    reference::PreparedNistEnergy,
    transport::{DiffusionCoefficients, OpticalDiffusionCoefficient, planar_fluence_at_depth},
};
use mnemosyne::counting::{AllocationDelta, CountingAllocator, measure};

#[global_allocator]
static ALLOCATOR: CountingAllocator<System> = CountingAllocator::new(System);

#[test]
fn transparent_domain_types_preserve_quantity_layout() {
    assert_eq!(size_of::<Absorption>(), 0);
    assert_eq!(
        size_of::<hyperion::coefficient::OpticalCoefficients<f64>>(),
        2 * size_of::<f64>()
    );
    assert_eq!(
        size_of::<hyperion::coefficient::ExtinctionSpectrum>(),
        size_of::<&f64>()
    );
    assert_eq!(
        size_of::<InteractionCoefficient<f64, Absorption>>(),
        size_of::<ReciprocalLength<f64>>()
    );
    assert_eq!(
        align_of::<InteractionCoefficient<f64, Absorption>>(),
        align_of::<ReciprocalLength<f64>>()
    );
    assert_eq!(
        size_of::<MassAttenuation<f32>>(),
        size_of::<AreaPerMass<f32>>()
    );
    assert_eq!(
        size_of::<Anisotropy<f64>>(),
        size_of::<Dimensionless<f64>>()
    );
    assert_eq!(
        size_of::<OpticalDepth<f32>>(),
        size_of::<Dimensionless<f32>>()
    );
    assert_eq!(
        size_of::<Transmission<f64>>(),
        size_of::<Dimensionless<f64>>()
    );
    assert_eq!(
        size_of::<SingleScatteringAlbedo<f64>>(),
        size_of::<Dimensionless<f64>>()
    );
    assert_eq!(
        size_of::<TransportAlbedo<f32>>(),
        size_of::<Dimensionless<f32>>()
    );
    assert_eq!(size_of::<PathLength<f64>>(), size_of::<Length<f64>>());
    assert_eq!(size_of::<PhotonEnergy<f32>>(), size_of::<Energy<f32>>());
    assert_eq!(
        size_of::<EnergyFluence<f64>>(),
        size_of::<EnergyPerArea<f64>>()
    );
    assert_eq!(
        size_of::<OpticalDiffusionCoefficient<f32>>(),
        size_of::<Length<f32>>()
    );
}

#[test]
fn representative_transport_path_allocates_nothing() {
    let absorption = coefficient::<f64, Absorption>(2.0);
    let reduced = coefficient(15.0);
    let surface = fluence(12.0);
    let depth = path(0.25);

    let (result, change) = measure(|| {
        let pair = DiffusionCoefficients::new(absorption, reduced)
            .expect("fixture transport coefficient is positive");
        let attenuation: InteractionCoefficient<f64, EffectiveAttenuation> = pair
            .effective_attenuation()
            .expect("fixture attenuation is finite");
        planar_fluence_at_depth(surface, attenuation, depth)
            .expect("fixture fluence remains finite")
    });

    assert!(result.into_quantity().into_base().is_finite());
    assert_eq!(change, AllocationDelta::default());
}

#[test]
fn validated_diffusion_pair_uses_two_scalars() {
    use eunomia::{F32, F64};

    assert_eq!(
        size_of::<DiffusionCoefficients<f32>>(),
        2 * size_of::<f32>()
    );
    assert_eq!(
        size_of::<DiffusionCoefficients<f64>>(),
        2 * size_of::<f64>()
    );
    assert_eq!(
        size_of::<DiffusionCoefficients<F32>>(),
        2 * size_of::<F32>()
    );
    assert_eq!(
        size_of::<DiffusionCoefficients<F64>>(),
        2 * size_of::<F64>()
    );
}

#[test]
#[ignore = "run in release mode for matched diffusion query measurements"]
#[expect(
    clippy::print_stdout,
    reason = "the benchmark reports timing and checksums"
)]
fn validated_diffusion_query_resources() {
    use eunomia::{F32, F64, RealField, UnitScalar};
    use std::{hint::black_box, time::Instant};

    fn measure_queries<T: RealField + UnitScalar>() {
        const QUERIES: u32 = 2_000_000;
        let pairs = [1.0, 2.5, 5.0, 11.5].map(|absorption| {
            DiffusionCoefficients::new(coefficient::<T, Absorption>(absorption), coefficient(15.0))
                .expect("positive finite pair")
        });
        let ((sum, elapsed), allocations) = measure(|| {
            let begin = Instant::now();
            let mut sum = T::ZERO;
            for (_, pair) in (0..QUERIES).zip(pairs.iter().cycle()) {
                let pair = black_box(pair);
                let transport = pair.transport_coefficient().expect("finite transport");
                let albedo = pair.transport_albedo().expect("defined albedo");
                let diffusion = pair.diffusion_coefficient().expect("finite diffusion");
                sum += black_box(
                    transport.into_quantity().into_base()
                        + albedo.into_quantity().into_base()
                        + diffusion.into_quantity().into_base(),
                );
            }
            (black_box(sum), begin.elapsed().as_secs_f64())
        });
        assert!(sum.is_finite());
        assert_eq!(allocations, AllocationDelta::default());
        println!(
            "{} ns/query={:.3} checksum={sum:?} allocations=0",
            core::any::type_name::<T>(),
            1e9 * elapsed / f64::from(QUERIES)
        );
    }

    measure_queries::<f32>();
    measure_queries::<f64>();
    measure_queries::<F32>();
    measure_queries::<F64>();
}

#[expect(
    clippy::print_stdout,
    reason = "the benchmark reports timing and checksums"
)]
fn measure_reference_queries<T: eunomia::RealField, I: Copy>(
    name: &str,
    inputs: &[I],
    query: impl Fn(I) -> T,
) {
    use std::{hint::black_box, time::Instant};

    const QUERIES: u32 = 500_000;
    let ((sum, elapsed), allocations) = measure(|| {
        let start = Instant::now();
        let mut sum = T::ZERO;
        for (_, input) in (0..QUERIES).zip(inputs.iter().cycle()) {
            sum += black_box(query(black_box(*input)));
        }
        (black_box(sum), start.elapsed().as_secs_f64())
    });
    assert!(sum.is_finite());
    assert_eq!(allocations, AllocationDelta::default());
    println!(
        "{name} {} ns/query={:.3} checksum={sum:?} allocations=0",
        core::any::type_name::<T>(),
        1e9 * elapsed / f64::from(QUERIES)
    );
}

#[test]
#[ignore = "run in release mode for matched chromophore query measurements"]
fn chromophore_query_resources() {
    use aequitas::systems::si::{
        quantities::{Length, MolarConcentration},
        units::{MolePerLiter, Nanometer},
    };
    use eunomia::{F32, F64, RealField, UnitScalar};
    use hyperion::coefficient::{HemoglobinConcentrations, OXYHEMOGLOBIN, hemoglobin_absorption};
    use std::hint::black_box;

    fn measure_scalar<T: RealField + UnitScalar>() {
        let wavelengths = [450.0, 474.25, 532.0, 605.5, 702.75, 812.0, 961.5, 1000.0]
            .map(|wavelength| Length::from_unit::<Nanometer>(T::from_f64(wavelength)));
        measure_reference_queries("single", &wavelengths, |wavelength| {
            OXYHEMOGLOBIN
                .molar_extinction(wavelength)
                .expect("wavelength in range")
        });
        let [oxy, deoxy] = [1e-4, 2e-4].map(|concentration| {
            MolarConcentration::from_unit::<MolePerLiter>(T::from_f64(concentration))
        });
        measure_reference_queries("mixed", &wavelengths, |wavelength| {
            hemoglobin_absorption(
                wavelength,
                HemoglobinConcentrations {
                    oxy: black_box(oxy),
                    deoxy: black_box(deoxy),
                },
            )
            .expect("valid absorption")
            .quantity()
            .into_base()
        });
    }

    measure_scalar::<f32>();
    measure_scalar::<f64>();
    measure_scalar::<F32>();
    measure_scalar::<F64>();
}

#[test]
#[ignore = "run in release mode for matched NIST query measurements"]
fn nist_query_resources() {
    use aequitas::systems::si::units::MegaElectronVolt;
    use eunomia::{F32, F64, RealField, UnitScalar};
    use hyperion::reference::NistMassAttenuationTable;

    fn measure_scalar<T: RealField + UnitScalar>() {
        use NistMassAttenuationTable::{CorticalBone, DryAir, LiquidWater};
        for (name, energies) in [
            ("knot", [0.01, 0.08, 0.4, 1.25, 5.0, 20.0]),
            ("interpolated", [0.013, 0.09, 0.42, 1.35, 4.8, 18.0]),
        ] {
            let inputs = core::array::from_fn::<_, 6, _>(|i| {
                let energy = Energy::from_unit::<MegaElectronVolt>(T::from_f64(energies[i]));
                let energy = PhotonEnergy::new(energy).expect("positive finite energy");
                ([DryAir, LiquidWater, CorticalBone][i % 3], energy)
            });
            measure_reference_queries(name, &inputs, |(table, energy)| {
                table
                    .at(energy)
                    .expect("table energy in range")
                    .into_quantity()
                    .into_base()
            });
        }
    }

    measure_scalar::<f32>();
    measure_scalar::<f64>();
    measure_scalar::<F32>();
    measure_scalar::<F64>();
}

#[test]
fn prepared_nist_query_stores_two_weights_and_a_compact_bracket() {
    use eunomia::{F32, F64};

    assert_eq!(size_of::<PreparedNistEnergy<f32>>(), 3 * size_of::<f32>());
    assert_eq!(size_of::<PreparedNistEnergy<f64>>(), 3 * size_of::<f64>());
    assert_eq!(size_of::<PreparedNistEnergy<F32>>(), 3 * size_of::<F32>());
    assert_eq!(size_of::<PreparedNistEnergy<F64>>(), 3 * size_of::<F64>());
}

#[test]
#[ignore = "run in release mode for matched multi-material NIST query measurements"]
fn nist_three_material_resources() {
    use crate::support::photon_energy;
    use eunomia::{F32, F64, RealField, UnitScalar};
    use hyperion::reference::NistMassAttenuationTable::{CorticalBone, DryAir, LiquidWater};

    fn measure_scalar<T: RealField + UnitScalar>() {
        let materials = [DryAir, LiquidWater, CorticalBone];
        for (name, energies) in [
            ("all-knots", [0.01, 0.08, 0.4, 1.25, 5.0, 20.0]),
            ("all-interpolated", [0.013, 0.09, 0.42, 1.35, 4.8, 18.0]),
        ] {
            let energies = energies.map(photon_energy::<T>);
            measure_reference_queries(name, &energies, |energy| {
                let query = PreparedNistEnergy::new(energy).expect("grid energy in range");
                materials.into_iter().fold(T::ZERO, |sum, table| {
                    sum + query
                        .at(table)
                        .expect("finite mass attenuation")
                        .into_quantity()
                        .into_base()
                })
            });
        }
    }

    measure_scalar::<f32>();
    measure_scalar::<f64>();
    measure_scalar::<F32>();
    measure_scalar::<F64>();
}

#[test]
#[ignore = "run in release mode for matched layered optical-depth measurements"]
fn layered_optical_depth_resources() {
    use eunomia::{F32, F64, RealField, UnitScalar};
    use hyperion::{coefficient::LinearAttenuation, transport::total_optical_depth};

    fn measure_scalar<T: RealField + UnitScalar>() {
        let layers = core::array::from_fn::<_, 32, _>(|i| {
            let attenuation = coefficient::<T, LinearAttenuation>([0.0, 0.5, 2.0, 11.5][i % 4]);
            (attenuation, path([0.125, 0.25, 0.5, 1.0][i % 4]))
        });
        for (name, layers) in [
            ("short-depth", &layers[..4]),
            ("layered-depth", layers.as_slice()),
        ] {
            measure_reference_queries(name, &[layers], |layers| {
                total_optical_depth(layers.iter().copied())
                    .expect("finite layer accumulation")
                    .into_quantity()
                    .into_base()
            });
        }
    }

    measure_scalar::<f32>();
    measure_scalar::<f64>();
    measure_scalar::<F32>();
    measure_scalar::<F64>();
}

#[test]
#[ignore = "run in release mode for matched ordinary optical-coefficient measurements"]
fn ordinary_optical_query_resources() {
    use eunomia::{F32, F64, RealField, UnitScalar};
    use hyperion::coefficient::OpticalCoefficients;

    fn measure_scalar<T: RealField + UnitScalar>() {
        let pairs = [0.0, 1.0, 3.5, 11.5].map(|absorption| {
            OpticalCoefficients::new(coefficient::<T, Absorption>(absorption), coefficient(15.0))
                .expect("finite optical pair")
        });
        measure_reference_queries("optical-pair", &pairs, |pair| {
            let attenuation = pair.total_attenuation().expect("finite total");
            let albedo = pair
                .single_scattering_albedo()
                .expect("finite ratio")
                .expect("positive total");
            let path = pair
                .mean_free_path()
                .expect("finite reciprocal")
                .expect("positive total");
            attenuation.into_quantity().into_base()
                + albedo.into_quantity().into_base()
                + path.into_quantity().into_base()
        });
    }

    measure_scalar::<f32>();
    measure_scalar::<f64>();
    measure_scalar::<F32>();
    measure_scalar::<F64>();
}
