# Genesis Franchise Factory — Engine migration copy

> **Canonical ownership:** This directory is a temporary migration copy only. The canonical Genesis Franchise Factory source, specifications, workflows, lifecycle, production graph, and artifact contracts are owned by [genesis-franchise-factory](https://github.com/A-TownChain-Okosystems/genesis-franchise-factory).

## Status

The implementation under `franchise_factory/gff/` is a divergent migration snapshot and is not the canonical package. The standalone `genesis-franchise-factory` repository owns the production implementation and its contracts. Existing tests in this directory validate only this local snapshot; they do not establish compatibility with, or verification of, a pinned canonical GFF revision.

Do not add new franchise-domain, workflow, lifecycle, production-graph, DAO, or GFF artifact-contract features here. Changes required for those capabilities belong in the canonical GFF repository.

## Current integration status

The canonical GFF repository is the only source for new production-domain changes. This Engine directory remains present solely for controlled migration, parity analysis, and rollback. Until the exact canonical package revision is pinned and verified by Engine adapter/contract tests, no canonical runtime integration or production cutover is claimed.

## Migration boundary

The intended integration direction is:

```text
genesis-franchise-factory (production SSOT)
                  |
       versioned contracts / adapter
                  |
                  v
genesis-engine (runtime SSOT)
```

The Engine may own a narrow adapter that translates validated production requests into public Engine runtime/build APIs. It must not own or reimplement GFF domain policy, factory orchestration, workflow definitions, lifecycle, dependency graphs, or GFF artifact semantics.

## Migration restrictions

- Do not delete, relocate, or switch production execution paths from this directory until the G0–G5 acceptance gates in `docs/architecture/ADR-001-GENESIS-ENGINE-GFF-BOUNDARY.md` are satisfied.
- Do not add a floating-branch dependency on GFF. The canonical package must be pinned to an immutable commit or release, and the exact resolved package/source SHA must be recorded in CI evidence.
- Before enabling the canonical package, CI must prove the imported `gff` module resolves to the pinned distribution and not this local directory. Include an explicit import-origin assertion and a negative regression check against local-path shadowing.
- Keep the existing migration source available for comparison and rollback until consolidation is approved.
- Do not interpret local test success as canonical GFF integration evidence.

## Historical implementation map

The files currently present under `gff/` include the previous reference implementation of franchise core, DAO model, lifecycle, specification loading, workflows, artifacts, and the Game Factory graph. They are retained solely to support controlled migration and parity analysis.

## Verification

The workflow in this directory currently tests the local migration copy. Canonical GFF quality and security evidence must be obtained from the standalone GFF repository at the exact dependency SHA. Engine adapter contract and integration tests must then run against that same pinned revision.

No production adapter or canonical package integration is claimed by this document.
