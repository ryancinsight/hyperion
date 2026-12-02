# Active development targets — law v0.3.1 and photon Monte Carlo v0.3.0

The [backlog](backlog.md) owns work items. The [milestones](backlog/milestones.md) own capability exits. This checklist orders implementation, qualification and delivery by version. A target advances after its applicable checks pass at a recorded revision. An unchecked gate is open even if an earlier revision passed it.

## Foundation — establish the starting point

- [x] [patch] Record the two workspace manifests, the two published package histories, the existing Git consumers, and applicable release decisions. See the [baseline audit](gap_audit.md#december-2026-sprint-baseline).
- [x] [patch] Run the existing locked workspace test suite on Rust 1.97.0, without an Atlas overlay. The baseline passed 49 tests. Existing tests establish the starting point for both crates.
- [x] [patch] Check both libraries on the Rust 1.95 MSRV and reproduce two geometry gaps in the pinned packet source. See the [baseline audit](gap_audit.md#december-2026-sprint-baseline).
- [x] [patch] Verify both registry archives against the cached sparse index and identify their source revisions. A fresh MSRV consumer resolved both published crates with one Aequitas 0.5.0 identity and reproduced the packet findings.
- [x] [patch] Mark photon 0.2.0 as released in the changelog using the verified archive provenance. [Patch #136](https://github.com/ryancinsight/hyperion/pull/136)

## Optical laws — patch, minor and integration sprints

### v0.3.1 — compatible maintenance of the published law line

- [ ] [patch] Compare the `hyperion-transport` 0.3.0 archive and tag with main. Run the diffusion/radicand witnesses, Proteus attenuation and source-table tests against both, with real `f32`/`f64` and Eunomia `F32`/`F64` where supported. Reuse the existing range fixtures and identify any compatible fixes still missing in the archive.
- [ ] [patch] Exercise zero, subnormal, smallest normal and largest finite Proteus densities with extreme mass coefficients. Compare against the correctly rounded product and check typed overflow. Decide and document the underflow-to-zero policy before pinning it. A contract change moves to a pre-1.0 minor. If the archive needs only test or documentation work, close v0.3.1 as a verification checkpoint and record any release decision separately. A verification checkpoint still exits on checked evidence and takes no release tag.
- [ ] [patch] Reconcile draft [#130](https://github.com/ryancinsight/hyperion/pull/130) with the chosen patch branch. Use its native-scalar changes only after value-semantic comparison. The Eunomia `LN_10` item resumes when a compatible provider exposes the constant.

### v0.4.0 — converge the law distribution and qualify a fresh consumer

- [ ] [minor] Resolve the law crate identity through [ADR 0002](docs/adr/0002-release-scope-1-0.md). The proposed default continues `hyperion-transport` while keeping the `hyperion` Rust import. Reconcile the publication branch and main as one law implementation. If the owner chooses Git-only delivery or a new package ID, record the migration and Atlas registry-gate disposition before setting release metadata.
- [ ] [minor] Complete the [Git consumer and range exits](backlog/milestones.md#M-git-consumer). The fresh pinned consumer must combine a real Proteus density with the independently transcribed NIST reference knots, assert common SI units and cover range rejection. Add the corresponding registry-path consumer for an authorized package. Prove one Aequitas identity at the consumer boundary.
- [ ] [minor] Run the default-on and allocation-free no-std law path, maintained examples and book, then verify the dependency declaration and migration in Kwavers and the affected Helios and CFDrs law callers. Record version, source, feature set and observed values for each caller.

### v0.4.1 — close numerical resource acceptance

- [ ] [patch] Complete [HYPERION-DIFFUSION-RANGE-RESOURCE](backlog.md#HYPERION-DIFFUSION-RANGE-RESOURCE). Record paired results on AArch64 and x86-64, O2/O3, all four supported scalar forms, the three documented call contexts, no-std timing, peak stack and RSS. Apply the existing +2.206 ns/call upper confidence bound and baseline memory limits. Preserve the two-step effective-attenuation bound and the documented diffusion bounds.
- [ ] [patch] Check any repair against the same value and resource fixtures. Publish a maintenance patch only if the compatibility and delivery gates are met. The measurement blocks the stable law qualification.

### v0.5.0 — qualify the public numerical contract

- [ ] [minor] Establish the supported modules, typed value and error semantics, scalar and feature matrix, and reference-data provenance. Close value-semantic receipts for Beer–Lambert composition, diffusion, NIST range and interpolation, OMLC units and concentration, and absorbed deposition. Keep interpolation residual limits tied to the independent fixture evidence.
- [ ] [minor] Run pinned and registry consumers as applicable, with the documented support and migration rules. Measure zero allocation for the law path. Re-run the actual Kwavers, Helios and CFDrs contract checks where the candidate changes their inputs, feature unification or package identity. Archive the completed board entries tracked by [HYPERION-LEGACY-ITEMS](backlog.md#HYPERION-LEGACY-ITEMS) before freeze.

## Photon Monte Carlo — patch, minor and integration sprints

### v0.2.1 — repair valid rays in thin voxels

- [x] [patch] Merge the shallow-ray correction with passing public geometry and trace regressions. Verify both signs, a subnormal face start, exact tie ordering, and tally order through two thin cells. The public signature and earlier flight cases pass. [Sprint evidence](gap_audit.md#packet-geometry-v021)
- [x] [patch] Compare the 0.2.1 API with published 0.2.0, then package and run the tests from the normalized archive on Rust 1.95. See the sprint evidence above.
- [ ] [patch] Record the independent release approval, registry receipt and fresh registry consumer for v0.2.1.

### v0.3.0 — validate packet and material contracts

- [ ] [minor] Specify and enforce grid and geometry invariants, finite normalized directions, finite nonnegative weights, `0 ≤ μa ≤ μt`, `−1 ≤ g ≤ 1`, positive finite refractive indices, valid roulette inputs and limit semantics. Distinguish invalid inputs from exterior launches and exhausted histories. Test the zero-spacing-at-origin finding through the public entry, malformed cells and media, and valid face/corner and dielectric crossings. Document any pre-1.0 breaking API under Breaking and migrate both callers.
- [ ] [minor] Demonstrate correct incident-cell tallies, residual optical depth over vacuum and repeated material faces, internal Fresnel transmission/reflection including TIR, and exterior Open, Mirror and Dielectric behavior. Declare how zero budgets, boundary ties and tolerance-sensitive rounding affect the reported outcome.

### v0.3.1 — statistical and resource regression gates

- [ ] [patch] Assert analytic ballistic transmission `exp(−ΣμtL)` on a pure-absorbing layered domain, Fresnel and Snell behavior at normal/oblique incidence and near critical angle, and the Henyey–Greenstein mean cosine. Record seeds, counts, expected values, and confidence/precision bounds fixed before sampling.
- [ ] [patch] Compare analog and weighted absorption estimates to the same analytic or independently computed oracle. With roulette disabled, account for launched, absorbed, escaped and residual/truncated weight per history. With roulette enabled, verify unbiased ensemble estimates against the no-roulette reference and report unresolved step-limit tails separately. Benchmark packets/s and per-packet allocations against v0.3.0 on homogeneous and heterogeneous volumes, with the same source, seeds and outputs.

<a id="packet-consumers"></a>
### v0.4.0 — qualify the two actual packet consumers

- [ ] [minor] Run the Kwavers optical adapter and the Atlas registered CT/MR transport runner against the same candidate. The adapter retains source, scheduler and tally ownership. The study retains label-to-material mapping, contact geometry and first-passage observations. Demonstrate equal-index equivalence and a heterogeneous-index case with changed interface behavior, a common source and declared uncertainty. Inspect depth/fluence/absorption outputs and compare deposited, escaped and truncated contributions with the reference.
- [ ] [minor] Verify that both downstream product paths resolve the same approved crate version and compatible Aequitas identity with no workspace overrides. Record which quantities and callbacks the caller supplies, including RNG injection and reproducibility expectations. The packet crate stays independently releasable from the law crate.

<a id="major-version-sprints"></a>
## Major-version sprints — independent promotions

| Target | Optical-law exit | Photon Monte Carlo exit |
| --- | --- | --- |
| v1.0.0-alpha.1 | [ ] [major] Inventory supported types, errors, features, scalar coverage and provider identities. Demonstrate the pinned law consumer on the proposed API. | [ ] [major] Inventory checked inputs, terminal states, callbacks, estimators and reproducibility scope. Compile and exercise both adapters. |
| v1.0.0-beta.1 | [ ] [major] Freeze the approved surface and table/error policy. Pass the numerical, resource and downstream law checks. | [ ] [major] Freeze typed units, interface/tally conventions, limits and dependency/MSRV contract. Pass analytic, statistical, resource and downstream packet checks. |
| v1.0.0-rc.1 | [ ] [major] Repeat the complete law matrix and fresh-consumer run at the exact RC, exercising its approved source and artifact format. | [ ] [major] Repeat the complete packet matrix, fresh consumer and both product paths using the exact RC. |
| v1.0.0 | [ ] [major] Require the law release approval and exact final-tree evidence. Verify the authorized tag and any registry receipt. Resolve one fresh law consumer on the stable requirement. | [ ] [major] Require the packet release approval and exact final-tree evidence. Verify the tag, archive checksum and published dependency graph. Repeat both consumer paths with the stable requirement. |

- [ ] [major] Close the repository when both stable receipts are recorded and Atlas passes its Hyperion qualification criteria at the intended gitlink. Re-run the paired Kwavers graph with both stable providers and its shared typed dependencies. Advance the Atlas pin only after that evidence and independent review.
- [ ] [major] Reissue an affected prerelease with an incremented suffix after any frozen-contract fix. Repeat the affected numerical, compatibility and consumer gates before promotion.

## Common candidate gates

- [ ] [patch] From an isolated checkout, pass `cargo fmt --all -- --check`, `python3 scripts/lockfile.py --check`, workspace locked strict Clippy, Nextest, doctests, warning-denied Rustdoc, examples and supply-chain checks. Qualify both package libraries on the declared Rust 1.95 MSRV and run `cargo check --locked -p <law-package> --lib --no-default-features`. Record build and execution coverage per supported target.
- [ ] [patch] Run `cargo semver-checks` per changing package and applicable feature mode. Compare with the previous authorized tag or registry version, and compare beta/RC/stable against the frozen public surface. Resolve compatibility exceptions through the applicable ADR and migration notes.
- [ ] [patch] Use an exact candidate revision, normalized package contents and a fresh consumer outside the Atlas overlay. Verify the Git source package for Git delivery and use `cargo package --locked -p <package>` plus the authorized registry preflight for registry delivery. Record tag, archive checksums, lock and dependency IDs, checks, fixture bounds, performance context and consumer revisions in the [audit](gap_audit.md).
- [ ] [patch] Keep version and changelog updates atomic. Check required CI and independent review on the exact tree, then obtain release authorization before tagging or publishing. After authorized delivery, repeat clean resolution against the released artifact. A blocked gate keeps the previous verified version available.
