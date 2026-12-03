//! Compose the published constitutive and optical APIs at native range edges.
use super::{Native, pair};
use aequitas::systems::si::quantities::{
    AreaPerMass, EnergyPerArea, Length, MassDensity as DensityQuantity,
    SpecificHeatCapacity as HeatCapacityQuantity, ThermalConductivity as ConductivityQuantity,
};
use eunomia::{F32, F64};
use hyperion::{
    TransportError, TransportLaw,
    coefficient::MassAttenuation,
    quantity::{EnergyFluence, PathLength},
    transport::planar_fluence_at_depth,
};
use proteus::{ConstantLaw, MassDensity, Material, NoState, ThermophysicalProperties};

fn constitutive_density<T: Native>(bits: u64) -> MassDensity<T> {
    let properties = ThermophysicalProperties::try_from_quantities(
        DensityQuantity::from_base(T::from_raw_bits(bits)),
        HeatCapacityQuantity::from_base(T::ONE),
        ConductivityQuantity::from_base(T::ONE),
    )
    .expect("positive density and heat capacity");
    *Material::borrowed("range witness", ConstantLaw::new(properties))
        .properties(NoState)
        .expect("constant law")
        .density()
}

fn assert_proteus_edges<T: Native>() {
    let (normal, max) = if T::WIDTH == "32" {
        (0x0080_0000, 0x7f7f_ffff)
    } else {
        (0x0010_0000_0000_0000, 0x7fef_ffff_ffff_ffff)
    };
    let half = T::ONE / T::from_count(2);
    // With q the least subnormal, half of q ties to even zero and half
    // of 3q ties to even 2q. The half-normal product is exact.
    let cases = [
        (1, half, Some(0)),
        (2, half, Some(1)),
        (3, half, Some(2)),
        (normal, half, Some(normal / 2)),
        (max, T::ONE, Some(max)),
        (max, T::from_count(2), None),
    ];
    for (density_bits, mass, expected) in cases {
        let attenuation =
            MassAttenuation::new(AreaPerMass::from_base(mass)).expect("valid mass coefficient");
        let result = attenuation.to_linear(constitutive_density::<T>(density_bits));
        if let Some(bits) = expected {
            let linear = result.expect("representable optical product");
            assert_eq!(linear.into_quantity().into_base().bits(), bits);
        } else {
            assert!(matches!(
                result,
                Err(TransportError::DerivedNonFinite {
                    law: TransportLaw::MassToLinearAttenuation,
                    value,
                }) if value.bits() == max + 1
            ));
        }
    }

    // Proteus allows zero in MassDensity but rejects it in the thermophysical
    // bundle. Evaluate the zero product directly through the typed density.
    let zero = MassDensity::new(DensityQuantity::from_base(T::ZERO)).expect("zero mass density");
    let max_mass = MassAttenuation::new(AreaPerMass::from_base(T::from_raw_bits(max)))
        .expect("largest finite mass coefficient");
    assert_eq!(
        max_mass
            .to_linear(zero)
            .expect("finite zero product")
            .into_quantity()
            .into_base()
            .bits(),
        0,
    );

    let half_mass = MassAttenuation::new(AreaPerMass::from_base(half)).expect("positive mass");
    let absorption = half_mass
        .to_linear(constitutive_density::<T>(2))
        .expect("least subnormal absorption")
        .into_quantity()
        .into_base();
    let attenuation = pair(absorption, T::ONE)
        .effective_attenuation()
        .expect("finite attenuation");
    // q + 1 rounds to one, so the independently expected radicand is 3q.
    let reference = T::from_raw_bits(3).sqrt();
    assert!(
        attenuation
            .quantity()
            .into_base()
            .bits()
            .abs_diff(reference.bits())
            <= 2,
        "effective attenuation stays within the established bound"
    );
    let distance = PathLength::new(Length::from_base(reference.recip())).expect("finite depth");
    let surface = EnergyFluence::new(EnergyPerArea::from_base(T::ONE)).expect("unit fluence");
    let output = planar_fluence_at_depth(surface, attenuation, distance)
        .expect("finite downstream fluence")
        .into_quantity()
        .into_base();
    assert!((output - (-T::ONE).exp()).abs() <= T::from_count(8) * T::EPSILON);
}

#[test]
fn extreme_densities_give_rounded_product_or_typed_overflow() {
    assert_proteus_edges::<f32>();
    assert_proteus_edges::<f64>();
    assert_proteus_edges::<F32>();
    assert_proteus_edges::<F64>();
}
