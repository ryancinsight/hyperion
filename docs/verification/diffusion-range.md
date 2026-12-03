# Native diffusion range repair (0.1.1)

Baseline: `4a888e176199065c7f72731742d4b51af6e94a78`.
The public canonical state remains nonnegative finite absorption/reduced
scattering with a finite positive transport sum. D has length dimension;
effective attenuation has reciprocal-length dimension. There is no API,
provider-cohort, publication policy, error-policy or domain-tolerance change.

## Demonstrated failures and preserved policy

For pure absorption s=2^127 (binary32) or 2^1023 (binary64), tripling transport
produces infinity. The old reciprocal then returns Ok(D=0), violating the
positive-only OpticalDiffusionCoefficient constructor. Exact 1/(3s) rounds to
positive subnormal bits 00155555 or 0002aaaaaaaaaaab; those independent reference
bits and both original failing tests remain unchanged.

For pure absorption a=2^-80 or 2^-600, the old 3*a*a radicand underflows to 0.
The true sqrt(3)*a is positive and normal, with independently rounded bits
17ddb3d7 or 1a7bb67ae8584caa. The derived zero makes penetration_depth return
None and predicts full planar transmission at the finite expected attenuation
length, instead of approximately exp(-1). Both original failures remain.

Zero absorption is still valid (including its signed zero), with zero effective
attenuation and None penetration depth. Both-zero transport is degenerate.
Invalid/nonfinite inputs and genuine reciprocal overflow keep typed errors.
The documented nonfinite-radicand rejection is deliberately retained: it was
one of the four original controls, not a third audit finding. No recovery is
claimed for that separate policy. Nonnegative sums/products have no cancellation
in this subsystem; the existing anisotropy endpoint tests remain unchanged.

## Arithmetic argument

For D, retain 1/(3s) when 3s is finite. Taking 1/s first in this range would
prematurely overflow near the lower admitted inputs. If 3s overflows, s is large;
1/s is a positive subnormal, and (1/s)/3 stays far above half the least subnormal
in the provider's binary32/64 formats. Thus the recovered finite D is positive,
without weakening its wrapper. Both operations run in T; no rounded 1/3
coefficient, widened scalar or clamp is introduced.

Effective attenuation first executes the existing native radicand and rejects
nonfinite values exactly as before. Only a positive absorption and a subnormal
or zero finite radicand enter the recovery path. The normal threshold is the
exact encoding ONE bitwise-XOR HALF: adjacent odd/even IEEE exponent fields
isolate exponent bit 1. HALF is computed exactly as ONE/(ONE+ONE). This removes
the ordinary-path constant scaling call without changing the threshold. The
[full scalar and policy proof](diffusion-threshold.md) covers all supported
scalar implementations and every boundary neighbor, independently of sampling.

Write a=A*2^ea and t=B*2^et using provider-native binary exponent/scale methods.
The normalized A,B are exact in [1,2), even for subnormal source inputs.
Evaluate 3*A*B in [3,12). For odd ea+et, multiply that product by 2 and use the
floor half exponent, so all root intermediates remain in [3,24). One native
square root and final binary scaling restore the result. The final scaling
alone can round to a subnormal; intermediate product underflow is avoided.
Since t>=a>=the least positive scalar, sqrt(3at)>=sqrt(3) times that scalar;
its rounded result remains positive. Legitimate zero absorption never enters
this branch. Positive sums have no cancellation, and standard relative-error
bounds cover their rounding plus the bounded products/root. Rounding the
sum and the tripling ahead of the final reciprocal bounds the distance of D from
the correctly rounded reference at two steps: the two roundings are coupled
through the binade of the tripled sum, where independent bounds would allow
three. Rounding the radicand's sum, tripling and product ahead of the root,
which halves their relative error, bounds effective attenuation at two, and
the corpus attains it: rows lie two steps from the reference above and below in
binary32 and above in binary64. No binary64 row two steps below is known. The
roundings are to nearest, ties to even, and the square root is correctly
rounded (IEEE 754 defaults, recalled; the five witness rows reproduce under
exactly that emulation). The derivation
is the documentation of `Quantity` in
`tests/diffusion_range_boundaries/main.rs`. Its displacement test moves every
computed value of each quantity by one step more than the corpus leaves under
the bound, in both directions, and requires exactly the rows at the extreme to
be rejected, so it pins the comparator to the bound; only those rows cross it.
Four rows of D lie two steps from the reference, one above and one below in
each format, and five rows of effective attenuation do, so a bound loosened by
one step fails a test, while a corpus row that attains a bound in a direction
without a recorded witness fails it until recorded. The corpus has zero
error-policy or zero-value mismatches. This is bounded verification, not an
exhaustive correct-rounding claim.

## Verification

The original four failures/four controls are retained byte for byte. They first
reproduce against the unchanged baseline. Two added tests cover the committed
native neighborhood cases and the actual recovered penetration/planar-fluence
consumer, each instantiated for f32, f64, F32 and F64. The fixture includes
least subnormals, normal/subnormal radicand transitions, tripled-denominator
overflow, reciprocal-overflow midpoints, separated coefficient scales, signed
zero and the documented overflow errors.

Another 330 previously unsampled threshold-neighbor cases and two four-scalar
encoding/policy tests cover the constant-construction change.

Run python3 scripts/verify_diffusion_range.py to check every fixture reference
with exact Fraction arithmetic, integer nearest-even division and square-root
midpoint comparison. An expanded external corpus covers 4,421 input pairs per
O2/O3/default/no-default mode. All four API outputs agree bit for bit; D differs
from exact-input rounding by at most two ULP, effective attenuation by at most
one ULP on that corpus, with zero policy
mismatches. The one-ULP bound belongs to that corpus alone: the five committed
witness rows of effective attenuation above each lie two ULP from the
reference. The package's whole nextest suite passes in debug,
release and no-default modes (author runs, nextest on rustc 1.97.0); all 24
original tests and their assertions remain unchanged.
Format, strict Clippy/Rustdoc, doctests in both modes, all three examples and
an explicit Rust 1.95 all-target/all-feature check pass.

## Cost, resources and release boundary

Representative baseline/candidate timing evidence covers ordinary, weak,
recovered-small, large and mixed input streams; constructor, each repaired
accessor, effective attenuation plus penetration, and a construct/derive
workflow, in direct/opaque-indirect/1024-input streaming contexts. Complete
Results are blackboxed; setup and validation are outside timing. Native
O2/O3 and unchanged overflow checks are used. Across 4,200 sampled regions, heap requests/bytes are zero. State sizes remain
8/16 bytes and Result sizes 16/32 bytes for binary32/64. Ordinary/weak deltas
span -0.254 to +1.767 ns/call. Mixed construct/derive populations differ by
caller context. Direct and opaque-indirect calls cycle over 16 inputs: 14 ordinary,
1 small and 1 large (87.5%, 6.25%, 6.25%). Each 1024-input streaming pass contains
1002 ordinary, 11 small and 11 large (97.8515625%, 1.07421875%, 1.07421875%). The
streaming population alone approximates 98%/1%/1%; the combined timing range
cannot be interpreted as an estimate for that population.

The original author medians across native scalars and O2/O3 are:

| Context | Baseline ns/call | Repaired ns/call | Paired delta ns/call |
| --- | --- | --- | --- |
| Direct, 16 inputs |3.303–3.558|5.075–5.500|+1.638–2.109|
| Opaque-indirect, 16 inputs |2.879–3.554|5.085–5.302|+1.630–2.206|
| Streaming, 1024 inputs |3.742–4.402|4.653–4.777|+0.374–0.912|

Ranges collect per-scalar/profile medians; paired deltas are calculated before
aggregation. The heavier recovery weighting in the 16-input populations must be
retained when judging their absolute costs. Recovered workflows reach 9.265 ns/call.
Wrong baseline recovered results are not throughput targets. Peak stack/RSS,
no_std timing, other platforms and solver-level effects remain unmeasured.
These are author measurements, not performance/resource acceptance or a
universal cost bound.

### Integrated constant-construction comparison

A fresh paired run compares the integrated threshold with the prior correct
scaling implementation, using the same 4200 timing regions and exact 16/1024
populations. Complete Results, native O2/O3, overflow checks and setup exclusions
remain unchanged. These medians concern the complete construct/derive workflow:

| Context | Prior correct ns/call | Integrated ns/call | Paired delta ns/call |
| --- | --- | --- | --- |
| Direct, 16 inputs |5.038–5.284|4.219–4.946|-1.005 to -0.092|
| Opaque-indirect, 16 inputs |5.141–5.274|4.302–4.915|-0.843 to -0.359|
| Streaming, 1024 inputs |4.661–4.771|3.733–4.574|-0.940 to -0.198|

Affected ordinary/weak attenuation, attenuation-plus-penetration and full
workflow medians improve by 0.260–1.501 ns/call. Across all APIs, ordinary/weak
deltas span -1.501 to +0.245 ns/call; the positive endpoint is the unchanged D
accessor. The largest positive delta across all regimes is +0.376 ns/call on an
all-large workflow, where radicand rejection precedes threshold evaluation.
These observations support removing the call, not a universal no-regression
bound or independent performance/resource acceptance.

Generated ARM64 O2/O3 code removes the constant scalbn call from all affected
monomorphs. Local accessor frames shrink 64 to 32 bytes for binary32 and 80 to
48 for binary64; full-workflow frames shrink 144 to 96 and 208 to 192 bytes.
Cold recovery remains. All measured heap requests/bytes remain zero, and public
state/Result sizes stay unchanged. Local CFI frames exclude total peak stack,
foreign callees and RSS; those remain unmeasured. Other platforms and solver
workloads still require their own assessment.

Only Hyperion's own patch version advances. External Cargo.lock records and
Git provider identities are unchanged. The active dependency PR is not resumed.
The Git-first publish=false decision stays, and the registry name is not a
publication target. No merge, release/tag, registry authentication, publication
or service deployment is authorized by this draft. Proteus's reviewed head and
all protected release/authentication/service holds remain unchanged.

## Repeated queries on a validated pair

The Git-source v0.1.2 constructor checks that the native transport sum
is finite and positive. The private coefficient pair remains two
scalars. Each query recomputes the same sum in the same precision
without repeating the constructor's checks. The nonnegative reduced
coefficient is at most the rounded sum, so their quotient lies in
[0, 1]. The reciprocal, diffusion and effective-attenuation methods
retain their derived-result checks.

The Proteus test uses the real constant constitutive law for positive
densities, including subnormal, minimum normal and largest finite
inputs. It checks ties at the lower boundary, exact subnormal products,
and typed overflow against the binary encodings. Zero density uses the
Proteus density type directly. The checked thermophysical property
bundle requires positive density. Native rounding to zero is a valid
mass-attenuation outcome. The least subnormal absorption also feeds
effective attenuation and planar fluence with the same dimensional types.

The exact fixtures and the NIST assertions passed against the
`hyperion-transport` 0.3.0 registry archive on Rust 1.95, in a fresh
consumer with one Aequitas 0.5.0 identity. The immutable-pair
optimization belongs to the Git-source v0.1.2 patch.

Compare the v0.1.1 and v0.1.2 builds with the same harness. For v0.1.1,
copy the harness in `tests/contracts/layout_and_allocation.rs` into an
isolated checkout. Run the release binaries in alternating order.

```sh
cargo +1.97.0 test --locked --release --test contracts -- \
  --ignored --exact layout_and_allocation::validated_diffusion_query_resources --nocapture
```

Each measurement uses 2,000,000 groups of transport coefficient,
transport albedo and diffusion coefficient queries on four prevalidated
pairs. The table gives medians from 15 interleaved comparisons,
in nanoseconds per group on macOS arm64 using Rust 1.97.0.

| Scalar | v0.1.1 | v0.1.2 | Time change |
| --- | ---: | ---: | ---: |
| f32 | 1.711 | 0.911 | −46.76% |
| f64 | 1.684 | 0.905 | −46.26% |
| Eunomia F32 | 1.702 | 0.903 | −46.94% |
| Eunomia F64 | 1.685 | 0.908 | −46.11% |

Both builds produced matching checksums and zero measuring-thread
allocations. These measurements cover the prepared ordinary query
path. The existing cross-platform and exceptional-range resource
checklist remains open.
