# OrbitalEcho

Native Rust shoot-em-up engine + level-editor + cheat-engine, geïnspireerd door MSX shoot-em-up klassiekers (en hun engine-archeologie).

**Werknaam intern:** Gradius Lives! — geen Konami-trademark in publieke artefacten (zie [LEGAL.md](LEGAL.md)).

## Status

**v0.0.1-Jarvis** (skeleton, 2026-06-01) — geen runnable game nog, alleen Cargo workspace + docs.

Zie [STATUS.md](STATUS.md) en [ROADMAP.md](ROADMAP.md) voor fasering.

## Architectuur (kort)

Cargo workspace met 5 crates:

| Crate | Rol |
|---|---|
| `core` | Engine — game-loop, state-machines, no GUI/IO |
| `runtime` | Native game-binary (SDL2 rendering, `cpal` audio) |
| `editor` | Native level-editor binary (`egui` UI) |
| `cheat` | Cheat-engine — stable-handle protocol naar engine-state |
| `shared-data` | Level/sprite/audio data-formaten + `serde` |

Zie [ARCHITECTURE.md](ARCHITECTURE.md) voor volledige uitleg.

## Principes

8 principes (P-OE-01..08). Zie [PRINCIPLES.md](PRINCIPLES.md). Belangrijkste:

- **P-OE-01** — Geen Konami-bytes (ROMs, sprites, audio) in deze repo
- **P-OE-02** — Eigen graphics/audio/level-design voor remake-runtime
- **P-OE-04** — Engine-state heeft stable handles voor cheat-engine + dev-tools
- **P-OE-07** — Cycle-equivalent gedrag wáár mogelijk, maar geen ROM-runtime-emulatie

## Family

Onderdeel van het **Gaming**-ecosysteem onder [Meta_Gaming](https://github.com/cpaglebbeek/Meta_Gaming). Naast [SteamDeckMSX](https://github.com/cpaglebbeek/Meta_SteamDeckMSX) (originele Konami-ROMs spelen via openMSX-fork) — OrbitalEcho is de moderne remake-stack.

Disassembly-research staat in de private companion repo `OrbitalEcho_Disasm` (niet publiek).

## Build

```bash
cargo check          # alle crates compileren skeleton-stubs
cargo run -p runtime # game-binary (skeleton: lege window)
cargo run -p editor  # editor-binary (skeleton: lege window)
cargo test           # unit + integration tests
```

## Licentie

AGPL-3.0 — zie [LICENSE](LICENSE).

## Codenaam-bron

v0.0.1 codenaam **Jarvis** = Eugene Jarvis, ontwerper Defender (1981), pionier scrolling shoot-em-up genre.
