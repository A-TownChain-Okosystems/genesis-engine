<!-- atc metadata block (ATC-STD-README-001 §14) -->
<!--
atc:
  standard: ATC-STD-README-001
  version: 1.0.0
repository:
  id: ATC-REPO-GAME-001
  name: genesis-engine
  type: software
  status: development
ownership:
  organization: A-TownChain-Okosystems
technology:
  primary_language: Rust
  secondary_language: Python
-->

# ATC Genesis Engine

[![ATC-COMPLIANCE](https://img.shields.io/badge/ATC-COMPLIANCE-v1.0-green)](./AGENTS.md)

> General-purpose, modulare Game-Engine für ECS, Weltensimulation, Rendering, Physik, Audio, Animation, Networking, AI, Editor und Franchise-Production-Workflows.

**Project:** `genesis-engine`  
**Organization:** `A-TownChain-Okosystems`  
**Status:** `development`  
**Version:** `0.1.0`  
**License:** `Apache-2.0 — A-TownChain-Okosystems`

## Overview

Genesis Engine ist die **general-purpose Game-Development-Plattform** des A-TownChain-Ökosystems. Die Engine stellt wiederverwendbare Runtime-, Simulations-, Tooling-, SDK- und Produktionsfunktionen bereit. `genesis-chronicles` ist ein unabhängiger Consumer/Flagship-Titel und keine technische Voraussetzung für die Engine.

Die kanonische Cargo-Workspace-Struktur umfasst Runtime-, Simulation-, Rendering-, AI-, Networking-, Editor-, Build- und SDK-Module. Die **Genesis Franchise Factory (GFF)** ist ein eigenständiges Produktionssystem im Repository `genesis-franchise-factory`. Der Engine-lokale Bestand unter `franchise_factory/` ist ausschließlich eine zeitlich begrenzte Migrationskopie; er ist keine kanonische GFF-Implementierung und wird erst nach den dokumentierten Integrations- und Konsolidierungsgates entfernt oder verlagert.

## Genesis Franchise Factory

### Ownership and source of truth

| Responsibility | Canonical owner | Boundary |
|---|---|---|
| Runtime, simulation, rendering, engine lifecycle, public Engine APIs | `genesis-engine` | Runtime SSOT |
| Franchise domain, production workflows, lifecycle, production graph, artifact/provenance contracts | `genesis-franchise-factory` | Production SSOT |
| Engine integration | `genesis-engine` adapter | Adapter only; no GFF domain ownership |

The dependency direction is one-way: GFF may consume versioned public Engine interfaces through an explicit adapter boundary. The Engine must not reimplement GFF workflows, lifecycle policy, DAO semantics, production orchestration, dependency-graph policy, or artifact contracts.

### Migration copy

The directory `franchise_factory/` in this repository is a historical migration copy. It is divergent from the canonical GFF repository and must not receive new GFF domain features. Its local tests exercise only that copy; they do not prove compatibility with the canonical package or establish a production integration.

The migration copy remains available for parity analysis and rollback until the G0–G5 acceptance gates are satisfied. Do not delete it, change production execution paths, or introduce a floating-branch dependency before those gates pass.

### Integration acceptance

Before enabling canonical GFF consumption, the integration must demonstrate all of the following:

1. A versioned public contract and narrow Engine-owned adapter are defined.
2. The canonical GFF dependency is pinned to an immutable commit or release.
3. CI proves that the imported `gff` package resolves to that pinned distribution, not the local migration directory.
4. Contract and integration tests execute against the exact pinned GFF revision.
5. Runtime behavior, rollback, and migration-copy retirement are explicitly validated and documented.

No production adapter, canonical-package runtime integration, or completed migration is claimed by this README.

Canonical production source: [genesis-franchise-factory](https://github.com/A-TownChain-Okosystems/genesis-franchise-factory). Migration details: [`franchise_factory/README.md`](franchise_factory/README.md).

## Purpose

Genesis Engine ist für die generische Laufzeit- und Simulationsinfrastruktur der Genesis-Spielplattform verantwortlich:

- Engine-Lifecycle und Runtime-Orchestrierung
- ECS-basierte Simulation
- Welt-, Chunk- und Streaming-Infrastruktur
- Gameplay-Systeme
- Rendering, Physik, Audio und Animation
- Input und UI
- AI- und Networking-Integration
- Editor- und Entwicklerwerkzeuge
- SDK- und Build-/Packaging-Infrastruktur
- Engine-seitige Runtime-/Build-Integration für Produktionssysteme über versionierte öffentliche Schnittstellen (GFF-Ownership verbleibt im eigenständigen GFF-Repository)

Spielspezifische Logik gehört in das jeweilige Spiel-Repository. Generische Features werden nur über den vorgesehenen Feature-Promotion-Prozess in die Engine übernommen.

## Architecture

### Dependency direction

```text
Platform primitives
       ↓
 ECS / World / Input / Assets
       ↓
Physics / Animation / Audio / Gameplay
       ↓
AI / Network / Renderer / UI
       ↓
     Runtime
       ↓
 Editor / Tools / CLI / Build / SDK
       ↓
 Production Adapter (optional; no GFF domain ownership)
```

### Ecosystem Boundary

```text
ATCLang / ATC-VM / A-TownChain
              │
              │ Chain- und On-Chain-Funktionen
              ▼
       Genesis Integration
              │
              ▼
       Genesis Engine
        ┌─────┴─────┐
        │           │
 Franchise      Runtime/Editor
 Factory             │
        │            ▼
        └──────► Games / Franchises
```

Die Engine ist keine Blockchain, kein Kernel und kein Ersatz für ATC-VM oder ShivaCore. Chain-seitige Zustandsübergänge und Contracts bleiben an der vorgesehenen Chain-/VM-Grenze.

## Determinism

Deterministische Simulation ist ein explizites Engine-Ziel. Für deterministische Pfade müssen ECS-Iteration, RNG/Seeds, Gameplay-State, Physik, Streaming, Netzwerk-Ticks, Serialisierung und Replay/State-Verification kontrolliert werden.

## AI Boundary

Externe oder asynchrone AI darf den deterministischen Simulationszustand nicht direkt verändern:

```text
AI Inference
    ↓
Validated Command
    ↓
Deterministic Simulation
    ↓
State Change
```

Die Franchise Factory folgt demselben Prinzip: Workflows sind provider-neutral; AI-Provider und externe Aktionen werden über injizierte Executor-Grenzen angeschlossen.

## Requirements

- Rust >= 1.75 / Cargo
- Python >= 3.11 für Franchise-Factory-Tooling und vorhandenes Tooling
- Git >= 2.30

## Installation

```bash
git clone https://github.com/A-TownChain-Okosystems/genesis-engine.git
cd genesis-engine
cargo build --workspace
cd franchise_factory
python -m pip install -e '.[dev]'
pytest -q
```

## Testing

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps

cd franchise_factory
ruff check gff tests
pytest -q
```

Testergebnisse sind Evidence. Ein erfolgreicher Testlauf bedeutet nicht automatisch `AUDITED` oder `PRODUCTION_READY`.

## Documentation

- `ARCHITECTURE.md` — technische Architektur
- `STATUS.md` — aktueller Projektstatus
- `ROADMAP.md` — Entwicklungs-Roadmap
- `franchise_factory/README.md` — verbindliche Ownership- und Migrationsgrenze für den Engine-lokalen GFF-Bestand
- `franchise_factory/gff/` — divergente Migrationskopie; nicht kanonisch, keine neuen GFF-Domain-Features
- `docs/ENGINEERING_AUDIT.md` — Audit-Baseline
- `docs/ENGINEERING_AUDIT_FINDINGS.md` — Findings

## Governance

Das Repository folgt dem A-TownChain-Governance-Modell und den geltenden ATC-Standards. Änderungen an Factory-, Engine-, Chain- oder VM-Grenzen müssen nachvollziehbar dokumentiert und durch Tests/Evidence belegt werden.

## License

Apache-2.0 — A-TownChain-Okosystems. Details siehe [`LICENSE`](LICENSE).

## AI Agent Instructions

1. Lies `STATUS.md`, `AGENT_MANIFEST.md`, `ARCHITECTURE.md` und `ROADMAP.md` vor größeren Änderungen.
2. Beachte die geltenden ATC-Standards und Repository-Governance.
3. Verwende Conventional Commits.
4. Führe Engine- und Franchise-Factory-Tests aus.
5. Trenne deklarierte Zustände, Testergebnisse und Governance-Evidence strikt voneinander.
6. Verändere keine Chain-/VM-Grenzen, um Engine-Funktionalität zu implementieren.


