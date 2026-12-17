# Hyperion

Hyperion is the Atlas provider for validated photon and optical interaction
coefficients and their local transport laws. It consolidates repeated
Beer-Lambert, optical-depth, reduced-scattering, diffusion, and reference-table
implementations in the root law crate. The [optical photon Monte Carlo member](crates/hyperion-photon-mc/README.md) supplies spatial packet transport to Kwavers and independent optical applications.

The name refers to Hyperion, the Titan associated with heavenly light.

## Distribution

Hyperion is published on crates.io as `hyperion-transport`, continuing the
0.2 and 0.3 releases of that package. The bare crates.io name `hyperion`
belongs to an unrelated project, so the package name differs from the Rust
import, which stays `hyperion`:

```toml
hyperion = { package = "hyperion-transport", version = "0.5.0" }
```

The source lives at `https://github.com/ryancinsight/hyperion`.

## Boundary

Hyperion owns:

- validated absorption, scattering, reduced-scattering, linear-attenuation,
  effective-attenuation, and mass-attenuation coefficients;
- additive optical depth and Beer-Lambert transmission;
- total attenuation, ordinary and transport mean free paths, ordinary and
  reduced transport albedos, diffusion coefficient, effective attenuation,
  penetration depth, and planar fluence decay;
- bounded NIST mass-attenuation lookup for the first-wave photon materials;
- oxy- and deoxyhemoglobin molar-extinction spectra and their validated
  Beer–Lambert absorption conversion;
- local absorbed deposition, `Q = mu_a phi` in W/m3 and `q = mu_a Phi` in J/m3,
  the point where a transport result becomes a thermal or damage source term.

The root law crate excludes material identity or tissue presets, CT/HU calibration,
ray or mesh geometry, numerical solvers, dose deposition,
GPU dispatch, Maxwell or radiative-transfer solvers, photoacoustic source
generation, or workflow policy. The spatial optical solver is a separate workspace member. The remaining domains have owners including `Proteus`, `Helios`,
`Kwavers`, `CFDrs`, `Gaia`, `Athena`, and `Hephaestus`.

## Example

```rust
use aequitas::systems::si::{
    quantities::{EnergyPerArea, ReciprocalLength},
    units::{JoulePerSquareMeter, PerMeter},
};
use hyperion::{
    coefficient::{EffectiveAttenuation, InteractionCoefficient},
    quantity::{EnergyFluence, PathLength},
    transport::planar_fluence_at_depth,
};
use aequitas::systems::si::{quantities::Length, units::Meter};

let attenuation = InteractionCoefficient::<_, EffectiveAttenuation>::new(
    ReciprocalLength::from_unit::<PerMeter>(2.0_f64),
)?;
let surface = EnergyFluence::new(
    EnergyPerArea::from_unit::<JoulePerSquareMeter>(10.0_f64),
)?;
let depth = PathLength::new(Length::from_unit::<Meter>(0.5_f64))?;
let fluence = planar_fluence_at_depth(surface, attenuation, depth)?;

let expected = 10.0 / core::f64::consts::E;
let gamma_32 = 32.0 * f64::EPSILON / (1.0 - 32.0 * f64::EPSILON);
assert!((fluence.into_quantity().into_base() - expected).abs()
    <= gamma_32 * expected.max(1.0));
# Ok::<(), hyperion::TransportError<f64>>(())
```

## Architecture

```text
src/
├── coefficient/  # role-typed reciprocal-length and mass coefficients
├── quantity/     # validated paths, energies, fluence, and ratios
├── transport/    # Beer-Lambert and diffusion laws
├── reference/    # bounded NIST photon-interaction tables
├── error.rs      # allocation-free typed failures
└── lib.rs        # documented module and re-export manifest
```

All arithmetic executes in `T: eunomia::RealField`; no computation widens to a
different scalar. Aequitas owns dimensions and units. Proteus supplies
validated mass density. Hyperion contains no array, allocator, scheduler,
geometry, backend, or consumer dependency.

The NIST reference lookup returns exact embedded knots and uses a natural
cubic spline in log-energy/log-coefficient space between them, matching the
interpolation family documented by
[NIST XCOM](https://physics.nist.gov/PhysRefData/Xcom/Text/chap3.html).
NIST's four-significant-digit display is an interpolation aid, not an accuracy
claim; independent XCOM off-knot checks are therefore regression evidence, not
a global error bound.

## Mathematical specification

For passive coefficients and non-negative path length:

```text
mu_s' = mu_s (1 - g)
mu_t = mu_a + mu_s
ell = 1 / mu_t
omega = mu_s / mu_t
tau = sum_i mu_i L_i
T = exp(-tau)
mu = (mu/rho) rho
D = 1 / (3 (mu_a + mu_s'))
ell_tr = 1 / (mu_a + mu_s')
mu_eff = sqrt(3 mu_a (mu_a + mu_s'))
delta = 1 / mu_eff
F(z) = F_0 exp(-mu_eff z)
```

The coefficient and Beer-Lambert definitions follow
[NISTIR 5632, Section 2](https://physics.nist.gov/PhysRefData/XrayMassCoef/chap2.html).
The diffuse-optics definitions and their domain follow the summary in
[Jacques and Pogue, Table 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC11166171/).
The ownership decision, validity boundaries, numerical evidence, and migration
ledger are recorded in
[ADR 0001](docs/adr/0001-photon-optical-interaction-boundary.md), including the
chromophore ownership revision. The chromophore lookup and
concentration-validation contract is documented in
[`docs/chromophore_spectra.md`](docs/chromophore_spectra.md).

## Verification

The committed gate is:

```sh
cargo fmt --all -- --check
cargo check --locked --all-features
cargo check --locked --no-default-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo nextest run --locked --all-features
cargo test --locked --doc --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
cargo run --locked --example photon_transport
cargo deny check
```

### Pre-push hook

Install the hooks once per clone:

```sh
git config core.hooksPath .githooks
```

Git never applies tracked hooks on its own, so this is a one-time step per
clone. The `pre-push` hook runs `scripts/lockfile.py --check`, which is the
same check CI runs. It matters most when working inside the Atlas stack: the
stack's `[patch]` overlay makes cargo resolve first-party dependencies to
local paths and write a `Cargo.lock` with every `source = "git+..."` line
stripped. That lock resolves fine under the overlay and fails every
`--locked` job in CI, so without the hook the corruption is invisible until a
runner reports it. Repair with `python3 scripts/lockfile.py --regenerate`.

## License

Licensed under either the MIT License or Apache License 2.0.
