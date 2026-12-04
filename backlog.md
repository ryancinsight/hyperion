# Hyperion backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

The [sprint checklist](backlog/sprints.md) sequences the law and packet release lines. The [milestone ladder](backlog/milestones.md) binds capability exits to their workspace packages. The [audit](gap_audit.md#december-2026-sprint-baseline) records the starting evidence.

<a id="HYPERION-LAW-LINEAGE"></a>
## HYPERION-LAW-LINEAGE — Reconcile Git and published law sources [minor] — todo
- priority: architecture; milestone: M-git-consumer; needs: none; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: root law manifests, release branch, README, ADR 0002 and downstream dependency declarations.
- Outcome: v0.3.1 qualifies the released baseline and scopes compatible maintenance. v0.4.0 provides one law source with reviewed package identity and a Kwavers, Helios and CFDrs migration where their dependencies change.
- Oracle: resolve each supported distribution in a fresh consumer, obtain one Aequitas identity at the typed boundary and match the Proteus/NIST oracle. Compare the approved candidate with the previous release of the same package lineage.
- Next step: compare the v0.3.0 archive, tag and main; record the owner decision and update package selectors in the board, CI and release tooling with any authorized rename.

<a id="HYPERION-PACKET-ORACLES"></a>
## HYPERION-PACKET-ORACLES — Qualify absorption, scattering and boundary tallies [patch] — todo
- priority: verification; milestone: M-packet-1.0; needs: none; basis: 71629e3bbfdb599ab5a2dcc76aeeaf7c9c7525b8.
- scope: packet analytical and statistical acceptance plus paired resource measurements.
- Outcome: v0.3.1 checks analog and weighted estimators, roulette, optical-depth residuals and Fresnel/Henyey–Greenstein laws with independent oracles.
- Oracle: `layered_analog_and_weighted_match_beer_lambert` and `roulette_preserves_ensemble_absorption_and_escape` pass, with predeclared error bounds and measured throughput and allocations.
- Next step: record release approval and fresh registry verification. [#138](https://github.com/ryancinsight/hyperion/pull/138) merged after hosted checks. [Sprint evidence](gap_audit.md#packet-estimators-v031)

<a id="HYPERION-PACKET-HOT-PATH"></a>
## HYPERION-PACKET-HOT-PATH — Share and streamline packet traversal [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-ORACLES; basis: 445378a8648658c69fdd88d0f78e23fe255f1fe6.
- scope: grid traversal, Fresnel sampling, estimator dispatch and paired resource verification.
- Outcome: v0.3.2 reuses checked bounds and crossing geometry, shares Fresnel sampling, and dispatches the concrete estimator once per packet.
- Oracle: the fixed-seed harness preserves absorption, escape and track totals at the reported precision with zero tracing-thread allocations. The analytic suite, Rust 1.95 archive, patch API comparison and both isolated consumer checks pass.
- Next step: record release approval and fresh registry verification in the [v0.3.2 checklist](backlog/sprints.md#packet-hot-path-v032). [#140](https://github.com/ryancinsight/hyperion/pull/140) merged after hosted checks.

<a id="HYPERION-PACKET-CONSUMERS"></a>
## HYPERION-PACKET-CONSUMERS — Verify Kwavers and registered CT/MR transport [minor] — todo
- priority: verification; milestone: M-packet-1.0; needs: HYPERION-PACKET-HOT-PATH; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: existing Kwavers optics adapter and Atlas CT/MR transport study.
- Outcome: v0.4.0 shares validated grid geometry across histories. Both consumers use the same prepared provider while owning their source, geometry, labels, scheduling and tally policy.
- Oracle: both actual paths resolve the candidate without patches and pass equal-index and heterogeneous-index runs. Compare path and weight outputs with independent analytic fixtures and record study sensitivity with uncertainty bounds.
- Next step: record the v0.4.0 release receipt. The provider and both pinned migrations merged. [Kwavers #1211](https://github.com/ryancinsight/kwavers/pull/1211) · [Atlas #886](https://github.com/ryancinsight/atlas/pull/886) · [Sprint evidence](gap_audit.md#packet-prepared-grid-v040)

<a id="HYPERION-PACKET-SCATTERING-FLIGHT"></a>
## HYPERION-PACKET-SCATTERING-FLIGHT — Specialize scattering and defer vacuum depth [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-CONSUMERS; basis: bbfdbbffe9e8050d16cd9237ae2a4b2d0047b9a3.
- scope: Cartesian scattering frame, optical-flight depth state and seeded trace checks.
- Outcome: v0.4.1 shares the azimuth rotation, statically specializes the unit-axis cross product, and postpones depth conversion during vacuum launches.
- Oracle: match the general basis bit for bit, preserve the first random draw through vacuum and preserve aggregate absorption, escape and track scores with zero tracing-thread allocations.
- Next step: record the registry release receipt. The patch merged after the hosted checks. [Hyperion #144](https://github.com/ryancinsight/hyperion/pull/144)

<a id="HYPERION-PACKET-GAIA-GRID"></a>
## HYPERION-PACKET-GAIA-GRID — Adopt Gaia's implicit voxel geometry [patch] — todo
- priority: architecture; milestone: M-packet-1.0; needs: HYPERION-PACKET-SCATTERING-FLIGHT; basis: bbfdbbffe9e8050d16cd9237ae2a4b2d0047b9a3.
- scope: prepared and one-shot grid geometry, typed API and packet resource verification.
- Outcome: v0.4.2 uses Gaia for bounds, point location, face crossings and adjacency. Hyperion keeps the optical transport and Aequitas interface.
- Oracle: preserve crossed-face ties, shallow and subnormal rays, deposited and escaped tallies, and zero tracing-thread allocations. Retain the Rust 1.95 library check and patch-level API compatibility.
- Next step: refresh the consumer pins and record packet publication. The registry-backed Gaia dependency merged at `c60ed9d1c891`. [Gaia #259](https://github.com/ryancinsight/gaia/pull/259) · [Hyperion #143](https://github.com/ryancinsight/hyperion/pull/143)

<a id="HYPERION-PACKET-FLIGHT-STATE"></a>
## HYPERION-PACKET-FLIGHT-STATE — Compact optical depth and streamline material validation [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-GAIA-GRID; basis: c60ed9d1c89120a628f4431812891fa3b8e671ad.
- scope: deferred vacuum sampling, residual optical depth and validation at launch and neighboring voxels.
- Outcome: v0.4.3 stores the flight state in one scalar and uses one inline material predicate inside the specialized packet loops.
- Oracle: the signed-zero and full-precision draw cases preserve deferred depth and RNG order, the optical and transport checks pass, and paired measurements preserve tallies and zero tracing allocations.
- Next step: record registry delivery in the [v0.4.3 checklist](backlog/sprints.md#packet-flight-state-v043). Source merged at `443c2342f752`. [Hyperion #146](https://github.com/ryancinsight/hyperion/pull/146)

<a id="HYPERION-PACKET-CARTESIAN-REFRACTION"></a>
## HYPERION-PACKET-CARTESIAN-REFRACTION — Specialize voxel-face refraction [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-FLIGHT-STATE; basis: 443c2342f7528bbe53a8363ace4845ca7ffbfdd6.
- scope: Cartesian Fresnel interactions, shared Snell scaling and the prepared-trace resource benchmark.
- Outcome: v0.4.4 scales and reduces a two-component tangent for each axis using the same interface sampling and scaling as the arbitrary-normal path.
- Oracle: match direction bits and RNG advancement against the full Cartesian calculation, including signed-zero tangents, critical incidence and extreme index ratios. Compare throughput and tallies in a lossless refracting grid and the three existing workloads.
- Next step: record delivery evidence in the [v0.4.4 checklist](backlog/sprints.md#packet-cartesian-refraction-v044). Source merged at `150300edc3112`. [Hyperion #147](https://github.com/ryancinsight/hyperion/pull/147)

<a id="HYPERION-PACKET-NORMAL-INCIDENCE"></a>
## HYPERION-PACKET-NORMAL-INCIDENCE — Specialize axial interface interactions [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-CARTESIAN-REFRACTION; basis: 150300edc3112b26e718091387c257c6925f2e99.
- scope: polarization power, exact axial transmission, and the normal-incidence resource fixture.
- Outcome: v0.4.5 uses a single polarization power at normal incidence and resolves axial transmission without building a tangent.
- Oracle: preserve bitwise Fresnel, direction and RNG results, including near-axis rays that still require tangent scaling. Retain seeded tallies, zero tracing allocations, patch compatibility and the MSRV archive.
- Next step: record registry delivery in the [v0.4.5 checklist](backlog/sprints.md#packet-normal-incidence-v045). Source merged at `0aaa3732539b`. The downstream pin changes are in [Kwavers #1218](https://github.com/ryancinsight/kwavers/pull/1218) and [Atlas #909](https://github.com/ryancinsight/atlas/pull/909).

<a id="HYPERION-PACKET-LAUNCH-VALIDATION"></a>
## HYPERION-PACKET-LAUNCH-VALIDATION — Inline the shared packet launch gate [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-NORMAL-INCIDENCE; basis: 0aaa3732539b1129266199d349ee810b62e06613.
- scope: launch validation for typed packet traces and the boundaries of the unit-direction check.
- Outcome: v0.4.6 uses one inline gate and rejects invalid direction norms with the same inclusive bounds.
- Oracle: both norm boundaries pass, adjacent rejected directions and NaN retain the typed error, and an invalid launch still leaves the RNG and tallies untouched. Compare five fixed-seed workloads in both prepared and one-shot traces.
- Next step: record source merge and registry evidence in the [v0.4.6 checklist](backlog/sprints.md#packet-launch-validation-v046).

<a id="HYPERION-LAW-VALIDATED-DIFFUSION"></a>
## HYPERION-LAW-VALIDATED-DIFFUSION — Reuse validated diffusion invariants [patch] — todo
- priority: tightening; milestone: M-git-consumer; needs: none; basis: fdbbc82b8d0a45ab3fd9b56588d0350ee72e459e.
- scope: Git-source law v0.1.2, prepared diffusion queries and the Proteus range oracle.
- Outcome: validate the transport sum once, preserve two-scalar storage and verify native rounded attenuation through real Proteus inputs.
- Oracle: the four scalar cohorts preserve exact constructor errors, finite query outputs, resource checksums and zero tracing-thread allocations. Run the same 17 boundary and reference fixtures against both source distributions.
- Next step: address published package convergence on the law lineage checklist. Git-source v0.1.2 merged at `47258de1295e`. [Hyperion #145](https://github.com/ryancinsight/hyperion/pull/145)

<a id="HYPERION-DIFFUSION-RANGE-RESOURCE"></a>
## HYPERION-DIFFUSION-RANGE-RESOURCE — Accept diffusion range resource cost [patch] — todo
- priority: verification; milestone: M-law-1.0; needs: none; basis: 8a1f7e3c8af2.
- scope: `src/transport/diffusion/range.rs`, `docs/verification/diffusion-range.md`.
- Outcome: resource acceptance of the repairs in [#84](https://github.com/ryancinsight/hyperion/pull/84)
  (merge `57dc43348b7f`); v0.4.1 records resource acceptance before stable qualification. The note holds author timings only, with peak stack,
  RSS, no_std timing and other platforms unmeasured.
- Oracle: stored paired comparison of head against `4a888e176199065c7f72731742d4b51af6e94a78`
  on an isolated-core local host (ISA and cores recorded; aarch64 and x86-64),
  O2/O3, f32/f64/F32/F64, the note's three call contexts: median ns/call delta
  with confidence interval, upper edge at most +2.206 ns/call (the largest
  delta the note records); peak stack with callees and RSS, neither above the
  baseline; no_std timing. An excess is root-caused in production code.
- Next step: commit a measurement harness for these metrics, output under the
  run-output root, and record its result in the note.

<a id="HYPERION-PROTEUS-RANGE-EDGES"></a>
## HYPERION-PROTEUS-RANGE-EDGES — Exercise Proteus densities at the representability edges [minor] — todo
- priority: feature; milestone: M-git-consumer; needs: none; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: `tests/diffusion_range_boundaries/proteus_range_edges.rs`, `src/coefficient/mass.rs`.
- Outcome: v0.3.1 characterizes and v0.4.0 qualifies the edge policy. The real Proteus constitutive law supplies the smallest positive normal, the largest finite and a product-underflowing density; with extreme finite mass attenuations, `to_linear` returns the exactly rounded product or `TransportError::DerivedNonFinite` on overflow in each supported scalar, and the recovered effective attenuation feeds planar fluence at the same edges. Serves the second exit of M-git-consumer and carries the old requirement to exercise underflow and the positive-range boundaries with Proteus inputs; at the basis the files importing Proteus and the files testing underflow are disjoint.
- Oracle: `cargo nextest run -p hyperion --locked --all-features -E 'test(=proteus_range_edges::extreme_densities_give_rounded_product_or_typed_overflow)'` passes, fails against a mutant that flushes a subnormal product to zero or clamps an overflow, and is absent at the basis. Expected values come from exact rational arithmetic in the test.
- Next step: use the documented native rounding policy in the minor-version consumer qualification. The Rust 1.95 source and registry rehearsals passed and both range mutants were rejected. [Evidence](gap_audit.md#law-validated-diffusion-v012)

<a id="HYPERION-GIT-CONSUMER"></a>
## HYPERION-GIT-CONSUMER — Verify a pinned Git consumer against the NIST reference tables [minor] — todo
- priority: feature; milestone: M-git-consumer; needs: none; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: `scripts/git_consumer.py`, `tests/git_consumer/` (consumer crate source), `Cargo.toml` (`exclude` the fixture from the workspace).
- Outcome: a fresh Cargo project with no lock and no development overlay depends on this repository at one pinned commit and, through the real Proteus constitutive law, compares its linear attenuation with the reference-table value at each compared knot. The run records provider commit, table provenance, units and domain exclusions. Serves the first exit of M-git-consumer.
- Oracle: `python3 scripts/git_consumer.py` exits 0 and prints the pinned commit and each compared value with its derived bound; `--rev <rev>` pins another revision. The script runs only `cargo nextest run --manifest-path tests/git_consumer/Cargo.toml -E 'test(=reference_attenuation::proteus_density_matches_nist_linear_attenuation)'`; a perturbed table knot or a changed unit makes that test fail. At the basis the script is absent.
- Build: through the stack's committed overlay-free cargo command, into the stack's configured target root and never a `target/` beside the fixture.
- Next step: write the script (resolve and run only) and the consumer test over the knots of `src/reference/nist.rs`.

<a id="HYPERION-RELEASE"></a>
## HYPERION-RELEASE — Promote the optical-law package to 1.0.0 [major] — blocked
- priority: feature; milestone: M-law-1.0; needs: HYPERION-LAW-LINEAGE, HYPERION-GIT-CONSUMER, HYPERION-PROTEUS-RANGE-EDGES, HYPERION-DIFFUSION-RANGE-RESOURCE; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- Blocker: stable release authority and law capability gates. Re-open when its exact candidate passes the [major-version checklist](backlog/sprints.md#major-version-sprints) and the owner authorizes delivery.
- Outcome: the law v0.5.0 numerical contract enters alpha and promotes through beta, RC and stable.
- Oracle: the law capability exit, independent SemVer and source/package evidence, and a clean fresh consumer pass. Record the Atlas registry-gate disposition for Git-only law delivery.
- Next step: build law capability evidence while release approval remains open.

<a id="HYPERION-PACKET-RELEASE"></a>
## HYPERION-PACKET-RELEASE — Promote photon Monte Carlo to 1.0.0 [major] — blocked
- priority: feature; milestone: M-packet-1.0; needs: HYPERION-PACKET-CONSUMERS; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- Blocker: stable release authority and packet capability gates. Re-open when its exact candidate passes the [major-version checklist](backlog/sprints.md#major-version-sprints) and the owner authorizes delivery.
- Outcome: the packet v0.4.0 consumer contract enters alpha and promotes through beta, RC and stable.
- Oracle: the packet capability exit, SemVer and normalized package checks, archive receipt, and clean resolution by both real callers pass.
- Next step: qualify the packet candidate. The repository closes after both stable receipts and the Atlas cohort check.

<a id="HYPERION-SMALL-INTEGER-BUILDERS"></a>
## HYPERION-SMALL-INTEGER-BUILDERS — Build small integers in T with eunomia's from_count [patch] — todo
- priority: tightening; milestone: M-git-consumer; needs: none; basis: 1dc6eb890b820d8a9952caeb2eafbf1e425af94e.
- scope: `src/transport/diffusion/range.rs`, `src/transport/diffusion.rs`, `src/reference/nist.rs`.
- Outcome: small integers in `T` come from `T::from_count(n)`, `FloatElement::from_count` (`RealField: FloatElement`, `traits/field.rs:17` of the locked eunomia 0.12.1), not from a local builder or a sum of ones. f32, F32, f64 and F64 override the trait default (`traits/float.rs:52`) with `F32::from_count` and `F64::from_count` (`convert/count.rs:64`, `:110`), `n as f32` and `n as f64`, exact for n <= 2^24 and 2^53, so 2, 3 and 6 are exact. Converted: `pub(super) fn three` (`range.rs:5`) and its callers (`range.rs:14`, `:25`, `:68`; `diffusion.rs:154`); `let three` and `let six = three + three` (`nist.rs:136-137`); the sums of ones at `range.rs:34` and `:70`. No `as`, no `to_f64`/`from_f64` round trip and no new helper enter.
- Oracle: at the delivering revision (1) `git grep -nE "ONE \+ [A-Za-z:<> ]*ONE|\bone \+ one\b|fn three\b|\bthree(::<[A-Za-z]+>)?\(" -- src` prints nothing (rc 1; 9 lines at the basis); (2) `git grep -nE "from_count\(" -- <file>` prints at least one line (rc 0) for each file in scope (rc 1 each at the basis); (3) `git grep -nE "from_f(32|64)\(-?[0-9]|\bas (f32|f64)\b" -- src/transport src/reference` stays empty; (4) `cargo nextest run -p hyperion --all-features` passes, and a wrong count at a converted site fails an existing value test: `range.rs:14` `ordinary_native_controls` and `native_range_neighborhoods`; `range.rs:25` `diffusion_positive_single` and `diffusion_positive_double`; `range.rs:34` `minimum_normal_encoding_neighbors`; `range.rs:68` `effective_underflow_single` and `effective_underflow_double`; `range.rs:70` `native_range_neighborhoods`; `diffusion.rs:154` `ordinary_native_controls`; `nist.rs:136-137` `spline_curvature_term_matches_the_stored_second_derivatives` (one mutant per site, count changed by one, each killed); (5) `diffusion_coefficient`, `effective_attenuation` and `NistMassAttenuationTable::at` return the basis bits in f32, f64, F32 and F64 over special values and a seeded sweep, the comparison command and equal results recorded in the delivering PR body.
- Rejects: a renamed local builder (`fn triple<T>() -> T { T::ONE + T::ONE + T::ONE }`) fails (1); `T::from_f64(3.0)` at every site fails (2) and (3); a wrong count at any converted site fails (4).
- Next step: apply the replacements, delete this block, and run the comparison of (5).
- Source: hyperion#130 judge verdict 1 finding F4 (https://github.com/ryancinsight/hyperion/pull/130#issuecomment-7336568512).

<a id="HYPERION-SMALL-INTEGER-TESTS"></a>
## HYPERION-SMALL-INTEGER-TESTS — Build the tests' small integers with from_count [patch] — todo
- priority: tightening; milestone: M-git-consumer; needs: HYPERION-SMALL-INTEGER-BUILDERS; basis: 1dc6eb890b820d8a9952caeb2eafbf1e425af94e.
- scope: `tests/diffusion_range_regressions.rs`, `tests/diffusion_range_boundaries/downstream.rs`.
- Outcome: the test-local `fn three` (`diffusion_range_regressions.rs:19`) and the sums of ones in `downstream.rs` (`:21`, `:45`, `:61`, `:114`, `:133`, `:200`) become `T::from_count(k)`, k the number of ones summed, the form `proteus_range_edges.rs:35` already uses. Four of those sites are tolerance arithmetic (`:21` and `:61` in `gamma` and the sweep radius, `:114` in `planar_fluence_tolerance`, `:200` in `half_shortfall`), where a wrong count loosens a bound and no test fails, so the oracle pins their values. It needs BUILDERS so these expected values stay independent sums while BUILDERS is judged; afterwards they share `from_count` with the implementation, and BUILDERS' clauses (4) and (5) are the independent check.
- Oracle: at the delivering revision (1) `git grep -nE "ONE \+ [A-Za-z:<> ]*ONE|\bone \+ one\b|fn three\b|\bthree(::<[A-Za-z]+>)?\(" -- tests` prints nothing (rc 1; 14 lines at the basis); (2) every `T::from_count(k)` the diff adds replaces a removed expression that sums exactly k ones, read on `git diff 1dc6eb8 -- tests`; (3) for f32, f64, F32 and F64, `planar_fluence_tolerance(want)`, `tolerance_shortfall::<T>() / 2`, `gamma::<T>(7)` and the radius `gamma::<T>(7) * 2` equal their basis bits, the comparison recorded in the delivering PR body; (4) `cargo nextest run -p hyperion --all-features` passes and `cargo nextest list` names exactly the tests the basis lists.
- Rejects: `T::from_count(3)` for the two ones at `downstream.rs:114` or `:200` fails (2) and (3).
- Next step: apply after HYPERION-SMALL-INTEGER-BUILDERS lands, then delete this block.

<a id="HYPERION-LN10-CONSTANT"></a>
## HYPERION-LN10-CONSTANT — Take ln 10 from the scalar trait [patch] — blocked
- priority: tightening; milestone: M-git-consumer; needs: none; basis: b840f71cabb398bd43c8ab5e93e5646380f3c065.
- scope: `src/coefficient/chromophore.rs`.
- Blocker: `RealField` of the locked eunomia 0.12.1 has `PI`, `TAU`, `FRAC_PI_2`, `E`,
  `LN_2`, `SQRT_2`, `EPSILON` and no `LN_10` (`src/traits/field.rs:19-31` in the registry
  copy). Owner: [EUNOMIA-REALFIELD-LN10-MIN-POSITIVE](../eunomia/backlog.md#EUNOMIA-REALFIELD-LN10-MIN-POSITIVE).
  Re-open: a Eunomia release exposing `LN_10`.
- Outcome: `hemoglobin_absorption` takes ln 10 from `RealField::LN_10` instead of
  `T::from_f64(core::f64::consts::LN_10)` (`chromophore.rs:185`).
- Oracle: `git grep -nE "f64::consts|consts::|from_f(32|64)\(.*LN_10" -- src` prints nothing
  (the one line at the basis); `git grep -nE "(T|Self|RealField>)::LN_10" -- src/coefficient/chromophore.rs`
  prints the use (nothing at the basis); `cargo nextest run -p hyperion --all-features` passes.
- Next step: replace line 185 with `T::LN_10` and compare outputs bit for bit in all four formats.
- Source: [#123 judge verdict 1](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229000290) (F2), [#123 re-judge](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229061714) (R2).
