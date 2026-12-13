# Genesis Game Studio — implementation program

**Program issue:** [#49](https://github.com/A-TownChain-Okosystems/genesis-engine/issues/49)  
**Program status:** G0 — inventory in progress  
**Change type:** documentation-only; no runtime behavior changed  
**Audit date:** 2026-12-13

## 1. Objective

Deliver a native game-creation workflow on top of the existing Genesis Engine workspace. The intended scope includes 2D/3D projects, scene authoring, gameplay, assets, simulation, AI-assisted development, multiplayer, testing, packaging and platform deployment.

This document is an integration plan. It does not claim that all listed capabilities are implemented or production-ready.

## 2. SSOT and ownership

| Domain | Canonical owner | Boundary |
|---|---|---|
| Engine runtime, ECS integration, renderer integration, editor contracts, build tooling | `genesis-engine` | Runtime-SSOT |
| Franchise production orchestration | `genesis-franchise-factory` | Production-SSOT |
| AI inference and agent capabilities | `aurora-ai` | Optional provider; validated proposals only |
| Consensus / on-chain execution | A-TownChain / ATC-VM | Separate protocol boundary |

The embedded `franchise_factory/` tree must not become a second production source of truth. Integration must use the approved adapter boundary and preserve GFF Production-SSOT ownership. See [PR #48](https://github.com/A-TownChain-Okosystems/genesis-engine/pull/48).

No duplicate ECS, renderer, physics, asset registry, animation, world, runtime or editor implementation may be introduced. New modules require a demonstrated ownership gap.

## 3. Existing work to reconcile

This program coordinates rather than replaces the following open work:

- [#35 — Native Game Art & 3D Production Pipeline](https://github.com/A-TownChain-Okosystems/genesis-engine/issues/35)
- [#37 — Native World Design System](https://github.com/A-TownChain-Okosystems/genesis-engine/issues/37)
- [#40 — ATGAF deterministic asset format](https://github.com/A-TownChain-Okosystems/genesis-engine/issues/40)
- [#42 — Central graphics settings](https://github.com/A-TownChain-Okosystems/genesis-engine/issues/42)
- [#43 — Runtime Architecture, Profiles and Platform HAL](https://github.com/A-TownChain-Okosystems/genesis-engine/issues/43)
- [PR #48 — Engine/GFF ownership boundary](https://github.com/A-TownChain-Okosystems/genesis-engine/pull/48)

Before implementation, overlap and dependency relationships must be reconciled in the issue tracker. This program does not silently supersede the component issues.

## 4. Initial source inventory (partial)

The following source files were fetched from `main` on 2026-12-13. The values below are Git blob SHAs returned by GitHub, not the repository commit SHA.

| Path | Blob SHA | Observed responsibility | Initial classification |
|---|---|---|---|
| `Cargo.toml` | `5befdfbbfedf7756cdc44ca57df9d20b7e3085cc` | Workspace with 19 Rust members | Source present; workspace tests not run in this audit |
| `modules/atc-genesis-runtime/src/lib.rs` | `9ffa6dc6f46b1db61a7cc272b291be1163587d10` | `GenesisRuntime`, world/ECS, physics, renderer, audio, input, gameplay, animation and replication integration | Partial runtime integration observed; end-to-end game loop not proven |
| `modules/atc-genesis-renderer/src/lib.rs` | `484e01007f26364ad80067f255e611e31b42be94` | Camera, render graph, draw commands, deterministic sorting, culling, NullRenderer | Render abstraction observed; production GPU rendering not proven |
| `modules/atc-genesis-ecs/src/lib.rs` | `e5227050fb472819fd670e4eb44a333d07a3479f` | Typed component tables, resources, lifecycle hooks, system access/scheduling | ECS foundation observed; full game-authoring workflow not proven |
| `modules/atc-genesis-assets/src/lib.rs` | `8c10432c2e937e4519dc39a1abdd6cb8642889a5` | Asset records and in-memory asset store | Basic asset abstraction observed; production pipeline not proven |
| `modules/atc-genesis-world/src/lib.rs` | Source fetched; blob SHA to be recorded in the complete inventory | Chunk records, distance-based streaming, asset-backed load planning and lifecycle | World streaming foundation observed; terrain/biome authoring not proven |

### Confirmed architectural gaps from the repository's existing audit record

The existing `docs/ENGINEERING_AUDIT_FINDINGS.md` records the following as open or in progress:

- GEN-004: canonical core lifecycle contract — IN_PROGRESS.
- GEN-006: transform numerical validation — OPEN.
- GEN-007: complete asset pipeline — OPEN.
- GEN-008: production physics backend — OPEN.
- GEN-009: production renderer — OPEN.
- GEN-010: deterministic tick/lifecycle — OPEN.
- GEN-011: cross-subsystem determinism — OPEN.
- GEN-012: validated AI command boundary — OPEN.
- GEN-013: multiplayer replication/rollback completeness — OPEN.
- GEN-014: production editor — OPEN.
- GEN-015: stable SDK/plugin boundary — OPEN.
- GEN-016: reproducible build and packaging — OPEN.
- GEN-017: engine-specific conformance CI — OPEN.

These are statuses in the existing audit document, last dated 2026-09-16. They are not asserted as freshly re-verified in this documentation change.

## 5. Critical runtime observations

The fetched runtime source shows that `GenesisRuntime::step(dt)` currently calls physics, animation, gameplay, renderer begin/end, audio update and increments the network tick/frame. The observed implementation does not itself demonstrate a complete project lifecycle, asset loading, scene authoring, GPU submission, fixed-timestep accumulator, deterministic replay, or packaged game launch.

The fetched renderer source exposes `NullRenderer`, a render graph and camera visibility helpers. These are useful abstractions, but they are not evidence of a production graphics backend or a visible rendered frame.

Therefore, the first vertical slice must prove an actual asset-to-rendered-frame path rather than treating module presence or a green generic Rust workflow as completion.

## 6. Execution gates

### G0 — complete exact-SHA inventory (current gate)

- Record the exact base commit SHA and current PR heads.
- Inventory all 19 workspace members, public symbols, dependencies, tests, workflows and platform targets.
- Map each capability to path, symbol, owner, evidence and residual gap.
- Reconcile issues #35, #37, #40, #42, #43 and PR #48.
- Record actual commands, exit codes, workflow/job URLs and artifact hashes.
- No runtime code changes until the ownership and duplicate audit is complete.

### G1 — minimal project and scene contracts

Define and test the project manifest, scene/entity lifecycle, asset references, runtime profiles, fixed simulation tick and renderer submission contracts using existing modules.

### G2 — first runnable native vertical slice

A minimal project must be created/loaded, load a versioned asset, instantiate a scene, advance simulation, submit geometry to a verified rendering backend, and produce a runnable artifact on one verified target. Add deterministic headless regression coverage.

### G3 — native Studio workflow

Build the project browser, scene hierarchy, inspector, asset browser, viewport, save/load, undo/redo, diagnostics and Play-In-Editor as consumers of canonical engine contracts.

### G4 — advanced capabilities

Add terrain/world authoring, animation, physics, audio, scripting, Aurora-AI assistance and multiplayer through separate, independently tested integrations.

### G5 — release and platform expansion

Add reproducible packaging, artifact manifests, SBOM, security validation and target-specific evidence. Windows/Linux are initial targets; GlobusOS and Web remain NOT_RUN/BLOCKED until verified.

## 7. AI, scripting and security constraints

- Aurora-AI output is untrusted proposal data, not direct runtime authority.
- All AI-generated commands pass schema, policy, authorization and deterministic simulation validation.
- Native Rust gameplay remains supported without requiring an external AI service.
- Any future sandboxed scripting runtime requires a threat model, capability allowlist, memory/instruction limits and deterministic behavior contract.
- No ambient filesystem, network, process or chain authority is granted to scripts or agents.

## 8. Capability status vocabulary

Use the repository's evidence discipline: `IMPLEMENTED`, `TESTED`, `CI_VERIFIED`, `E2E_VERIFIED`, `VERIFIED`, `RESIDUAL`, `BLOCKED`, `EXCLUDED` and `NOT_RUN`.

A module or type existing in source does not establish a working feature. Generic CI success does not establish end-to-end game functionality. Every closure must cite exact source SHA, tests, workflow/job evidence and relevant artifact hashes.

## 9. Current decision

**G0 remains OPEN.** This change adds the coordinating program and records a partial source inventory only. It does not modify runtime code, close engineering findings, claim a working editor, or claim production-ready rendering, physics, multiplayer or export.


## 10. G0 live audit addendum — 2026-12-13

### Exact repository and PR state

- Current `main` HEAD: `3c2be8c11c00bf5b6a1a4de87760004e9c5d35ef`.
- PR #50 head: `3ee510e41476f85c36e71fc74e500f0b0fc1b2b9`.
- PR #50 base SHA equals the current `main` HEAD at audit time.
- PR #50 is OPEN / DRAFT; GitHub reports mergeable=true; one documentation file changed.
- PR #50 check-runs: 12 total; 11 completed with success; `Dependency security gate` was still IN_PROGRESS at the time of this check. This is not a final CI verdict.

### Workspace and non-member reconciliation

Root `Cargo.toml` blob SHA: `5befdfbbfedf7756cdc44ca57df9d20b7e3085cc`. It declares 19 Cargo workspace members:

1. `atc-genesis-animation`
2. `atc-genesis-assets`
3. `atc-genesis-audio`
4. `atc-genesis-ecs`
5. `atc-genesis-physics`
6. `atc-genesis-platform`
7. `atc-genesis-renderer`
8. `atc-genesis-ui`
9. `atc-genesis-sdk`
10. `atc-genesis-ai`
11. `atc-genesis-network`
12. `atc-genesis-build`
13. `atc-genesis-tools`
14. `atc-genesis-cli`
15. `atc-genesis-editor`
16. `atc-genesis-input`
17. `atc-genesis-world`
18. `atc-genesis-gameplay`
19. `atc-genesis-runtime`

The recursive Git tree also contains directories outside the Cargo workspace: `modules/atc-genesis-engine`, `modules/atc-genesis-creatures`, `modules/atc-genesis-docs`, `modules/atc-genesis-samples` and `modules/atc-genesis-templates`. These must not be silently counted as Cargo packages.

**P0 ownership finding:** `modules/atc-genesis-engine` contains a separate Python engine tree (`engine/main.py`, `engine/core/ecs.py`, `engine/render/renderer2d.py`) alongside `.atc` files and documentation. Its own `STATUS.md` says `Aktiv` (dated 2026-08-05). This overlaps conceptually with the Rust workspace runtime/ECS/renderer. G0 must determine whether this is an intentionally retained legacy/reference implementation, a migration source, or an active competing implementation. Do not extend it and do not delete/archive it until ownership is explicitly resolved.

### Additional source-level observations

- `modules/atc-genesis-editor/src/lib.rs` contains a serializable `SceneDocument`, node CRUD, selection, undo and ECS application. It has no declared dependencies on renderer, runtime, asset, UI or build modules in its current `Cargo.toml`. This is a scene-document foundation, not yet a full visual editor/viewport.
- `modules/atc-genesis-renderer/src/backend.rs` exposes backend enum variants Vulkan/Metal/DirectX12/OpenGL/WebGPU, but the inspected implementations are `NullBackend` and `CommandBufferBackend`. No GPU API implementation was evidenced in this source inspection. `CommandBufferBackend::capabilities()` reports backend `Null` while setting `compute: true`; this capability contract needs review before consumers rely on it.
- `modules/atc-genesis-physics/src/lib.rs` implements a custom fixed-step point-body/AABB simulation and world-chunk collider bridge. It is a useful native foundation, but the inspected implementation does not establish a production rigid-body solver with broad/narrow phase, manifolds, joints, CCD or full ECS synchronization.
- `modules/atc-genesis-assets/src/lib.rs` contains an asset pipeline abstraction, content hash, dependency ordering and mesh validation. This is more than an in-memory registry, but a production importer/compiler/cache/streaming/hot-reload path and persistent content store are not yet proven.
- `modules/atc-genesis-build/src/lib.rs` contains package manifest validation, file collection and a 64-bit FNV-1a checksum. This is not by itself a reproducible executable build/package pipeline; FNV-1a must not be represented as a cryptographic artifact-integrity hash.
- `modules/atc-genesis-runtime/src/lib.rs` integrates multiple subsystems, but the first vertical slice still requires a real renderer, project/scene loading, asset resolution and runnable artifact evidence.
- `modules/atc-genesis-templates/templates/minimal-2d/project.genesis.yaml` exists outside the workspace; template-to-CLI/runtime integration must be tested rather than assumed.

### Updated G0 decision

G0 remains OPEN. The immediate P0 sequence is:

1. Resolve the Python `atc-genesis-engine` versus Rust workspace ownership and migration boundary.
2. Run `cargo metadata --no-deps`, `cargo fmt --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` against the exact current main/PR head and preserve run URLs/results.
3. Inspect all 19 workspace member manifests, dependency graph, public symbols and tests; classify each of the five non-member directories.
4. Correct renderer backend capability semantics and establish whether any concrete GPU backend exists before planning rendering integration.
5. Define project manifest/template → CLI → editor SceneDocument → runtime → asset → render path.
6. Only then authorize the smallest code change for the first runnable game vertical slice.

No runtime code is changed by this audit addendum.
