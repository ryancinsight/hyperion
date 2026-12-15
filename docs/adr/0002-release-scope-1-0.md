# ADR 0002: Hyperion release scope for 1.0

- Status: Accepted
- Date: 2026-11-09
- Class: `[arch]` `[minor]`

## Context

The default workspace has two packages with independent manifests. The root law crate is Git-only `hyperion` 0.1.1. Its published law lineage, `hyperion-transport`, uses the same Rust import `hyperion` and has tags `v0.2.0` and `v0.3.0` on release branches. The workspace member `hyperion-photon-mc` is at 0.2.0 in the manifest and on crates.io. See the [sprint baseline](../../gap_audit.md#december-2026-sprint-baseline) for evidence and open provenance checks.

## Decision

Version the packages independently. The [capability ladder](../../backlog/milestones.md) provides runnable source exits. The [checklist](../../backlog/sprints.md) sequences compatible patch work, minor qualification, and independent 1.0.0-alpha, beta, RC and stable promotions. Keep existing tags intact. Plan future package-qualified tags `<package>-v<version>` and confirm exact release metadata with the owner.

The proposed law identity continues the `hyperion-transport` 0.3 line while preserving the Rust import path. Atlas [ADR 0032](https://github.com/ryancinsight/atlas/blob/74f75b73e4acca2d771bf80aef0a934dbb57ce21/docs/adr/0032-modality-transport-and-therapy-boundaries.md) records that lineage. Atlas [ADR 0037](https://github.com/ryancinsight/atlas/blob/74f75b73e4acca2d771bf80aef0a934dbb57ce21/docs/adr/0037-facade-crates-and-registry-naming.md) proposes `hyperion-photon` instead. Before law v0.4.0 changes distribution, release authority must resolve this discrepancy, document migration from every admitted law source and pick one maintained source. The planning floor of 0.3.0 reserves subsequent versions above the known law release history. If `publish = false` remains in force, qualify the Git delivery by its exact source and obtain an explicit Atlas registry-gate disposition. A registry delivery requires the package dry run and registry receipt.

| Package | Supported 1.0 scope |
| --- | --- |
| Optical law | Typed interaction coefficients and optical depth, Beer–Lambert and local diffusion laws, OMLC chromophore spectra, bounded NIST lookup, Proteus density composition and local absorbed deposition. Keep the allocation-free no-std path. |
| Photon Monte Carlo | CPU Cartesian voxel traversal, typed packets and materials, residual optical depth, optical Fresnel and Henyey–Greenstein behavior, analog and weighted estimators, roulette, caller-provided RNG and tallies. |
| Caller-owned boundaries | Material identity and tissue presets, CT/HU and registration, source construction, scheduling, tally storage, therapy response and photoacoustic coupling. Ionizing cascades, dose transport, Maxwell solvers and GPU dispatch stay outside this release scope. |

## Consequences

- Land capability evidence at reviewed revisions. Resolve correctness findings and complete numerical/resource acceptance before the respective beta freeze. Diffusion range resource acceptance enters the law v0.4.1 checkpoint and gates its stable promotion.
- Keep release authority independent of engineering readiness. Each crate closes its own checklist at its exact release revision. Repository closure requires both stable receipts, the reviewed Atlas gitlink and applicable [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/74f75b73e4acca2d771bf80aef0a934dbb57ce21/docs/parity/repositories.json).
- Keep the accepted [ownership boundary](0001-photon-optical-interaction-boundary.md). Qualify Kwavers, Helios and CFDrs on the law paths they use. Qualify the packet boundary through Kwavers and the registered Atlas CT/MR runner.

## Revision 2026-12-15

The owner chose to continue the `hyperion-transport` registry line at 0.4.0 from main, with the Rust import `hyperion`. This settles the lineage discrepancy above in favour of `hyperion-transport` over the `hyperion-photon` name proposed in Atlas ADR 0037. Main is the one maintained law source; the v0.2.0 and v0.3.0 release-branch tags stay intact. A registry delivery still requires the package dry run, which passes at this revision, and the registry receipt.

## Revision 2026-12-02

The earlier source-capability ladder preserved the landed range repairs of [#84](https://github.com/ryancinsight/hyperion/pull/84) and added Proteus range and fresh Git consumer exits in [#134](https://github.com/ryancinsight/hyperion/pull/134). This revision assigns those exits to the law v0.4.0 capability milestone, adds packet geometry and release milestones, and puts distribution authorization in the release checklist. The authority decision precedes any registry transition.
