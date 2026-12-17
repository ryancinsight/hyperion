# Checked packet tracing

The checked entry point accepts the same Aequitas quantities, material callback,
observer and RNG as the existing tracer. It separates invalid arguments and
numerical failures from normal transport outcomes. A single integrator serves
both entry points so sampling and tally order follow the same code.

Validate the grid, source packet and estimator before the first material lookup.
Validate the initial material before drawing a random sample. Validate each
subsequent material or dielectric boundary when the ray reaches it. The observer
receives each traversed segment in its incident cell at its initial weight.
An error at a later interface leaves earlier tallies intact. Consumers can
accumulate into a per-packet observer if they need to discard interrupted work.

Use half-open voxel intervals and a single coordinate for each shared face.
`TraceLimits` names the collision budget and the consecutive-face budget.
Either field at zero yields a step-limited history for a valid occupied
launch, with zero samples and tallies. The face count resets after scattering.
For equal face distances, cross x first, then y, then z. Round-off may produce
zero-length segments at an edge or corner as each face is processed in order.

Grid extents must be finite, and each axis may contain at most 2^52 cells so
neighboring coordinates remain distinct. A squared launch direction norm within
eight binary64 epsilons of one accommodates rounding in normalized inputs.
Materials require finite 0 ≤ μa ≤ μt, a scattering cosine in [−1, 1], and a
finite positive index. Weighted estimation requires a finite nonnegative
threshold and a survival probability in (0, 1].

The compatibility entry point preserves its return type for valid histories
and reports contract violations as a panic. Use the checked entry point to
handle errors directly. Existing callers with reviewed inputs keep their
interactions and can adopt recoverable errors without changing their medium
or observer implementations. Acceptance exercises invalid values, exterior
launches, zero budgets, corner crossings, residual optical depth and interfaces.
