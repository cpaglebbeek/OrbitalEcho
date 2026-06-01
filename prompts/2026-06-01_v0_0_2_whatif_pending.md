---
date: 2026-06-01
session_type: whatif_resume
resume: orbital_echo_v0_0_2_dependency_baseline_akkoord
status: pending
project: OrbitalEcho
trigger: verder met OrbitalEcho v0.0.2 — dependency-baseline + CI groen
---

# v0.0.2-Iwatani WhatIf — pending op akkoord

## Status

WhatIf voor v0.0.2 voorgelegd op 2026-06-01 02:35. **Niet uitgevoerd** — wachtte op akkoord dat niet meer is gegeven voor /over en uit.

## Plan-essentie (volledig in conversatie-transcript)

### Codenaam

v0.0.2-**Iwatani** (Toru Iwatani, Pac-Man 1980, opvolger Jarvis in pioniers-pool).

### Stack-keuze (BESLOTEN in WhatIf, akkoord open)

**Switch van SDL2 naar `eframe/wgpu`** voor zowel `runtime` als `editor`-crate:
- Zero native deps (geen brew install sdl2 nodig)
- Steam Deck Flatpak out-of-the-box
- Eén UI-backend voor runtime + editor

ARCHITECTURE.md zou meegepatch worden (SDL2-referentie verwijderen).

### Dependencies in workspace.dependencies

```toml
serde      = { version = "1", features = ["derive"] }
ron        = "0.8"
eframe     = { version = "0.28", default-features = false, features = ["default_fonts", "glow", "wgpu"] }
egui       = "0.28"
cpal       = "0.15"
anyhow     = "1"
thiserror  = "1"
log        = "0.4"
env_logger = "0.11"
```

### Per-crate deps

- `core` — serde optional (feature)
- `shared-data` — serde + ron (hard)
- `cheat` — core + serde optional
- `runtime` — core + shared-data + eframe + egui + cpal + anyhow + log + env_logger
- `editor` — core + shared-data + eframe + egui + anyhow + log + env_logger

### Runtime + editor: leeg window

Vervang println-stubs door minimale `eframe::run_native`-app met titel. Bewijs dat UI-stack live is.

### CI workflow `.github/workflows/ci.yml`

- Triggers: push naar main + PRs
- Matrix: ubuntu-latest (primary, Steam Deck baseline) + macos-latest (dev-host parity)
- Steps: checkout → `dtolnay/rust-toolchain@stable` → `Swatinem/rust-cache@v2` → `cargo check --workspace` → `cargo test --workspace` → `cargo fmt --check` → `cargo clippy --workspace -- -D warnings`
- Geen ROMs in CI

### Niet binnen v0.0.2

- Geen game-loop logic (v0.0.3+)
- Geen audio-output (cpal alleen ingerold, niet geactiveerd)
- Geen gamepad-input (v0.0.3)
- Geen daadwerkelijke disasm (v0.1 in OrbitalEcho_Disasm)

## Geschatte tijd

~30-50 min in volgende sessie.

## Risico's

- eframe 0.28 vs egui 0.28 versie-mismatch — pin beide in workspace
- Clippy `-D warnings` te streng voor skeleton → kleine `#[allow]` per geval
- Eerste cargo-build cached miss op CI ~3-5 min

## Trigger om te hervatten

- "akkoord v0.0.2 plan, bouw" — directe uitvoering volgens dit plan
- "v0.0.2 met SDL2 toch" — terug naar oorspronkelijk ARCHITECTURE.md-pad
- "v0.0.2 andere codenaam: <X>" — uit pool: Iwatani / Yokoi / Bushnell / Bunten / Romero
