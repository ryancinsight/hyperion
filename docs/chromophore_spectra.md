# Chromophore spectra

Hyperion owns the tabulated oxyhemoglobin (`HbO₂`) and deoxyhemoglobin (`Hb`)
molar-extinction spectra used to derive optical absorption. The tables are
borrowed static slices, so lookup remains allocation-free and works under
`no_std`.

The samples come from Scott Prahl's OMLC compilation, which identifies
the source contributors as Gratzer and Kollias:
<https://omlc.org/spectra/hemoglobin/summary.html>.
OMLC reports molar extinction in `cm⁻¹/M` using 64,500 g/mol hemoglobin. A
hemoglobin molecule is the tetramer, so Hyperion pairs these values directly
with tetramer-molar concentrations; it does not apply an additional factor of
four. The source table's `lambda`, `Hb02`, and `Hb` columns are the locator for
the embedded values. The committed source-knot test independently transcribes
representative rows from those columns and is the value oracle; it does not
read the production slices to construct its expected values.

The source's 64,500 g/mol molecular mass already describes hemoglobin as a
tetramer. Applying a further per-heme-to-tetramer factor would therefore
double-count the four heme groups and is not part of Hyperion's contract.

## Continuous interpolation

From 650 through 1000 nm both spectra use every 2 nm OMLC sample.
Below 650 nm the original sparse grid is unchanged. The finer grid resolves
the deoxy peak near 760 nm. Values between former knots can change, so
regenerate cached spectra, blood phantoms and unmixing matrices together.


`ExtinctionSpectrum::molar_extinction` accepts a real scalar wavelength in
nanometres. Exact table knots return the stored sample; values between knots are
linearly interpolated in continuous wavelength. Queries outside the measured
450–1000 nm interval return `TransportError::WavelengthOutOfRange` rather than
silently clamping or extrapolating.

```rust
use hyperion::coefficient::OXYHEMOGLOBIN;

let extinction = OXYHEMOGLOBIN.molar_extinction::<f64>(812.0)?;
assert!(extinction.is_finite());
# Ok::<(), hyperion::TransportError<f64>>(())
```

Interpolation uses the native scalar type for both `f32` and `f64`. Only the
bounded grid position is converted to obtain an integer array index.

## Absorption validation

The OMLC extinction ε is decadic. For a path z in metres, transmission is
`10^(-100 ε c z) = exp(-μₐ z)`, where c is in mol/L. The method
`ExtinctionSpectrum::absorption_at_one_molar` returns the Aequitas
reciprocal length at 1 M. Its value in inverse metres is numerically
`100 ln(10) ε` in m⁻¹/M. The mixed law applies the same conversion once.


`hemoglobin_absorption` combines tetramer-molar oxy/deoxy concentrations using
Beer–Lambert and converts the centimetre-based spectrum to SI reciprocal metres.
Each concentration is validated before arithmetic, so a negative or non-finite
input cannot be hidden by a positive counterpart. Hyperion returns its typed
`TransportError::InvalidValue` with `ValueKind::ChromophoreConcentration` at
that trust boundary.

```rust
use hyperion::coefficient::hemoglobin_absorption;
use aequitas::systems::si::units::PerMeter;

let absorption = hemoglobin_absorption(800.0_f64, 5.0e-4, 5.0e-4)?;
assert!(absorption.in_unit::<PerMeter>().is_finite());
# Ok::<(), hyperion::TransportError<f64>>(())
```

Run `cargo run --example chromophore_spectrum` to see the allocation-free
lookup and typed absorption path together.
