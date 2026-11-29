pub mod ai;
pub mod arena;
pub mod game;
pub mod rng;
pub mod types;

#[cfg(target_arch = "wasm32")]
pub mod audio;
#[cfg(target_arch = "wasm32")]
pub mod renderer;

#[cfg(test)]
mod tests;

#[cfg(target_arch = "wasm32")]
mod wasm_app {
    use std::collections::HashSet;
    use std::fmt::Write;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Gamepad, HtmlCanvasElement};

    use crate::audio::AudioEngine;
    use crate::game::{GameState, MatchConfig, MAX_PLAYERS};
    use crate::renderer::Renderer;
    use crate::types::{ArenaId, BotDifficulty, CharacterId, GameMode, MatchPhase, PlayerInput};

    #[wasm_bindgen]
    pub struct ClackedEngine {
        renderer: Renderer,
        audio: AudioEngine,
        state: GameState,
        keys: HashSet<String>,
        paused: bool,
        attract_mode: bool,
    }

    #[wasm_bindgen]
    impl ClackedEngine {
        #[wasm_bindgen(constructor)]
        pub fn new(canvas_id: &str) -> Result<ClackedEngine, JsValue> {
            console_error_panic_hook::set_once();
            let window = web_sys::window().ok_or("no window")?;
            let document = window.document().ok_or("no document")?;
            let el = document
                .get_element_by_id(canvas_id)
                .ok_or("canvas element not found")?;
            let canvas: HtmlCanvasElement = el.dyn_into()?;
            let renderer = Renderer::new(&canvas).map_err(|e| JsValue::from_str(&e))?;
            let audio = AudioEngine::new();

            // Start an all-AI attract battle behind the title menu!
            let seed = (js_sys::Math::random() * 1e12) as u64 + 1;
            let cfg = MatchConfig {
                mode: GameMode::StarGrab,
                arena: ArenaId::StudioChaos,
                attract: true,
                ..Default::default()
            };
            let state = GameState::new(cfg, seed);

            Ok(ClackedEngine {
                renderer,
                audio,
                state,
                keys: HashSet::new(),
                paused: false,
                attract_mode: true,
            })
        }

        pub fn unlock_audio(&mut self) {
            self.audio.unlock();
        }

        pub fn set_muted(&mut self, muted: bool) {
            self.audio.muted = muted;
        }

        pub fn set_paused(&mut self, paused: bool) {
            self.paused = paused;
        }

        pub fn start_match(
            &mut self,
            mode: u8,
            arena: u8,
            time_limit: f32,
            star_target: u8,
            bot_difficulty: u8,
            c0: u8,
            c1: u8,
            c2: u8,
            c3: u8,
        ) {
            self.audio.unlock();
            let seed = (js_sys::Math::random() * 1e12) as u64 + 1;
            let cfg = MatchConfig {
                mode: GameMode::from_u8(mode),
                arena: ArenaId::from_u8(arena),
                attract: false, // one human (P1) versus three bots
                characters: [
                    CharacterId::from_u8(c0),
                    CharacterId::from_u8(c1),
                    CharacterId::from_u8(c2),
                    CharacterId::from_u8(c3),
                ],
                time_limit: time_limit.max(10.0).min(600.0),
                star_target: star_target.max(1) as u32,
                bot_difficulty: BotDifficulty::from_u8(bot_difficulty),
            };
            self.state = GameState::new(cfg, seed);
            self.paused = false;
            self.attract_mode = false;
        }

        pub fn start_attract(&mut self, arena: u8) {
            let seed = (js_sys::Math::random() * 1e12) as u64 + 1;
            let cfg = MatchConfig {
                mode: GameMode::StarGrab,
                arena: ArenaId::from_u8(arena),
                attract: true,
                ..Default::default()
            };
            self.state = GameState::new(cfg, seed);
            self.paused = false;
            self.attract_mode = true;
        }

        pub fn set_key(&mut self, code: &str, down: bool) {
            if down {
                self.keys.insert(code.to_string());
            } else {
                self.keys.remove(code);
            }
        }

        pub fn clear_keys(&mut self) {
            self.keys.clear();
        }

        pub fn step_and_render(&mut self, dt_sec: f32, width: u32, height: u32) -> String {
            let dt = dt_sec.clamp(0.001, 0.05);
            if !self.paused {
                let input = self.collect_inputs();
                self.state.tick(dt, &input);

                if self.attract_mode && self.state.phase == MatchPhase::Finished {
                    let next_arena = ((self.state.config.arena as u8) + 1) % 3;
                    self.start_attract(next_arena);
                }
            }

            for sfx in self.state.drain_sounds() {
                if !self.attract_mode {
                    self.audio.play(sfx);
                }
            }

            self.renderer.render(&self.state, width, height, dt);
            self.hud_json()
        }

        fn collect_inputs(&self) -> PlayerInput {
            let has = |k: &str| self.keys.contains(k);
            let mut input = PlayerInput::default();

            // Single human player: keyboard
            if has("KeyA") || has("ArrowLeft") {
                input.move_x -= 1.0;
            }
            if has("KeyD") || has("ArrowRight") {
                input.move_x += 1.0;
            }
            if has("KeyW") || has("ArrowUp") {
                input.move_z -= 1.0;
            }
            if has("KeyS") || has("ArrowDown") {
                input.move_z += 1.0;
            }
            input.jump = has("Space") || has("KeyK");
            input.attack = has("KeyF") || has("KeyJ") || has("KeyZ");
            input.dash = has("KeyG") || has("ShiftLeft") || has("KeyX");

            // The first connected gamepad also drives the single player
            if let Some(win) = web_sys::window() {
                if let Ok(pads) = win.navigator().get_gamepads() {
                    let val = pads.get(0);
                    if !val.is_null() && !val.is_undefined() {
                        if let Ok(gp) = val.dyn_into::<Gamepad>() {
                            let axes = gp.axes();
                            let ax = axes.get(0).as_f64().unwrap_or(0.0) as f32;
                            let az = axes.get(1).as_f64().unwrap_or(0.0) as f32;
                            if ax.abs() > 0.2 {
                                input.move_x = ax;
                            }
                            if az.abs() > 0.2 {
                                input.move_z = az;
                            }
                            let btns = gp.buttons();
                            let pressed = |idx: u32| -> bool {
                                btns.get(idx)
                                    .dyn_into::<web_sys::GamepadButton>()
                                    .map(|b| b.pressed())
                                    .unwrap_or(false)
                            };
                            if pressed(0) {
                                input.jump = true;
                            }
                            if pressed(2) || pressed(1) {
                                input.attack = true;
                            }
                            if pressed(3) || pressed(5) || pressed(7) {
                                input.dash = true;
                            }
                        }
                    }
                }
            }

            input
        }

        fn hud_json(&self) -> String {
            let phase = match self.state.phase {
                MatchPhase::Intro => "intro",
                MatchPhase::Playing => "playing",
                MatchPhase::Finished => "finished",
            };
            let mut out = String::with_capacity(768);
            let _ = write!(
                out,
                "{{\"phase\":\"{}\",\"mode\":{},\"arena\":{},\"time\":{:.1},\"bombTimer\":{:.1},\"suddenDeath\":{},\"starTarget\":{},\"banner\":{:?},\"bannerActive\":{},\"winner\":{},\"players\":[",
                phase,
                self.state.config.mode as u8,
                self.state.config.arena as u8,
                self.state.time_remaining,
                self.state.bomb_timer,
                self.state.sudden_death,
                self.state.config.star_target,
                self.state.banner_text,
                self.state.banner_timer > 0.0,
                match self.state.winner {
                    Some(w) => w as i32,
                    None => -1,
                }
            );
            for i in 0..MAX_PLAYERS {
                let p = &self.state.players[i];
                let stats = p.character.stats();
                let (wname, wammo) = match p.weapon {
                    Some((w, a)) => (w.name(), a),
                    None => ("FISTS", 0),
                };
                let pname = match p.powerup {
                    Some((pw, _)) => pw.name(),
                    None => "",
                };
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(
                    out,
                    "{{\"index\":{},\"name\":\"{}\",\"charId\":{},\"human\":{},\"hp\":{:.0},\"stars\":{},\"kos\":{},\"deaths\":{},\"score\":{},\"alive\":{},\"hasBomb\":{},\"weapon\":\"{}\",\"ammo\":{},\"powerup\":\"{}\"}}",
                    p.index,
                    stats.name,
                    p.character as u8,
                    match p.human_slot {
                        Some(s) => s as i32,
                        None => -1,
                    },
                    p.hp,
                    p.stars,
                    p.kos,
                    p.deaths,
                    self.state.score_for(p),
                    p.alive,
                    p.has_bomb,
                    wname,
                    wammo,
                    pname
                );
            }
            out.push_str("]}");
            out
        }
    }
}
