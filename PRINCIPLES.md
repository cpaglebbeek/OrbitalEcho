# OrbitalEcho — Principes

Acht principes (P-OE-01..08). Cross-reference vanuit Meta_Gaming (P-GM-01..08) en code-comments.

## P-OE-01 — Geen Konami-bytes in repo

Geen `.rom`-files, geen extracted sprites, geen extracted audio, geen verbatim level-data. ROMs leven uitsluitend lokaal in `.gitignore`-de `roms/`. Verwijst naar P-GM-01.

## P-OE-02 — Eigen assets voor runtime

Alle player-visible graphics, audio en levels in de runtime-binary zijn eigen werk. Konami-assets dienen enkel als specificatie via disassembly-docs in `OrbitalEcho_Disasm` (private). Verwijst naar P-GM-02.

## P-OE-03 — Geen Konami-trademark in publieke artefacten

Project-naam, repo-naam, README, marketing, commit-messages, publieke commentaar, social-media-posts: vermijden van "Gradius", "Nemesis", "Salamander", "Vic Viper", "Option" (als Konami-eigennaam) en andere trademarks. Werknaam intern toegestaan. Verwijst naar P-GM-07.

## P-OE-04 — Stable engine-state-handles

Engine-state-structs (`crates/core`) hebben gedocumenteerde stable handles voor:
- `cheat`-crate (live state-manipulation)
- `editor`-crate (level-validation tegen engine-rules)
- `runtime`-crate (frame-update bus)
- dev-overlay (debug-inspectie)

Breaking changes aan stable handles = major version bump.

## P-OE-05 — Cargo workspace discipline

Eén workspace, 5 crates. Geen crate publiceert op crates.io zonder expliciete v1.0+ keuze. `core` is no-GUI/no-IO. `runtime` en `editor` zijn frontends. `cheat` en `shared-data` zijn library-crates.

## P-OE-06 — Deterministische tests waar mogelijk

Game-loop tests gebruiken vaste seeds. Level-format round-trip tests bewijzen serializer-symmetrie. Geen flaky tests.

## P-OE-07 — Cycle-equivalent waar zinvol, geen ROM-emulatie

Engine reproduceert observerbaar gedrag van originele Konami-engine (option-trail-spacing, capsule-bar-step-timing, scroll-snelheid-profiel) waar dat zinvol is voor authenticiteit. Dit is geen Z80-emulatie — geen ROM-bytes worden uitgevoerd. Verwijst naar P-GM-04.

## P-OE-08 — Steam Deck eerste-klas

`runtime` en `editor` builden en draaien op Linux-x86_64 (Steam Deck Holo). Steam Input passthrough. Andere platforms (Mac/Windows/web) zijn nice-to-have, niet basis-vereiste. Verwijst naar P-GM-06.
