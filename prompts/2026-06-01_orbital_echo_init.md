---
date: 2026-06-01
session_type: newp
resume: orbital_echo_v0_0_2_dependency_baseline
status: closed
project: OrbitalEcho
trigger: newp "Gradius Lives!" remake — Konami Nemesis-familie decompilen
---

# Sessie 2026-06-01 — OrbitalEcho v0.0.1-Jarvis init

## Trigger

newp-prompt door Christian. Volledige WhatIf doorlopen, alle 8 beslispunten vastgelegd. Skeleton aangemaakt.

## Beslispunten samengevat

- BP-1 scope: A — strict Nemesis-familie (4 ROMs)
- BP-3 doel: β native Rust + cheat-engine + level-editor
- BP-4 publicatie: hybride split (public engine, private disasm)
- BP-5 naam: OrbitalEcho (werknaam intern: "Gradius Lives!")
- BP-6 meta-positie: Meta_Gaming sub-master
- BP-7 licentie: AGPL-3.0 public, proprietary private
- BP-8 SteamDeckMSX: geen runtime-koppeling

## Skeleton aangemaakt

5 crates (`core`, `runtime`, `editor`, `cheat`, `shared-data`) met minimale stubs + unit-tests. Docs: README, LEGAL, PRINCIPLES, ARCHITECTURE, ROADMAP, STATUS, CHANGELOG, CLAUDE.

## Volgende stap

v0.0.2 — dependency-baseline (sdl2, egui, serde, ron, cpal) + CI groen + `cargo check` skeleton bewijst de stack.

## Trigger om te hervatten

- "verder met OrbitalEcho v0.0.2 — dependency-baseline + CI groen"
