# CHRONAGON (*Chronos* + *Agon*)

A native Linux **Rust + SDL3** single-screen couch/co-op strategic arena game played on **one monitor with multiple physical keyboards (no mouse)** plus **per-player Phone Companions via Browser + QR Code**.

---

## Features

- **Single-Screen Full-Map Arena**: All 17 interconnected nodes (Foundries, Bell-Shrines, Bridge-Valves, Gate-Locks, Anchor Pylons, and the Central Loom) are visible at once.
- **Piping Through Time**: Link directional **Temporal Pipes** (`+0 LIVE`, `+1 ECHO`, `+2 ECHO`, `LOOP x4`) synchronized to the 4-beat **Epoch Wheel** (*Dawn → Zenith → Dusk → Eclipse*). Dispatch **Couriers**, **Iron-Golems**, and **Pulse-Sparks** to dynamically raise/lower Sluice-Bridges and open/seal Iron Gates.
- **True Linux Multi-Keyboard (`evdev`) + Split-Keyboard Fallback**:
  - Automatically detects plugged-in USB/Bluetooth keyboards via `/dev/input/event*` so each keyboard controls its own Weaver.
  - Automatically falls back to **Split-Keyboard Mode** on a single keyboard (press `F2` in the lobby to toggle).
- **Phone Companion (Embedded Web Server + Scannable QR Codes)**:
  - Scan your player's QR code in the lobby (or press `F1` mid-match) to open your private console on your phone:
    - **Visual Loom (Immediate Visual Upgrades)**: Continuously integrate into live game visuals (*Gilded Conduits*, *Civic Lanterns*, *Twin-Weave Loom*, *Iron Bastion*).
    - **Hidden Ledger (Stealth Upgrades)**: Secretly boost income, troop surges, or charge speed—rivals only see the sudden effects!
    - **Hidden Stockpile (Charge & Unleash All)**: Secretly stack up to 5× *Sky-Lantern Fireworks* or *Starfall Choir*, then unleash the entire salvo at once.
    - **Consumable Forge (Thrown via Keyboard)**: Craft *Explosive Iron Rain*, *World-Tremor*, *Gilded Firework Salvo*, or *Epoch-Slip* on your phone and throw them directly in the arena with your keyboard!
- **Civic Indexes & Democracy Riots**: Victory and collapse depend on a composite blend of **DEM** (Democracy), **HDI** (Human Development), **GCI** (Good-Realm Index), **STB** (Stability), and survival time. Dropping `DEM < 25` triggers **Civic Riots** with visual sparks and random keyboard action misfires!
- **Dynamic Greater Events**: Periodically shifts the arena into shared cooperative crises (*The Abyssal Breach*, *The Pendulum Stall*, *The Gilded Warden*).
- **Procedural SDL3 Audio**: Synthesized epoch bells, silk chimes, firework bursts, earthquakes, riot alarms, and event horns.
- **Swappable 2D Sprites**: Silksong-inspired PNG sprite sheets in `assets/sprites/` described by `assets/sprites.json`.

---

## Build & Run on Linux

### Prerequisites
- Rust toolchain (`rustc` + `cargo`)
- `SDL3` development library (`libSDL3.so` + `pkg-config` for `sdl3`)

### Compile & Launch (Recommended for Multi-Keyboard)
```bash
# Automatically grants evdev access, pauses keyd if running (and restores it on exit), and launches:
./play.sh
```

Or run directly with Cargo:
```bash
# Regenerate default 2D PNG sprite sheets (already included in assets/sprites/)
cargo run --bin gen_sprites

# Build & run CHRONAGON (release mode recommended)
cargo run --release --bin chronagon
```

### Using a 2nd Laptop as a Keyboard (Over Wi-Fi, Ethernet, USB-Tether, or Bluetooth PAN)
Do **not** plug a passive USB-A to USB-A cable between two laptops (both ports are USB hosts). Instead, open the host's Player URL in any browser on the 2nd laptop:
```
http://<HOST_LAN_IP>:8787/?p=1
```
(Replace `p=1` with `p=0..3` for Players 1–4.) **Remote Laptop Keyboard Mode** auto-enables on desktop browsers, giving the 2nd laptop full `WASD` + `Space`/`R`/`Q`/`E`/`C` control over local WebSocket (~1–5 ms latency) alongside the live Ability Tree & Stockpile console — zero install, zero `sudo`, and zero `keyd` conflicts!

### Enabling True Multi-Keyboard (`evdev`) on Linux
Linux restricts reading `/dev/input/event*` to the `input` group, and keyboard remappers like `keyd` hold an exclusive `EVIOCGRAB` that merges all physical keyboards into one virtual keyboard. Using `./play.sh` handles both automatically (temporarily pausing `keyd` during play and restoring it on exit). For manual setup:
```bash
sudo usermod -aG input "$USER"
```
Log out and log back in (or reboot), plug in your keyboards, and launch CHRONAGON. Without `input` group permissions (or with only 1 keyboard), the game automatically uses **Split-Keyboard Mode**.

---

## Controls (No Mouse!)

### Multi-Keyboard Mode (Per Physical Keyboard)
| Action | Keys |
| :--- | :--- |
| Move Weaver | `W A S D` or `Arrow Keys` |
| Link / Complete Temporal Pipe | `Space` or `Enter` |
| Dispatch Unit / Pulse into Pipe | `R` or `F` |
| Cycle Pipe Time Mode (`+0`/`+1`/`+2`/`Loop`) | `Q` |
| Cycle Unit Type (`Courier`/`Golem`/`Pulse`) | `E` |
| Throw Phone-Forged Consumable | `C` or `Shift` |

### Split-Keyboard Mode (1 Keyboard, 2 Players)
- **Player 1**: `WASD` move · `Space` link pipe · `R`/`F` dispatch · `Q` pipe mode · `E` unit · `C` throw consumable
- **Player 2**: `Arrows` move · `Enter` link pipe · `.`/`/` dispatch · `N` pipe mode · `M` unit · `Right Shift`/`,` throw consumable

### Global Shortcuts
- `1`–`4` (Lobby): Toggle players 1–4 active/inactive
- `Enter` / `Space` (Lobby): Start match
- `F1`: Toggle Phone QR Code overlay mid-match
- `F2`: Toggle Split-Keyboard vs. Multi-Keyboard (`evdev`)
- `F11`: Toggle fullscreen
- `Esc`: Return to lobby / quit
