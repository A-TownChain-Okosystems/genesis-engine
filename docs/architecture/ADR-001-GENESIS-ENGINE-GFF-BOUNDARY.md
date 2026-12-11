# ADR-001: Genesis Engine and Genesis Franchise Factory boundary

- Status: Proposed
- Date: 2026-12-11
- Scope: `genesis-engine`
- Related: `genesis-franchise-factory/docs/ADR-001-CANONICAL-OWNERSHIP.md`

## Context

The Engine currently contains a Python implementation under `franchise_factory/gff/`. Its README describes GFF as an integrated Engine subsystem. The standalone `genesis-franchise-factory` repository already records the canonical-ownership decision: GFF owns franchise domain logic, specifications, workflows, artifact contracts, lifecycle, DAO reference model, and production graph.

The implementations have diverged. The Engine's current Python workflow tests its embedded copy, not the standalone canonical GFF revision. The distribution and import namespace require a deliberate packaging transition before a canonical dependency can safely replace the embedded source.

The current Rust workspace and its `atc-genesis-*` crates are the existing implementation baseline. This ADR does not prescribe a wholesale directory or crate rename.

## Decision

1. **Genesis Engine owns runtime capabilities:** runtime execution, ECS, world/simulation, rendering, audio, input, networking, assets, platform backends, editor, build and SDK capabilities present in the canonical Engine source.
2. **GFF owns production orchestration:** franchise/domain models, franchise specifications, factory/workflow definitions, production dependency graphs, GFF lifecycle, GFF artifact/provenance contracts, and the DAO reference model.
3. **Dependency direction is one-way:** GFF may call Genesis Engine through versioned public contracts and injected adapters. Engine core must remain buildable and usable without GFF installed and must not import GFF domain or orchestration modules.
4. **Engine integration is an adapter, not a second factory:** Engine-owned integration code translates GFF production requests into Engine public APIs and returns typed results. It must not reimplement franchise policy, workflow planning, lifecycle, graph scheduling, or artifact ownership.
5. **No speculative directory migration:** existing Rust workspace members and paths remain authoritative until a source inventory and migration plan demonstrate a concrete benefit. The proposed generic `engine/` and `crates/` tree is conceptual, not an instruction to create duplicate source trees.
6. **No immediate source deletion or runtime switch:** the embedded Engine copy remains a migration source only and must not gain new GFF domain features. Removal/relocation is gated on canonical feature parity, package/import isolation, exact-SHA pinning, consumer contract tests, and successful integration CI.
7. **External integrations remain explicit:** Aurora-AI, ATCLang, ATC-VM, A-TownChain, GlobusOS and ShivaCore integrations require explicit adapters/contracts and evidence. A diagram or directory does not prove implementation.

## Target dependency model

```text
Aurora-AI (optional generation / assistance)
                    |
                    v
Genesis Franchise Factory (production SSOT)
                    |
        versioned contracts + adapters
                    |
                    v
Genesis Engine (runtime SSOT)
                    |
                    v
GlobusOS / ShivaCore (platform and kernel boundary)
```

This is a logical responsibility model, not a requirement for synchronous calls or a direct runtime dependency. GFF core must remain usable with a dry-run/test executor and without an Engine installation.

## Ownership matrix

| Capability | Canonical owner | Engine responsibility |
|---|---|---|
| Runtime, ECS, simulation, rendering, audio, input, networking | `genesis-engine` | Implement and expose stable APIs |
| Franchise/IP/universe/project domain | `genesis-franchise-factory` | Consume validated production requests |
| Factory/workflow definitions and dependency graph | `genesis-franchise-factory` | Execute through adapter contracts |
| GFF lifecycle and production policy | `genesis-franchise-factory` | Report runtime/build state as typed results |
| GFF artifact/provenance contract | `genesis-franchise-factory` | Produce Engine build outputs and evidence |
| Engine build/runtime artifacts | `genesis-engine` | Own formats and runtime compatibility |

## Migration and acceptance gates

- **G0 — Inventory:** record Engine/GFF source paths, package metadata, import resolution, workflows, and consumer call sites at exact commit SHAs.
- **G1 — Ownership:** reconcile README, architecture docs, repository metadata, and ownership manifests with this ADR and GFF ADR-001.
- **G2 — Contract:** define versioned request/result schemas, error semantics, idempotency, executor injection, and compatibility policy. Engine internals must not leak into GFF domain models. The proposed GFF v1 baseline is maintained in [`genesis-franchise-factory/docs/ENGINE-INTEGRATION-CONTRACT-V1.md`](https://github.com/A-TownChain-Okosystems/genesis-franchise-factory/blob/docs/adr-002-genesis-engine-integration-contract/docs/ENGINE-INTEGRATION-CONTRACT-V1.md), with Draft 2020-12 schemas under `schemas/engine-integration/v1/`; it remains proposed until reviewed and verified.
- **G3 — Package integration:** consume the canonical GFF distribution from an immutable commit or release. Prove import resolution cannot select the embedded copy. Do not rely on a floating branch.
- **G4 — Verification:** run canonical GFF tests plus Engine adapter contract, integration, and failure-path tests on the exact dependency SHA.
- **G5 — Consolidation:** only after G0-G4 pass, remove or relocate the embedded migration source and update CI/docs. Preserve migration evidence and rollback instructions.

## Explicit non-goals

- Rewriting the Engine workspace into a new directory layout.
- Renaming Rust crates without source and dependency evidence.
- Moving GFF domain logic into Rust or the Engine repository.
- Introducing a second ECS, simulation, rendering, physics, workflow, or franchise runtime.
- Claiming production readiness from a green CI run alone.

## Documentation alignment in this proposal

At the inspected baseline Engine commit, `README.md` and `franchise_factory/README.md` described GFF as an integrated Engine subsystem. This conflicted with canonical ownership in GFF ADR-001. This proposal updates both files to identify the standalone GFF repository as the production SSOT and the Engine-local directory as migration-only. The Python workflow remains unchanged and still tests the local migration copy; it is not canonical package integration evidence.

## Evidence baseline

- Genesis Engine `main`: `3c2be8c11c00bf5b6a1a4de87760004e9c5d35ef`
- Genesis Franchise Factory `main`: `ecdb3b2bed12eb15773e2101fa5fb019149d7854`
- GFF canonical ownership ADR blob: `27eb8a89fedc748b9267343af6d5a271c45ff1f4`
- Engine architecture document blob: `fb5ae2f9d85590bd9622ddb81ec8c39700fabe75`

These SHAs identify the inspected baseline only; they do not prove integration gates have passed.
