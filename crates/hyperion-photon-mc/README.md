# Optical photon Monte Carlo

The provider traces a packet through a Cartesian material field. Its caller supplies Aequitas lengths, reciprocal-length material coefficients and dimensionless optical parameters, a unit-direction source packet, RNG, boundary policy and tally observer. Ordinary radiance is unpolarized. Henyey–Greenstein scattering and Fresnel interfaces model optical tissue interactions. The analog estimator deposits a whole packet at absorption. The weighted estimator deposits the absorption fraction at a collision and optionally uses Russian roulette on the surviving weight.

Call `transport::try_trace` for recoverable input errors. Pass `TraceLimits` with named collision and face budgets. It checks the grid, packet, estimator, and initial material before sampling or scoring. Fresnel helpers take a `RefractivePair` and dimensionless direction cosines. Invalid material and dielectric boundary values encountered during transport return a typed error with the voxel context. Earlier tallies remain in the observer. The existing `transport::trace` signature remains available for validated callers and panics on a tracing error.

Use `Grid::prepare` once when multiple histories share a grid. Call
`PreparedGrid::locate` and `PreparedGrid::try_trace` from the same immutable
value, including across worker threads. The prepared geometry caches the
outer faces inline and has no heap storage. Packet, estimator, and visited
material checks apply to every history.
Gaia's `gaia-cartesian` crate supplies the implicit voxel geometry.
Hyperion retains Aequitas units at its public boundary and owns optical
flight, estimator and tally semantics.


Use positive finite spacings and indices, nonzero grid axes, finite nonnegative packet weights and coefficients, absorption at most total extinction, and anisotropy in [−1, 1]. Grid cells are half-open. Normal outcomes include absorption, escape with face and weight, roulette, exterior launch and exhausted budgets. Residual optical thickness crosses material faces and vacuum. A reflected packet stays in its incident voxel. Kwavers supplies its source, material map, scheduler and tallies. The head study supplies CT labels, contact geometry and first-passage tallies. More detail lives in the [checked transport contract](src/transport/README.md).

This workspace member is separate from the no-std optical-law crate. The quantities store canonical SI values in the existing double precision and an injected `UniformStream` (with `PhotonStream` backed by `tyche-core`). It does not simulate ionizing radiation cascades or dose. Existing code moved from Kwavers retains the enclosed MIT license.
