# Milestone ladder ([ADR 0002](../docs/adr/0002-release-scope-1-0.md))

<a id="M-git-consumer"></a>
## M-git-consumer (hyperion 1.0.0) — A project pinned to one Hyperion Git revision turns a Proteus constitutive density, extreme densities included, into attenuation that matches the NIST reference tables.
- needs: (none). non-goals: in the root crate, material identity, tissue presets, CT/HU calibration, geometry, solvers, dose deposition, GPU dispatch, Maxwell and radiative-transfer solvers ([ADR 0001](../docs/adr/0001-photon-optical-interaction-boundary.md)); release candidate tagging and crates.io publication (release authority).
- exit: Resolve a fresh Git consumer pinned to a Hyperion revision and match NIST reference attenuation from a Proteus density: `python scripts/git_consumer.py`
- exit: Convert extreme Proteus densities and mass attenuations to an exactly rounded linear attenuation or a typed overflow in every supported format: `cargo nextest run -p hyperion --locked --all-features -E 'test(=proteus_range_edges::extreme_densities_give_rounded_product_or_typed_overflow)'`
- exit: Recover effective attenuation lost to radicand underflow in both formats: `cargo nextest run -p hyperion --locked --all-features -E 'test(=effective_underflow_single) | test(=effective_underflow_double)'`
- exit: Keep the diffusion coefficient positive when tripling the transport coefficient overflows, in both formats: `cargo nextest run -p hyperion --locked --all-features -E 'test(=diffusion_positive_single) | test(=diffusion_positive_double)'`
- exit: Compose a Proteus constitutive density with mass attenuation in both formats: `cargo nextest run -p hyperion --locked --all-features -E 'test(=transport_theorems::proteus_constitutive_material_composes_with_transport_for_supported_scalars)'`
- exit: Convert a Proteus mass density and a mass attenuation to a linear attenuation, self-checked: `cargo run --locked --example book_mass_attenuation`
- standing: no open `correctness` item; `board_items_outside_status_set` at 0 in hyperion's conformance row; the conformance installed-state assertions (hooks path, `include.path`, shared target dir) pass for hyperion.
- standing: the SemVer gate, the publish dry run and the README, example and book builds pass; the Lockfile integrity job passes and every provider requirement admits the fetched provider release.
