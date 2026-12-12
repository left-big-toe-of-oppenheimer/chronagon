# AGENTS.md — CHRONAGON Context & Architecture Handoff

> Compact, high-signal reference for agents resuming work on **CHRONAGON**.

## 1. Project Identity & Locked Design
- **Name**: **CHRONAGON** (*Chronos* [time] + *Agon* [Greek arena/contest]).
- **Platform & Stack**: Native Linux, **Rust (edition 2024)** + **SDL3 (`sdl3 0.23.0`, system `libSDL3.so` 3.4.22 via `use-pkg-config`)**. Zero mouse required.
- **Core Gameplay**:
  - **Single-screen full-map arena** (1920×1080 logical canvas, letterboxed): 17 interconnected nodes (4 Foundries, 4 Bell-Shrines, 2 Bridge-Valves, 2 Gate-Locks, 4 Anchor Pylons, 1 Central Loom) + dynamic **Sluice-Bridges** and **Iron Gates**.
  - **Piping Through Time**: Continuous 4-beat **Epoch Wheel** (*Dawn → Zenith → Dusk → Eclipse*, 3.5s/beat). Players link directional **Temporal Pipes** (`+0 LIVE`, `+1 ECHO`, `+2 ECHO`, `LOOP x4`) and dispatch **Couriers**, **Iron-Golems**, and **Pulse-Sparks** (which toggle bridges/gates/pylons).
  - **Civic Indexes & Victory/Collapse**: Weighted composite **Ascension Score** (`>= 88.0` wins, or highest at 7m cap, or last polity standing) across **DEM** (Democracy), **HDI** (Human Development), **GCI** (Good-Realm), **STB** (Stability), + survival time.
    - `DEM < 25` → **Civic Riot** (visual crimson sparks + random keyboard action misfires).
    - `STB <= 0` → **Collapse** (elimination).
  - **Dynamic Greater Events**: Periodic co-op shifts (*Abyssal Breach*, *Pendulum Stall*, *Gilded Warden*) that become everyone's shared objective.
  - **Phone Companion (Embedded HTTP + WebSocket + QR)**:
    - **Visual Loom**: Immediate upgrades continuously reflected on the main screen (*Gilded Conduits*, *Civic Lanterns*, *Twin-Weave Loom*, *Iron Bastion*).
    - **Hidden Ledger**: Secret upgrades (*Clandestine Extraction*, *Shadow Mobilization*, *Silent Reserves*); rivals only see the effects.
    - **Hidden Stockpile**: Privately charge up to 5× *Sky-Lantern Fireworks* or *Starfall Choir*, then **UNLEASH ALL** at once.
    - **Consumable Forge**: Fantasy/metaphorical consumables (*Explosive Iron Rain*, *World-Tremor*, *Gilded Firework Salvo*, *Epoch-Slip*) bought on phone → thrown in-arena via keyboard (`C` / `Shift`).
    - **Personal Objectives**: Private rotating objectives on phone that boost or trade off Civic Indexes.
- **Visuals & Audio**: Silksong-inspired 2D PNG sprite sheets (`assets/sprites/` + `assets/sprites.json`) + procedural synthesized SDL3 audio (`src/audio.rs`).

## 2. File Map
```
Cargo.toml                 # Dependencies: sdl3, hecs, evdev, axum, tokio, qrcode, image, serde, rand, local-ip-address
play.sh                    # Linux launcher: ensures /dev/input/event* access & temporarily pauses/restores keyd
README.md                  # User-facing build, multi-keyboard, and controls guide
web/index.html             # Mobile-first Phone Companion UI (embedded via include_str! in src/net.rs)
assets/sprites.json        # Sprite sheet manifest
assets/sprites/*.png       # Generated 2D sprite sheets (weavers, units, structures, warden)
src/bin/gen_sprites.rs     # Procedural Silksong-style PNG sprite sheet generator
src/main.rs                # SDL3 init, 60 Hz fixed-timestep loop, lobby/match/gameover routing
src/input.rs               # Unified input layer: Linux evdev multi-KB + split-KB fallback + Remote Laptop/Browser WS keyboard
src/audio.rs               # Real-time procedural SDL3 AudioCallback<f32> synth
src/net.rs                 # Embedded Axum HTTP + WebSocket server (:8787, / & /kb) + QR matrix generator + key-release on disconnect
src/render/mod.rs          # Layered 2D SDL3 renderer (lobby QR cards, arena, pipes, sprites, HUD, overlays)
src/render/font.rs         # Built-in 5x7 bitmap font renderer (zero external TTF dependency)
src/sim/mod.rs             # Master GameSim (hecs::World), tactical keyboard cursors, riot misfires, phone commands, unit tests
src/sim/ecs.rs             # hecs ECS components (Pos, Vel, Owner, Role, Carry, Health, Task) & autonomous Harvester/Rally/Swarm systems
src/sim/arena.rs           # 17 nodes, Sluice-Bridges, Iron Gates, collision blocking
src/sim/pipes.rs           # EpochWheel, TemporalPipe, TemporalCocoon, ActiveUnit, PipeMode, UnitKind
src/sim/civic.rs           # CivicIndexes, critical lines, PersonalObjective
src/sim/abilities.rs       # Branching Ability Tree, Hidden Stockpiles, Keyboard Consumables
src/sim/events.rs          # GreaterEvent (AbyssalBreach, PendulumStall, GildedWarden)
```

## 3. Build, Test & Run
```bash
cargo test --bin chronagon           # 4 unit tests (pipes/bridges, phone tree/stockpile/consumables, riots/collapse, greater events)
cargo build --release --bin chronagon
./play.sh                            # Recommended launch on this machine (handles evdev + keyd)
cargo run --bin gen_sprites          # Regenerate PNG sprite sheets if edited
```
Headless smoke test:
```bash
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy ./target/release/chronagon
```

## 4. Machine-Specific Linux Multi-Keyboard Notes
- User `luigi` is in `/etc/group` for `input` (activates on re-login; `play.sh` uses `setfacl` for immediate access).
- `keyd` is installed and active with `[ids] *` in `/etc/keyd/default.conf`, which holds `EVIOCGRAB` on physical keyboards (`AT Translated Set 2 keyboard` + `PIXART HP 230 Wireless Keyboard`) and merges them into `keyd virtual keyboard`.
- `src/input.rs` filters out virtual/keyd/consumer-control devices and warns if `keyd` is active. `play.sh` stops `keyd` during play and restores it via `trap` on exit.

## 5. Git & Conventions
- Repo initialized on `main` (`.gitignore` ignores `/target/`, tracks `Cargo.lock`; `.gitattributes` enforces LF and binary PNGs).
- Keep commits small, conventional (`feat:`, `fix:`, `docs:`), and verify `cargo test --bin chronagon` + `cargo build --release --bin chronagon` before committing.

## 6. Good Next Extension Points
- Add dedicated higher-res hand-painted/AI sprite art into `assets/sprites/` (drop-in via `assets/sprites.json`).
- Add keyboard-based aiming reticle or directional throw for `IronRain` / `WorldTremor`.
- Add phone Timeline Sequencer (per-beat auto-dispatch scheduling on `CycleLoop` / `Echo` pipes).
- Add more Greater Events and match-end statistics graphs.
