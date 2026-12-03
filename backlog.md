# Hyperion backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

The [sprint checklist](checklist.md) sequences the law and packet release lines. The [milestone ladder](backlog/milestones.md) binds capability exits to their workspace packages. The [audit](gap_audit.md#december-2026-sprint-baseline) records the starting evidence.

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
- Next step: record release approval and fresh registry verification in the [v0.3.2 checklist](checklist.md#packet-hot-path-v032). [#140](https://github.com/ryancinsight/hyperion/pull/140) merged after hosted checks.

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
- Next step: complete the Gaia first publish with a crates.io API token and verify the archive before merging the registry-backed dependency. [Gaia #259](https://github.com/ryancinsight/gaia/pull/259) · [Hyperion #143](https://github.com/ryancinsight/hyperion/pull/143)

<a id="HYPERION-LAW-VALIDATED-DIFFUSION"></a>
## HYPERION-LAW-VALIDATED-DIFFUSION — Reuse validated diffusion invariants [patch] — todo
- priority: tightening; milestone: M-git-consumer; needs: none; basis: fdbbc82b8d0a45ab3fd9b56588d0350ee72e459e.
- scope: Git-source law v0.1.2, prepared diffusion queries and the Proteus range oracle.
- Outcome: validate the transport sum once, preserve two-scalar storage and verify native rounded attenuation through real Proteus inputs.
- Oracle: the four scalar cohorts preserve exact constructor errors, finite query outputs, resource checksums and zero tracing-thread allocations. Run the same 17 boundary and reference fixtures against both source distributions.
- Next step: record the hosted Git-source merge. Keep published package convergence on the law lineage checklist. [Hyperion #145](https://github.com/ryancinsight/hyperion/pull/145)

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

<a id="HYPERION-LEGACY-ITEMS"></a>
## HYPERION-LEGACY-ITEMS — Retire the done and deferred board items [patch] — todo
- priority: verification; milestone: M-git-consumer; needs: none; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- scope: `backlog.md`, `gap_audit.md`.
- Outcome: the eight items `HYPERION-001` to `HYPERION-007` and `ATLAS-HYPERION-WORKFLOW-PIN-2026-08-20` leave the board. Each carries a status outside `todo` and `blocked`, an anchor-less heading, no priority and no milestone, so each raises four conformance classes. Residue that is not delivery narrative stays in `gap_audit.md`.
- Oracle: atlas `scripts/atlas-conformance.py report --repo hyperion --json` reports `board_items_outside_status_set`, `board_items_without_anchor`, `board_items_without_priority` and `board_items_without_milestone` at 0 (8 each at the basis).
- Next step: delete the eight blocks and keep the registry-identity watchpoint (`H-001`) in the gap inventory.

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
- Blocker: stable release authority and law capability gates. Re-open when its exact candidate passes the [major-version checklist](checklist.md#major-version-sprints) and the owner authorizes delivery.
- Outcome: the law v0.5.0 numerical contract enters alpha and promotes through beta, RC and stable.
- Oracle: the law capability exit, independent SemVer and source/package evidence, and a clean fresh consumer pass. Record the Atlas registry-gate disposition for Git-only law delivery.
- Next step: build law capability evidence while release approval remains open.

<a id="HYPERION-PACKET-RELEASE"></a>
## HYPERION-PACKET-RELEASE — Promote photon Monte Carlo to 1.0.0 [major] — blocked
- priority: feature; milestone: M-packet-1.0; needs: HYPERION-PACKET-CONSUMERS; basis: 584de5084193ab0901ad5d943b4bb54b2e3be711.
- Blocker: stable release authority and packet capability gates. Re-open when its exact candidate passes the [major-version checklist](checklist.md#major-version-sprints) and the owner authorizes delivery.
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
  `T::from_f64(core::f64::consts::LN_10)` (`chromophore.rs:185`).
- Oracle: `git grep -nE "f64::consts|consts::|from_f(32|64)\(.*LN_10" -- src` prints nothing
  (the one line at the basis); `git grep -nE "(T|Self|RealField>)::LN_10" -- src/coefficient/chromophore.rs`
  prints the use (nothing at the basis); `cargo nextest run -p hyperion --all-features` passes.
- Next step: replace line 185 with `T::LN_10` and compare outputs bit for bit in all four formats.
- Source: [#123 judge verdict 1](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229000290) (F2), [#123 re-judge](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229061714) (R2).

<a id="HYPERION-LITERAL-CONVERSIONS"></a>
## HYPERION-LITERAL-CONVERSIONS — Build exact constants in T without from_f64 [patch] — todo
- priority: tightening; milestone: M-git-consumer; needs: none; basis: b840f71cabb398bd43c8ab5e93e5646380f3c065.
- scope: `src/coefficient/chromophore.rs`, `src/reference/nist.rs` (`nist.rs:273-274` is test code in `mod tests`).
- Outcome: no generic body in these files converts a literal through `from_f64`:
  `100.0` (`chromophore.rs:186`), `6.0` (`nist.rs:136`) and `0.0` (`nist.rs:273-274`)
  come from the scalar trait's constants or a unit conversion. Table and fixture data stay;
  `LN_10` is its own item; `tests/contracts` (inputs, expected values, decimals such as `5.329`) is outside.
- Oracle: `git grep -nE "from_f(32|64)\((-?[0-9])" -- src/coefficient src/reference` prints
  nothing (4 lines at the basis) and
  `git grep -hoE "from_f(32|64)\([A-Za-z0-9_:.(]*" -- src/coefficient/chromophore.rs src/reference/nist.rs | grep -vxE "from_f64\((f64::from\([a-z_]+|self\.samples|table\.[a-z_]+|epsilon|lower_eps|M(IN|AX)IMUM_ENERGY_MEV|energy_mev|coefficient|energy|lower_energy|upper_energy|lower_coefficient|upper_coefficient|reference|core::f64::consts::LN_10)?"`
  prints nothing (the four sites at the basis); `cargo nextest run -p hyperion --all-features` passes.
  Limits: a literal under an allow-listed name (`let epsilon = 100.0;`) or on the next line passes; a renamed table argument fails until the list is updated.
- Next step: replace the four sites (6 and 100 are exact in every format; derived).
- Source: [#123 judge verdict 1](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229000290) (F2), [#123 re-judge](https://github.com/ryancinsight/hyperion/pull/123#issuecomment-7229061714) (R2).

## HYPERION-007 — Anchor chromophore source oracle [patch] — done 2026-08-20

- Owner: current Atlas session; scope is the chromophore source citation,
  source-knot test oracle, and synchronized provider documentation. Consumer
  repositories and the dirty detached primary checkout are non-goals.
- Acceptance met: the independent OMLC table URL, retrieval date, and
  preformatted `lambda`/`Hb02`/`Hb` column locator are recorded. The test
  fixture is independently transcribed from representative source rows and
  checks every embedded knot. OMLC's 64,500 g/mol value describes hemoglobin
  molecules (tetramers), so the provider applies no second factor of four;
  applying one would double-count the heme groups.
- Evidence: clean lane `fix/hyperion-chromophore-source-oracle`, based on
  fetched `origin/main` `4df62f6`, publishes `4542bc8`. The exact source rows
  at 450, 500, 532, 550, 600, 650, 800, and 1000 nm were reread from the
  OMLC table on 2026-08-20. A temporary source-knot mutation failed the
  source-oracle test and was restored.
- Provider format, locked all-target checks, warning-denied Clippy, all-feature
  and no-default Nextest (23/23 each), doctests (1/1 each), and warning-denied
  Rustdoc pass. `cargo-deny` is unavailable in the local toolchain; prior
  hosted supply-chain evidence remains the applicable external check.

## ATLAS-HYPERION-WORKFLOW-PIN-2026-08-20 — Refresh shared book workflow pin [patch] — done 2026-08-20

- Owner: Atlas integration. Scope is the Pages caller and this PM/changelog
  record; the Hyperion implementation and lockfile remain unchanged.
- Acceptance: pin the caller to the current Atlas reusable workflow while
  preserving the existing executable book-test inputs, then pass the exact
  hosted source and Pages gates before advancing the Atlas gitlink.
- Evidence: source `5e8d47008e01f401c8d1b464c30e2909ff1a56c8`, PR #19, and
  merged default `719d84e80163b958cc5500b5fa44a5b01095d6d1`. Exact PR
  `verify`, `supply-chain`, and Pages book-build checks pass; post-merge CI
  `32341198738`, Deploy mdBook `32341199236`, and dynamic Pages `32341197889`
  pass. Live Pages returns HTTP 200 with the expected Hyperion title.
- Delivery: the Atlas gitlink records the merged default and this provider
  item is closed.

## HYPERION-001 — Photon and optical interaction Phase 0 [arch] [minor] — done 2026-07-22

- Owner: Codex `/root`; completion evidence is maintained by the Atlas root
  board and the registered provider revision.
- Outcome: one allocation-free, `no_std` interaction-law provider replaces
  duplicated attenuation, optical-depth, reduced-scattering, and diffusion
  formulas in Helios, Kwavers, and CFDrs.
- Scope: typed coefficients and quantities, Beer-Lambert composition, diffusion
  coefficients, NIST mass-attenuation lookup, conformance tests, documentation,
  CI, and direct first-wave consumer migrations.
- Non-goals: material identity, tissue presets, chromophore spectra, CT/HU
  calibration, geometry, solvers, dose deposition, GPU dispatch, Maxwell or
  radiative-transfer solvers, and workflow policy.
- Acceptance: **met**. Hyperion's provider gate is green; the public remote
  default is anonymously fetchable; Atlas records provider `7b4561b` and the
  first-wave deletion evidence for Helios `105a093`, Kwavers `5fc6f0419`, and
  CFDrs merge `69323418`. The root `backlog.md` is the single source for those
  cross-repository test, differential, residue, and registration results; this
  file intentionally does not duplicate their detailed counts.
- Follow-up: registry publication remains intentionally out of scope because
  the occupied crates.io name requires `publish = false`; future consumer or
  provider work must be recorded as a new item rather than reopening this
  completed phase.
- Last update: 2026-08-06.

## HYPERION-002 — Post-registration release residuals [release] [minor] — deferred

- The Git-first provider is registered and consumed through reviewed revisions.
- Any future crates.io or hosted-release work requires a new package identity
  decision and must not introduce a parallel package or compatibility owner.
- No implementation is claimed by this deferred watchpoint.

## HYPERION-003 — NIST interpolation contract [minor] — done 2026-08-14

- Outcome: replace the self-referential geometric-midpoint check with the
  native-`T` natural cubic spline described by the NIST XCOM interpolation
  method and an independent off-knot regression fixture.
- Evidence: ten liquid-water off-knot values were queried from XCOM
  1.5 on 2026-08-14. The f32 and f64 contract test confirms the spline's
  maximum relative residual is below the former log-linear method's residual
  over the independent fixture set.
- Boundary: XCOM states that its fourth displayed digit aids interpolation but
  is not an accuracy claim. The sparse 28-knot provider therefore makes no
  global interpolation-error claim; the fixture is method-regression evidence,
  not a fabricated tolerance.

## HYPERION-004 — Proteus constitutive consumer contract [patch] — done 2026-08-16

- Owner: current Atlas session; scope: Hyperion's transport contract tests and
  provider-local adoption records. Proteus implementation and peer-dirty
  checkout state are non-goals.
- Acceptance: evaluate a real Proteus constitutive law for both supported real
  scalar types, pass its validated density directly into Hyperion's
  mass-to-linear attenuation conversion, and assert the dimensional result.
  The test must fail if the consumer bypasses the constitutive surface or the
  provider-to-consumer unit contract changes.
- Local implementation evidence: `31d3bb3` adds the generic f32/f64 contract;
  locked check, 23/23 Nextest, strict Clippy, doctest, Rustdoc, no-default-
  feature check, examples build, and cargo-deny all pass outside the Atlas
- overlay. Hosted PR verification `31962953235` passes `verify` and
  `supply-chain` at exact PR head `31d3bb3`; CodeRabbit reports pass. The
  merged-default workflow remains the post-merge integration check.

## HYPERION-005 — Proteus lockstep consumer pin [patch] — done 2026-08-16

- Owner: current Atlas session; scope: Hyperion's `Cargo.lock` and provider
  dependency-coherence records. No Proteus source or peer-dirty checkout files
  are in scope.
- Acceptance: the locked Proteus source revision equals the fetched Proteus
  default head `cb70021b104743010492c6ec76858eef6177c083`, and Hyperion's
  locked compile, tests, Clippy, documentation, and supply-chain checks pass
  against that graph.
- The dependency update is intentional co-evolution state after the merged
  Proteus provider head; no API compatibility shim or local path dependency is
  permitted.
- Evidence: `7f36069` advances Proteus `3d6021e7` to `cb70021b` and
  co-evolves Aequitas `681042b` to `5114cd1` plus Eunomia `69ff96d` to
  `88c685f`. The locked provider gates pass against the resulting graph.

## HYPERION-006 — Provider lock closure refresh [patch] — done 2026-08-18

- Owner: current Atlas session; scope: `Cargo.lock` and this provider's local
  PM records. Hyperion source, Proteus source, and peer-owned checkouts are
  non-goals.
- Acceptance met: the locked Aequitas, Eunomia, and Proteus revisions equal the
  fetched provider defaults `260ad10dd5480eef8c82958d1d148199656db59e`,
  `85e590b789505c66f5174043c2e7e851c20547a5`, and
  `f612c9981547d56021db3a1be7f75631fd78ff4c`; hosted `verify` and
  `supply-chain` pass at the exact pushed head.
- The manifest remains Git-sourced with its existing semver requirements. No
  path dependency, compatibility layer, or source change is permitted.
- Local evidence: `cargo fmt --all -- --check` and locked,
  all-feature dependency metadata pass. `cargo check --locked
  --all-features --all-targets` reaches the Atlas overlay and is rejected
  before compilation because the local patches are absent from this standalone
  lock. Full standalone locked compilation, tests, documentation, and
  supply-chain evidence passed in hosted PR #15 at exact head
  `880eb8cce28d1e887942fbeb185a1cf4173c776a`; the provider default is now
  `0156f59f78aba1e3b06d4511ffb1ce30d5c0c6d4`.
