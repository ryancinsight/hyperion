# ADR 0003: Own optical source descriptions and launch distributions in Hyperion

- Status: Proposed
- Date: 2026-12-10
- Class: `[arch]` `[minor]`
- Amends: [ADR 0002](0002-release-scope-1-0.md) (the "Caller-owned boundaries" row lists *source construction*) and Atlas [ADR 0030](https://github.com/ryancinsight/atlas/blob/f247fadbbdc05e6586ab87ae5691cfaccb955121/docs/adr/0030-hyperion-photon-optical-promotion.md#L51-L53) ("Kwavers retains … sources").

## Context

Atlas is a COMSOL-class multiphysics suite. Lasers, fibers and LEDs are needed by optoacoustics and photoacoustics, laser heating, photodynamic and photobiomodulation therapy, and optical diagnostics. Hyperion is the photon and optical provider. It owns the interaction coefficients, Beer–Lambert, diffusion, fluence and the NIST/OMLC reference tables ([ADR 0001](0001-photon-optical-interaction-boundary.md)), and its workspace member `hyperion-photon-mc` supplies packet transport to Kwavers and independent applications. Hyperion does not own the thing that makes light: the *source*. [ADR 0002](0002-release-scope-1-0.md) lists "source construction" as caller-owned, and Atlas ADR 0030 says Kwavers retains sources. The result, at Kwavers `6c90e42`, is three independent, raw-`f64` source definitions, none of them reusable outside Kwavers:

| Where | What | State |
| --- | --- | --- |
| [`kwavers-source/src/optical/`](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-source/src/optical/mod.rs#L1-L83) (`laser.rs`, `fiber.rs`, `led.rs`, 365 lines), re-exported at [`lib.rs` L44](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-source/src/lib.rs#L44) | `GaussianLaser`, `FiberSource`, `LEDSource`, an `OpticalSource` trait | No caller outside the module (`rg` over the whole Kwavers tree). Wrong profiles, tracked in kwavers#1738: Gaussian `exp(-r²/2w²)` for a documented 1/e² waist ([L87](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-source/src/optical/laser.rs#L87)), a 1 ps pulse buffer, `repetition_rate` never read, fiber 3-D distance with NA unused, LED normal fixed to +z. Raw `f64` throughout (kwavers#1740). |
| [`kwavers-physics/src/optics/monte_carlo/source.rs`](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-physics/src/optics/monte_carlo/source.rs#L9-L30) | `PhotonSource { PencilBeam, Gaussian, Isotropic }` plus `launch_photon`, which produces a `hyperion_photon_mc::photon::Photon` | The only source that reaches a transport solver. Raw `f64` origin, direction and waist. The Gaussian branch samples `r = w·sqrt(-2 ln u)` ([L65](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-physics/src/optics/monte_carlo/source.rs#L65)), a 2-D normal with σ = w, which is the same 2× too wide as #1738 for a 1/e² waist (σ must be w/2). It also calls the raw `scatter::{normalize, get_perpendicular, cross}` helpers of hyperion#171. |
| [`kwavers-imaging/src/photoacoustic/config.rs`](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-imaging/src/photoacoustic/config.rs#L14-L23) | `IlluminationGeometry { PencilBeam, IsotropicPoint }` with Aequitas `Length` and `Dimensionless` | The typed one, but the field ([L85](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-imaging/src/photoacoustic/config.rs#L85)) is only declared and set in one test. Nothing reads `.illumination`, so it selects nothing today. |

Hyperion's packet type already carries Aequitas position, direction cosines and weight ([`Photon`](https://github.com/ryancinsight/hyperion/blob/9bb0b0bc0ff49b4c4b8678dac98d59e491687250/crates/hyperion-photon-mc/src/photon.rs#L16-L25)), but the crate has no launch or source distribution. Callers hand `trace` a finished packet ([`transport.rs` L99](https://github.com/ryancinsight/hyperion/blob/9bb0b0bc0ff49b4c4b8678dac98d59e491687250/crates/hyperion-photon-mc/src/transport.rs#L99)). The diffusion path takes a surface `EnergyFluence`. Nothing connects a physical laser to either one.

Atlas splits providers by physics domain. A source belongs with the physics that transports its light, so that every consumer shares it without depending on Kwavers: photodynamic therapy and laser heating in Asclepius or Panacea, other optical workflows, and independent apps that use `hyperion-photon-mc`. The related Atlas decisions are consistent with this. [ADR 0032 §7](https://github.com/ryancinsight/atlas/blob/f247fadbbdc05e6586ab87ae5691cfaccb955121/docs/adr/0032-modality-transport-and-therapy-boundaries.md#L150) defers a photomedicine *integrator* until demand exists; this ADR creates no integrator, only the shared source library such an integrator would consume. [ADR 0055](https://github.com/ryancinsight/atlas/blob/f247fadbbdc05e6586ab87ae5691cfaccb955121/docs/adr/0055-continuum-domain-decomposition.md#L261) declines widening Hyperion into general electromagnetics; this ADR stays optical.

## Decision

Hyperion owns typed, solver-free optical source descriptions and their launch distributions.

1. **Root crate `hyperion`** gains a `source` module. It stays `no_std`, allocation-free, generic over `eunomia::RealField`, and depends only on `eunomia`, `aequitas` and `proteus`. It holds:
   - *Spatial profiles*: TEM00 Gaussian defined by its 1/e² **intensity** waist radius; top-hat (flat-top) of a given radius; fiber with core radius and numerical aperture; LED (Lambertian) with an orientable emission normal and a half-angle; the existing pencil beam and isotropic point as degenerate cases.
   - *Temporal profiles*: continuous wave; single pulse with a duration and a shape (rectangular, Gaussian); pulse train with a repetition rate. Profiles are evaluated analytically at a time `t`. No buffer is sampled at a fixed step.
   - *Emission*: wavelength, and either average/peak power or pulse energy, as distinct typed quantities.
   - *Emitter pose*: origin and axis (`[Length; 3]` and a validated unit direction). Grids, meshes and geometry stay in Gaia.
   - *Evaluation*: `irradiance_at(point, time)` and a per-pulse `EnergyFluence` for a surface patch, which is the boundary term the diffusion solver and the planar Beer–Lambert law already consume.
2. **`hyperion-photon-mc`** gains a `launch` module that samples the *same* descriptions into initial `Photon` packets (position, direction, weight) with a caller-provided RNG. Diffusion and Monte Carlo therefore read one source definition. The crate takes a normal dependency on `hyperion`. The existing `[dev-dependencies]` edge from the root crate to `hyperion-photon-mc` must be rechecked for the duplicate-crate-instance hazard of a dev-dependency cycle, or replaced by an integration-test member.
3. **Kwavers** keeps only the coupling and the acoustically driven light: absorbed energy → heat → Grüneisen initial pressure (photoacoustic and optoacoustic), and sonoluminescence (bubble-driven emission). `IlluminationGeometry` becomes a thin selector over Hyperion sources, or is deleted if it stays unread. `kwavers-source/src/optical` and `kwavers-physics`' `PhotonSource` are deleted after migration. The formula fixes of kwavers#1738 are made *in the Hyperion implementation* and verified by the analytic checks below. They are not patched in Kwavers.

### Ownership boundary

| Concern | `hyperion` (root) | `hyperion-photon-mc` | `kwavers` |
| --- | --- | --- | --- |
| Spatial profile (Gaussian, top-hat, fiber, LED/Lambertian), temporal profile (CW, pulse, train), wavelength, power or pulse energy, emitter pose | **owns** | uses | uses |
| Irradiance and per-pulse fluence on a surface; boundary term for diffusion | **owns** | n/a | passes it to its solver |
| Sampling a source into `Photon` packets (position, direction, weight), RNG supplied by the caller | n/a | **owns** | uses |
| Beer–Lambert, diffusion, coefficients, NIST/OMLC tables (unchanged, ADR 0001) | **owns** | uses | uses |
| Packet traversal, scattering, Fresnel, estimators, tallies (unchanged) | n/a | **owns** | supplies material map and tallies |
| Absorbed energy → heat → Grüneisen pressure (photoacoustic/optoacoustic coupling) | excluded | excluded | **owns** |
| Sonoluminescence (bubble-driven emission) | excluded | excluded | **owns** |
| Material identity, tissue presets, scheduling, solver policy, therapy response and damage models | excluded | excluded | caller-owned |
| Grids, meshes, patches and positions in world coordinates | excluded | uses `gaia-cartesian` as today | caller-owned (Gaia) |
| Non-optical electromagnetic sources (RF/microwave) | excluded | excluded | move to `astrape`, Atlas's electromagnetic field provider (decision below; ryancinsight/atlas#959, kwavers#1748) |

### Aequitas typing requirements

- No raw `f64`/`T` for any physical parameter in the new public API. Use `Length`, `Power`, `Energy`, `Time`, `Frequency`, `Angle`, `Irradiance`, `EnergyPerArea` (via `EnergyFluence`) and `Dimensionless`. Positions are `[Length; 3]`. Directions are validated unit `[Dimensionless; 3]`.
- Quantities of the same dimension that mean different things get distinct role types over the same representation, in the style of `InteractionCoefficient<T, Role>`: `BeamWaist` (1/e² intensity radius) versus `TopHatRadius` versus `FiberCoreRadius`, never a diameter; `HalfAngle` versus `FullAngle`; `AveragePower` versus `PeakPower` versus `PulseEnergy`; `PulseDuration` (FWHM for Gaussian, full width for rectangular) versus `RepetitionPeriod`. A swap must not compile, and a `compile_fail` doctest records each case, as `Photon` does today.
- `NumericalAperture` and the launch-medium refractive index are `Dimensionless` with validated bounds (`0 < NA ≤ n`). The fiber half-angle is `asin(NA/n)` in the medium that receives the light, so the same fiber gives different cones in air and in tissue.
- Constructors validate and return typed errors (non-positive waist, NA above the index, negative energy, repetition period shorter than the pulse). They never clamp and never normalise a zero vector to +z.
- Photon-mc launch functions take the typed description, not raw arrays. No consumer calls the raw `scatter::*` helpers once hyperion#171 lands.

### Verification and acceptance

Every check is an analytic oracle with a predeclared tolerance; none compares the code with itself.

| Property | Oracle |
| --- | --- |
| Gaussian waist | `I(r) = 2P/(πw²)·exp(-2r²/w²)`, so `I(w)/I(0) = e⁻²`; the numerical integral `∫I·2πr dr` equals `P`; the fraction inside `r = w` is `1 - e⁻² = 0.8647` (kwavers#1738 item 1 gives 0.393) |
| Top-hat | `I = P/(πR²)` inside, zero outside; flux equals `P` |
| Pulse energy | `∫P(t) dt = E` for rectangular and Gaussian (`P(t) = E·√(4 ln 2/π)/τ · exp(-4 ln 2·t²/τ²)`); a pulse train over `N` periods delivers `N·E`; evaluating a 1 ms pulse allocates nothing (kwavers#1738 item 2 allocates 8 GB) |
| Repetition | `P(t)` at `t = k/f + τ/2` is the in-pulse value for every `k`, and zero in the gap (kwavers#1738: `repetition_rate` unused) |
| Fiber | Power is conserved across planes at every `z`; the beam radius is `a + z·tan(asin(NA/n))`; the on-axis irradiance at 1 mm for NA 0.22 and a = 25 µm is non-zero, with a radius of about 251 µm (kwavers#1738 item 3 gives 0) |
| LED / Lambertian | Radiant intensity `J(θ) = J₀ cos θ` and `∫J dΩ = π J₀ sin²θ_max = P` inside the half-angle; the plane-irradiance law follows from inverse square and cosine; a rotated normal rotates the pattern |
| MC launch statistics | For ≥10⁶ packets with a fixed seed: Gaussian `E[r²] = w²/2` and the radial histogram passes a χ² test at a predeclared significance; the fiber cone is uniform in solid angle inside the NA cone; Lambertian `E[cos θ]` and `sin²θ` match the integral for `θ_max`; total packet weight equals one per packet |
| Diffusion/MC agreement | One source description drives both. Boundary fluence from `irradiance_at` and the MC launch histogram agree on the pencil-beam and Gaussian cases within the MC standard error |
| Typing and resources | `compile_fail` doctests for each role swap above; a no-allocation test and a `no_std` build of the root crate; a paired benchmark of `irradiance_at` against the current `GaussianLaser::beam_profile` for allocation and cost |

### Migration

1. Resolve the distribution that consumers use. The Kwavers workspace pins the root law crate as the registry package [`hyperion-transport` 0.3.0](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/Cargo.toml#L11) and `hyperion-photon-mc` by Git ([L10](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/Cargo.toml#L10)). The new `source` module can reach Kwavers only through the single law source that `HYPERION-LAW-LINEAGE` selects. This ADR depends on that decision and does not make it.
2. Hyperion root: add `source` with its tests, README and `gap_audit.md` entries, a backlog item and a milestone row.
3. `hyperion-photon-mc`: add `launch` and the dependency edge, with the statistical tests.
4. Kwavers: depend on the released revision. Move the `PhotonSource` call sites and the unread `IlluminationGeometry` onto Hyperion sources. Delete `kwavers-source/src/optical`, its re-export ([`lib.rs` L44](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-source/src/lib.rs#L44)), the `OpticalSource` trait and `kwavers-physics`' `PhotonSource`. This is a public API removal; note it in the changelog.
5. Close kwavers#1738 and the optical rows of kwavers#1740 once the oracles above pass in Hyperion. Amend Atlas ADR 0030 and ADR 0002 to match this ADR.

## Consequences

- One definition of a laser, fiber or LED serves diffusion and Monte Carlo and every consumer, with units enforced by type. The three Kwavers copies and their shared 2× Gaussian width error disappear.
- Hyperion's 1.0 scope grows by a bounded module. ADR 0002's "source construction" caller-owned entry narrows to *non-optical* sources, and Hyperion's own exclusions stay: material identity, geometry, solvers, photoacoustic source generation, workflow policy, and Maxwell solvers.
- `hyperion-photon-mc` gains a dependency on `hyperion`. The dependency direction stays acyclic for normal builds.
- Kwavers loses a public API (`kwavers_source::optical`, `GaussianLaser`, `LaserConfig`, `LaserSource`). There are no in-tree callers.
- A future photomedicine integrator (Atlas ADR 0032 §7) has a ready source library and nothing to duplicate.
- Risk: the law-lineage decision may delay Kwavers' ability to consume the module. Mitigation: land the module behind the lineage milestone, not ahead of it.

## Rejected alternatives

- **Keep sources in Kwavers and fix them in place** (kwavers#1738 option A). This leaves a COMSOL-class suite with its only light source inside one acoustic solver, so Asclepius, Panacea or an independent app must depend on Kwavers for a laser. It also keeps three drifting copies, and Hyperion's packet transport, which is meant for independent apps, would have no sources.
- **A new crate** (for example `hyperion-source`). A source description has no meaning apart from Hyperion's fluence, wavelength and packet conventions, so the new crate would depend on both Hyperion packages and become a third owner of a few hundred lines. ADR 0001 already rejects a package without a second deliverable or infrastructure boundary. Revisit if the surface grows to spectral lamps, mesh emitters or coherent beam propagation.
- **Put sources in Gaia.** Gaia owns geometry and grids ([Atlas ADR 0075](https://github.com/ryancinsight/atlas/blob/f247fadbbdc05e6586ab87ae5691cfaccb955121/docs/adr/0075-cartesian-grid-geometry-ownership.md)). Making it know lasers, wavelengths and pulse energy would reverse the dependency, since geometry would depend on photometry. Emitters need only a pose, which Hyperion holds.
- **Widen Hyperion into electromagnetics so RF/microwave sources move too.** Declined by Atlas ADR 0032 and ADR 0055.

## Decision: coherent electromagnetic field sources belong to `astrape`

Decided with Ryan on 2026-12-10, superseding the open question in the first draft of this ADR. **`astrape` becomes Atlas's owner of electromagnetic field physics**: electrostatics, magnetostatics, quasi-static induction, full-wave Maxwell, and coherent field sources (antenna, coil, port, plane-wave and dipole excitation). Promotion runs through the Atlas ADR 0056 new-construction path in [ryancinsight/atlas#959](https://github.com/ryancinsight/atlas/issues/959), which also amends ADR 0055 ("no consumer"), ADR 0056, ADR 0032 §6, ADR 0030 and the README provisional table.

The boundary rule is now a decision, not a proposal:

- *Incoherent radiative-transport sources (laser, fiber, LED, lamp) belong to Hyperion* (this ADR).
- *Coherent field sources for Maxwell solvers belong to `astrape`.*

[`kwavers-source/src/electromagnetic/mod.rs`](https://github.com/ryancinsight/kwavers/blob/6c90e4247f63a31e731ed06417530ba5d134d16b/crates/kwavers-source/src/electromagnetic/mod.rs#L1-L291) (291 lines, raw `f64`) moves to `astrape` and is rewritten as typed sources. The migration is [kwavers#1748](https://github.com/ryancinsight/kwavers/issues/1748). On re-inspection this module is **not** live: its only user, the PINN adapter `adapt_em_sources`, has no callers, and the field it feeds is never read ([kwavers#1750](https://github.com/ryancinsight/kwavers/issues/1750)). Its polarization handling is also wrong ([kwavers#1751](https://github.com/ryancinsight/kwavers/issues/1751)).

Hyperion is unaffected. It still declines Maxwell fields (Atlas ADR 0032 and ADR 0055), and if laser polarization or coherence ever needs a full-wave treatment, that path goes through `astrape`, not this crate. EM power deposition meets optical deposition on the Atlas ADR 0032 spine (`VolumetricPowerDensity` → bioheat). Hyperion does not depend on `astrape`, nor the reverse.
