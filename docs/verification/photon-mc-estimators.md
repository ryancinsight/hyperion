# Photon Monte Carlo estimator verification

## Analytic and statistical cases

The two-layer unit slab uses 1 and 2 m⁻¹ extinction, open boundaries, and
one metre of path per layer. For pure absorption the ballistic escape
probability is exp(−3). With exactly forward scattering and an absorption
fraction of 0.25, the same deterministic path has absorption depth 0.75.
Analog survival has expectation exp(−0.75). For the weighted estimator,
the number of interactions before escape is Poisson with mean 3. Its
post-collision weight multiplier is 0.75, so the Poisson generating function
gives the same expectation. Absorbed weight has expectation one minus escape.

Each estimator trial uses 131,072 histories. Seeds 431 and 432 select the pure
absorber, 433 and 434 select the forward-scattering slab, and 435 and 436
select the no-roulette reference and roulette trial. The finite limits are
128 collisions and eight consecutive faces. Before sampling, the absolute
tolerance for the bounded no-roulette observations is 0.01, which has a
two-sided Hoeffding bound of 2 exp(−2 × 131072 × 0.01²) per mean.
No-roulette histories must close their launched weight individually.
An independent finite-budget case verifies a 0.25 deposit and 0.75
residual in a truncated history.

Roulette starts below weight 0.65 with survival probability 0.5.
A survivor is weighted by 1/0.5, so its expectation equals the incoming
weight. Escape is bounded by 1.3 and its absolute tolerance is 0.014.
Each deposition is at most 0.325, and the number of deposits is bounded
by the underlying Poisson(3) interaction process. Therefore the second
moment of accumulated deposition is at most 0.325² × (3² + 3).
The 0.033 deposition tolerance bounds the two-sided miss probability
below 0.009 under Chebyshev's inequality. Compare with the no-roulette
reference using the sum of the respective absolute tolerances. Report
step-limit tails separately and require zero observed tails in the
statistical cases. Truncated histories in the deterministic case are
accounted for using the last incident weight minus the last deposit.
As a negative control, suppressing the survivor weight correction in an
isolated build produced mean absorption 0.43947 against the analytic
0.52763 for seed 436. The roulette check rejected that build.

The HG trials use 131,072 directions for each pair (seed, g) of
(831, −0.8), (832, 0), (833, 0.8), and (834, 0.98). The mean cosine
must differ from g by at most 0.018. Since cosines lie in [−1, 1],
the two-sided Hoeffding bound is 2 exp(−131072 × 0.018² / 2) per trial.
At the median quantile, the analytic cosine (3g − g³)/2 detects loss
of small nonzero anisotropy directly.

The Fresnel and Snell checks use independent 80-digit evaluations at
normal and oblique incidence and immediately below and above the
critical angle. The inputs are the exact binary64 values used by the
test. The near-critical case uses absolute tolerances of 2 × 10⁻⁹
for reflectance and 2 × 10⁻¹¹ for the transmitted cosine to allow for
the square root close to zero. Tests also check invariance under common
index scaling and exact grazing reflection for distinct indices.

## Matched resource comparison

Run the release-mode harness in a quiet environment from the repository root.

```sh
cargo +1.97.0 test -p hyperion-photon-mc --release --locked --test packet_resources -- --ignored --nocapture
```

For a baseline comparison, put the same test and root-only development
dependencies on the v0.3.0 source tree. Use v0.3.0 as the path dependency
requirement in that checkout and keep its packet sources and dependency versions. Build both test executables and run them in alternating order.
Each executable measures 200,000 weighted histories per geometry after a
warmup, with a fixed seed, identical launch, no roulette, and the same scored
outputs. The heterogeneous checkerboard changes absorption, extinction, HG
anisotropy and index. The harness checks total weight and zero step-limit
tails. Mnemosyne counts allocations in the measuring thread. The expected
delta is zero in both cases. Timings are comparative and host-specific.

The baseline was Hyperion main at `71629e3bbfdb` (packet v0.3.0). The
comparison used Rust 1.97.0 on macOS arm64 and seven interleaved runs per
revision. Throughput is the median of each set.

| Volume | v0.3.0 packets/s | v0.3.1 packets/s | Change | Allocations per history |
| --- | ---: | ---: | ---: | ---: |
| Homogeneous | 1,209,212 | 1,199,637 | −0.8% | 0 in both |
| Heterogeneous | 806,460 | 769,978 | −4.5% | 0 in both |

Escaped and absorbed weight, and weighted track length, matched at nine
printed decimal places for each volume. The heterogeneous workload
exercises the corrected dielectric calculation at material faces.

## Packet traversal and dispatch in v0.3.2

Repeat the same harness against the v0.3.1 candidate at
`445378a8648658c69fdd88d0f78e23fe255f1fe6`, with Rust 1.97.0 on macOS arm64.
Each median uses seven interleaved runs of 200,000 weighted histories per
volume. These workloads disable roulette. The ordinary suite separately
checks analog and roulette behavior.

| Volume | v0.3.1 packets/s | v0.3.2 packets/s | Change | Allocations per history |
| --- | ---: | ---: | ---: | ---: |
| Homogeneous | 1,298,006 | 1,300,278 | +0.18% | 0 in both |
| Heterogeneous | 790,287 | 789,667 | −0.08% | 0 in both |

Total absorption, escape and weighted track length matched at nine printed
decimal places. Both versions finished without any step-limit tails. The
throughput changes were within the variation between runs. The allocation
counter measures the tracing thread.

The patch selects the collision estimator once per history and shares one
statically dispatched loop. Grid validation supplies the rounded outer
bounds to the launch locator. Within the loop, a crossing supplies the
rounded face coordinate and reuses its optical thickness. Neighbor lookup
starts only when the packet reaches a face. Both Fresnel entry points use
the same index ratio and sampling logic. A seeded interface check exercises
reflection, transmission and total internal reflection, including extreme
index contrast, and checks that both paths advance the RNG by one sample.

## Prepared grid in v0.4.0

`Grid::prepare` checks the axis bounds once and stores the rounded outer
faces inline in `PreparedGrid`. The one-shot entry point uses the same
preparation and tracing implementation. Both paths validate each packet,
estimator and material before use. The prepared call reuses the launch
bounds across particles with the same grid.

```sh
cargo +1.97.0 test -p hyperion-photon-mc --release --locked --test packet_resources -- \
  --ignored --exact packet_throughput_and_allocation --nocapture
cargo +1.97.0 test -p hyperion-photon-mc --release --locked --test packet_resources -- \
  --ignored --exact prepared_packet_throughput_and_allocation --nocapture
```

On macOS arm64 with Rust 1.97.0, alternate these commands with both test
entry points from the same build. The table uses nine interleaved runs
of 200,000 weighted histories per path and workload. The homogeneous and
heterogeneous examples retain their prior geometry and material inputs.
The ballistic case launches at x = 0.125 m in a single vacuum voxel with an
outer face at x = 0.5 m and isolates the cost of the checked launch.

| Volume | One-shot packets/s | Prepared packets/s | Median change |
| --- | ---: | ---: | ---: |
| Homogeneous | 1,321,093 | 1,341,129 | +1.52% |
| Heterogeneous | 810,392 | 820,464 | +1.24% |
| Ballistic | 29,202,230 | 35,651,946 | +22.09% |

Both paths recorded zero allocations on the tracing thread and preserved
the printed escape, absorption and weighted track totals. The two
scattering workloads showed variation comparable to their median
differences. The one-voxel case escaped every packet and scored exactly
75,000 m of cumulative path length, as expected.

## Scattering frame and vacuum launch in v0.4.1

The frame uses a compile-time axis selection for the unit-axis cross
product and reuses each azimuth coefficient across the rotation.
An exact regression compares the specialized basis with the general
cross product over 1,000 finite vectors, including signed zeros,
subnormals and large values.

A vacuum launch still draws its first uniform sample. The logarithm
runs when the packet enters an attenuating cell, so a history that
escapes through vacuum avoids that evaluation. Coverage includes
signed-zero extinction, two initial vacuum cells, an absorbing
third cell and the random draws required by both outcomes.

Run the prepared-grid harness with the v0.4.0 and v0.4.1 packet builds.
Two series of nine interleaved runs on macOS arm64 and Rust 1.97.0
produced these median deltas.

| Volume | First series | Second series |
| --- | ---: | ---: |
| Homogeneous | +2.85% | −0.56% |
| Heterogeneous | +1.25% | −2.05% |
| Ballistic | +0.03% | +0.16% |

Machine load varied between runs. All paired runs produced matching
absorption, escape and track totals at nine printed decimal places
and recorded zero allocations on the tracing thread.

## Shared Cartesian geometry for v0.4.2

`gaia-cartesian` owns the allocation-free Cartesian grid. Aequitas lengths
and dimensionless directions convert to canonical values at Hyperion's
geometry boundary. The bounded face calculation specializes the index
step at compile time. The standalone `next_face` facade uses the common
general face calculation. The prepared geometry retains constant space
and a single copy of its bounds and spacing.

Nine interleaved runs in the preceding harness compared the prepared
tracer in v0.4.0 with the earlier migration trial based on v0.4.0 and the exact Gaia leaf tree
under Rust 1.97.0 on macOS arm64.

| Volume | v0.4.0 packets/s | Gaia migration trial packets/s | Median change |
| --- | ---: | ---: | ---: |
| Homogeneous | 1,316,903 | 1,354,274 | +2.84% |
| Heterogeneous | 802,219 | 806,993 | +0.60% |
| Ballistic | 34,365,247 | 34,067,923 | −0.87% |

Both revisions allocated zero times on the tracing thread and produced
matching absorption, escape and weighted track totals at nine printed
decimal places. A second run with higher system load produced variable
rates, including −0.25% homogeneous, +2.87% heterogeneous and −3.61%
ballistic in its medians. Performance varies by workload and host load.

The v0.4.2 integration borrows the prepared Gaia grid and inlines the
prepared trace entry and packet loop. Two series of nine interleaved
runs measured the combined change against v0.4.1 using the same
prepared-grid harness and fixed seed.

| Volume | First series | Second series |
| --- | ---: | ---: |
| Homogeneous | +4.55% | +2.49% |
| Heterogeneous | +1.36% | +0.86% |
| Ballistic | +33.36% | +35.31% |

The first combined revision slowed the one-voxel ballistic case by
8.95% in a paired run. Both final series preserved the printed tallies,
finished without step-limit tails and recorded zero tracing-thread
allocations. The measured binary increased by 16 bytes. These rates
apply to this harness on macOS arm64.

## Compact flight state in v0.4.3

The flight state uses eight bytes instead of 16. Its sign distinguishes a
deferred vacuum draw from an optical depth. Launch and neighboring materials
use the same inline predicate in the specialized analog and weighted loops.

Fifteen alternating release runs on macOS arm64 with Rust 1.97.0 compared
the prepared tracer against the merged v0.4.2 tree. Each workload traced
200,000 histories per run using the same seed. The last two columns report
the median and full range of the paired throughput differences.

| Volume | v0.4.2 packets/s | v0.4.3 packets/s | Median paired change | Paired range |
| --- | ---: | ---: | ---: | ---: |
| Homogeneous | 1,368,262 | 1,347,486 | −1.13% | −4.55% to +5.06% |
| Heterogeneous | 819,374 | 826,406 | +2.01% | −1.79% to +6.18% |
| Ballistic | 51,939,620 | 52,055,083 | +0.04% | −8.12% to +16.72% |

Both revisions allocated zero times on the tracing thread. Absorption, escape,
and weighted track agreed to all nine printed decimal places, and every trial
completed without step-limit tails. The throughput changes are small relative
to the spread of the paired measurements.

## Cartesian face refraction in v0.4.4

The specialized Cartesian path scales two tangential values and omits the
known zero from their squared norm. It retains the full-vector reduction
order. Fresnel sampling and the Snell scaling rule are shared with
arbitrary-normal refraction.

The existing opt-in prepared-trace benchmark adds a lossless checkerboard
with indices 1.33 and 1.48, an oblique launch, and repeated interface
crossings on x and y. Both revisions used the same four workloads and fixed
seed. The table shows the median of per-pair rate changes from v0.4.3 on
macOS arm64 with Rust 1.97.0.

| Workload | 15 pairs | 11 pairs |
| --- | ---: | ---: |
| Homogeneous | +10.67% | −1.17% |
| Heterogeneous | +3.67% | +7.16% |
| Ballistic | +0.73% | +0.93% |
| Lossless refracting | +8.89% | +6.99% |

Individual pairs varied substantially, so these timings describe this
host and workload. All runs preserved the printed tallies, completed
without step-limit tails, and recorded zero tracing-thread allocations.
Both release test binaries occupied 771,360 bytes.

## Normal incidence in v0.4.5

At normal incidence a single polarization power is sufficient. The tracer
leaves an exactly axial transmitted direction in place, avoiding tangent
storage and reconstruction. Near-axis transmission still uses the
specialized two-component calculation from v0.4.4.

The prepared-trace harness adds an axial launch through the same lossless
checkerboard as the oblique case. Both builds use the same workloads and
seed. The table gives the median per-pair throughput change from v0.4.4
on macOS arm64 with Rust 1.97.0.

| Workload | 11 candidate pairs | 13 final pairs |
| --- | ---: | ---: |
| Homogeneous | −0.10% | −1.32% |
| Heterogeneous | +1.98% | +1.75% |
| Ballistic | +0.10% | +0.18% |
| Oblique refracting | −0.07% | −0.21% |
| Axial refracting | +73.84% | +75.11% |

The axial workload improved in every pair in both series. The second
series had substantial run-to-run variation. All printed tallies matched,
every trial escaped or absorbed its full weight without step-limit tails,
and tracing allocated zero times in both builds.

Two scattering experiments were excluded. Specializing its orthogonal
basis normalization slowed homogeneous and heterogeneous tracing by
2.80% and 2.84%. Moving azimuth evaluation ahead of the basis slowed them
by 5.17% and 4.27%. The measurements use the same fixed-seed prepared tracer.

## Launch validation in v0.4.6

The generic prepared entry point inlines the same validator used by the
one-shot path. The inclusive unit-direction interval replaces the separate
tolerance and finiteness predicates. The change adds no per-packet state.

On macOS arm64 with Rust 1.97.0, each pair compared an identical seeded
workload against v0.4.5. The table reports median per-pair throughput
changes. The prepared candidate used the same production code as the
final build before the package version changed.

| Workload | Prepared candidate, 11 pairs | Prepared final, 11 pairs | One-shot final, 7 pairs |
| --- | ---: | ---: | ---: |
| Homogeneous | +0.41% | −0.59% | +0.01% |
| Heterogeneous | +0.13% | +4.58% | +0.00% |
| Ballistic | +14.92% | +20.24% | +4.06% |
| Oblique refracting | −0.60% | −0.44% | +0.30% |
| Axial refracting | +0.59% | +5.65% | +0.11% |

The final prepared timings showed greater variation. The prepared
candidate's smallest ballistic gain was +9.57% and the one-shot final's
was +1.20%. All printed tallies matched, and tracing allocated zero times
in both builds. Two loop experiments were excluded. The no-roulette
specialization slowed ballistic tracing by 12.79%, and the countdown
budget substitution showed no consistent gain.

## Checked movement in v0.4.7

The tracer inlines checked movement and snaps the selected face before
checking the final coordinates. Launch shares the same finite-position
check. Both revisions store the same packet fields and allocated zero
times on the tracing thread.

On macOS arm64 with Rust 1.97.0, the fixed-seed prepared comparison gave
the following median per-pair throughput changes against v0.4.6.

| Workload | Trial, 9 pairs | Final, 11 pairs |
| --- | ---: | ---: |
| Homogeneous | +0.27% | −0.15% |
| Heterogeneous | +1.46% | +1.61% |
| Ballistic | −1.12% | −0.79% |
| Oblique refracting | +6.85% | +6.37% |
| Axial refracting | +0.99% | +1.03% |

The oblique final medians were 1.41 million packets per second on the
baseline and 1.50 million on the candidate. Absorption, escape, and
weighted track matched at the reported precision in both series.
Ballistic and homogeneous differences were within run-to-run variation.


## Vacuum traversal in v0.4.8

The statically dispatched trace loop shares one typed face-depth calculation.
Vacuum returns zero consumed depth and no collision. Matter compares the
resolved depth against the face depth, with an exact tie assigned to the
face. The flight state still occupies one binary64 scalar. The shared
material check uses finite extinction as the inclusive absorption bound.

Eleven alternating baseline and candidate runs for each entry point used
200,000 histories per workload on macOS arm64 with Rust 1.97.0.
The table reports median within-pair throughput changes from v0.4.7.

| Workload | Prepared | One-shot |
| --- | ---: | ---: |
| Homogeneous | +1.48% | +3.63% |
| Heterogeneous | −1.13% | −0.14% |
| Ballistic | +5.08% | +0.86% |
| Oblique refracting | −0.48% | +0.56% |
| Axial refracting | +9.77% | +9.96% |

All printed absorption, escape and weighted track totals matched. Both
builds allocated zero times on the tracing thread. The ranges of individual
axial refraction changes were +9.21% to +10.30% for prepared traces and
+6.68% to +13.41% for one-shot traces.
