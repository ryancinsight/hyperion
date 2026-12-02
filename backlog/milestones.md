# Milestone ladder ([ADR 0002](../docs/adr/0002-release-scope-1-0.md))
Patch and prerelease checkpoints, prerequisite IDs and shared release gates live in the [checklist](../checklist.md).
<a id="M-git-consumer"></a>
## M-git-consumer (hyperion 0.4.0) — Qualify the law consumer against independent reference values.
- exit: `python3 scripts/git_consumer.py` and `cargo nextest run -p hyperion --locked --all-features -E 'test(=proteus_range_edges::extreme_densities_give_rounded_product_or_typed_overflow)'`
<a id="M-packet-contract"></a>
## M-packet-contract (hyperion-photon-mc 0.3.0) — Validate packet inputs and preserve geometry.
- exit: `cargo nextest run -p hyperion-photon-mc --locked -E 'test(=invalid_grid_is_rejected_before_tracing) | test(=valid_shallow_ray_crosses_the_thin_voxel_first) | test(=vacuum_follows_oblique_ray_and_reflection_retains_incident_voxel)'`
<a id="M-law-1.0"></a>
## M-law-1.0 (hyperion 1.0.0) — Qualify local optical laws, reference data and deposition on the frozen API.
- exit: `cargo nextest run -p hyperion --locked --all-features -E 'test(=effective_underflow_single) | test(=effective_underflow_double) | test(=diffusion_positive_single) | test(=diffusion_positive_double) | test(=transport_theorems::proteus_constitutive_material_composes_with_transport_for_supported_scalars)'` and `cargo run --locked --example book_diffusion_deposition`
<a id="M-packet-1.0"></a>
## M-packet-1.0 (hyperion-photon-mc 1.0.0) — Qualify spatial transport against analytical and downstream outputs.
- exit: `cargo nextest run -p hyperion-photon-mc --locked -E 'test(=layered_analog_and_weighted_match_beer_lambert) | test(=roulette_preserves_ensemble_absorption_and_escape)'` and both [downstream consumer runs](../checklist.md#packet-consumers).
