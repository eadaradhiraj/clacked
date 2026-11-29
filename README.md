# CLACKED!

A 3D prime-time arena party brawler inspired by the classic Xbox game **Whacked!**, built with **Rust**, **WebAssembly**, **WebGL2**, and **Web Audio API**.

## Features
- **4 Distinct Contestants**:
  - **RIVET** (Wind-Up Tin Bot) — Balanced speed & knockback resistance
  - **BIFF** (Hyper Plush Bunny) — High speed & jump height
  - **GLOOP** (Bio-Sludge Tank) — Heavyweight knockback resistance
  - **TOOTS** (Prime-Time Menace) — Bouncy all-rounder
- **3 Game-Show Modes**:
  - **Star Grab**: Collect 25 stars before the clock runs out — whack opponents to knock their stars loose!
  - **Clack Fest**: Pure KO brawl — ring-out rivals or deplete their HP.
  - **Hot Potato**: Pass the ticking Mega-Bomb before it detonates!
- **3 Interactive Arenas**:
  - **Studio Chaos**: Raised central prize dais, rotating sweeper arm, corner bounce pads, and dropping stage lights.
  - **Lava Foundry**: Conveyor belts, outer bridge islands, central bumper, erupting lava geysers, and a dropping stage light.
  - **Frostbite Rink**: Slippery ice physics, four pinball bumpers, a rotating sweeper bar, and two dropping stage lights.
- **9 Weapons + 3 Powerups**: Mega Mallet, Spring Glove, Rapid Stapler, Cherry Bomb, Homing Duck, Blast Horn, Zap Swatter, Power Racket, Strike Ball + Turbo Juice, Star Shield, and Star Magnet.
- **Stage Intros**: arena-specific opening banners ("LIVE FROM STUDIO CHAOS!", "WELCOME TO THE FOUNDRY!", "ICE-ICE, BABY!").
- **1 Player vs 3 AI Bots** (PvE) with **Gamepad API** support. 2-player local mode is disabled for now.
- **Match Settings**: round length (60/90/120s), Star Grab target (15/25/40 stars), and bot difficulty (Chill/Normal/Mean).

## Build & Run

```bash
# Run simulation unit tests
cargo test

# Build the WebAssembly package
wasm-pack build --target web

# Serve locally (ES modules require an HTTP server)
python3 -m http.server 8080
```

Then open `http://localhost:8080` in a WebGL2-capable browser.
