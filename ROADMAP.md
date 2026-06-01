# OrbitalEcho — Roadmap

## Strata (cumulatief)

### S0 — Toolchain + eerste ROM (v0.0.1 → v0.3)

- v0.0.1-Jarvis (vandaag) — skeleton, 5 crates compileren, docs
- v0.0.2 — CI groen, dependency-baseline (SDL2, egui, serde, ron, cpal), eerste `cargo run -p runtime` met lege window
- v0.0.3 — eerste sprite op scherm, gamepad-input, frame-clock
- v0.1.x — Nemesis 1 disassembly start (in `OrbitalEcho_Disasm`), eerste level-format-draft, runtime kan een handmatige level renderen
- v0.2.x — Nemesis 1 disassembly grotendeels af, level-editor v0 (laadt + saved levels)
- v0.3.x — Nemesis 1 cycle-equivalent gedrag in core (option-trail, capsule-bar, scroll), cheat-engine v0 (Konami-code, lives, weapons)

**Mijlpaal S0:** Nemesis 1 als "remake playable" met eigen assets — bewijst de hele toolchain.

### S1 — Volle Gradius-stam (v0.4 → v1.0)

- v0.4 — Nemesis 2 disassembly + SCC-audio-protocol toegevoegd aan engine
- v0.5 — Salamander disassembly + co-op-mode
- v0.6 — Nemesis 3 disassembly + V9938 horizontal-scroll-equivalent
- v0.7-v0.9 — engine consolideren, alle 4 ROMs gespiegeld in engine-state-spec, level-editor mature
- v1.0 — Vier originele-engine-modes speelbaar met eigen assets

**Mijlpaal S1:** alle vier Konami-ROMs hebben een gespeelde tegenhanger in OrbitalEcho-runtime met eigen assets.

### S2 — Nieuwe content + community (v1.0 → v2.0)

- Eigen scenarios, levels, vijanden
- Level-editor public-friendly maken
- Cheat-engine-protocol publiek-stabiel
- Steam Deck Flatpak-release
- Optioneel: web-WASM-poort (geen runtime-koppeling met SteamDeckMSX nodig)

### S3 — Bonus / optioneel (v2.0+)

- Andere Konami shoot-em-ups (Space Manbow, evt. Parodius MSX) — alleen wanneer er energie+tijd is
- MSX-rom-target via SDCC cross-compile (puristisch bonus-pad)

## Open punten

- ROM Nemesis 1 is 128KB (afwijkt van standaard 64KB) — formaat-verificatie vóór disasm-start
- BetweentSteamDeckMSX en OrbitalEcho geen runtime-dependency, maar content-relatie te documenteren in Meta_Gaming bij S2+
