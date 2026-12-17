# Hyperion backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

The [sprint checklist](backlog/sprints.md) sequences the law and packet release lines. The [milestone ladder](backlog/milestones.md) binds capability exits to their workspace packages. The [audit](gap_audit.md#december-2026-sprint-baseline) records the starting evidence.

<a id="HYPERION-LAW-LINEAGE"></a>
## HYPERION-LAW-LINEAGE — Reconcile Git and published law sources [minor] — todo
- priority: architecture; milestone: M-git-consumer; needs: none; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: root law manifests, release branch, README, ADR 0002 and downstream dependency declarations.
- Outcome: v0.3.1 qualifies the released baseline and scopes compatible maintenance. v0.4.0 provides one law source with reviewed package identity and a Kwavers, Helios and CFDrs migration where their dependencies change.
- Oracle: resolve each supported distribution in a fresh consumer, obtain one Aequitas identity at the typed boundary and match the Proteus/NIST oracle. Compare the approved candidate with the previous release of the same package lineage.
- Next step: record the registry receipt for hyperion-transport 0.4.0. The owner chose to continue the `hyperion-transport` line from main on 2026-12-15 ([ADR 0002 revision](docs/adr/0002-release-scope-1-0.md#revision-2026-12-15)); the manifest rename and dry run landed with it.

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
- Next step: record registry evidence in the [v0.4.6 checklist](backlog/sprints.md#packet-launch-validation-v046). Source merged at `541ec4b0f87b`. [Hyperion #150](https://github.com/ryancinsight/hyperion/pull/150)

<a id="HYPERION-PACKET-CHECKED-MOVEMENT"></a>
## HYPERION-PACKET-CHECKED-MOVEMENT — Share checked packet movement [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-LAUNCH-VALIDATION; basis: b535781c3bcd9a650ef9b87c323308ff43ac5d8e.
- scope: inlined packet advancement, rounded face snapping, and the launch and transport position predicate.
- Outcome: v0.4.7 keeps movement and its validation together and reuses one typed position check.
- Oracle: the snapped coordinate replaces the computed coordinate before the finite-position test. Invalid paths retain their typed errors, and the prepared tracer preserves tallies and its allocation count.
- Next step: record registry evidence in the [v0.4.7 checklist](backlog/sprints.md#packet-checked-movement-v047). Source merged at `9f6137115652`. [Hyperion #159](https://github.com/ryancinsight/hyperion/pull/159)

<a id="HYPERION-PACKET-VACUUM-TRAVERSAL"></a>
## HYPERION-PACKET-VACUUM-TRAVERSAL — Skip vacuum optical-depth arithmetic [patch] — todo
- priority: tightening; milestone: M-packet-1.0; needs: HYPERION-PACKET-CHECKED-MOVEMENT; basis: 15fdcd23de380e71063b23f83de2f3c47b48396c.
- scope: packet flight to a voxel face and shared material bounds.
- Outcome: v0.4.8 skips optical-depth work in vacuum, stores one flight scalar, and bounds absorption by finite extinction.
- Oracle: keep signed zero, exact crossing ties, invalid-material errors, seeded RNG order and optical tallies. Compare five workloads in both checked entry points.
- Next step: record registry delivery in the [v0.4.8 checklist](backlog/sprints.md#packet-vacuum-traversal-v048). Source passed independent review and merged at `b723a24685bc`. [Hyperion #166](https://github.com/ryancinsight/hyperion/pull/166)

<a id="HYPERION-LAW-CHROMOPHORE-LOOKUP"></a>
## HYPERION-LAW-CHROMOPHORE-LOOKUP — Share the hemoglobin wavelength grid [patch] — todo
- priority: tightening; milestone: M-law-1.0; needs: none; basis: 9f61371156529064a48b1b114f578360730788ec.
- scope: spectral storage, wavelength search and mixed absorption.
- Outcome: Git-source v0.1.3 stores one grid and uses one interpolation bracket for both spectra.
- Oracle: all knots and sub-knot samples preserve results in four scalar types. Check the typed mixed coefficient, allocations, patch compatibility, and a pinned Rust 1.95 consumer.
- Next step: carry the shared-grid pattern into the NIST tables. Git-source v0.1.3 merged at `b36cddeabc51`. [Hyperion #160](https://github.com/ryancinsight/hyperion/pull/160)

<a id="HYPERION-LAW-NIST-GRID"></a>
## HYPERION-LAW-NIST-GRID — Share NIST spline energy grids [patch] — todo
- priority: tightening; milestone: M-law-1.0; needs: HYPERION-LAW-CHROMOPHORE-LOOKUP; basis: 734da57f5dc1ef13a753c0eb45889e5815b491ed.
- scope: NIST reference data, lookup success and range-error paths, and resource qualification.
- Outcome: Git-source v0.1.4 stores the common energy and log-energy grids once and converts to MeV for error reporting on demand.
- Oracle: all material knots and error payloads match in four scalar types. The spline re-solve, independent XCOM fixtures, timed checksums and allocation checks pass.
- Next step: continue optical-law tightening. Git-source v0.1.4 passed independent review and merged at `9bc484d20d53`. [Hyperion #162](https://github.com/ryancinsight/hyperion/pull/162)

<a id="HYPERION-LAW-LAYERED-OPTICAL-DEPTH"></a>
## HYPERION-LAW-LAYERED-OPTICAL-DEPTH — Validate the running optical-depth sum [patch] — todo
- priority: tightening; milestone: M-law-1.0; needs: none; basis: 9bc484d20d53379d78e0848bc1e31dc28f9c624f.
- scope: typed Beer–Lambert segment multiplication and a streaming layered reduction.
- Outcome: Git-source v0.1.5 shares segment multiplication and checks the cumulative sum once per segment.
- Oracle: retain native multiplication and addition rounding, the overflow payload, and iterator short-circuiting. Compare four- and 32-layer workloads across four scalar types.
- Next step: reuse validated inputs in ordinary coefficient queries. Git-source v0.1.5 passed independent review and merged at `d7ee5c6f7db3`. [Hyperion #163](https://github.com/ryancinsight/hyperion/pull/163)

<a id="HYPERION-LAW-VALIDATED-OPTICAL-COEFFICIENTS"></a>
## HYPERION-LAW-VALIDATED-OPTICAL-COEFFICIENTS — Reuse validated ordinary optical coefficients [patch] — todo
- priority: tightening; milestone: M-law-1.0; needs: none; basis: fa014128b8c6860c6092c29a78f7f14c3fa2995f.
- scope: ordinary attenuation, mean free path, single-scattering albedo, and shared optional reciprocal paths.
- Outcome: Git-source v0.1.6 validates the ordinary coefficient sum once and keeps both source scalars. Optional path queries share zero handling and preserve native division.
- Oracle: preserve signed zero, vacuum, constructor overflow, and the distinct reciprocal and half-value behavior at subnormal coefficients. Compare the three ordinary queries in all four scalar forms.
- Next step: continue the law-lineage work. Git-source v0.1.6 passed independent review and merged at `15fdcd23de38`. [Hyperion #165](https://github.com/ryancinsight/hyperion/pull/165)

<a id="HYPERION-LAW-PREPARED-NIST-ENERGY"></a>
## HYPERION-LAW-PREPARED-NIST-ENERGY — Reuse NIST energy preparation [patch] — todo
- priority: tightening; milestone: M-law-1.0; needs: HYPERION-LAW-NIST-GRID; basis: b723a24685bcc58f90b6796397fa0ebe5083cfbc.
- scope: one shared bracket, typed spline weights and repeated material queries.
- Outcome: Git-source v0.1.7 adds a compact reusable energy state and preserves the existing 0.1 dependency range.
- Oracle: preserve all knots, off-knot rounding and range errors in four scalar forms. Compare direct and three-material latency and allocations.
- Next step: record independent review and source delivery in the [v0.1.7 checklist](backlog/sprints.md#law-prepared-nist-energy-v017).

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

<a id="HYPERION-SHORTFALL-COUNT"></a>
## HYPERION-SHORTFALL-COUNT — Check the planar tolerance shortfall count [patch] — todo
- priority: verification; milestone: M-git-consumer; needs: none; basis: b535781c3bcd9a650ef9b87c323308ff43ac5d8e.
- scope: `tests/diffusion_range_boundaries/downstream.rs`.
- Outcome: the count in `tolerance_shortfall` (`downstream.rs:135-137`, `T::from_count(6)`, already present at `1dc6eb8`) is checked against the shortfall it bounds, and the test comment at `:231` states what the test checks. The doc (`:126-127`) bounds the amount by which `planar_fluence_tolerance` falls below `e^-1 (e^gamma_7 - 1) + 2 E` by 6 EPSILON^2. At the basis lowering the count fails no test: the value reaches only the left side of the margin assertion (`:220`, which a smaller count weakens) and `half + half == tolerance_shortfall` (`:250`, true for every count; both derived, not run). A new test compares that shortfall, evaluated at a precision beyond `T` (`Native::exp_neg_one_split`, `main.rs:154`, gives e^-1 to about twice the precision of `T`), at `want = (-T::ONE).exp()` (`:181`), with `tolerance_shortfall::<T>()` in f32, f64, F32 and F64. It fixes a lower bound only; counts from the measured value up to 6 stay allowed. My derivation at `want` = the nearest value to e^-1 gives 2.15 to 2.25 EPSILON^2 in f32 and 2.47 to 2.56 in f64 (exact fractions emulating round-to-nearest, the series of e^gamma - 1 to gamma^4, computed or ideal gamma_7; not a Rust run). The comment at `:231` ("with no `from_count`") is false: the expected sides call `gamma` (`:245`; `from_count` at `:21`), `tolerance_shortfall` (`:250`), `exp_binade_ulp` (`:236`, `:263`) and `T::from_count(1 << 10)` (`:255`); it becomes "omits the count its comparison checks".
- Oracle: at the delivering revision (1) `git grep -nE "(no|without|free of) .?from_count" -- tests` prints nothing (`downstream.rs:231` at the basis) and `git grep -nE "omits the count" -- tests/diffusion_range_boundaries/downstream.rs` prints a line (nothing at the basis); (2) `git grep -nE "fn tolerance_shortfall_covers_measured_shortfall" -- tests/diffusion_range_boundaries/downstream.rs` prints a line (nothing at the basis) and `cargo nextest run -p hyperion --all-features -E 'test(=downstream::tolerance_shortfall_covers_measured_shortfall)'` passes; (3) `git grep -nE "from_count\(6\)" -- tests` prints only the helper's line (`downstream.rs:136` at the basis), since a restated count would pass the mutants of (4) without checking adequacy; (4) the delivering PR body records the measured shortfall in EPSILON^2 for the four scalars, and for each scalar a mutant with the largest integer count below the recorded value fails the named test.
- Rejects (grep clauses run on scratch copies of the basis with a stub test): fixing only the comment fails (2); deleting the comment fails (1); rewording it to "free of from_count" fails (1); a stub restating `from_count(6) * EPSILON * EPSILON` fails (3). An empty-bodied test passes (1) to (3): only the nextest run of (2) and clause (4) reject it.
- Next step: write the test, record the four measured values, run the four mutants of (4), then fix the comment.
- Source: [hyperion#157 judge verdict 1](https://github.com/ryancinsight/hyperion/pull/157#issuecomment-7409890495) (F3; the count is the pre-existing one it names).

<a id="HYPERION-BOARD-INDEX-SPRINTS"></a>
## HYPERION-BOARD-INDEX-SPRINTS — Keep `backlog/` to item files so the index check passes [patch] — todo
- priority: verification; milestone: M-git-consumer; needs: none; basis: b535781c3bcd9a650ef9b87c323308ff43ac5d8e.
- scope: `backlog/sprints.md`, `backlog.md`, `backlog/milestones.md`, `docs/adr/0002-release-scope-1-0.md`, `docs/release-sprints.md` (new).
- Outcome: atlas's `scripts/atlas-board-index.py` (hyperion has no such script) reads every `backlog/*.md` except `milestones.md` as an item file (`item_files`, `scripts/atlas_board_items.py:168-172`), so `backlog/sprints.md` fails its check with "heading carries no item id: '## Foundation — establish the starting point'". The conformance scan does not count it (`board_checklist_files` counts only a root `checklist.md`, `scripts/atlas-board-lint.py:655`). The check passes with the checklist's content kept and every link into it resolving. Recommended: move it unchanged to `docs/release-sprints.md` and follow its 11 link lines (`backlog.md` 8, `backlog/milestones.md` 2, ADR 0002 1; 7 distinct anchors). Folding it into item blocks also meets the clauses if the PR maps its content; an exemption in the atlas generator is atlas work and files on the atlas board.
- Oracle: at the delivering revision (1) `python scripts/atlas-board-index.py check <hyperion root>`, run from atlas origin/main, exits 0 (rc 1 with the message above at the basis); it also passes with the file deleted, so it needs (2); (2) each link target containing `sprints` in `backlog.md`, `backlog/*.md` and `docs/adr/*.md` names an existing file, and each `#anchor` an `<a id="anchor"></a>` line in it (11 links, 7 anchors, all resolving at the basis); (3) `git diff <basis> <rev> -- backlog.md | grep -E '^\+<a id="[^"]*"></a>- \['` prints nothing (no generated index line).
- Rejects (run on scratch copies of the basis): deleting `sprints.md` passes (1) and fails (2) with 11 dangling links; moving it and updating the links but dropping its anchors passes (1) and fails (2) with 8 bad links; giving its headings fake item ids and running `generate` passes (1) and (2) and fails (3) with 1 line.
- Next step: `git mv backlog/sprints.md docs/release-sprints.md`, rewrite the 11 link lines, run the three clauses.
- Source: [hyperion#153 judge verdict 1](https://github.com/ryancinsight/hyperion/pull/153#issuecomment-7402399077) (F2), [verdict 2](https://github.com/ryancinsight/hyperion/pull/153#issuecomment-7404299690) (pre-existing note).

<a id="HYPERION-PROTEUS-RANGE-EDGES"></a>
## HYPERION-PROTEUS-RANGE-EDGES — Exercise Proteus densities at the representability edges [minor] — todo
- priority: feature; milestone: M-git-consumer; needs: none; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: `tests/diffusion_range_boundaries/proteus_range_edges.rs`, `src/coefficient/mass.rs`.
- Outcome: v0.3.1 characterizes and v0.4.0 qualifies the edge policy. The real Proteus constitutive law supplies the smallest positive normal, the largest finite and a product-underflowing density; with extreme finite mass attenuations, `to_linear` returns the exactly rounded product or `TransportError::DerivedNonFinite` on overflow in each supported scalar, and the recovered effective attenuation feeds planar fluence at the same edges. Serves the second exit of M-git-consumer and carries the old requirement to exercise underflow and the positive-range boundaries with Proteus inputs; at the basis the files importing Proteus and the files testing underflow are disjoint.
- Oracle: `cargo nextest run -p hyperion-transport --locked --all-features -E 'test(=proteus_range_edges::extreme_densities_give_rounded_product_or_typed_overflow)'` passes, fails against a mutant that flushes a subnormal product to zero or clamps an overflow, and is absent at the basis. Expected values come from exact rational arithmetic in the test.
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

<a id="HYPERION-LN10-CONSTANT"></a>
## HYPERION-LN10-CONSTANT — Take ln 10 from the scalar trait [patch] — blocked
- priority: tightening; milestone: M-git-consumer; needs: none; basis: b840f71cabb398bd43c8ab5e93e5646380f3c065.
- scope: `src/coefficient/chromophore.rs`.
- Blocker: `RealField` of the locked eunomia 0.12.1 has `PI`, `TAU`, `FRAC_PI_2`, `E`,
  `LN_2`, `SQRT_2`, `EPSILON` and no `LN_10` (`src/traits/field.rs:19-31` in the registry
  copy). Owner: [EUNOMIA-REALFIELD-LN10-MIN-POSITIVE](../eunomia/backlog.md#EUNOMIA-REALFIELD-LN10-MIN-POSITIVE).
  Re-open: a Eunomia release exposing `LN_10`.
- Outcome: `hemoglobin_absorption` takes ln 10 from `RealField::LN_10` instead of
  `T::from_f64(core::f64::consts::LN_10)` (the `ln10` binding in `chromophore.rs`).
- Oracle: `git grep -nE "f64::consts|consts::|from_f(32|64)\(.*LN_10" -- src` prints nothing
  (the one line at the basis); `git grep -nE "(T|Self|RealField>)::LN_10" -- src/coefficient/chromophore.rs`
  prints the use (nothing at the basis); `cargo nextest run -p hyperion-transport --all-features` passes.
- Next step: replace line 185 with `T::LN_10` and compare outputs bit for bit in all four formats.
- Source: [#123 judge verdict 1](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229000290) (F2), [#123 re-judge](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229061714) (R2).
