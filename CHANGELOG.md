# Changelog

All externally observable changes are recorded here.

## `hyperion-photon-mc 0.10.1`, `hyperion-transport 0.8.2` (unreleased)

- [patch] Transport and Photon MC inherit Aequitas and Mnemosyne requirements. Package patch versions advance because Cargo archives include the original manifests.

## hyperion-photon-mc 0.7.0 — Unreleased

### Breaking

- Use Aequitas 0.12 quantities and Gaia Cartesian 0.5 coordinates at the
  photon transport boundary. Update callers passing typed grid values.

## hyperion-transport 0.6.0 — Unreleased

### Breaking

- Use Aequitas 0.12 with Proteus 0.7 so mass attenuation and density share
  the same quantity types. Wavelength diagnostics retain nanometre units.

## hyperion-photon-mc 0.6.0 — Unreleased

### Breaking

- `fresnel_reflectance`, `refract_direction`, and `apply_fresnel` take a
  `RefractivePair { incident, transmitted }` of Aequitas `Dimensionless`
  values. Direction and normal arguments are `[Dimensionless; 3]`, the same
  cosine type as `Photon::direction`. `scatter::{normalize, cross,
  get_perpendicular, sample_isotropic_direction}` use that cosine type too.
  The azimuth constant is `RealField::TAU`.
- `trace`, `try_trace`, and `PreparedGrid::try_trace` take `TraceLimits {
  collisions, faces }` instead of a positional `[usize; 2]`.

The packet loop still runs on binary64 after one conversion at the public
boundary. Existing reflectance, Snell, and Henyey–Greenstein oracles are
unchanged, including R = 0.089… at 60° from n = 1 into n = 1.5 and R = 1
for the swapped indices.

### Downstream

- `ryancinsight/kwavers` git-pins `hyperion-photon-mc` 0.5.0, re-exports
  `fresnel_reflectance`, and calls it as `fresnel_reflectance(1.0, n, 1.0)`
  from `kwavers-physics`. `try_trace` is called from
  `crates/kwavers-physics/src/optics/monte_carlo/solver/trace.rs`. Both call
  sites need `RefractivePair` and `TraceLimits` when the pin moves to 0.6.0.
- `ryancinsight/atlas` calls `try_trace` from
  `verification/ct-optical-transport`. That call needs `TraceLimits` on 0.6.0.
  This revision is not published.

## hyperion-transport 0.5.0 — Unreleased

### Breaking

- Chromophore queries take Aequitas lengths and molar concentrations.
  `ExtinctionSpectrum::molar_extinction` takes `Length` (nanometres via
  `Nanometer`). `wavelength_bounds` replaces `wavelength_bounds_nm` and
  returns those bounds as `Length`. `hemoglobin_absorption` takes
  `HemoglobinConcentrations { oxy, deoxy }` of `MolarConcentration`, so an
  oxy/deoxy swap is not a positional argument swap and a mol/m³ base value
  is not read as mol/L.
- `TransportError::WavelengthOutOfRange` carries `Length` values.
  `TransportError::PhotonEnergyOutOfRange` carries `Energy` values. Both
  `Display` implementations print the unit (`nm`, `MeV`).
- Decadic molar extinction is still a bare scalar in M⁻¹·cm⁻¹.
  Aequitas has no molar-attenuation quantity yet
  ([aequitas#247](https://github.com/ryancinsight/aequitas/issues/247)).
  The decadic-to-napierian factor in `hemoglobin_absorption` stays a scalar
  multiply until Aequitas has a level-per-length quantity
  ([aequitas#246](https://github.com/ryancinsight/aequitas/issues/246));
  the centimetre-to-metre step already goes through `PerCentimeter`.

### Downstream

- `ryancinsight/kwavers` calls `hemoglobin_absorption` from
  `kwavers-phantom` and `kwavers-diagnostics` and currently pins
  `hyperion-transport` 0.3.0. Moving that pin onto 0.5.0 requires the typed
  wavelength and `HemoglobinConcentrations` arguments, and `Energy` payloads
  on NIST out-of-range errors. This revision is not published.

## hyperion-photon-mc 0.5.0 — Unreleased

### Breaking

- Move to Aequitas 0.11 (from 0.5). Packet positions, directions and
  weights are public Aequitas `Length` and `Dimensionless` fields, so
  callers construct them with Aequitas 0.11. No packet-crate source
  changed and every transport oracle passes unchanged.

## hyperion-transport 0.4.0 — Unreleased

### Distribution

- The root package is now `hyperion-transport` on crates.io, continuing the
  0.2.0 and 0.3.0 registry releases, which were cut from release branches.
  Main previously carried the Git-only name `hyperion` at 0.2.0 with
  `publish = false`; there is now one law source. The Rust import stays
  `hyperion`. Git consumers that named the package `hyperion` rename the
  dependency key's `package` to `hyperion-transport`.
- The packet throughput harness moves from the root package's tests to
  `hyperion-photon-mc`, the package it measures, so the law package no
  longer needs an unpublished `hyperion-photon-mc` to publish.

### Breaking

- Move to Eunomia 0.13 (from 0.12.1), Aequitas 0.11 (from 0.5) and
  Proteus 0.5 (from 0.3). Coefficients, quantities and transport laws take
  and return Aequitas 0.11 quantities bounded by Eunomia 0.13 `RealField`
  and `UnitScalar`, so callers resolve the same provider versions. No
  crate source changed: none of the intervening breaking provider changes
  (Eunomia's `Complex` bound, `ZERO_TOLERANCE` rename, integer division and
  `abs` contracts; Aequitas's tag-level additivity, `Activity::decayed`
  and `roche_limit` signatures) touches an item this crate uses.
- `UnitScalar` now rounds each unit conversion once against the exact
  coefficient for storage narrower than `f64`, so `f32` values converted
  through non-coherent units (for example per-centimetre or MeV inputs)
  can differ from 0.1.x in the last bit. The `f64` path is unchanged.
  Every existing contract and regression passes without re-pinning.
- The `mnemosyne-memory` dev-dependency moves to 0.11; the
  `hyperion-photon-mc` dev-dependency moves to 0.5.

## hyperion-photon-mc 0.4.8 — Unreleased

### Changed

- Skip optical-depth arithmetic in vacuum. The typed flight calculation keeps
  the original collision comparison and carries the residual depth unchanged
  through a vacuum segment.
- Validate absorption against the finite extinction bound for both launch
  and neighboring materials.

## hyperion-photon-mc 0.4.7 — Unreleased

### Changed

- Inline checked packet movement, including face snapping, and share its
  finite-position predicate with launch validation.

## hyperion-photon-mc 0.4.6 — Unreleased

### Changed

- Inline shared launch validation into the typed trace entry point. Check
  the unit direction against one inclusive interval, which also rejects
  nonfinite norms.

## hyperion-photon-mc 0.4.5 — Unreleased

### Changed

- Evaluate one polarization at normal incidence and reuse the scaled
  Fresnel calculation at oblique interfaces. Exactly axial rays keep
  their direction on transmission without constructing a tangent.

## hyperion-photon-mc 0.4.4 — Unreleased

### Changed

- Specialize Cartesian refraction for each face axis. Scale the two
  tangential components using the shared Snell calculation and preserve
  the previous rounding and RNG order.

## hyperion-photon-mc 0.4.3 — Unreleased

### Changed

- Store the deferred vacuum sample or remaining optical depth in one scalar.
  The first draw, residual depth, and face ordering are preserved.
- Share an inline validation predicate for launch and neighboring materials.

## hyperion-photon-mc 0.4.2 — Unreleased

### Changed

- Use Gaia's allocation-free Cartesian geometry for checked grid bounds,
  point location, face crossings and neighbors. The typed packet and grid
  entry points retain their behavior and signatures.

## hyperion-photon-mc 0.4.1 — Unreleased

### Changed

- Build the scattering frame with a statically selected basis axis and
  reuse the azimuth coefficients across its three components.
- Defer converting a vacuum launch's initial random draw into optical
  depth until the packet enters a material with positive extinction.
  Sampling order and tallies stay the same.

## hyperion-photon-mc 0.4.0 — Unreleased

### Added

- Prepare a Cartesian grid once with `Grid::prepare`. `PreparedGrid` validates
  and stores the outer faces for repeated point location and packet tracing.
  The prepared and one-shot entry points share the checked tracer.

## hyperion-photon-mc 0.3.2 — Unreleased

### Changed

- Select the concrete analog or weighted collision estimator once per packet.
  The two implementations share the same tracing loop.
- Reuse a single refractive-index ratio and sampling routine across Cartesian
  and arbitrary-normal interfaces.
- Reuse the grid bounds from launch validation and the rounded plane and optical
  depth selected for a crossing. Calculate the neighboring cell only when the
  packet reaches the face.

## hyperion-photon-mc 0.3.1 — Unreleased

### Fixed

- Scale Fresnel admittances before evaluating reflectance and refract using the transmitted tangential component. Preserve reflection at grazing incidence for distinct indices and the finite normal-incidence result across large index ratios.
- Preserve small nonzero Henyey–Greenstein anisotropy by canceling the vanishing factor in the inverse CDF instead of switching to isotropic sampling.

### Verification

- Add independent Beer–Lambert, Fresnel, Snell, and HG checks, closed weight accounting without roulette, and ensemble checks with roulette. Measure packet throughput and allocation deltas using matched homogeneous and heterogeneous workloads.

## hyperion-photon-mc 0.3.0 — Unreleased

### Added

- `transport::try_trace` returns a typed error for invalid grid, packet, estimator, material or dielectric boundary inputs. It separates these errors from normal exterior launches and step limits. Errors reached later in transport preserve prior tallies.

### Fixed

- Locate and traverse voxels using the same shared face coordinates. Use one deterministic axis order at ties. A valid occupied launch with a zero collision or face budget consumes no RNG samples.

### Changed

- `transport::trace` retains its signature and enforces the documented input contract. Migrate callers that handle invalid inputs to `try_trace` and handle its `Result`.

## hyperion-photon-mc 0.2.1 — Unreleased

### Fixed

- Compute the closest voxel face for shallow rays at any representable direction component. Only zero components are parallel. Preserve face-start and tie ordering and score each incident cell along the path.

## hyperion-photon-mc 0.2.0 — Released

The workspace lint policy covers the packet crate. Its public API documents SI quantities, optical boundaries, tally timing and packet termination.

### Breaking

Packet positions, lattice spacings, and observed distances now use Aequitas `Length`. Material absorption and extinction use `ReciprocalLength`. Direction cosines, indices, weights, anisotropy and roulette parameters use `Dimensionless`. Supply a unit at the input boundary and extract the required unit at the output boundary. The grid-face function accepts typed vectors plus three-dimensional cell and grid indices. The root optical-law API is unchanged.

## hyperion-photon-mc 0.1.0 — Unreleased

- [arch] Add the separate hyperion-photon-mc workspace member at 0.1.0. Keep the root optical-law API and its no-std dependencies intact.

## 0.1.7 — Unreleased

### Added

- Prepare a single photon energy with `PreparedNistEnergy` and reuse its
  bracket and native spline weights for any embedded NIST material.

### Changed

- Share grid admission and spline setup between direct and prepared
  evaluation. Retain native rounding, knot bypass, and range errors.

## 0.1.6 — Unreleased

### Changed

- Reuse the validated ordinary coefficient sum across attenuation, albedo
  and mean-free-path queries without storing a third scalar.
- Share zero and reciprocal-overflow handling for optional path queries.

## 0.1.5 — Unreleased

### Changed

- Share typed segment multiplication between single-segment and layered
  optical depth. Validate each running total once while preserving native
  rounding and short-circuiting on overflow.

## 0.1.4 — Unreleased

### Changed

- Share the NIST energy and log-energy knots across all three materials.
  Convert the query back to megaelectronvolts only for a range error.

## 0.1.3 — Unreleased

### Changed

- Store one wavelength grid for the hemoglobin spectra. Binary search the
  grid and reuse the interpolation bracket for mixed absorption.

## 0.1.2 — Unreleased

### Changed

- Validate the transport sum at diffusion-pair construction. Queries reuse
  that invariant without storing an additional scalar.
- Specify native rounding at the attenuation underflow boundary and verify
  the Proteus constitutive and downstream fluence paths with four scalars.

## 0.1.1 — Unreleased

### Fixed

- Preserve positive finite optical diffusion coefficients when tripling the
  transport coefficient would overflow, retaining the positive wrapper invariant.
- Recover effective attenuation lost to radicand underflow with native binary
  scaling; retain legitimate zero absorption and typed nonfinite-radicand errors.
  Recovered attenuation feeds finite penetration and planar-fluence evaluation.

### Changed

- Construct the exact native minimum-normal threshold by IEEE encoding instead
  of a constant scaling call. Preserve every branch/value/error decision for
  the supported scalar cohort; retain corrected mixed-workload attribution.

### Verification

- Add330 threshold-neighbor rows and four-scalar encoding/zero/nonfinite policy
  checks; document the complete constant-identity proof and measured cost limits.
- Preserve the four original failures/four controls; add rational boundary
  fixtures and actual downstream coverage. Source/ordinary-cost evidence and
  limitations are documented in docs/verification/diffusion-range.md. Independent
  review and resource acceptance remain required; Git-first publish=false stays.

## Unreleased

### Added

- Absorbed-deposition laws `Q = mu_a * phi` and `q = mu_a * Phi`, with the
  validated `FluenceRate`, `AbsorbedPowerDensity`, and `AbsorbedEnergyDensity`
  quantities. Deposition is where a transport result becomes a source term for
  a thermal or damage model, so it belongs to one owner rather than to each
  consumer. Verified against the Beer-Lambert conservation identity
  `integral of mu_a Phi_0 exp(-mu_a x) dx = Phi_0`, an oracle independent of
  the product being computed.
- Validated, role-typed photon and optical interaction coefficients over
  Aequitas quantities and Eunomia real scalars.
- Typed optical depth, Beer-Lambert transmission, diffuse optical coefficients,
  ordinary and transport mean free paths, ordinary and reduced transport
  albedos, penetration depth, planar fluence decay, and mass-to-linear
  attenuation.
- Bounded NIST mass-attenuation reference tables for dry air, liquid water,
  and cortical bone over 0.01–20 MeV.

### Changed

- Correct the hemoglobin spectrum normalization against Prahl's OMLC source:
  the published values already use 64,500 g/mol hemoglobin (the tetramer), so
  the provider no longer applies an additional factor of four before pairing
  them with tetramer-molar concentrations. Source-knot regression coverage and
  the ownership decision are now independent of the retired Kwavers table.

- Refresh the Pages caller to the current Atlas reusable workflow revision;
  retain the existing package-staged executable book gate. Exact hosted CI,
  mdBook, and Pages deployment runs pass at merged default `719d84e`; live
  Pages returns HTTP 200.

- NIST reference-table intervals now use a native-`T` natural cubic spline in
  log-energy/log-coefficient space, matching the interpolation family
  documented by XCOM. The contract suite adds independently queried liquid-
  water off-knot values and records that XCOM's fourth displayed digit is an
  interpolation aid rather than an accuracy guarantee.
- `hemoglobin_absorption` validates both molar concentrations through the
  shared `finite_non_negative` boundary check before combining them, so an
  invalid negative or non-finite input is rejected with
  `ValueKind::ChromophoreConcentration` instead of silently propagating into
  the linear combination. Monomorphization across `f32`/`f64` is pinned by
  test.
- Generic quantity and transport contracts now carry Eunomia's
  provider-owned `UnitScalar` bound wherever they convert through Aequitas
  linear units. This preserves the existing real scalar behavior while
  keeping the provider contract compile-complete.
