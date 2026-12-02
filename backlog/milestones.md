# Milestone ladder ([ADR 0002](../docs/adr/0002-release-scope-1-0.md))
<a id="M-git-consumer"></a>
## M-git-consumer (hyperion 0.4.0) — A project pinned to one Hyperion Git revision turns a Proteus constitutive density into attenuation that matches the NIST reference tables.
- needs: (none). non-goals: material identity, tissue presets, CT/HU calibration, geometry, solvers, dose deposition and GPU dispatch ([ADR 0001](../docs/adr/0001-photon-optical-interaction-boundary.md)); crates.io publication (release authority).
- exit: Resolve a fresh Git consumer pinned to a Hyperion revision and match NIST reference attenuation from a Proteus density: `python scripts/git_consumer.py`
- exit: Compose a Proteus constitutive density with mass attenuation in both formats: `cargo nextest run -p hyperion --locked --all-features -E 'test(=transport_theorems::proteus_constitutive_material_composes_with_transport_for_supported_scalars)'`
- exit: Convert a Proteus mass density and a mass attenuation to a linear attenuation, self-checked: `cargo run --locked --example book_mass_attenuation`
- standing: no open `correctness` item; `board_items_outside_status_set` at 0 in hyperion's conformance row; the conformance installed-state assertions (hooks path, `include.path`, shared target dir) pass for hyperion.

<a id="M-1.0"></a>
## M-1.0 (hyperion 1.0.0) — A project pinned to the 1.0.0 release candidate tag passes the same consumer suite; the surface freezes at beta, the release candidate repeats the exits, 1.0.0 follows (authority-gated).
- needs: M-git-consumer. non-goals: those of M-git-consumer; crates.io publication unless the release item's identity decision authorizes it.
- exit: Resolve a fresh Git consumer pinned to the 1.0.0 release candidate tag and match NIST reference attenuation from a Proteus density: `python scripts/git_consumer.py --rev v1.0.0-rc.1`
- exit: Derive diffuse coefficients and local deposition from one absorption and scattering pair, self-checked: `cargo run --locked --example book_diffusion_deposition`
- standing: no open `correctness` item; `member_lockfile_copies` at 0 in hyperion's conformance row; the SemVer gate and the README, example and book builds pass; no publish dry run while `publish = false`.
