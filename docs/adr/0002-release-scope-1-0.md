# ADR 0002: Hyperion release scope for 1.0

- Status: Accepted
- Date: 2026-11-09
- Class: `[arch]` `[minor]`

## Context

The workspace holds two packages and no `[workspace.package]`, so their versions are independent: the root law crate `hyperion` (manifest 0.1.1, `publish = false`) and the member `hyperion-photon-mc` (manifest 0.2.0). At default `584de5084193`:

- Tags `v0.2.0` and `v0.3.0` name `hyperion-transport` 0.2.0 and 0.3.0, the registry identity of the root law crate (`[lib] name = "hyperion"` in the tagged manifest). They sit on `release/aequitas-0.4` and `release/aequitas-0.5`; neither is reachable from the default branch. crates.io lists `hyperion-transport` 0.2.0 and 0.3.0 and `hyperion-photon-mc` 0.2.0 (lookup 2026-12-02).
- The correctness repairs of PR #84 are merged (`57dc43348b7f`); resource acceptance of the diffusion range repair is open on the board.
- Hosted CI at that revision passes its 49 tests and three examples (run 46573625632).

## Decision

Scope is the capability areas below. The ladder in `backlog/milestones.md` plans versions of `hyperion` only, counted from the later of its highest tag (0.3.0) and its manifest (0.1.1): M-git-consumer 0.4.0, then M-1.0 at 1.0.0 through beta, release candidate and release.

| Capability area | Package | State | Evidence |
| --- | --- | --- | --- |
| Typed coefficients, optical depth, Beer-Lambert transmission, mean free paths, albedos | `hyperion` | delivered | `tests/contracts/transport_theorems.rs` |
| Diffusion coefficient, effective attenuation, penetration depth and planar fluence decay across each format's positive range | `hyperion` | delivered; resource acceptance open | `tests/diffusion_range_regressions.rs`, `tests/diffusion_range_boundaries/` |
| Bounded NIST mass-attenuation lookup | `hyperion` | delivered | `tests/contracts/nist_reference.rs` |
| Hemoglobin extinction spectra and absorption | `hyperion` | delivered | `src/coefficient/chromophore/tests.rs` |
| Local absorbed deposition | `hyperion` | delivered | `src/transport/deposition.rs` tests, example `book_diffusion_deposition` |
| Proteus constitutive density into mass attenuation | `hyperion` | delivered in repository; through a Git consumer in scope | contract test; M-git-consumer |
| Git-first distribution at a pinned revision | `hyperion` | in scope | M-git-consumer, M-1.0 |
| Voxel photon packet transport | `hyperion-photon-mc` | delivered and released 0.2.0; versions apart from the ladder | `crates/hyperion-photon-mc/tests/flight.rs` |
| Registry identity of the root law crate (`hyperion`, unpublished, against `hyperion-transport` 0.3.0) | `hyperion` | non-goal here; release authority decides | none |
| Material identity, tissue presets, CT/HU calibration, geometry, solvers, dose deposition, GPU dispatch | none | non-goal | [ADR 0001](0001-photon-optical-interaction-boundary.md) |

Publication stays Git-first unless explicit release authority decides the registry identity.

At 1.0.0 each exit carries evidence at its exact revision, with this member's [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json); every critical feature needs a complete implementation and passing product-path acceptance.

Resource acceptance of the diffusion range repair is a `verification` item of M-git-consumer; it does not gate that milestone, whose standing condition is no open `correctness` item.

## Alternatives

- Keep the ladder M-correctness (0.1.2), M-consumer-contract (0.2.0), M-1.0: rejected. The repairs of M-correctness landed, its remainder is a verification item and not a capability, and both planned versions sit below the 0.3.0 tag.
- Plan 0.2.0 and 0.3.0 for the root crate: rejected. Both collide with existing tags and registry versions of `hyperion-transport`.

## Consequences

- Open board items carry `milestone:` values that name a ladder block.
- A milestone closes when its exit checks pass at a fetched default commit; release authority stays explicit for every release.
- This ADR is rewritten in place as scope evidence changes.

Revised 2026-12-02: three milestones (M-correctness 0.1.2, M-consumer-contract 0.2.0, M-1.0) became M-git-consumer 0.4.0 and M-1.0; the 0.1.2 repairs landed and the old versions sat below tags v0.2.0 and v0.3.0 (tags and crates.io lookup above).
