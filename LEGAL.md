# LEGAL.md — OrbitalEcho

Dit document beschrijft de juridische guard-rails voor deze repo. Het is geen juridisch advies.

## Wat OrbitalEcho **is**

- Eigen Rust-implementatie van een side-scrolling shoot-em-up game-engine
- Eigen level-editor en cheat-engine
- Eigen graphics, audio en level-design (vanaf S2-remake-fase)
- Geïnspireerd door — niet kopie van — Konami's MSX-Gradius-engine-stamboom (Nemesis 1/2/3, Salamander, 1986-1988)

## Wat OrbitalEcho **niet is**

- Geen emulator
- Geen distributie van originele Konami-ROMs of -assets
- Geen gebruik van Konami-merken (Gradius, Nemesis, Salamander, Vic Viper, Option) in publieke artefacten
- Geen runtime-uitvoering van originele ROM-bytes

## Repo-discipline

| Onderdeel | Regel |
|---|---|
| ROMs (`.rom`/`.ROM`/`.mx1`/`.mx2`/`.cas`/`.dsk`) | NOOIT in git. `.gitignore`-d. Bestaan alleen lokaal in `roms/` voor de eigenaar |
| Extracted assets (sprites, audio, level-bytes als files) | Niet in deze repo. Spec-tabellen in `OrbitalEcho_Disasm` private repo zijn beschrijvingen, geen verbatim data |
| Verbatim Konami-code-snippets | Niet in deze repo. Korte verwijzingen naar disassembly-output mogen in commentaar als `// see disasm Nemesis 2 routine 0x4F5E` zonder verbatim bytes |
| Project-/repo-naam | Geen Konami-trademark |
| README-titel / marketing | Geen Konami-trademark; werknaam intern "Gradius Lives!" niet in publieke artefacten |
| Compatible save-states met originele ROMs | Niet ondersteund — andere engine, ander state-model |

## Asset-strategie (S2-remake-fase)

- **Sprites**: eigen pixel-art, geïnspireerd door visuele taal vector-stijl shoot-em-ups, niet 1-op-1 Konami-overgenomen
- **Audio**: eigen SCC-waveform-stijl composities (de PSG/SCC-synthese-techniek is publiek-domein, de specifieke Konami-tracks niet)
- **Levels**: eigen ontwerp, eventueel "inspired-by"-niveau-structuren maar niet identiek

## Disassembly-output

De disassembly van originele ROMs leeft in `OrbitalEcho_Disasm` (private repo). Die output wordt in deze repo gebruikt als specificatie via:
- Verwijzingen in commentaar (geen verbatim)
- Data-formaten als YAML/RON-schema's (geen byte-dumps)
- State-machine descriptions in Markdown

## Voor bezoekers / forks / contributors

Als je deze repo cloned of forked: respecteer P-OE-01 t/m P-OE-08 (zie PRINCIPLES.md). Bij twijfel: verwijder content, niet committen.

## Bij DMCA-notice / juridische correspondentie

Contact: zie GitHub-profiel cpaglebbeek. Reactie binnen 5 werkdagen. Eventuele wijzigingen worden gelogd in CHANGELOG.md.

---

*Versie: 2026-06-01 v0.0.1. Wijzigingen aan dit document zijn een meta-event en vereisen expliciete commit met `legal:` prefix.*
