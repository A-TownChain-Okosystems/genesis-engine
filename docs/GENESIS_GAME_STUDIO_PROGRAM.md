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


## 10. G0 live audit addendum — 2026-12-13 (intermediate snapshot; superseded by sections 11–12)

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


## 11. G0 exact-SHA reconciliation — 2026-12-13 (follow-up)

### Corrected PR and CI evidence

The earlier section 10 captured an intermediate state and is superseded by this reconciliation:

- PR #50 HEAD at the time of this follow-up: `2dd35bb498e06bffd627b0e47b2b297ea0316777`.
- PR base SHA / observed main HEAD: `3c2be8c11c00bf5b6a1a4de87760004e9c5d35ef`.
- PR state: OPEN / DRAFT; GitHub reports mergeable=true; one documentation file changed.
- The 12 check-runs for the current HEAD completed successfully (12/12, conclusion=success).
- Classification: CI_VERIFIED for this documentation commit only. This does not establish runtime, GPU, editor, game-launch or E2E capability.

### Python implementation — source evidence

The recursive main tree contains these implementation files outside the Rust Cargo workspace:

| Path | Blob SHA | Size | Evidence |
|---|---|---:|---|
| `modules/atc-genesis-engine/engine/core/ecs.py` | `64e833fcd29713bd9e1705bc6dc8bf34b904eba7` | 2,984 B | Entity/component stores, query, systems, Position/Velocity/Sprite and MovementSystem |
| `modules/atc-genesis-engine/engine/render/renderer2d.py` | `f23f46d26d26bb410efc6c13a7282d708b9052e5` | 1,721 B | pygame rectangle renderer plus headless draw-list path |
| `modules/atc-genesis-engine/engine/main.py` | `bf4a917c9c7008fa965a5629e35629dd6a7e5be5` | 1,638 B | Demo world, 60-frame loop, headless output |
| `modules/atc-genesis-engine/engine/tests/test_ecs.py` | `99cf379b5f6e8df325d3d9b42db379afe2657e32` | 1,942 B | Four direct ECS tests |
| `modules/atc-genesis-engine/engine/MILESTONE_1.md` | `d71f052e6b1a676f6a25e7d67102a03c5b14479d` | 1,749 B | Reports four tests and headless demo as passing on 2026-07-07 |

The Python source is real implementation, not vision-only. The milestone document reports successful execution, but this audit did not rerun Python or verify a display-backed pygame session. Treat the four tests and headless run as REPORTED evidence until independently executed at the recorded source SHAs.

### Rust workspace manifest inventory

Root workspace manifest SHA remains `5befdfbbfedf7756cdc44ca57df9d20b7e3085cc`. All 19 member manifests were fetched from main:

| Cargo package | Manifest blob SHA |
|---|---|
| atc-genesis-ai | `9686948fb88c6c2aa88d867dfa2f536eb162000f` |
| atc-genesis-animation | `85b65082200d51df6271656068ae455b43ae114c` |
| atc-genesis-assets | `8ff9f9354f2fb5b2193736176e8f26d3e56673f0` |
| atc-genesis-audio | `c5446e0c490b6009437793707d03acdb886c5cb5` |
| atc-genesis-build | `ae975e8b8ea631959d86a9e11b447410dd344864` |
| atc-genesis-cli | `ce896b2ddd1ef390604bf2ce21dda40d10f5ce25` |
| atc-genesis-ecs | `8148a56d148dd6296782e7ecc0adc9aca4f623fe` |
| atc-genesis-editor | `8fe89d1ca1ec6d9135bd45ce07f5c34e191d5c58` |
| atc-genesis-gameplay | `fd7607276fdc722d7338d3210a084324f007caaf` |
| atc-genesis-input | `58e95a2fe0e4370ee3947221f1dbac8d2609feed` |
| atc-genesis-network | `a797f0a156bb50ef5d1d3e6ab07b455bb81ffb0d` |
| atc-genesis-physics | `869f9eb0156f94e2adf6b8981bf1f028eff94e41` |
| atc-genesis-platform | `77d3ae024e369e68d82329016f7396a1c97999bc` |
| atc-genesis-renderer | `0871c4748978db5838a9c455ff3fe94f723516d5` |
| atc-genesis-runtime | `629b088979e7b45f92fcd9b243a5a9109e2152d4` |
| atc-genesis-sdk | `0f2285b42f7c8703d9fb4446a5a75b8ec28130d9` |
| atc-genesis-tools | `cf6d982a5e5e536218689a1e1008a388902c596e` |
| atc-genesis-ui | `331db4f0e7857e3f4908b15b7f7f9e5f6dc31b3e` |
| atc-genesis-world | `5282a497f5821cc38cf923735ea70dc0692ffcb8` |

Manifest review shows a layered path: platform is dependency-free; ECS depends on platform and world; renderer depends on platform, ECS and animation; editor depends on platform and ECS; runtime composes ECS, physics, platform, renderer, world, gameplay, input, audio, network and animation. This is a manifest-level dependency observation, not proof that the vertical slice works.

### Test inventory and limitations

The recursive source tree exposes one Rust integration-test file, `modules/atc-genesis-runtime/tests/lifecycle.rs` (blob SHA `f571dcbf088d59d7cccf9a1edacaa14fa3f87020`), containing two fixed-timestep tests: default 60 Hz tick and bounded frame-spike behavior. This count excludes inline `#[cfg(test)]` modules embedded in Rust source files; those require source-level enumeration and execution.

No Cargo command was executed in this GitHub-only audit. `cargo metadata`, `cargo fmt --check`, `cargo test --workspace` and strict Clippy remain NOT_RUN here. The successful PR checks are documentation-commit CI, not a substitute for these explicitly recorded commands unless their workflow logs demonstrate that exact coverage.

### G0.1 ownership decision — BLOCKED pending authority

The evidence establishes two implementations, but does not authorize an ownership transfer:

- Python: active-labelled, standalone minimal ECS + pygame renderer + demo loop.
- Rust: 19-member Cargo workspace with ECS, renderer, runtime and related subsystems.

Recommended resolution for approval: retain Python unchanged as a historical/reference milestone, designate the Rust workspace as the sole forward runtime implementation, and prohibit new Python engine features after an approved migration/retention record is merged. This is a recommendation, not an adopted governance decision. No deletion, archival, migration or ownership change is performed by this commit.

### Remaining G0 work

1. Obtain explicit owner approval for the Python/Rust boundary.
2. Enumerate inline Rust tests and public API symbols for all 19 crates.
3. Execute the full Rust baseline on a runner and attach run URLs, exit codes and artifact identities.
4. Execute the Python four-test suite and headless demo at the exact recorded blobs; separately verify display-backed rendering where a display runner exists.
5. Inspect renderer capability consumers and test the semantic contract before changing capability values.
6. Keep runtime implementation changes blocked until G0 ownership and baseline gates close.


## 12. G0.1 CI completion — 2026-12-13

### Exact-SHA evidence

- Audited commit: `dd058e0e0c06c4266ae98f6a8c02407af45e986c`.
- GitHub check-runs endpoint returned 12 check-runs for this exact `head_sha`.
- Result: **12/12 completed with conclusion `success`**.
- Check names: CodeQL; analyze; Rust quality gates; Dependency review; Dependency security gate; cargo; determinism; dependency-review; audit (two check-runs); Analyze (python); cargo (second check-run).
- Associated workflow runs: Dependency Review, Determinism Gate, Repository Governance (ATC-STD-201/202/203), SDK Build and Test, CodeQL and Enterprise CI — all completed with conclusion `success`.
- PR #50 remains OPEN / DRAFT; GitHub reports mergeable=true. Head remains `dd058e0e0c06c4266ae98f6a8c02407af45e986c`; base SHA remains `3c2be8c11c00bf5b6a1a4de87760004e9c5d35ef` at this check.

### Classification and limits

- `CI_VERIFIED`: documentation commit `dd058e0e0c06c4266ae98f6a8c02407af45e986c` only.
- This result supersedes the earlier pending/in-progress CI snapshot recorded before completion.
- Green CI does not prove a runnable game, GPU backend, complete editor, Python test execution, or E2E behavior.
- The 19-member Rust workspace source audit and the Python implementation/test rerun remain separate G0 tasks. No ownership decision or runtime modification is implied by this CI result.


## 13. G0.2 source-level audit — 2026-12-13

### Audit anchor and method

- Source audit anchor: PR branch HEAD `4ebd4a8c5affee6ab9b2411d15cfcd7dc40f6d30`.
- Root workspace manifest: `Cargo.toml`, blob SHA `5befdfbbfedf7756cdc44ca57df9d20b7e3085cc`.
- Recursive Git tree: 276 entries; not truncated.
- All 19 workspace member manifests were fetched and reviewed. Rust source files were reviewed for exported API surfaces and `#[test]` annotations.
- Counts below are source annotations, not executed test results.

### Workspace member dependency and test inventory

| Cargo member | Direct internal dependencies | `#[test]` annotations |
|---|---|---:|
| atc-genesis-ai | — | 4 |
| atc-genesis-animation | — | 2 |
| atc-genesis-assets | platform | 10 |
| atc-genesis-audio | platform | 2 |
| atc-genesis-build | — | 2 |
| atc-genesis-cli | — | 0 |
| atc-genesis-ecs | platform, world | 10 |
| atc-genesis-editor | platform, ecs | 2 |
| atc-genesis-gameplay | ecs, input, platform | 9 |
| atc-genesis-input | — | 0 |
| atc-genesis-network | — | 18 |
| atc-genesis-physics | platform, ecs, world | 8 |
| atc-genesis-platform | — | 0 |
| atc-genesis-renderer | platform, ecs, animation | 9 |
| atc-genesis-runtime | ecs, physics, platform, renderer, world, gameplay, input, audio, network, animation | 12 |
| atc-genesis-sdk | platform, ecs | 2 |
| atc-genesis-tools | — | 0 |
| atc-genesis-ui | platform | 1 |
| atc-genesis-world | platform | 5 |
| **Total** | **19 members** | **96 annotations** |

The 96 annotations are distributed across Rust source files, including inline unit-test modules. The only separately located Rust integration-test file in the recursive tree is `modules/atc-genesis-runtime/tests/lifecycle.rs` (two tests, included in the runtime count above). These annotations are not proof that all tests pass. No local Cargo workspace command was executed in this audit; workspace test execution remains NOT_RUN here.

### Interface and integration findings

- **Platform:** provides shared IDs, Transform and subsystem traits; it is a contract crate, not a concrete platform backend.
- **ECS / World:** native entity/component storage, resources, lifecycle, system access and chunk streaming foundations are present. World generation DSL files are present, but a complete authoring/runtime pipeline is not proven.
- **Physics:** fixed-step simulation, body/collider management, AABB queries and a world bridge exist. This remains a limited custom solver, not evidence of a production rigid-body stack.
- **Renderer:** camera, render graph, draw collection, sorting, culling, resource bindings and backend traits exist. Inspected concrete backends remain Null/command-buffer implementations; no GPU API backend or rendered GPU frame is evidenced. The command-buffer capability report (`backend=Null`, `compute=true`) remains a contract inconsistency requiring review.
- **Assets:** import/cook records, dependency ordering, validation and registry logic exist. The in-memory store and 64-bit content identifiers do not establish persistent content storage, production importers, cache, streaming or cryptographic integrity.
- **Animation:** skeleton, tracks, clips and player primitives exist; full asset-driven animation import and runtime/editor authoring are not established.
- **Audio:** spatial attenuation, mixer and voice/bus structures exist; the inspected backend is Null. No hardware audio output path is established.
- **AI:** the crate contains behavior-state and grid pathfinding primitives, but its manifest has no dependency on ECS/runtime and no Aurora-AI integration is established.
- **Network:** snapshot/replication structures and packet guards exist. The runtime integration is present at source level, but transport deployment, multiplayer session E2E and rollback completeness are not established.
- **Editor:** `SceneDocument` supports node CRUD, transforms, selection, undo and serialization. Its manifest depends only on platform and ECS; no direct renderer, runtime, assets, UI or build integration is declared. This is a document/model foundation, not a complete visual Studio.
- **UI:** basic rectangles, pointer/key events, focus and button tree primitives exist; this is not a dockable editor shell or viewport.
- **SDK:** a small GamePlugin lifecycle and GameContext abstraction exist; it depends on ECS/platform rather than the canonical runtime crate.
- **Build:** manifest validation, file collection and FNV-1a checksum exist. FNV-1a is not a cryptographic integrity digest; a reproducible target compiler/link/package pipeline is not established.
- **CLI:** `create` writes a basic README and placeholder `main.rs`; it does not consume the existing minimal-2D template. `build` and `test` delegate to Cargo. `run` and `package` only print delegation messages and do not launch or package a game. The CLI manifest declares no engine-module dependencies.
- **Tools:** the inspected crate is a minimal profiler/counter surface, with no direct dependencies on runtime or platform.

### Five directories outside the Cargo workspace

- `modules/atc-genesis-engine`: contains the Python ECS/pygame renderer/demo, test and milestone documentation, plus design/DSL files. It is an actual separate implementation tree, not a Cargo package.
- `modules/atc-genesis-creatures`: contains documentation and five `.atc` design/spec files; no Cargo manifest or Rust package was found.
- `modules/atc-genesis-docs`: README only.
- `modules/atc-genesis-samples`: README only.
- `modules/atc-genesis-templates`: README and `templates/minimal-2d/project.genesis.yaml`; no Cargo package. CLI/template integration is not implemented by the inspected CLI path.

### Python implementation — exact-blob execution

The following Git blob hashes were reproduced locally from the fetched file contents before execution:

| Path | Git blob SHA | Result |
|---|---|---|
| `engine/core/ecs.py` | `64e833fcd29713bd9e1705bc6dc8bf34b904eba7` | exact blob hash match |
| `engine/tests/test_ecs.py` | `99cf379b5f6e8df325d3d9b42db379afe2657e32` | exact blob hash match |
| `engine/render/renderer2d.py` | `f23f46d26d26bb410efc6c13a7282d708b9052e5` | exact blob hash match |
| `engine/main.py` | `bf4a917c9c7008fa965a5629e35629dd6a7e5be5` | exact blob hash match |

Execution results against these byte-identical source blobs:
- `python -m pytest -q engine/tests/test_ecs.py`: **4 passed**.
- `python -m py_compile engine/core/ecs.py`: passed.
- `python main.py --headless`: completed 60 frames; final frame reported five entities rendered and emitted five draw records.
- Display-backed pygame window/render path: **NOT_RUN**. The headless path deliberately does not initialize pygame.

Classification: Python ECS tests and headless demo are now independently TESTED at the exact recorded source blobs. This does not resolve whether Python is an active implementation or a retained reference; the ownership decision remains BLOCKED pending explicit owner approval.

### P0/P1 implementation gaps

1. **RESOLVED — Runtime ownership:** owner approval in section 14 makes Rust the sole forward runtime implementation; Python is retained unchanged as historical/reference code. No deletion, archival or migration is authorized.
2. **P0 — Runnable vertical slice:** CLI `run`/ `package` are placeholders; the CLI does not load the template, connect SceneDocument to runtime, resolve assets or produce a game artifact.
3. **P0 — Rendering:** no concrete GPU backend is evidenced; command-buffer capability metadata needs correction before consumers depend on it.
4. **P1 — Studio integration:** editor has no declared renderer/runtime/assets/UI/build integration; no complete viewport/inspector/project browser/play-in-editor path.
5. **P1 — Audio/AI:** only Null audio backend is evidenced; AI primitives are not integrated with ECS/runtime or Aurora-AI.
6. **P1 — Release pipeline:** build module does not prove reproducible executable packaging, signed artifact manifests, SBOM or cryptographic artifact integrity.

### G0.2 disposition

- 19 Cargo manifests: source-reviewed.
- Rust source API/test-marker inventory: source-reviewed; 96 test annotations identified.
- Rust tests and Cargo commands: NOT_RUN locally in this audit.
- Python ECS tests: TESTED, 4/4, exact Git blob hashes verified.
- Python headless demo: TESTED, 60 frames / five entities.
- Python display-backed pygame path: NOT_RUN.
- Python/Rust ownership: APPROVED / RECORDED in section 14.
- Runtime source changes: none.


## 14. G0.1 ownership decision — owner-approved 2026-12-13

### Decision and authority

The repository owner explicitly approved the following ownership boundary in the project conversation on 2026-12-13:

- **Rust Cargo workspace:** sole forward implementation of the active Genesis Engine runtime.
- **Python engine under `modules/atc-genesis-engine`:** retained unchanged as a historical/reference implementation. No new Python engine features.
- **Genesis Engine:** remains Runtime-SSOT.
- **Migration:** prohibited unless separately approved.
- **Deletion or archival:** prohibited unless separately approved.
- **No parallel runtime development:** new runtime capabilities are implemented in the canonical Rust workspace only.

This decision resolves the forward-ownership ambiguity. It does not retroactively erase the Python implementation's tested historical value, transfer its code, or authorize destructive repository operations.

### Scope and controls

- Preserve all existing Python source, tests, documentation and history unchanged.
- Do not delete, archive, rename, move or rewrite Python files as part of this decision.
- Do not add new Python runtime/ECS/renderer/game-loop features.
- Any future migration must have a separate reviewed plan with source mapping, behavior-parity tests, provenance and explicit approval.
- Rust remains the canonical implementation; avoid introducing duplicate subsystem implementations elsewhere.
- This is an ownership decision, not evidence that Rust runtime, GPU rendering, editor integration or a runnable game is complete.

### G0 disposition

- G0.1 ownership decision: **APPROVED / RECORDED**.
- G0.2 source inventory: **SOURCE_REVIEWED** at the recorded SHAs in sections 11–13.
- Python exact-blob tests and headless demo: **TESTED** as recorded in section 13.
- Rust full local baseline commands: **NOT_RUN** in the recorded audit; do not mark the entire G0 gate closed until the required baseline evidence and issue/PR reconciliation are complete.
- Runtime source changes: **NONE** in this governance update.

### G1 preparation boundary

G1 may proceed as a contract/design phase using existing canonical Rust modules. First define project manifest and template identity, scene/entity lifecycle, versioned asset references, runtime profile/fixed-tick semantics and renderer submission/capability semantics. The first implementation remains blocked until these contracts have tests and the smallest vertical-slice dependency path is agreed. No new module or parallel subsystem is authorized by this decision.


## 15. G1 contract baseline — source review at owner-approved Rust boundary

### Scope and source identity

This is a contract-design baseline only. It authorizes no runtime implementation, new Cargo member, migration, Python modification or backend claim. The reviewed source is the PR branch at `a46c73f2d0e7afa61229c65c793a87e99b65896e`.

| Existing source | Blob SHA | G1 relevance |
|---|---|---|
| `Cargo.toml` | `5befdfbbfedf7756cdc44ca57df9d20b7e3085cc` | 19-member workspace boundary |
| `modules/atc-genesis-platform/src/lib.rs` | `53aea87706fea8a30967475dd670a09581e80bd4` | Shared EntityId, AssetId, Transform, Renderer, AssetStore contracts |
| `modules/atc-genesis-editor/Cargo.toml` | `8fe89d1ca1ec6d9135bd45ce07f5c34e191d5c58` | Editor currently depends only on platform and ECS |
| `modules/atc-genesis-editor/src/lib.rs` | `f735195d889b90b77778955068dcf8914d1bef74` | SceneDocument and ECS application |
| `modules/atc-genesis-runtime/src/lifecycle.rs` | `7809076c911a6d80d0aa8c13861e72c30ba64e7b` | Fixed timestep and runtime phases |
| `modules/atc-genesis-runtime/src/lib.rs` | `9ffa6dc6f46b1db61a7cc272b291be1163587d10` | Runtime composition |
| `modules/atc-genesis-renderer/src/backend.rs` | `c5bd15099195c933756b734583307941e372a0fc` | Renderer abstraction and current Null/command-buffer implementations |
| `modules/atc-genesis-assets/src/lib.rs` | `8c10432c2e937e4519dc39a1abdd6cb8642889a5` | In-memory asset store and import metadata |
| `modules/atc-genesis-build/src/lib.rs` | `c8ca893727f292f0ae397dcb35549dabdb68e710` | Package manifest and file collection primitives |
| `modules/atc-genesis-cli/src/main.rs` | `031dc140acb7d9e9179b6ae89be41ebb8696d510` | Current CLI behavior |
| `modules/atc-genesis-templates/templates/minimal-2d/project.genesis.yaml` | `78e76c75a567da671bdc6d8fedaae1c1d8537d7a` | Existing minimal-2d manifest |

### G1.1 — Project and template contract

Existing template fields are `engine`, `version`, `name`, `rendering`, `simulation` and `entry_scene`. Treat these as the compatibility baseline, not yet as a ratified schema.

Required contract decisions before implementation:
- schema identifier/version and strict unknown-field policy;
- canonical project-root resolution and path traversal/symlink policy;
- stable project identity separate from display name;
- template ID/version and immutable template provenance;
- entry-scene existence and supported rendering/simulation profile validation;
- deterministic diagnostics and fail-closed behavior for unsupported schema versions.

Acceptance evidence: valid minimal-2d fixture loads; malformed, unknown-version, missing-entry-scene and path-escape fixtures fail with stable diagnostics.

### G1.2 — Scene, entity and lifecycle contract

Current SceneDocument supports node CRUD, transform, selection, undo, text serialization and ECS application. It is not yet a complete persisted scene contract.

Source-level issues to resolve with tests before implementation:
- `create_node` accepts a parent ID that may not exist at insertion time;
- parent cycles are not rejected by deserialization's current missing-parent check;
- `deserialize` parses floats but does not reject NaN/infinity;
- parent ID zero is used as the no-parent sentinel, although EntityId is an unrestricted u64 wrapper;
- undo restores nodes but not selection state;
- applying a document mutates ECS incrementally, so an error can leave partial changes.

Required contract: validate the entire scene graph and all numeric values before mutation; define stable entity-ID allocation, parent-cycle policy, transform invariants, scene schema/versioning, atomic apply semantics and undo/redo scope. Acceptance evidence must include round-trip/property tests, malformed-input corpus, cycle/duplicate/missing-parent tests, non-finite transform rejection and all-or-nothing ECS application.

### G1.3 — Asset identity and resolution contract

The platform exposes AssetId(u128), AssetStore and WorldAssetResolver. The current AssetPipeline stores source strings, AssetKind, FNV-1a 64-bit content hashes, cooked flags and dependency IDs in memory.

Required contract: define canonical asset URI/path rules, stable identity vs content digest, cryptographic digest algorithm, importer/cooker versioning, dependency-cycle handling, missing-dependency diagnostics, cache invalidation and deterministic resolution. FNV-1a may remain a non-security lookup checksum but must not be presented as artifact-integrity evidence. Acceptance evidence: stable manifest fixtures, dependency DAG/cycle tests, missing asset tests and content-change invalidation tests.

### G1.4 — Runtime profile and fixed-tick contract

Runtime lifecycle currently defaults to 1/60 s and eight maximum steps per presented frame; it reports dropped time and interpolation alpha. The broader runtime composes systems but does not yet expose a complete project-to-runtime bootstrap contract.

Required contract: distinguish simulation tick from presentation frame; specify pause/step/time-scale behavior, backlog/drop policy, input sampling boundary, deterministic command ordering and shutdown semantics. State whether determinism is guaranteed only for a fixed input/tick stream or across hardware/platforms. Acceptance evidence: fixed input trace yields identical canonical state hashes on repeated headless runs; overload, invalid delta, pause/resume and shutdown tests.

### G1.5 — Renderer submission and capability contract

The platform Renderer trait exposes begin/submit/end. Current inspected backends are NullBackend and CommandBufferBackend. CommandBufferBackend reports GraphicsBackend::Null while claiming compute=true; that is a capability-contract inconsistency to resolve before consumers rely on it. No concrete GPU API backend is evidenced by this audit.

Required contract: separate API/backend identity from feature capabilities; define frame lifecycle, resource lifetime, resize/surface loss, submission ordering, error propagation and headless behavior. Capabilities must be derived from the actual backend and must not advertise unsupported features. Acceptance evidence: backend conformance tests and an actual GPU-backed vertical-slice proof on one declared target before any GPU capability is marked implemented.

### G1.6 — Editor and vertical integration boundary

The editor manifest currently declares only platform and ECS dependencies. Runtime already depends on ECS, physics, platform, renderer, world, gameplay, input, audio, network and animation; it does not depend on editor, assets or build. Avoid reversing dependency direction by making runtime depend on editor.

Proposed dependency flow for the first slice:
`CLI/project-loader -> project contract -> scene loader -> asset resolver -> runtime -> renderer backend`.
Editor should consume the same project/scene/runtime-facing contracts through a thin adapter; it must not own a second runtime or renderer. Build/package consumes validated project and asset manifests, not editor internals.

The minimal-2d template is currently outside the Cargo workspace and the inspected CLI `create` path generates a generic skeleton rather than consuming it. `run` and `package` currently print delegation messages rather than executing the pipeline.

### G1.7 — Deterministic headless acceptance gate

Before a runtime implementation PR is authorized, define a test fixture that:
1. loads the versioned minimal-2d project manifest;
2. validates and loads the entry scene;
3. resolves a versioned asset set;
4. instantiates the scene atomically into the canonical Rust ECS;
5. advances a fixed, explicit input/tick trace;
6. submits a deterministic render command stream to a headless backend;
7. emits canonical state and render-command digests;
8. repeats the run and compares digests byte-for-byte.

The headless gate proves orchestration and determinism only; it does not prove a GPU backend, display output, packaging or cross-platform determinism.

### G1 disposition

- G1 source baseline: **SOURCE_REVIEWED** at the exact SHAs above.
- Contract design: **DRAFT**, pending owner/maintainer review and explicit ratification.
- Implementation authorization: **NOT_GRANTED** by this document.
- New Cargo members or duplicate implementations: **NOT_AUTHORIZED**.
- Python source changes, migration, deletion or archival: **NOT_AUTHORIZED**.
- G0 overall remains **OPEN** until the Rust workspace baseline commands and remaining evidence are completed on an exact current HEAD.



## 16. G1.1–G1.3 contract refinement — implementation-aware corrections

This refinement is documentation-only and is based on a fresh source read of the following exact blobs:
- minimal-2d template: `78e76c75a567da671bdc6d8fedaae1c1d8537d7a`
- CLI: `031dc140acb7d9e9179b6ae89be41ebb8696d510`
- Editor SceneDocument: `f735195d889b90b77778955068dcf8914d1bef74`
- platform contracts: `53aea87706fea8a30967475dd670a09581e80bd4`
- AssetPipeline: `8c10432c2e937e4519dc39a1abdd6cb8642889a5`

### G1.1 Project manifest — current facts and proposed contract

The existing YAML fixture contains exactly:
- `engine: genesis-engine`
- `version: 0.1.0`
- `name: minimal-2d`
- `rendering: 2d`
- `simulation: fixed`
- `entry_scene: scenes/main.scene`

This is a fixture, not yet a versioned schema. The CLI's current `create` implementation creates `assets/`, `src/`, README and a placeholder Rust main; it does not copy or instantiate this template. `run` and `package` only print delegation messages. No actual project loader is evidenced.

Draft contract proposal:
- Keep `engine` as a stable engine identifier; add an explicit `schema_version` independent of the human-facing project `version`.
- Treat `version` as project content/release version, not schema compatibility.
- Treat `name` as display metadata; add or derive a stable immutable `project_id` rather than using a mutable name as identity.
- Restrict `rendering` and `simulation` to declared enums; reject unsupported values (fail closed).
- Resolve `entry_scene` relative to the canonical project root; reject absolute paths, parent traversal, symlink escapes and missing files.
- Require deterministic diagnostics with field path, stable error code and actionable reason.
- Template identity/version and source digest must be recorded so generated projects are reproducible.

Acceptance tests: canonical fixture round-trip; missing/unknown schema version; unknown fields policy; unsupported rendering/simulation; missing entry scene; absolute and traversal path rejection; symlink escape rejection; stable diagnostic ordering.

### G1.2 SceneDocument — verified defects and contract

The current `SceneDocument` has concrete correctness defects:
- `create_node` accepts duplicate IDs as a silent no-op and accepts a parent that is absent.
- `deserialize` maps parent value 0 to `None`, making EntityId(0) impossible to represent as a parent.
- Parent validation checks existence but not cycles or self-parenting.
- Float parsing accepts non-finite IEEE values unless explicitly rejected after parsing.
- `undo` restores nodes but not selection.
- `apply_to_world` mutates incrementally; a later failure can leave earlier entities changed.
- Serialization sorts nodes by ID, but the delimiter escaping format needs adversarial round-trip tests (including backslash sequences).

Required contract: non-sentinel optional parent encoding; unique IDs; parent existence; no self-parent/cycles; finite transforms; defined quaternion and scale invariants; versioned serialization; deterministic canonical ordering; full document validation before world mutation; atomic apply/rollback; undo state includes all user-visible document state.

Acceptance tests: self-cycle and multi-node cycle; ID zero as valid ID; duplicate ID; missing parent; NaN/±Infinity; zero/invalid quaternion policy; malformed escape sequences; deterministic serialization; undo/selection restoration; fault-injected apply proving world remains unchanged on error.

### G1.3 Asset resolution — correction to the earlier gap wording

The existing AssetPipeline already sorts and deduplicates dependency lists, detects missing dependency records, rejects dependency cycles, and produces deterministic dependency order. Its tests explicitly cover transitive ordering, missing dependencies and cycles. These capabilities are **implemented in the in-memory pipeline** and must not be described as wholly absent.

Remaining gaps are different:
- AssetPipeline records are in-memory only; no persistent asset database or cache is evidenced.
- The content digest is FNV-1a 64-bit. It is suitable only as a lightweight non-cryptographic checksum, not authenticity or collision-resistant integrity.
- `stable_asset_id` mixes source, kind and 64-bit content hash into a u128, but does not provide a cryptographic identity guarantee.
- The pipeline does not evidence importer/cooker version pinning, content-addressed cooked artifacts, cache invalidation, atomic artifact writes or durable provenance.
- The generic `AssetStore` contract only exposes `contains` and `kind`; it does not resolve a stable URI/path to an asset record or provide bytes/handles to the runtime.

Draft contract proposal:
- Separate stable logical AssetId from cryptographic content digest.
- Define canonical project-relative asset URI rules and case/Unicode normalization.
- Define a cryptographic digest (e.g. SHA-256) for source and cooked artifact integrity; do not silently repurpose the existing FNV field.
- Persist source URI, AssetId, AssetKind, source digest, importer/cooker identity+version, dependency list, cooked artifact digest and schema version.
- Require deterministic topological ordering and fail-closed behavior for missing/cyclic dependencies (the current in-memory pipeline already provides a baseline for this).
- Define cache invalidation and atomic artifact publication.

Acceptance tests: same project inputs yield identical manifests/order; source changes invalidate cooked outputs; importer version changes invalidate outputs; missing/cyclic dependencies fail; tampered artifact digest fails; restart reload reproduces the same asset graph.

### G1.1–G1.3 disposition

- Current implementation facts: **SOURCE_REVIEWED** at the exact blobs above.
- Contract proposals: **DRAFT**, not ratified.
- Existing in-memory dependency graph behavior: **IMPLEMENTED / SOURCE_TESTS_PRESENT**; execution status remains NOT_RUN in this audit.
- Persistent asset database, cryptographic content integrity and runtime asset-handle resolution: **NOT_EVIDENCED**.
- Project loader/template integration: **NOT_IMPLEMENTED** in the inspected CLI path.
- Runtime implementation authorization: **NOT_GRANTED**.


## 17. Exact-HEAD Rust workspace baseline and G1 ratification gate

### Exact source identity
- Branch: `docs/genesis-game-studio-program`
- Commit: `9df5a98a4a8bcdceacff47826cbb80d8a7619d3c`
- Cargo workspace manifest blob: `5befdfbbfedf7756cdc44ca57df9d20b7e3085cc`
- Workspace members declared: 19.
- No source, Cargo manifest, dependency, test or Python changes were made by this documentation update.

### CI evidence for this exact commit
- SDK Build and Test run `49216762221`: completed SUCCESS. Job `cargo`; Build and Test steps completed SUCCESS.
- Determinism Gate run `49216762184`: completed SUCCESS.
- Dependency Review run `49216762170`: completed SUCCESS.
- Repository Governance run `49216762343`: completed SUCCESS.
- CodeQL run `49216762192`: completed SUCCESS.
- Enterprise CI run `49216762411`: Rust quality gates (format, check, test, clippy, documentation) completed SUCCESS; dependency security gate was still IN_PROGRESS at observation time.

Therefore: Rust format/check/test/clippy/documentation gates and SDK Build/Test are verified successful on this exact HEAD. Overall CI is **NOT YET FULLY COMPLETE** while the Enterprise dependency security job remains in progress. Do not mark the commit fully CI_VERIFIED until that job and the workflow conclude successfully.

### G1.1–G1.3 ratification package — decision required

The following are proposed normative defaults, not ratified decisions:
1. Manifest: introduce `schema_version: 1` independent of project `version`; use a stable explicit `project_id`; strict v1 validation; reject unsupported schema versions and unknown fields; project-relative entry-scene paths only, with traversal and symlink escape rejection.
2. SceneDocument: serialize parent as an explicit optional value (never reserve EntityId(0)); reject duplicate IDs, missing parents, self-parenting and cycles; reject all non-finite transform values; require a normalized finite quaternion within a defined tolerance; validate the full document before mutation; apply atomically; include selection in undo snapshots. A versioned scene format migration policy must be defined before changing the current format.
3. Assets: retain AssetId as logical identity, independent of content identity; use SHA-256 for source and cooked artifact digests; preserve FNV-1a only as legacy/non-security metadata during transition; define canonical project-relative asset URIs; persist importer/cooker name+version, dependency graph and artifact digest; publish cooked artifacts atomically and invalidate cache on source or toolchain identity changes.

No contract is marked RATIFIED in this section. Owner approval is required for these normative choices, especially strict unknown-field handling, project_id generation, quaternion tolerance/zero-scale policy, scene format migration, URI normalization/case rules and the digest transition.

### Disposition
- G0 Rust workspace baseline: CI execution evidence substantially complete on exact HEAD; final security workflow result pending.
- G1.1–G1.3: source-reviewed; ratification package prepared; **RATIFICATION PENDING**.
- Runtime implementation authorization: **NOT GRANTED**.
- Vertical integration scope: blocked until G1 ratification and test/evidence review are complete.
