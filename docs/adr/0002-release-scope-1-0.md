# ADR 0002: Hyperion release scope for 1.0

- Status: Accepted
- Date: 2026-11-09
- Class: `[arch]` `[minor]`

## Context

The workspace holds two packages and no `[workspace.package]`: the root law crate `hyperion` (manifest 0.1.1, `publish = false`) and the member `hyperion-photon-mc` (manifest 0.2.0). At default `584de5084193`:

- Tags `v0.2.0` and `v0.3.0` name `hyperion-transport` 0.2.0 and 0.3.0 (`[lib] name = "hyperion"`, `publish = true`) on `release/aequitas-0.4` and `release/aequitas-0.5`; neither is reachable from the default branch. crates.io lists `hyperion-transport` 0.2.0 and 0.3.0 and `hyperion-photon-mc` 0.2.0 (lookup 2026-12-02). The bare crates.io name `hyperion` belongs to an unrelated crate (repository patrickisgreene/hyperion, 0.2.1; same lookup).
- Assumption A1 (labelled, not decided): the root crate `hyperion` continues the `hyperion-transport` lineage. Atlas ADR 0032 (Accepted for shared optical photon transport, 2026-11-30) states that `hyperion-transport` is the published name of the optical-law crate on the 0.3 line and that its identity is preserved. Atlas ADR 0037 (Proposed) would instead rename the root crate `hyperion-photon` and leave `hyperion-transport` free. The ladder plans only 1.0.0, which is valid under either answer; the answer changes tag collisions and nothing else here.
- The correctness repairs of PR #84 are merged (`57dc43348b7f`); resource acceptance of the diffusion range repair is open on the board.
- Hosted CI at that revision passes its 49 tests and three examples (run 46573625632).

## Decision

**Independent versioning.** `hyperion` and `hyperion-photon-mc` version independently, and release tags take the independent form `<package>-v<version>`; the existing `v0.2.0` and `v0.3.0` stay the `hyperion-transport` lineage. Rejected: one `[workspace.package]` unit, which would renumber a crate already published at 0.2.0 or the root crate below its 0.3.0 line.

**Scope.** The capability areas below are the 1.0 scope. They are delivered today except the two rows marked in scope, so the ladder holds one block, the final one, planned at 1.0.0 with no intermediate minor.

| Capability area | Package | State | Evidence |
| --- | --- | --- | --- |
| Typed coefficients, optical depth, Beer-Lambert transmission, mean free paths, albedos | `hyperion` | delivered | `tests/contracts/transport_theorems.rs` |
| Diffusion coefficient, effective attenuation, penetration depth and planar fluence decay across each format's positive range | `hyperion` | delivered; resource acceptance open | `tests/diffusion_range_regressions.rs`, `tests/diffusion_range_boundaries/` |
| Bounded NIST mass-attenuation lookup | `hyperion` | delivered | `tests/contracts/nist_reference.rs` |
| Hemoglobin extinction spectra and absorption | `hyperion` | delivered | `src/coefficient/chromophore/tests.rs` |
| Local absorbed deposition | `hyperion` | delivered | `src/transport/deposition.rs` tests, example `book_diffusion_deposition` |
| Proteus constitutive density into mass attenuation | `hyperion` | delivered in repository | `tests/contracts/transport_theorems.rs` |
| Proteus densities at the representability edges | `hyperion` | in scope | exit of M-git-consumer |
| Git-first distribution consumed at a pinned revision | `hyperion` | in scope | exit of M-git-consumer |
| Voxel photon packet transport | `hyperion-photon-mc` | delivered, released 0.2.0 | `crates/hyperion-photon-mc/tests/flight.rs` |
| Registry identity of the root law crate | `hyperion` | non-goal here; release authority decides | none |
| In the root crate: material identity, tissue presets, CT/HU calibration, geometry, solvers, dose deposition, GPU dispatch, Maxwell and radiative-transfer solvers | `hyperion` | non-goal; packet transport lives in `hyperion-photon-mc` | [ADR 0001](0001-photon-optical-interaction-boundary.md) |
| Release candidate tagging and the 1.0.0 release | `hyperion` | non-goal of the ladder; the blocked release item owns it | board |
| Exact-revision review of the consumer contract | `hyperion` | non-goal of the ladder; the judge status on each merge delivers it | board |

**Publish dry run waived.** The final block's publish dry run cannot run while `publish = false`, because `cargo publish --dry-run` refuses the package. The decision waives it until release authority decides the registry identity; the first release under a registry name runs it. Reason: distribution is Git-first (README) and the identity is undecided. This is a decision the owner can veto.

Resource acceptance of the diffusion range repair is a `verification` item of M-git-consumer; it does not gate that milestone, whose standing condition is no open `correctness` item.

At 1.0.0 each exit carries evidence at its exact revision, with this member's [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json); every critical feature needs a complete implementation and passing product-path acceptance. Those criteria list a registry receipt and a `registry` gate, which conflict with Git-first distribution until the identity decision lands; the release item records that conflict.

## Alternatives

- Keep the ladder M-correctness (0.1.2), M-consumer-contract (0.2.0), M-1.0: rejected. The repairs landed, 0.1.2 is a patch, and both planned versions sit below the 0.3.0 line of tag `v0.3.0` under A1.
- A separate M-1.0 block for beta freeze and release candidate: rejected. Its only failing exit would test a tag that needs release authority, so no feature change could pass it.
- Plan 0.2.0 before 1.0.0 if the root crate is a distinct identity from `hyperion-transport`: possible, since a distinct identity has no 0.3.0 line; it still ends at 1.0.0 and the intermediate minor adds no capability.

## Consequences

- Open board items carry `milestone:` values that name a ladder block.
- The milestone closes when its exit checks pass at a fetched default commit; its close files the release item's candidate steps.
- This ADR is rewritten in place as scope evidence changes.

## Revision 2026-12-02

Three milestones (M-correctness 0.1.2, M-consumer-contract 0.2.0, M-1.0) became one, M-git-consumer 1.0.0. Evidence: the tags, the crates.io lookup and `backlog/milestones.md`.

- M-correctness: the exit named `HYPERION-DIFFUSION-POSITIVE-RANGE` and `HYPERION-EFFECTIVE-UNDERFLOW`, which no board item carried, plus the whole gates (format, Clippy, Nextest, doctests, Rustdoc). Moved: the two IDs became the tests `diffusion_positive_single`, `diffusion_positive_double`, `effective_underflow_single` and `effective_underflow_double` (passing in the CI run above). Removed: the whole-gate conditions, which the Definition of Done applies to every merge. Why: an exit is one feature with a named check.
- M-consumer-contract: the exit "contract tests pass on `cargo nextest run`" moved to the test `transport_theorems::proteus_constitutive_material_composes_with_transport_for_supported_scalars`. Moved: "provider dependency pins and lock coherent with fetched stack defaults" became a standing condition (Lockfile integrity job; requirements admit the fetched provider release). Planned 0.2.0 equalled an existing tag.
- M-1.0: the exit "README and rustdoc describe the public boundary and examples" moved to the standing README, example and book builds, with warning-denied Rustdoc in the CI verify job. Weakened: a description of the boundary became builds that must pass. The beta, candidate and 1.0.0 steps moved to the blocked release item.
- Deleted qualification item: underflow with Proteus inputs became an exit and an item (no test combined the two at the base); the Git consumer and reference tables became an exit and an item; resource cost stays an item; the exact-revision review of the consumer contract and the repeat of exits at the candidate became the two non-goal rows above and the release item.
