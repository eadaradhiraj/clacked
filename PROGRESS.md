# CLACKED! — Project Progress

**Last Updated:** 2026-11-29  
**Workspace:** `/home/edhiraj/Documents/projs/clacked`  
**Status:** Playable MVP built, verified, and committed locally as `bb4a07a` on `main` (**not yet pushed** to `origin` at `git@github-eadaradhiraj:eadaradhiraj/clacked.git`). Gameplay is **single-player only**: 1 human vs 3 bots (2P support removed).

---

## 1. Completed Work

### Project & Toolchain Setup
- Configured Rust/WASM crate in `Cargo.toml` (`edition = "2021"`, `crate-type = ["cdylib", "rlib"]`) with `glam 0.27.0`, `wasm-bindgen =0.2.130`, `js-sys 0.3.107`, `web-sys 0.3.107`, and `console_error_panic_hook 0.1.7`.
- Built WASM package into `pkg/` with `wasm-pack build --target web --no-opt` (~226 KB) and with the release command `wasm-pack build --target web` using bundled `wasm-opt` (~163 KB, **28% smaller**). The optimized build is committed. `pkg/` is tracked so static files can be served without a build step.
- Added usage documentation in `README.md`.
- Added a root `.gitignore` (ignores `target/`, logs, OS noise) and made the initial commit `bb4a07a`.

### Core Game Simulation (`src/`)
- **`src/rng.rs`**: Deterministic XorShift64 `Rng` used across simulation, spawning, and tests.
- **`src/types.rs`**: Core enums and data structures:
  - `CharacterId`: `Rivet` (balanced), `Biff` (agile), `Gloop` (heavyweight), `Toots` (bouncy striker).
  - `GameMode`: `StarGrab` (first to 25 stars; hits knock stars loose), `BattleRoyale` (`CLACK FEST`), `HotPotato` (pass ticking bomb).
  - `ArenaId`: `StudioChaos`, `LavaFoundry`, `FrostbiteRink`.
  - `WeaponKind`: `Mallet`, `BoxingGlove`, `Stapler`, `CherryBomb`, `HomingDuck`, `ShockHorn`, `Flyswatter`, `PowerRacket` (wide sweep that scatters extra stars), `BowlingBall` (rolling impact projectile).
  - `PowerupKind`: `SpeedBoost`, `Shield`, `StarMagnet`.
  - `PlayerInput`, `SoundEvent`, `Particle`, `ParticleKind`, `MatchPhase`.
- **`src/arena.rs`**: `Arena` definitions with circular/rectangular platforms, `SurfaceKind` (`Normal`, `Ice`, `BouncePad`, `Conveyor`), `Bumper` pillars, pulsing `LavaGeyser` hazards, and rotating `SweeperArm` obstacles.
- **`src/ai.rs`**: `compute_bot_input` driving AI bots to recover from stage edges, jump over sweepers, avoid telegraphing/erupting lava geysers, chase or flee the Hot Potato carrier, and pursue stars, weapon crates, and rivals.
- **`src/game.rs`**: `GameState` simulation (`tick`, `update_player`, `perform_attack`, `melee_sweep`, `apply_hit`, `resolve_player_collisions`, `update_hazards`, `update_hot_potato`, `update_projectiles`, `update_items`, `resolve_time_up`, `check_sudden_death_leader`) plus arena-specific stage-intro banners, falling stage-light hazards, and one-shot impact tracking.

### 3D Rendering, Audio & WASM Bindings
- **`src/renderer.rs`**: WebGL2 `Renderer` with GLSL ES 3.00 cel/hemisphere/rim-lit shader, procedural floor patterns (checkerboard, stripes, molten lava), procedural 3D meshes (`cube`, `cylinder`, `sphere`, `star`, `cone`, `ring`, `disc`) plus flat-shaded low-poly variants (`icosphere`, 6-sided cylinder, 5-sided cone) used for all contestants and held weapons, dynamic tracking camera with screen shake, contact drop shadows, articulated contestant models, powerup visuals, and particles.
- **`src/audio.rs`**: `AudioEngine` using Web Audio API oscillators and lowpass filter sweeps for 16 `SoundEvent` effects (`Punch`, `MalletHit`, `ZapHit`, `Jump`, `Bounce`, `Dash`, `StarPickup`, `MegaStarPickup`, `CratePickup`, `Shoot`, `Explosion`, `RingOut`, `HornBlast`, `BombTick`, `Whistle`, `Victory`).
- **`src/lib.rs`**: `ClackedEngine` `#[wasm_bindgen]` API (`new`, `start_match`, `start_attract`, `set_key`, `clear_keys`, `set_paused`, `set_muted`, `unlock_audio`, `step_and_render`) with single-player keyboard bindings, Web Gamepad API polling (first pad drives P1), and JSON HUD snapshots. The engine now models only one human + three bots (attract mode uses four bots).

### TV Game-Show Frontend
- **`index.html`, `styles.css`, `main.js`**: Full-viewport WebGL2 canvas with an animated attract-mode background battle, character/mode/arena selection menu (**1 human vs 3 bots only — 2P UI removed for now**) with match settings (round length, star target, bot difficulty), live 4-pod scoreboard HUD, match clock, Hot Potato bomb timer, announcer banner, pause modal, and victory podium.

---

## 2. Verification Results (as of 2026-11-29)
- **Unit Tests (`src/tests.rs`)**: `cargo test` passed **10 / 10** tests:
  - `all_arenas_have_valid_spawn_ground`
  - `bounce_pad_launches_player_upward`
  - `star_grab_wins_when_target_reached`
  - `melee_mallet_knocks_stars_out_of_target`
  - `hot_potato_transfers_bomb_on_contact`
  - `ai_simulation_runs_cleanly_for_hundreds_of_ticks`
  - `power_racket_sweep_knocks_stars_loose`
  - `stage_intro_banner_names_the_arena`
  - `bowling_ball_impact_hits_and_scatters_stars`
  - `falling_stage_light_slams_player`
- **WASM Builds**: Both `wasm-pack build --target web --no-opt` (~226 KB) and the release `wasm-pack build --target web` with `wasm-opt` (~170 KB) succeeded cleanly after the low-poly, match-settings, and new-content changes (only an informational wasm-pack version notice).
- **Browser Smoke Test**: Served via `python3 -m http.server` and checked in headless Chromium (`--enable-webgl --use-gl=angle --use-angle=swiftshader`). Menu renders the 4 `char-card` elements with no 2P controls; gameplay screenshots (unoptimized **and** optimized WASM) confirmed the faceted low-poly contestants and `YOU`/`BOT` HUD labels.
- **Mode/Arena Matrix**: Automated headless pass over all **9 combinations** (3 modes × 3 arenas): each showed the correct mode pill, visible HUD, and 4 scoreboard pods, with zero console errors or exceptions.
- **Match Settings**: Headless check with 60s / ★15 / Mean Bots confirmed the HUD clock (`60.0s`) and score (`★ 0 / 15`) reflect the chosen settings, with zero console errors.
- **New Content**: Headless load of the 9-weapon build produced zero console errors across all three arenas, with visible stage-light warning rings; intro banners, bowling-ball impacts and falling-light hits are verified deterministically by `stage_intro_banner_names_the_arena`, `bowling_ball_impact_hits_and_scatters_stars`, and `falling_stage_light_slams_player` (headless rAF throttling freezes match time, so browser timing checks are unreliable). Manual play-testing with audio and a physical gamepad is still outstanding.

---

## 3. Pending / Next Steps
1. **Git**: Root `.gitignore` added, `pkg/` tracked, `target/` ignored. `main` is pushed to `origin/main`; current tip includes the new-content commit.
2. **Interactive Gameplay QA**: Manually play-test all 3 modes and 3 arenas in single-player (PvE) with keyboard and gamepad inputs in a desktop browser with audio enabled.
3. **Future Enhancements (Optional — match settings now implemented)**:
   - Still more *Whacked!*-style weapons/hazards (Power Racket, Strike Ball, stage lights and stage intros now implemented).
   - Online multiplayer via WebRTC/WebSockets.
   - ~~Match settings customization (time limit, star target, bot difficulty)~~ — implemented.
