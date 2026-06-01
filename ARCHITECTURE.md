# OrbitalEcho — Architectuur

## Conceptueel

OrbitalEcho is een **moderne remake** van het Konami MSX-Gradius-engine-gedrag, geïmplementeerd in Rust met eigen assets. Het project bestaat uit:

- Een **engine** (`core`) — game-loop, state-machines, deterministisch
- Een **runtime** (`runtime`) — speelbare game-binary
- Een **editor** (`editor`) — level-editor binary
- Een **cheat-engine** (`cheat`) — runtime memory-manipulation tool
- **Gedeelde data-formaten** (`shared-data`) — levels, sprites, audio

Disassembly-research van originele ROMs (Nemesis 1/2/3, Salamander) is afgesplitst naar de private companion-repo `OrbitalEcho_Disasm`. De output daarvan voedt OrbitalEcho als specificatie, niet als runtime-asset.

## Logisch

```
shared-data ─┬─→ core ─┬─→ runtime
             │         └─→ cheat
             └─→ editor
```

- `shared-data` is de **canonieke definitie** van level/sprite/audio-formaten
- `core` is de pure engine — gegeven een wereld-state + input produceert een nieuwe state
- `runtime` voegt SDL2-rendering, `cpal`-audio en gamepad-input toe
- `editor` is een aparte binary die `shared-data` deelt voor consistent format
- `cheat` is een library die `core`-state mag introspecteren en muteren via stable handles (P-OE-04)

## Fysiek

```
OrbitalEcho/
├── Cargo.toml                     # workspace root
├── crates/
│   ├── core/
│   │   ├── Cargo.toml
│   │   └── src/lib.rs            # game-engine
│   ├── runtime/
│   │   ├── Cargo.toml
│   │   └── src/main.rs           # native game binary
│   ├── editor/
│   │   ├── Cargo.toml
│   │   └── src/main.rs           # native level-editor binary
│   ├── cheat/
│   │   ├── Cargo.toml
│   │   └── src/lib.rs            # cheat-engine library
│   └── shared-data/
│       ├── Cargo.toml
│       └── src/lib.rs            # data-formaten
├── docs/                          # architectuur-docs verdieping
├── roms/                          # lokaal, .gitignore'd
├── cheats/                        # voorbeeldcheats (.ron)
├── levels/                        # voorbeeldlevels (.ron)
├── prompts/                       # sessie-MDs
├── README.md
├── LEGAL.md
├── PRINCIPLES.md
├── ROADMAP.md
├── ARCHITECTURE.md
├── STATUS.md
├── CHANGELOG.md
├── VERSION
├── LICENSE                        # AGPL-3.0
├── CLAUDE.md
└── .gitignore                     # incl. *.rom
```

## Cycle-equivalent gedrag (P-OE-07)

Het doel is **observerbaar identiek gedrag** waar het de speel-ervaring raakt:

- Option-trail spacing (player-positie-buffer, fixed delay)
- Capsule-bar advancement timing
- Scroll-snelheid per level-stage
- Enemy-wave spawn-timing (gegeven RNG-seed)
- Power-up effecten (Speed Up, Missile, Double, Laser, Option, Shield)

Niet:

- Z80-cycle-accurate (we voeren geen Z80-code uit)
- VDP-register-accurate (we gebruiken een moderne renderer)
- SCC-byte-accurate (we synthesizen audio in eigen pipeline)

## Niet binnen scope v0.0.1

- Daadwerkelijke game-loop (alleen stub-`init()` per crate)
- SDL2/`wgpu`/`egui`-dependencies (worden in v0.0.2 toegevoegd)
- Audio (in v0.0.3+)
- Level-data-format-spec (afhankelijk van eerste Nemesis 1 disassembly — v0.1)
- Cheat-engine-protocol (afhankelijk van eerste engine-state — v0.1)
- CI/CD (in v0.0.2)
