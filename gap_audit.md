# Hyperion ownership gap audit

## [patch] Workspace dependencies

Eunomia stays local because Transport requires 0.14.3 and Photon MC accepts 0.14.1. Before versioning, locked metadata matched the base byte for byte across default, no-default and all features. The Atlas guard detected changes to the published original manifests.

## December 2026 sprint baseline

The 2026-12-02 review uses [Hyperion default `584de5084193`](https://github.com/ryancinsight/hyperion/tree/584de5084193ab0901ad5d943b4bb54b2e3be711), also the [Atlas pin](https://github.com/ryancinsight/atlas/tree/74f75b73e4acca2d771bf80aef0a934dbb57ce21/repos). The board builds on draft [#134](https://github.com/ryancinsight/hyperion/pull/134). Draft [#130](https://github.com/ryancinsight/hyperion/pull/130) carries the overlapping scalar cleanup.

| Source | Observed state | Planning implication |
| --- | --- | --- |
| Root workspace law manifest | `hyperion` 0.1.1, `publish = false`, Rust 1.95, no-std with defaults disabled | Qualify a fresh pinned Git caller and preserve its numeric, unit and feature contracts. The bare registry name belongs to another project. |
| Released law manifest | [`hyperion-transport` 0.3.0](https://docs.rs/hyperion-transport/0.3.0/hyperion/) exports `hyperion`. The [`v0.3.0` tag](https://github.com/ryancinsight/hyperion/tree/v0.3.0) points to the release commit for the Aequitas 0.5 rollout, and [`v0.2.0`](https://github.com/ryancinsight/hyperion/tree/v0.2.0) is the earlier law release. | Use 0.3.0 as the planning floor for the law line. Scope the v0.3.1 maintenance patch against the released archive. Resolve the distribution discrepancy in ADR 0002 before changing the manifest identity. |
| Photon Monte Carlo member | [`hyperion-photon-mc` 0.2.0](https://docs.rs/hyperion-photon-mc/0.2.0/hyperion_photon_mc/) is on crates.io and in the workspace. The repository's changelog still says Unreleased. Its Rust 1.95 manifest uses Aequitas 0.5 and rand 0.8. | Use the verified archive provenance below to reconcile the release record and qualify v0.2.1. |
| Real consumer paths | [Kwavers `6e126dc57a7d`](https://github.com/ryancinsight/kwavers/blob/6e126dc57a7d6fb41ff42d6b5ea7ca7e1ecb79f4/Cargo.toml) uses registry laws and the pinned Git packet package. The [Atlas CT/MR runner](https://github.com/ryancinsight/atlas/blob/74f75b73e4acca2d771bf80aef0a934dbb57ce21/verification/ct-optical-transport/Cargo.toml) also uses the pinned Git packet package. | Repeat the real adapters without overlays, proving one Aequitas identity per graph. Carry study-specific labels and source geometry at the caller boundary. |

- Cached archives match their sparse-index SHA-256 records. Law 0.3.0 records source [`7aff50b55e57`](https://github.com/ryancinsight/hyperion/commit/7aff50b55e57c0baff6e601d0f9a5314d56fcad2), checksum `e388fba851d5719c9acb7d78cf52b0781c58896292d6808ca5b51e543010d5a2`. Its two source differences from main are the native-scalar radicand refactor in [#129](https://github.com/ryancinsight/hyperion/pull/129). Packet 0.2.0 records source [`584de5084193`](https://github.com/ryancinsight/hyperion/commit/584de5084193ab0901ad5d943b4bb54b2e3be711), checksum `7c5a495ff92e796420c7cd79ff3b61d29cfc59e73e6443d05b88f54beae9c21a`. All six packet source files match main. A fresh offline Rust 1.95 consumer resolved both published packages against one Aequitas 0.5.0 and observed the same two packet results.
- Existing suite on Apple AArch64, isolated and offline with Rust 1.97.0: `cargo nextest run --offline --workspace --locked --all-features` passed 49 of 49, including nine packet tests. Formatting, strict workspace Clippy and both doctests also passed. The default's [hosted CI](https://github.com/ryancinsight/hyperion/actions/runs/46573625632) reports lockfile, verification and supply-chain success.
- On Rust 1.95.0, both `cargo check --offline --locked -p hyperion --lib --no-default-features` and `cargo check --offline --locked -p hyperion-photon-mc --lib` passed. The checks establish the current local MSRV library baseline. Candidate consumer, resource and architecture coverage remain open.
- Reproduced a valid-ray traversal error with a scratch test at `584de5084193`. Choose position `[0.5, 0, 0.5]` m, direction `[1, 10⁻¹⁶, 0]` (unit norm at binary64 precision), spacing `[1, 10⁻¹⁷, 1]` m, shape `[2, 2, 1]` and initial cell `[0, 0, 0]`. The y face is 0.1 m away and the x face 0.5 m away. `next_face` returns the x face and 0.5 m because the y component is below the fixed `10⁻¹⁵` cutoff. Target v0.2.1.
- A second scratch test showed that `Grid::locate` returns `Some([0, 0, 0])` for an origin launch with spacing `[0, 1, 1]` and shape `[1, 1, 1]`. The grid is outside the documented domain. Specify typed rejection before tally work in v0.3.0 alongside invalid packet, material and estimator inputs. Both findings require maintained regressions in their implementation sprints.
- Diffusion range values and attainment already have landed evidence. The full no-std timing, peak stack, RSS and cross-ISA acceptance in [HYPERION-DIFFUSION-RANGE-RESOURCE](backlog.md#HYPERION-DIFFUSION-RANGE-RESOURCE) and the external Git/reference consumer remain open.

<a id="packet-geometry-v021"></a>
## Packet geometry v0.2.1

HYPERION-PACKET-GEOMETRY landed in [#136](https://github.com/ryancinsight/hyperion/pull/136) at [`91a7146a0f76`](https://github.com/ryancinsight/hyperion/commit/91a7146a0f76c0b01d23100de2c89b48d19610a1). Three maintained cases failed on the 0.2.0 source and pass on the candidate. The public tracer now records two successive 0.1 m segments through the thin cells and exits at the positive y face with unit weight. The geometry tests also check the negative direction, the subnormal face start and the existing axis tie order.

The exact candidate passed the [three required hosted jobs](https://github.com/ryancinsight/hyperion/actions/runs/46922500431). Locally 52 workspace tests and 2 doctests passed. Strict Clippy and warning-denied Rustdoc passed. Cargo SemVer checks against published 0.2.0 found no API incompatibility. The normalized 0.2.1 archive built on Rust 1.95 and its 12 tests and doctest passed outside the workspace. The registry receipt remains a release gate. The v0.3.0 sprint takes the invalid-grid finding and checked-input contract.

<a id="packet-validation-v030"></a>
## Packet validation v0.3.0

HYPERION-PACKET-VALIDATION and milestone M-packet-contract landed in [#137](https://github.com/ryancinsight/hyperion/pull/137) at [`71629e3bbfdb`](https://github.com/ryancinsight/hyperion/commit/71629e3bbfdb599ab5a2dcc76aeeaf7c9c7525b8). `try_trace` checks the source and visited medium with typed errors, retains valid preceding tallies and distinguishes exterior launches and zero budgets. Geometry checks share rounded face coordinates. Existing valid callers retain the `trace` signature.

All three required [hosted jobs](https://github.com/ryancinsight/hyperion/actions/runs/46925620569) passed on the final candidate. The local suite passed 60 workspace tests and two doctests. The normalized archive passed 20 packet tests and its doctest on Rust 1.95. Patch-level SemVer checks passed against both published v0.2.0 and the merged v0.2.1 source. Isolated `try_trace` migrations passed 14 Kwavers optics tests and all seven Atlas CT/MR tests, including the 100,000-packet absorber. The Atlas CT/MR fixture was tested at `e9b0cca63b8d`; the Kwavers optical adapter and dependency manifests match `6e126dc57a7d`. Performance and estimator comparison follow in v0.3.1, and consumer pin changes are in v0.4.0.

<a id="packet-estimators-v031"></a>
## Packet estimator qualification v0.3.1

[PR #138](https://github.com/ryancinsight/hyperion/pull/138) records the Fresnel scale and small-anisotropy corrections, the analytic and statistical checks, and the resource measurements. A [fresh hosted run](https://github.com/ryancinsight/hyperion/actions/runs/47021167799) on the unchanged candidate passed all three jobs. The PR auto-merged at `9e119c5f7c3d`.

Local qualification passed 67 workspace tests, two doctests, patch-level API checks against v0.3.0, and 27 packet tests plus one doctest from the Rust 1.95 archive. Isolated consumer runs passed all 14 Kwavers optics tests and seven Atlas CT/MR tests. The [numerical and resource evidence](https://github.com/ryancinsight/hyperion/blob/6a31dfa6f6db7221edbec3879e435be7da183096/docs/verification/photon-mc-estimators.md) includes seven paired arm64 measurements. Both revisions allocated zero times in each workload, and printed tally totals matched. The candidate lockfile selects unyanked pin-project-lite 0.2.19 and passed the full local lockfile check with the verified registry archive.

<a id="packet-optimization-v032"></a>
## Packet traversal and dispatch v0.3.2

[PR #140](https://github.com/ryancinsight/hyperion/pull/140) merged at `57a076d11a33` after all three [hosted jobs](https://github.com/ryancinsight/hyperion/actions/runs/46943931092) passed. The candidate passed 68 workspace tests and two doctests, 223 applicable patch-level API checks, and 28 tests plus a doctest from its normalized Rust 1.95 archive. Local Kwavers and Atlas CT/MR rehearsals passed 14 and seven tests respectively. Consumer pin migration and end-to-end qualification remain in v0.4.0.

Seven paired runs against v0.3.1 on macOS arm64 yielded median throughput changes of +0.18% on the homogeneous volume and −0.08% on the heterogeneous volume. Both changes were within run-to-run variation. Both revisions had zero tracing-thread allocations and matching absorption, escape and track totals at nine decimal places. [Measurement protocol and results](https://github.com/ryancinsight/hyperion/blob/28b7f791dee81edde9acb54af2c0f568c8b5f90f/docs/verification/photon-mc-estimators.md#packet-traversal-and-dispatch-in-v032)

<a id="packet-prepared-grid-v040"></a>
## Packet prepared grid v0.4.0

[PR #142](https://github.com/ryancinsight/hyperion/pull/142) adds immutable
geometry with cached outer faces. It merged at `38194e2f5322` after all three
[hosted jobs](https://github.com/ryancinsight/hyperion/actions/runs/47022109747) passed. The candidate passed 69 workspace tests,
two doctests, 196 applicable minor-version SemVer checks, and 29 tests and
one doctest from the Rust 1.95 package. The paired release benchmark measured
+22.09% on the launch-heavy ballistic case. Median changes of +1.52%
homogeneous and +1.24% heterogeneous were within run variation. Both paths
reported zero tracing-thread allocations and matched all printed tallies.
[Protocol and rates](https://github.com/ryancinsight/hyperion/blob/eb8ee3cc58c7791168b7697b68618f3412d720f0/docs/verification/photon-mc-estimators.md#prepared-grid-in-v040)

The Kwavers adapter and dependency manifests match `6e126dc57a7d` before
migration. The prepared adapter passed 15 tests, including a lossless
two-layer test. At matched index, the upper layer scored
`64 × 0.96 × 0.001 / 0.6` m of weighted track length. With indices 1.5 and
1.0 and incident sine 0.8, total internal reflection gave zero upper-layer
track. The registered Atlas runner at `e9b0cca63b8d` passed seven tests.
Its independent three-layer MCML screen traced 1,003,200 histories.
Reflectance, absorption and transmission differed from the fixed MCML
reference by +0.0570, −0.0108 and −0.0462 percentage points, respectively,
within the predeclared sampling allowance.

Replay the registered case on an isolated input copy with
`weberbrain-transport 78 12 2048 home`. Use the same labels, coefficient
table, and contact list for both index configurations. The uniform index
is 1.37. The heterogeneous indices in label order are 1.37, 1.43, 1.33,
1.37, 1.38, and 1.46. Each configuration traces 1,867,776 histories per
band. For each configuration, v0.3.2 one-shot and v0.4.0 prepared runs
produced byte-identical JSON and track maps at all three wavelengths.
Every history terminated in escape or absorption.

The table reports heterogeneous minus uniform. Bounds are marginal
two-sided 95% Student t intervals over 12 paired batch differences. The
relative L1 map difference uses the sum of absolute bin changes divided
by the uniform map sum. It includes sampling variation.

| Wavelength | Absorbed change (pp) | Reached 20 mm change (pp) | Contour track change (mm/history) | Contour absorption change (per history) | Relative L1 map difference |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 680 nm | +0.749 ± 0.077 | −0.00284 ± 0.01095 | +6.05e−5 ± 1.35e−4 | +9.49e−7 ± 2.26e−6 | 8.06% |
| 808 nm | +0.797 ± 0.110 | +0.00985 ± 0.00835 | −2.65e−4 ± 4.22e−4 | −3.26e−6 ± 5.42e−6 | 8.03% |
| 1,064 nm | +0.834 ± 0.076 | −0.00605 ± 0.00889 | +6.74e−6 ± 1.07e−4 | +1.30e−7 ± 3.58e−6 | 7.06% |

Escape changes are the corresponding negative absorption changes. All
three contour-track and contour-absorption intervals include zero.
These bounds describe Monte Carlo variation for the matched inputs in
this registered case.

Both rehearsals used direct locked Git dependencies on a local commit with
the same tree as #142, outside the Atlas overlay. Kwavers and Atlas each
resolved one registry Aequitas 0.5.0. The product PRs pin the corresponding
GitHub provider commit. Both migrations merged after hosted checks. Registry
delivery is open in the checklist. [Kwavers #1211](https://github.com/ryancinsight/kwavers/pull/1211) · [Atlas #886](https://github.com/ryancinsight/atlas/pull/886)

<a id="law-validated-diffusion-v012"></a>
## Validated diffusion queries and Proteus range policy

[Hyperion #145](https://github.com/ryancinsight/hyperion/pull/145) merged at
`47258de1295e` and advanced the Git-source law package to v0.1.2. Construction validates the sum once.
The two-scalar pair reuses this invariant for its queries. Across 15
interleaved comparisons on macOS arm64, median time per group of three
ordinary queries fell by 46.11% to 46.94% for f32, f64, Eunomia F32 and
Eunomia F64. Checksums matched and both revisions recorded zero allocations.
[Measurement protocol](https://github.com/ryancinsight/hyperion/blob/7e8fb8c04a94fd3147d92d52f5fee428fe949237/docs/verification/diffusion-range.md#repeated-queries-on-a-validated-pair)

The registry archive's source receipt and the v0.3.0 tag both point to
`7aff50b55e57`. Two fresh locked Rust 1.95 consumers checked the archive
and the same-tree Git dependency. Both passed 17 boundary and NIST tests
with one Aequitas 0.5.0 identity each. The native product oracle rejected
both a flushed-subnormal mutant and an overflow-to-finite mutant. The Git
patch passed 73 workspace tests, two doctests and 223 applicable patch
SemVer checks. The cross-platform diffusion resource requirement remains
in the law checklist.

<a id="packet-scattering-v041"></a>
## Scattering frame and vacuum launch v0.4.1

[Hyperion #144](https://github.com/ryancinsight/hyperion/pull/144) merged at
`fdbbc82b8d0a` after the required hosted checks. It specializes
the axis cross product and reuses the azimuth factors. It defers the
vacuum launch logarithm without changing when the random draw occurs.
The workspace passed 71 tests and two doctests, 223 applicable patch
SemVer checks and the extracted Rust 1.95 archive's 31 tests and doctest.
Locked consumer rehearsals passed 15 Kwavers tests and seven Atlas
CT/MR tests.

Two nine-pair release-mode runs recorded zero tracing-thread allocations
and matching tally totals at nine printed decimals. Throughput depended
on workload and run conditions. [Measurement protocol](https://github.com/ryancinsight/hyperion/blob/796e4a143e6b5c5509f95d7f669960ca99b13452/docs/verification/photon-mc-estimators.md#scattering-frame-and-vacuum-launch-in-v041)

<a id="packet-gaia-v042"></a>
## Gaia Cartesian geometry v0.4.2

Gaia's existing structured-grid builders materialize mesh vertices, cells
and faces for FEM and topology workflows. [Gaia #259](https://github.com/ryancinsight/gaia/pull/259)
adds the separate origin-zero `gaia-cartesian` 0.1.0 leaf for implicit voxels.
It builds on Rust 1.95 with no runtime dependencies. Gaia workspace
verification passed 1,267 tests and 58 doctests. The extracted leaf archive
passed all four grid cases.

[Hyperion #143](https://github.com/ryancinsight/hyperion/pull/143) moves
rounded-face math to the leaf and retains the typed public voxel and trace
entry points. The initial adoption trial on the v0.4.0 base used the identical Gaia tree and
passed 69 workspace tests, two doctests, Rust 1.95 library compilation and
223 applicable patch-level API checks. Prepared path measurements in nine
interleaved runs gave +2.84% homogeneous, +0.60% heterogeneous and −0.87%
ballistic on macOS arm64. The runs had zero tracing-thread allocations and
matching aggregate tallies at the reported precision. A second series
varied with system load. [Measurement protocol](https://github.com/ryancinsight/hyperion/blob/d8f383c9b3eedd31da7611832de1d310b380105a/docs/verification/photon-mc-estimators.md#shared-cartesian-geometry-in-v041)

Gaia merged at `b9cbade9f87b`, the source revision of the published
`gaia-cartesian` 0.1.0 archive. The cached registry index records its
publication on 2026-12-03. The archive SHA-256 matches the locked
`4d725e0a051eae7c07cc3e2afed510464bc0944eeb5b2b3533173e1350cb69a4`
checksum. Its source, tests, and license match the verified Gaia tree.
[Registry package](https://crates.io/crates/gaia-cartesian/0.1.0)

The normalized Hyperion v0.4.2 archive resolved Gaia through the
registry and passed 31 tests and one doctest on Rust 1.95. The combined
workspace passed 73 tests, two doctests, denied-warning Clippy and
Rustdoc, lockfile and supply-chain checks, and 223 applicable patch
SemVer checks. The registry-backed source merged at `c60ed9d1c891` after
all three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47147328732)
passed. The checklist still tracks packet publication and downstream pins.

The combined v0.4.2 candidate borrows the Gaia grid and inlines the
prepared trace. It passed 71 workspace tests, both doctests, the
Rust 1.95 library check and 223 patch-level API checks. In two
nine-pair series against v0.4.1, the final candidate improved ballistic
median throughput by 33.36% and 35.31%, homogeneous throughput by
4.55% and 2.49%, and heterogeneous throughput by 1.36% and 0.86%.
Both series maintained matching tallies and zero allocations on the
tracing thread. [Protocol](https://github.com/ryancinsight/hyperion/blob/53673a3f26e6c64fc5113dbd34e02c9e5accedc9/docs/verification/photon-mc-estimators.md#shared-cartesian-geometry-for-v042)

<a id="packet-flight-state-v043"></a>
## Compact packet flight state v0.4.3

`FlightDepth` stores either the deferred vacuum sample or resolved optical
depth in eight bytes, down from 16. The sign distinguishes the phases.
The regression covers zero, the smallest positive uniform draw, a midpoint,
and the largest draw. It checks the exact resolved depth, RNG advancement,
and a face tie that consumes the remaining depth. Both concrete collision
estimators use the same depth and material validation code. Gaia still
owns Cartesian crossings and adjacency.

The workspace passed 74 tests, two doctests, strict Clippy and Rustdoc,
lockfile and supply-chain checks, and all three examples. The candidate
passed 223 patch SemVer checks against v0.4.2. The normalized package
passed 32 tests and one doctest on Rust 1.95.
[Paired throughput and allocation evidence](docs/verification/photon-mc-estimators.md#compact-flight-state-in-v043)

All three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47155465996)
passed. [PR #146](https://github.com/ryancinsight/hyperion/pull/146)
merged at `443c2342f752`.

<a id="packet-cartesian-refraction-v044"></a>
## Cartesian face refraction v0.4.4

The Cartesian path selects a concrete two-component tangent calculation
for each face axis. Both interface paths share Fresnel sampling, scaling
and total-internal-reflection handling. The exact comparison with the
previous three-component Cartesian reduction covers all axes, both face
signs, signed-zero tangents, critical incidence and both directions of
extreme index contrast. Direction bits, outcomes and RNG advancement agree.

The workspace passed 75 tests, two doctests, strict Clippy and Rustdoc,
the three examples, and lockfile and supply-chain checks. All 223 patch
SemVer checks passed against v0.4.3. Both libraries build on Rust 1.95,
including the optical-law library with default features disabled. The
normalized packet archive passed 33 tests and one doctest. Local locked
Git-pin rehearsals passed 106 Kwavers optics-related tests and seven Atlas
CT/MR transport tests.
[Paired measurements](docs/verification/photon-mc-estimators.md#cartesian-face-refraction-in-v044)

All three [hosted checks](https://github.com/ryancinsight/hyperion/actions/runs/47204262695)
passed. [PR #147](https://github.com/ryancinsight/hyperion/pull/147)
merged at `150300edc3112`.

<a id="packet-normal-incidence-v045"></a>
## Axial interface interactions v0.4.5

At normal incidence the two polarization powers agree. A single evaluation
using the shared scaled indices preserves the binary64 result, including
when the unscaled Snell ratio overflows. Exact Cartesian-axis transmission
leaves the direction as-is. Rays whose normal component rounds to one
still scale both tangents when either is nonzero. The tests cover all
axes, face signs, signed zero, extreme indices and RNG advancement.

The workspace passed 76 tests, two doctests, strict Clippy and Rustdoc,
lockfile and supply-chain checks, and all three examples. All 223 patch
SemVer checks passed against v0.4.4. The extracted Rust 1.95 archive passed
34 tests and one doctest, and the optical-law library compiled with default
features disabled on the same toolchain. The local locked consumer
rehearsals passed 106 Kwavers optics-related tests and seven Atlas CT/MR
transport tests.
[Paired measurements](docs/verification/photon-mc-estimators.md#normal-incidence-in-v045)

All three hosted checks passed on [Hyperion #148](https://github.com/ryancinsight/hyperion/pull/148),
which merged at `0aaa3732539b`. The v0.4.5 consumer pin upgrades are tracked
in [Kwavers #1218](https://github.com/ryancinsight/kwavers/pull/1218) and
[Atlas #909](https://github.com/ryancinsight/atlas/pull/909).

<a id="packet-launch-validation-v046"></a>
## Packet launch validation v0.4.6

Both packet entry points use the same inline launch validator. The
direction check compares the squared norm against the closed interval
around one. At the interval boundaries the subtraction in the prior
tolerance test was exact. The interval rejects NaN and infinity directly.
Checked launch fixtures cover both edges, out-of-range directions, and
overflow of the norm for a finite component. Invalid launches still
leave the observer and random stream untouched.

The workspace passed 76 tests, two doctests, strict Clippy and Rustdoc,
lockfile and supply-chain checks, and three examples. All 223 patch
compatibility checks passed against v0.4.5. The extracted Rust 1.95 archive
passed 34 tests and one doctest. Local locked candidate rehearsals passed
106 Kwavers optics-related tests and seven Atlas CT/MR tests.
[Paired measurements](docs/verification/photon-mc-estimators.md#launch-validation-in-v046)

[Hyperion #150](https://github.com/ryancinsight/hyperion/pull/150) merged
at `541ec4b0f87b` after the required checks passed. The earlier v0.4.5
consumer rollout merged in [Kwavers #1218](https://github.com/ryancinsight/kwavers/pull/1218)
and [Atlas #909](https://github.com/ryancinsight/atlas/pull/909). The
current Kwavers lock has since advanced to a v0.4.6 Git revision.

<a id="packet-checked-movement-v047"></a>
## Checked packet movement v0.4.7

The monomorphized transporter inlines checked movement. A nonfinite
length returns before the packet position changes. On a face crossing the
rounded face coordinate overrides the computed position on that axis
before the finite-position test. Launch and advancement use the same
predicate. The regression exercises intermediate overflow corrected by
snapping, overflow on an unsnapped axis, and a nonfinite path length.

The workspace passed 80 tests, two doctests, strict Clippy and Rustdoc,
lockfile and supply-chain checks, and three examples. The Rust 1.95
archive passed 35 tests and one doctest. All 223 patch compatibility
checks passed against the current v0.4.6 source. Locked local consumer
rehearsals passed 106 Kwavers optics-related tests and seven Atlas CT/MR
transport tests.
[Paired measurements](docs/verification/photon-mc-estimators.md#checked-movement-in-v047)

[Hyperion #159](https://github.com/ryancinsight/hyperion/pull/159) merged at
`9f6137115652` after all three hosted checks passed.

<a id="law-chromophore-lookup-v013"></a>
## Shared hemoglobin lookup in Git-source v0.1.3

The two independent 24-row spectra shared the same wavelengths. On
arm64 their tuple tables occupied 768 bytes. The common 48-byte wavelength
grid and two 192-byte extinction columns occupy 432 bytes. Each spectrum
handle is one pointer. A typed binary search returns the exact knot or
one interpolation fraction, which mixed absorption reuses for both columns.

The OMLC fixture checks all intervals at three interior fractions and
both endpoints, with exact typed comparisons for both spectra and mixed
absorption in all four scalar types. On macOS arm64 with Rust 1.97.0,
11 alternating release-mode trials of 500,000 queries per workload gave
these medians and paired latency changes from v0.1.2.

| Scalar | Single ns/query | Single change | Mixed ns/query | Mixed change |
| --- | ---: | ---: | ---: | ---: |
| `f32` | 6.61 → 4.07 | −37.34% | 15.36 → 8.44 | −44.61% |
| `f64` | 6.15 → 4.03 | −34.63% | 15.50 → 8.40 | −45.79% |
| `F32` | 6.25 → 4.16 | −32.41% | 14.21 → 5.88 | −58.58% |
| `F64` | 6.19 → 4.18 | −33.79% | 14.41 → 5.81 | −59.38% |

Both revisions produced the same checksums and allocated zero times on
the measuring thread. Run the maintained fixture with
`cargo test --release --locked --test contracts chromophore_query_resources -- --ignored --nocapture`.

All 81 workspace tests and two doctests passed with strict Clippy and
Rustdoc, lockfile and supply-chain checks, and three examples. All 223
patch compatibility checks passed against v0.1.2. Rust 1.95 passed 18
law tests with default features disabled and 18 tests in a locked
local Git consumer, including an independent mixed-absorption fixture.

Git-source v0.1.3 merged at `b36cddeabc51`. [Hyperion #160](https://github.com/ryancinsight/hyperion/pull/160)

<a id="law-nist-grid-v014"></a>
## Shared NIST spline grids in Git-source v0.1.4

Three material tables previously contained their own copies of the
28 canonical energy knots and log knots. Moving the common arrays outside
the material tables removes 896 bytes of duplicated table payload, from
2,688 to 1,792 bytes for the material values, curvature and shared SI
grids. The existing MeV search grid is unchanged. The query converts the
incoming energy back to MeV only for an out-of-range error.

The exact knot and range-error fixtures cover all three materials and
`f32`, `f64`, `F32`, and `F64`. The stored curvature still matches a
fresh solve from the shared grid. Thirteen paired release-mode trials on
macOS arm64 with Rust 1.97.0 exercised 500,000 queries per workload, rotating
through the three materials. Median paired changes ranged from −2.23% to
+0.18% at exact knots and +0.60% to +2.34% for interpolated queries.
Checksums matched and both revisions allocated zero times on the measuring
thread. Run `cargo test --release --locked --test contracts nist_query_resources -- --ignored --nocapture`.

The workspace passed 82 tests, two doctests, strict Clippy and Rustdoc,
lockfile and supply-chain checks, and three examples. All 223 patch checks
passed against v0.1.3. Rust 1.95 passed 19 law tests with default features
disabled.

[Hyperion #162](https://github.com/ryancinsight/hyperion/pull/162) merged at
`9bc484d20d53` after independent review and all required checks.

<a id="law-layered-optical-depth-v015"></a>
## Layered optical depth in Git-source v0.1.5

The single-segment and layered entry points share typed segment
multiplication. The layered loop checks each sum. With finite,
nonnegative segments, either a product overflow or a sum overflow
produces the same positive infinity and terminates iteration. Products
and sums keep separate native rounding. The regression covers a
rounding tie, both overflow cases and a sentinel after the first failure
in all four scalar forms.

Thirteen paired runs on macOS arm64 with Rust 1.97.0 used 500,000 queries
per workload. The table reports median per-pair latency changes from
v0.1.4. Both builds used one running sum, matched checksums and allocated
zero times on the measuring thread.

| Scalar | Four layers | 32 layers |
| --- | ---: | ---: |
| `f32` | −19.12% | −14.86% |
| `f64` | −18.40% | −18.81% |
| `F32` | −16.83% | −14.10% |
| `F64` | −17.09% | −19.76% |

Run `cargo test --release --locked --test contracts layered_optical_depth_resources -- --ignored --nocapture`.
All 83 workspace tests, two doctests, 223 patch compatibility checks,
strict Clippy and Rustdoc, and the lockfile and supply-chain checks passed.
Rust 1.95 passed 19 law unit tests and 13 contract tests with default
features disabled.

[Hyperion #163](https://github.com/ryancinsight/hyperion/pull/163) merged at
`d7ee5c6f7db3` after independent review and the required hosted checks.
[Hyperion #164](https://github.com/ryancinsight/hyperion/pull/164) strengthened
the overflow oracle.

<a id="law-validated-optical-coefficients-v016"></a>
## Validated ordinary optical coefficients in Git-source v0.1.6

Construction validates the attenuation sum. Queries recompute the same
native sum from the pair's two scalars and reuse the invariant. For a
positive sum the finite single-scattering ratio follows from the sum
being at least the scattering term. Optional mean free path,
penetration depth and half-value layer share the zero guard and the
path validation. Each law retains its original division.

Thirteen interleaved Rust 1.97.0 release runs on macOS arm64 measured
500,000 groups of attenuation, albedo and mean-free-path queries.
Checksums matched, and both builds allocated zero times.

| Scalar | Median ns per group, base → candidate | Median paired change |
| --- | ---: | ---: |
| `f32` | 1.27 → 1.01 | −21.64% |
| `f64` | 1.28 → 0.99 | −23.72% |
| `F32` | 1.34 → 1.02 | −23.94% |
| `F64` | 1.32 → 1.00 | −24.15% |

Run `cargo test --release --locked --test contracts ordinary_optical_query_resources -- --ignored --nocapture`.
The workspace passed 84 tests, two doctests, strict Clippy and Rustdoc,
three examples, lockfile and supply-chain checks, and 223 patch
compatibility checks. Rust 1.95 passed 19 unit tests and 14 contract
tests with default features disabled.

<a id="law-prepared-nist-energy-v017"></a>
## Prepared NIST queries in Git-source v0.1.7

Each energy uses the shared grid to resolve a knot or compute two native
spline weights. One-shot evaluation uses the shared lookup directly.
Repeated-material queries keep the weights and a compact bracket and
read the span from the shared grid. The prepared value occupies 12 bytes
for `f32` and `F32`, and 24 bytes for `f64` and `F64`. Neither query
allocates. The prepare step preserves the range error, and exact knots
use the original NIST coefficients. The spline test reuses each prepared
off-knot energy across all three materials and compares each typed result
with the one-shot query in every scalar form.

Thirteen alternating release comparisons on macOS arm64 with Rust 1.97.0
used 500,000 queries per workload. The three-material run includes one
preparation for each group. Both builds produced identical checksums.
The table reports median within-pair latency changes from Git-source
v0.1.6.

| Scalar | Direct knot | Direct interpolated | Three knots | Three interpolated |
| --- | ---: | ---: | ---: | ---: |
| `f32` | −6.40% | −4.16% | −36.85% | −35.08% |
| `f64` | −8.85% | −9.18% | −39.83% | −32.75% |
| `F32` | −6.88% | −3.88% | −44.74% | −35.78% |
| `F64` | −9.59% | −14.93% | −44.01% | −34.29% |

Run `cargo test --release --locked --test contracts nist_three_material_resources -- --ignored --nocapture`.
The baseline fixture uses three separate calls to `NistMassAttenuationTable::at`.
The workspace passed 87 tests and three doctests. Rust 1.95 with default
features disabled passed 34 law tests and two doctests. All 223 patch
compatibility checks passed. The compatible Git-source patch preserves
consumer requirements on the 0.1 minor line.

## Verified downstream provider migration

A new external Cargo project resolved the consuming package without a pre-existing lock or provider overrides. Its registry graph includes `proteus-mat 0.3.0`. The committed lock passes 37 executed tests covering material properties, diffusion range boundaries and reference values (0 tests excluded or skipped in that run).

## Incremental release baseline

Reviewed [hyperion 0.1.1](Cargo.toml) at [e4dbb88fef35](https://github.com/ryancinsight/hyperion/tree/e4dbb88fef35ab85eb71ccfdf7931465353c8cf0). The manifest disables Cargo publication. Verify the pinned Git distribution.

The range repairs are checked by [tests](src/transport/diffusion/range/tests.rs). [Planned versions and exit checks](backlog/milestones.md).

<a id="HYPERION-LEGACY-ITEMS"></a>
### Archived board entries

The eight historical items have left the active backlog. HYPERION-004
through HYPERION-007 retain their detailed records below. HYPERION-002
remains in the gap inventory as a release-lineage watchpoint.


## HYPERION-004 — Proteus constitutive consumer contract — closed 2026-08-16

Hyperion now exercises the direct provider path rather than only constructing
Proteus's `MassDensity` wrapper. The generic contract test evaluates a real
`proteus::Material<proteus::ConstantLaw<T>>` for `f32` and `f64`, obtains its
validated density through `Material::properties`, and passes that value into
Hyperion's mass-attenuation conversion. The analytical oracle is the declared
SI conversion `0.07072 cm^2/g * 1000 kg/m^3 = 7.072 m^-1`; the assertion is
value-semantic and independent of the test's construction path.

Local evidence at `31d3bb3`:

- `cargo check --locked --workspace --all-targets --all-features`: pass.
- `cargo nextest run --locked --workspace --all-features`: 23/23 pass.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`:
  pass.
- `cargo test --locked --workspace --all-features --doc`: 1/1 pass.
- `RUSTDOCFLAGS=-D warnings cargo doc --locked --workspace --all-features
  --no-deps`: pass.
- `cargo check --locked --no-default-features`: pass; examples build: pass.
- `cargo deny ... --metadata-path ... --locked check`: advisories, bans,
  licenses, and sources pass.

Hosted PR verification `31962953235` passes repository-owned `verify` and
`supply-chain` at exact head `31d3bb3`; CodeRabbit reports pass. The merged-
default workflow remains the post-merge integration check. The Atlas root
record owns the cross-repository gitlink and hosted-run identifiers.

## HYPERION-005 — Proteus lockstep consumer pin — closed 2026-08-16

Hyperion's locked graph now follows the fetched Proteus default. Commit
`7f36069` changes only `Cargo.lock`: Proteus advances from `3d6021e7` to
`cb70021b`, while its locked Aequitas and Eunomia provider revisions advance to
`5114cd1` and `88c685f`, respectively. The manifest remains Git-sourced with
the declared semver requirements; no path dependency or compatibility layer
was introduced.

Final local evidence against that lock:

- locked workspace check with all targets/features: pass;
- locked Nextest: 23/23 pass;
- strict all-target Clippy: pass;
- locked no-default-features check: pass;
- locked doctest: 1/1 pass;
- warning-denied Rustdoc: pass;
- locked examples build: pass;
- cargo-deny advisories, bans, licenses, and sources: pass.

The provider default and Pages workflow are the remaining integration boundary
for this dependency-only change; the Atlas root owns the resulting gitlink.

## HYPERION-006 — Provider lock closure refresh — closed 2026-08-18

The committed lock now follows the current provider defaults:
Aequitas `260ad10dd5480eef8c82958d1d148199656db59e`, Eunomia
`85e590b789505c66f5174043c2e7e851c20547a5`, and Proteus
`f612c9981547d56021db3a1be7f75631fd78ff4c`. The manifest remains Git-sourced;
no source or compatibility path is introduced.

Local evidence on `codex/hyperion-lockstep-076` includes formatting and locked,
all-feature dependency metadata. `cargo check --locked --all-features
--all-targets` reaches the parent Atlas overlay and is rejected before
compilation because the local patches are not represented by this standalone
lock. A full locked compilation/test/doc/supply-chain claim therefore
uses hosted PR #15 evidence: `verify` and `supply-chain` pass at exact head
`880eb8cce28d1e887942fbeb185a1cf4173c776a`, and the PR merged at default
`0156f59f78aba1e3b06d4511ffb1ce30d5c0c6d4`. The Atlas gitlink records that
verified merge commit.

## ATLAS-HYPERION-AUDIT-074 — Isolated provider re-verification — closed 2026-08-16

The provider default `1da0da0` was re-verified from outside the Atlas umbrella
directory so the parent `.cargo/config.toml` development overlay could not
rewrite the standalone lockfile. The exact locked commands were:

- `cargo fmt --check --manifest-path D:\atlas\worktrees\hyperion-audit-20260816\Cargo.toml`
- `cargo check --locked --all-features --all-targets --manifest-path D:\atlas\worktrees\hyperion-audit-20260816\Cargo.toml`
- `cargo clippy --locked --all-targets --all-features --manifest-path D:\atlas\worktrees\hyperion-audit-20260816\Cargo.toml -- -D warnings`
- `cargo nextest run --locked --all-features --manifest-path D:\atlas\worktrees\hyperion-audit-20260816\Cargo.toml` — 22/22 passed
- `cargo test --locked --doc --all-features --manifest-path D:\atlas\worktrees\hyperion-audit-20260816\Cargo.toml` — 1 passed
- `cargo doc --locked --no-deps --all-features --manifest-path D:\atlas\worktrees\hyperion-audit-20260816\Cargo.toml`
- `cargo deny check` from the provider lane — advisories, bans, licenses, and
      sources passed; three expected unmatched-source warnings identify the
      local overlay paths for Aequitas, Eunomia, and Proteus.

The provider source and standalone lockfile remain unchanged after
verification. A locked Cargo command invoked from inside `D:\atlas` is a
separate environment: local first-party patches are not represented in the
standalone lockfile, so Cargo rejects the command before compilation and asks
to rewrite `Cargo.lock`. That is an umbrella verification/configuration
boundary, not a reason to commit overlay-generated lockfile churn.

These checks establish formatting, compilation, static diagnostics, supply
chain policy, test, doctest, and documentation behavior only. They make no new
runtime, performance, memory, or hardware-backend claim. No source-level
placeholder markers were found. Remaining release and consumer watchpoints
retain their documented status below.

## Current default re-verification — 2026-08-19

The merged provider default `a33c2f7` was re-verified from the Atlas stack root
against its committed lockfile. The no-default-feature check, all-feature
check, warning-denied all-target Clippy, and locked examples build pass. Locked
Nextest passes 23/23, the README doctest passes 1/1, and warning-denied
Rustdoc completes successfully. The mdBook test passes every chapter after
the exact Hyperion, Aequitas, and Proteus package artifacts are rebuilt and
the dependency directory is supplied with `-L D:/atlas/target/debug/deps`.

Running a locked command from inside the provider directory while the Atlas
development overlay is active attempted to rewrite the standalone lockfile;
the committed lockfile remained authoritative and was restored before the
stack-root recheck. This is an environment boundary, not a source or
dependency change. The evidence establishes build, static, test, doctest,
example, and book behavior only; it adds no runtime, performance, memory, or
hardware-backend claim.

## Boundary

Hyperion owns validated photon and optical interaction coefficients: typed
coefficients and quantities, Beer-Lambert composition, diffusion/deposition
coefficients, chromophore spectra, and NIST mass-attenuation lookup. It does
not own material identity, tissue presets, CT/HU calibration, geometry,
solvers, dose deposition, GPU dispatch, or Maxwell/radiative-transfer solvers
(non-goals of HYPERION-001).

## Provider verification (2026-08-14)

- Strict all-target check with `-D warnings`: pass.
- Clippy `-D warnings` (all-targets/all-features): pass.
- Nextest (all-features): 22/22 pass, 0 skipped.
- Doctests: pass.
- `--no-default-features` check: pass.
- NIST off-knot contract: ten independent liquid-water XCOM 1.5 queries;
  f32/f64 spline residual maximum is below the former log-linear residual
  maximum. XCOM's published fourth-digit limitation is recorded; no global
  error bound is claimed from the sparse knot set.
- ADR index: the generated index records ADR 0001's existing canonical
  `Accepted` status.
- Local planning trail completed at this audit with the missing `gap_audit.md`
  authored; `backlog.md` predates this audit.

## HYPERION-007 — Anchor chromophore source oracle — closed 2026-08-20

The chromophore source boundary is now independently traceable. The source
record is Scott Prahl's 1999 OMLC compilation at
<https://omlc.org/spectra/hemoglobin/summary.html>, retrieved 2026-08-20; the
locator is its preformatted `lambda`/`Hb02`/`Hb` table columns. The source
reports molar extinction using 64,500 g/mol hemoglobin, so the provider's
tetramer-molar contract uses those values directly without a second factor of
four.

The source-knot fixture is separate from the production slices and was reread
from representative OMLC rows. It catches a perturbed embedded sample. Exact
lane gates pass at `4542bc8`: format, locked all-target checks, warning-denied
Clippy, all-feature and no-default Nextest (23/23 each), doctests (1/1 each),
and warning-denied Rustdoc. The local cargo-deny executable is unavailable;
the existing hosted supply-chain evidence is not re-claimed by this local
pass.

## Gap inventory

| ID | Description | Status |
|----|-------------|--------|
| HYPERION-007 | Chromophore source citation and independent source-knot oracle | Closed — OMLC table locator, normalization, and mutation-backed checks recorded at `4542bc8` |
| HYPERION-002 | Post-registration release residuals (crates.io identity decision) | Deferred — watchpoint only; no implementation claimed |
| H-001 | Registry publication (`publish = false`, occupied crates.io name) | Decided 2026-12-15 — publish as `hyperion-transport` 0.4.0 with import `hyperion`; awaiting the registry receipt (`backlog.md`, HYPERION-LAW-LINEAGE) |
| H-002 | Material identity / tissue presets / chromophore spectra beyond the coefficient layer | Open — consumer-gated; explicitly out of HYPERION-001 scope |
| H-003 | A global interpolation-error theorem for the sparse 28-knot table | Closed as a false precision requirement — NIST XCOM documents the interpolation family and explicitly disclaims accuracy for the fourth displayed digit; independent off-knot method regression is the supported evidence |
| H-005 | Stale ADR index status for ADR 0001 | Closed — regenerated `docs/adr/README.md` from the existing `Status: Accepted` header |

No source-level gaps remain in the delivered surface: no `TODO`/`FIXME`/
`unimplemented!` markers exist in `src/`, and all gates are green at the
audited revision. First-wave consumer migrations (Helios `105a093`, Kwavers
`5fc6f0419`, CFDrs merge `69323418`) are recorded at the Atlas root SSOT.

### Shared optical transport

[arch] Add the separate hyperion-photon-mc workspace member at 0.1.0. Keep the root optical-law API and its no-std dependencies intact.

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


<a id="packet-vacuum-traversal-v048"></a>
## Vacuum traversal in photon Monte Carlo v0.4.8

Flight planning branches on validated zero extinction before forming the
optical-depth product. Entering a material with positive extinction resolves
a deferred sample before the comparison. Existing transport ordering checks
geometric advancement before scoring and retains the strict depth comparison
for a collision. The checked material interval accepts both signed zeros,
subnormal extinction and equal finite bounds, and rejects nonfinite values.

The workspace passed 86 tests and two doctests. The normalized Rust 1.95
packet archive passed 37 tests and one doctest, and all 223 patch API checks
passed against v0.4.7. The paired workloads continued to allocate zero times.
[Throughput and tally evidence](docs/verification/photon-mc-estimators.md#vacuum-traversal-in-v048)
