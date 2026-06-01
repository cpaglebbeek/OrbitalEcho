# OrbitalEcho — Status

**Versie:** v0.0.1-Jarvis (skeleton, 2026-06-01)

## Skeleton-status

| Onderdeel | Status |
|---|---|
| Cargo workspace | ✅ |
| crates/core stub | ✅ (lib.rs met `init()`-stub) |
| crates/runtime stub | ✅ (main.rs met println-stub) |
| crates/editor stub | ✅ (main.rs met println-stub) |
| crates/cheat stub | ✅ (lib.rs met `enable_konami_code()`-stub) |
| crates/shared-data stub | ✅ (lib.rs met `Level`-struct-stub) |
| `cargo check` | ⏳ niet gerund in skeleton-fase — pending v0.0.2 |
| Docs (README, LEGAL, PRINCIPLES, ARCHITECTURE, ROADMAP) | ✅ |
| `.gitignore` met `*.rom` | ✅ |
| ROMs lokaal in `roms/` | ✅ (NEMESIS, NEMESIS2, NEMESIS3, SALAMANDER) |

## Open punten

- v0.0.2: dependency-baseline + CI groen (SDL2, egui, serde, ron, cpal)
- v0.1: eerste Nemesis 1 disassembly in `OrbitalEcho_Disasm`
- ROM Nemesis 1 is 128KB (afwijkt van standaard 64KB) — formaat-verificatie eerst

## Veilig afsluiten

Skeleton-commit + push → ja, mits ROMs niet per ongeluk gecommit raken (zie `.gitignore` controle).

## Trigger-zinnen om te hervatten

- "verder met OrbitalEcho v0.0.2 — dependency-baseline + CI groen"
- "verder met OrbitalEcho_Disasm v0.1 — Nemesis 1 ROM-formaat verifiëren + memory-map"
- "verder met OrbitalEcho cheat-engine protocol-draft"
