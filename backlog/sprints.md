# Active development targets — Git law v0.1.7 and photon Monte Carlo v0.4.8

The [backlog](../backlog.md) owns work items. The [milestones](milestones.md) own capability exits. This checklist orders implementation, qualification and delivery by version. A target advances after its applicable checks pass at a recorded revision. An unchecked gate is open even if an earlier revision passed it.

## Foundation — establish the starting point

- [x] [patch] Record the two workspace manifests, the two published package histories, the existing Git consumers, and applicable release decisions. See the [baseline audit](../gap_audit.md#december-2026-sprint-baseline).
- [x] [patch] Run the existing locked workspace test suite on Rust 1.97.0, without an Atlas overlay. The baseline passed 49 tests. Existing tests establish the starting point for both crates.
- [x] [patch] Check both libraries on the Rust 1.95 MSRV and reproduce two geometry gaps in the pinned packet source. See the [baseline audit](../gap_audit.md#december-2026-sprint-baseline).
- [x] [patch] Verify both registry archives against the cached sparse index and identify their source revisions. A fresh MSRV consumer resolved both published crates with one Aequitas 0.5.0 identity and reproduced the packet findings.
- [x] [patch] Mark photon 0.2.0 as released in the changelog using the verified archive provenance. [Patch #136](https://github.com/ryancinsight/hyperion/pull/136)

## Optical laws — patch, minor and integration sprints

<a id="law-chromophore-lookup-v013"></a>
### Git-source v0.1.3 — share hemoglobin lookup

- [x] [patch] Store one wavelength grid. Look up the interpolation bracket once for mixed absorption and preserve exact knots and sub-knot arithmetic across four scalar types.
- [x] [patch] Compare paired timings and allocations. Pass 223 patch compatibility checks, 18 Rust 1.95 law tests with default features disabled, and 18 pinned consumer tests. [Sprint evidence](../gap_audit.md#law-chromophore-lookup-v013)
- [x] [patch] Pass hosted checks and merge the Git-source patch at `b36cddeabc51`. [Hyperion #160](https://github.com/ryancinsight/hyperion/pull/160)

<a id="law-nist-grid-v014"></a>
### Git-source v0.1.4 — share NIST spline energy grids

- [x] [patch] Share the energy and log-energy grids, preserve all knot values and error payloads across four scalar types, and verify the stored spline curvature.
- [x] [patch] Compare paired timings and allocations. Pass 223 patch compatibility checks and 19 Rust 1.95 law tests with default features disabled. [Sprint evidence](../gap_audit.md#law-nist-grid-v014)
- [x] [patch] Complete the independent PR review, pass the hosted checks, and merge at `9bc484d20d53`. [Hyperion #162](https://github.com/ryancinsight/hyperion/pull/162)

<a id="law-layered-optical-depth-v015"></a>
### Git-source v0.1.5 — validate the running optical-depth sum

- [x] [patch] Share typed multiplication and verify native rounding, overflow payloads and iterator stopping across all four scalar forms.
- [x] [patch] Compare short and long layered workloads. Pass 223 patch compatibility checks and 32 Rust 1.95 law unit and contract tests with default features disabled. [Sprint evidence](../gap_audit.md#law-layered-optical-depth-v015)
- [x] [patch] Complete the independent PR review, pass the hosted checks, and merge at `d7ee5c6f7db3`. [Hyperion #163](https://github.com/ryancinsight/hyperion/pull/163)

<a id="law-validated-optical-coefficients-v016"></a>
### Git-source v0.1.6 — reuse validated ordinary optical coefficients

- [x] [patch] Reuse the constructor invariant while storing two scalars. Share zero and reciprocal-overflow handling for optional paths. Exercise signed zero, vacuum and subnormal coefficients in all four scalar forms.
- [x] [patch] Compare the three ordinary queries across all four scalar forms and pass 223 patch checks and 33 Rust 1.95 law unit and contract tests with default features disabled. [Sprint evidence](../gap_audit.md#law-validated-optical-coefficients-v016)
- [x] [patch] Complete independent review, pass hosted checks, and merge at `15fdcd23de38`. [Hyperion #165](https://github.com/ryancinsight/hyperion/pull/165)

<a id="law-prepared-nist-energy-v017"></a>
### Git-source v0.1.7 — reuse NIST energy preparation

- [x] [patch] Share the exact-knot bypass and native interpolation weights. Expose a prepared energy for reuse by all three embedded materials.
- [x] [patch] Verify compact layout, allocation-free evaluation, matched one- and three-material timings, Rust 1.95, and 223 compatibility checks. [Sprint evidence](../gap_audit.md#law-prepared-nist-energy-v017)
- [ ] [patch] Record independent review, hosted checks and delivery of the Git-source patch.

### v0.3.1 — compatible maintenance of the published law line

- [x] [patch] Compare the `hyperion-transport` 0.3.0 archive, tag and Git source. Both Rust 1.95 consumer paths passed 17 range, Proteus and NIST checks across the supported scalar forms. [Sprint evidence](../gap_audit.md#law-validated-diffusion-v012)
- [x] [patch] Verify zero, subnormal, smallest normal and largest finite densities. Native attenuation rounds to zero at underflow where applicable. Reject flushed subnormal products and finite replacements for overflow.
- [x] [patch] Merge the Git-source law v0.1.2 optimization after hosted checks. The registry law maintenance checkpoint retains the 0.3.0 archive as its baseline. [Hyperion #145](https://github.com/ryancinsight/hyperion/pull/145)
- [ ] [patch] Reconcile draft [#130](https://github.com/ryancinsight/hyperion/pull/130) with the chosen patch branch. Use its native-scalar changes only after value-semantic comparison. The Eunomia `LN_10` item resumes when a compatible provider exposes the constant.

### v0.4.0 — converge the law distribution and qualify a fresh consumer

- [ ] [minor] Resolve the law crate identity through [ADR 0002](../docs/adr/0002-release-scope-1-0.md). The proposed default continues `hyperion-transport` while keeping the `hyperion` Rust import. Reconcile the publication branch and main as one law implementation. If the owner chooses Git-only delivery or a new package ID, record the migration and Atlas registry-gate disposition before setting release metadata.
- [ ] [minor] Complete the [Git consumer and range exits](milestones.md#M-git-consumer). The fresh pinned consumer must combine a real Proteus density with the independently transcribed NIST reference knots, assert common SI units and cover range rejection. Add the corresponding registry-path consumer for an authorized package. Prove one Aequitas identity at the consumer boundary.
- [ ] [minor] Run the default-on and allocation-free no-std law path, maintained examples and book, then verify the dependency declaration and migration in Kwavers and the affected Helios and CFDrs law callers. Record version, source, feature set and observed values for each caller.

### v0.4.1 — close numerical resource acceptance

- [ ] [patch] Complete [HYPERION-DIFFUSION-RANGE-RESOURCE](../backlog.md#HYPERION-DIFFUSION-RANGE-RESOURCE). Record paired results on AArch64 and x86-64, O2/O3, all four supported scalar forms, the three documented call contexts, no-std timing, peak stack and RSS. Apply the existing +2.206 ns/call upper confidence bound and baseline memory limits. Preserve the two-step effective-attenuation bound and the documented diffusion bounds.
- [ ] [patch] Check any repair against the same value and resource fixtures. Publish a maintenance patch only if the compatibility and delivery gates are met. The measurement blocks the stable law qualification.

### v0.5.0 — qualify the public numerical contract

- [ ] [minor] Establish the supported modules, typed value and error semantics, scalar and feature matrix, and reference-data provenance. Close value-semantic receipts for Beer–Lambert composition, diffusion, NIST range and interpolation, OMLC units and concentration, and absorbed deposition. Keep interpolation residual limits tied to the independent fixture evidence.
- [ ] [minor] Run pinned and registry consumers as applicable, with the documented support and migration rules. Measure zero allocation for the law path. Re-run the actual Kwavers, Helios and CFDrs contract checks where the candidate changes their inputs, feature unification or package identity.

- [x] [patch] Archive the eight legacy board entries and preserve their delivery and distribution records. [Audit](../gap_audit.md#HYPERION-LEGACY-ITEMS)

## Photon Monte Carlo — patch, minor and integration sprints

### v0.2.1 — repair valid rays in thin voxels

- [x] [patch] Merge the shallow-ray correction with passing public geometry and trace regressions. Verify both signs, a subnormal face start, exact tie ordering, and tally order through two thin cells. The public signature and earlier flight cases pass. [Sprint evidence](../gap_audit.md#packet-geometry-v021)
- [x] [patch] Compare the 0.2.1 API with published 0.2.0, then package and run the tests from the normalized archive on Rust 1.95. See the sprint evidence above.
- [ ] [patch] Record the independent release approval, registry receipt and fresh registry consumer for v0.2.1.

### v0.3.0 — validate packet and material contracts

- [x] [minor] Enforce checked grid, packet, estimator, material and dielectric inputs. Test the zero-spacing launch, shared rounded face, corner and boundary outcomes. [Sprint evidence](../gap_audit.md#packet-validation-v030)
- [x] [minor] Check incident-cell tallies, residual optical depth through vacuum, oblique transmission and total internal reflection. Rehearse both consumer adapters against `try_trace`; version pin migration and end-to-end qualification remain in v0.4.0.
- [ ] [minor] Record release approval, registry receipt and a fresh registry consumer for v0.3.0.

### v0.3.1 — statistical and resource regression gates

- [x] [patch] Match layered Beer–Lambert, Fresnel, Snell and HG oracles at fixed tolerances. Close individual weight without roulette and compare roulette with the unweighted ensemble expectation. Verify finite-budget residuals and record the negative control.
- [x] [patch] Compare the v0.3.0 and v0.3.1 resource harness on both volumes. Confirm zero allocations and matched printed totals. Median throughput changed by −0.8% for the homogeneous volume and −4.5% for the heterogeneous volume. [Sprint evidence](../gap_audit.md#packet-estimators-v031)
- [x] [patch] All three required hosted checks passed on the unchanged candidate. [PR #138](https://github.com/ryancinsight/hyperion/pull/138) auto-merged.
- [ ] [patch] Record the v0.3.1 release approval, registry receipt and fresh registry consumer.

<a id="packet-hot-path-v032"></a>
### v0.3.2 — share traversal, Fresnel sampling and estimator dispatch

- [x] [patch] Choose the concrete collision policy once per packet. Reuse checked grid bounds and rounded face data. Share Fresnel sampling across axis-aligned and arbitrary normals.
- [x] [patch] Pass the analytic and seeded checks, compare aggregate tallies and allocations using paired release-mode runs, and rehearse both downstream consumers. [Sprint evidence](../gap_audit.md#packet-optimization-v032)
- [x] [patch] Verify all three hosted checks and merge [#140](https://github.com/ryancinsight/hyperion/pull/140) to main after #138.
- [ ] [patch] Record the v0.3.2 release approval, registry receipt and a fresh registry consumer.

<a id="packet-consumers"></a>
### v0.4.0 — qualify the two actual packet consumers

- [x] [minor] Validate the grid once and use the same checked transport loop for one-shot and prepared launches. Verify core behavior, launch throughput, and traced allocations. [PR #142](https://github.com/ryancinsight/hyperion/pull/142)
- [x] [minor] Rehearse the prepared path in Kwavers and the registered Atlas CT/MR runner. Verify matched indices, heterogeneous interfaces, the MCML reference slab, and seeded equivalence against v0.3.2. Inspect depth, track-length and absorption tallies and report paired sampling uncertainty. [Sprint evidence](../gap_audit.md#packet-prepared-grid-v040)
- [x] [minor] Merge the provider after the [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47022109747). [PR #142](https://github.com/ryancinsight/hyperion/pull/142) merged at `38194e2f5322`.
- [x] [minor] Pass both product checks on the exact Git pin and merge the prepared adapter changes. The isolated locked checks resolved one Aequitas 0.5.0 identity in each product. [Kwavers #1211](https://github.com/ryancinsight/kwavers/pull/1211) · [Atlas #886](https://github.com/ryancinsight/atlas/pull/886)
- [ ] [minor] Record release approval, the packet registry receipt and both clean downstream resolutions.

<a id="packet-scattering-flight-v041"></a>
### v0.4.1 — specialize the scattering frame and vacuum flight

- [x] [patch] Share scattering azimuth coefficients and the optical-depth state. Verify the exact unit-axis basis and preserve random sampling when a vacuum launch enters material.
- [x] [patch] Pass the Rust 1.95 archive, patch SemVer checks, both locked consumer rehearsals and paired throughput and allocation runs. [Sprint evidence](../gap_audit.md#packet-scattering-v041)
- [x] [patch] Pass all three hosted checks and merge to main at `fdbbc82b8d0a`. [Hyperion #144](https://github.com/ryancinsight/hyperion/pull/144)
- [ ] [patch] Record the v0.4.1 registry release receipt.

<a id="packet-gaia-grid-v042"></a>
### v0.4.2 — share Cartesian voxel geometry with Gaia

- [x] [patch] Consolidate bounds, location, face crossings and neighbors in the zero-dependency Gaia leaf. Preserve Aequitas quantities and optical estimator, material and observer behavior. [Gaia #259](https://github.com/ryancinsight/gaia/pull/259) · [Hyperion #143](https://github.com/ryancinsight/hyperion/pull/143)
- [x] [patch] Run Rust 1.95 library checks, patch API comparison and the fixed-seed throughput and allocation tests. [Sprint evidence](../gap_audit.md#packet-gaia-v042)
- [x] [patch] Merge the Gaia provider after its hosted checks. The initial Hyperion adoption trial and the combined v0.4.2 candidate passed source checks on the exact Git pin. [Gaia CI](https://github.com/ryancinsight/gaia/actions/runs/47122648623) · [Hyperion CI](https://github.com/ryancinsight/hyperion/actions/runs/47123127662)
- [x] [patch] Remove the initial ballistic regression by borrowing the Gaia grid and inlining the prepared trace. Two paired series measured +33.36% and +35.31% on the one-voxel benchmark with matching tallies and zero allocations.
- [x] [patch] Verify the Gaia v0.1.0 registry checksum and source revision, pin the registry provider, and pass 31 tests and one doctest from the normalized Hyperion archive on Rust 1.95. [Registry package](https://crates.io/crates/gaia-cartesian/0.1.0)
- [x] [patch] Pass all three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47147328732) and merge the registry-backed packet crate at `c60ed9d1c891`. [Hyperion #143](https://github.com/ryancinsight/hyperion/pull/143)
- [x] [patch] Refresh the Kwavers and Atlas CT/MR pins through the [v0.4.5 rollout](#packet-normal-incidence-v045).
- [ ] [patch] Record the v0.4.2 registry release receipt.

<a id="packet-flight-state-v043"></a>
### v0.4.3 — compact optical depth and streamline validation

- [x] [patch] Store both flight phases in one scalar. Share the material predicate at launch and adjacent voxels without changing errors or scoring order.
- [x] [patch] Pass the signed-zero, residual depth, optical, and paired resource checks. Pass 223 patch SemVer checks and 32 tests and one doctest from the normalized Rust 1.95 package. [Sprint evidence](../gap_audit.md#packet-flight-state-v043)
- [x] [patch] Pass three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47155465996) and merge at `443c2342f752`. [Hyperion #146](https://github.com/ryancinsight/hyperion/pull/146)
- [ ] [patch] Record the registry receipt and locked downstream resolution.

<a id="packet-cartesian-refraction-v044"></a>
### v0.4.4 — specialize voxel-face refraction

- [x] [patch] Share Snell scaling and Fresnel sampling and specialize the Cartesian tangent for each axis. Check direction bits, reflection/transmission outcomes, and RNG advancement against the full calculation.
- [x] [patch] Compare paired release-mode throughput, tallies and allocations in four workloads. Pass 223 patch compatibility checks and 33 tests plus one doctest from the Rust 1.95 archive. [Sprint evidence](../gap_audit.md#packet-cartesian-refraction-v044)
- [x] [patch] Rehearse direct locked pins in Kwavers and the Atlas CT/MR transport runner. Pass both local consumer checks.
- [x] [patch] Pass all three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47204262695) and merge at `150300edc3112`. [Hyperion #147](https://github.com/ryancinsight/hyperion/pull/147)
- [ ] [patch] Record registry delivery and actual downstream pins.

<a id="packet-normal-incidence-v045"></a>
### v0.4.5 — specialize normal-incidence interfaces

- [x] [patch] Share scaled Fresnel power and skip tangent reconstruction for exact axial transmission. Compare both polarizations and exercise signed-zero tangents, near-axis rays and extreme indices.
- [x] [patch] Compare five seeded workloads and pass 223 patch compatibility checks, 34 tests and one doctest from the Rust 1.95 archive, and both local locked consumer checks. [Sprint evidence](../gap_audit.md#packet-normal-incidence-v045)
- [x] [patch] Pass hosted checks and merge at `0aaa3732539b`. [Hyperion #148](https://github.com/ryancinsight/hyperion/pull/148) · [CI](https://github.com/ryancinsight/hyperion/actions/runs/47240733343)
- [x] [patch] Merge [Kwavers #1218](https://github.com/ryancinsight/kwavers/pull/1218) and [Atlas #909](https://github.com/ryancinsight/atlas/pull/909), which advanced the consumers to v0.4.5.
- [ ] [patch] Record registry delivery.

<a id="packet-launch-validation-v046"></a>
### v0.4.6 — inline launch validation

- [x] [patch] Inline the common launch gate and use one inclusive unit-direction interval. Cover both interval boundaries, overflow, infinity and NaN before any tally or RNG use.
- [x] [patch] Compare five prepared and one-shot workloads. Pass 223 patch compatibility checks, 34 tests and one doctest from the Rust 1.95 archive, and both local locked consumer checks. [Sprint evidence](../gap_audit.md#packet-launch-validation-v046)
- [x] [patch] Pass all three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47245357405) and merge at `541ec4b0f87b`. [Hyperion #150](https://github.com/ryancinsight/hyperion/pull/150)
- [ ] [patch] Record registry delivery.

<a id="packet-checked-movement-v047"></a>
### v0.4.7 — share checked packet movement

- [x] [patch] Inline movement, snapping and finiteness checks. Share the position predicate with launching and verify that snap order preserves a valid face crossing after an intermediate overflow.
- [x] [patch] Compare the five prepared workloads. Pass 223 patch compatibility checks, 35 tests and one doctest from the Rust 1.95 archive, and both local locked consumer checks. [Sprint evidence](../gap_audit.md#packet-checked-movement-v047)
- [x] [patch] Pass all three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47391261180) and merge at `9f6137115652`. [Hyperion #159](https://github.com/ryancinsight/hyperion/pull/159)
- [ ] [patch] Record registry delivery.

<a id="packet-vacuum-traversal-v048"></a>
### v0.4.8 — bypass vacuum optical-depth arithmetic

- [x] [patch] Share typed face-depth and collision selection. Verify signed-zero vacuum, exact ties and the inclusive finite material interval.
- [x] [patch] Compare all five workloads with prepared and one-shot traces. Pass 223 patch compatibility checks and the Rust 1.95 archive tests. [Sprint evidence](../gap_audit.md#packet-vacuum-traversal-v048)
- [x] [patch] Pass independent review and all hosted checks. Merge at `b723a24685bc`. [Hyperion #166](https://github.com/ryancinsight/hyperion/pull/166)
- [ ] [patch] Record registry delivery.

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
- [ ] [patch] Use an exact candidate revision, normalized package contents and a fresh consumer outside the Atlas overlay. Verify the Git source package for Git delivery and use `cargo package --locked -p <package>` plus the authorized registry preflight for registry delivery. Record tag, archive checksums, lock and dependency IDs, checks, fixture bounds, performance context and consumer revisions in the [audit](../gap_audit.md).
- [ ] [patch] Keep version and changelog updates atomic. Check required CI and independent review on the exact tree, then obtain release authorization before tagging or publishing. After authorized delivery, repeat clean resolution against the released artifact. A blocked gate keeps the previous verified version available.
