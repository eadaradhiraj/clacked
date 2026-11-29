use glam::{Vec2, Vec3};

use crate::ai::{compute_bot_input, AiItemView, AiTargetView};
use crate::arena::{Arena, SurfaceKind};
use crate::rng::Rng;
use crate::types::{
    ArenaId, BotDifficulty, CharacterId, GameMode, MatchPhase, Particle, ParticleKind, PickupKind,
    PlayerInput, PowerupKind, SoundEvent, WeaponKind,
};

pub const MAX_PLAYERS: usize = 4;
pub const STAR_WIN_TARGET: u32 = 25;
pub const MATCH_DURATION: f32 = 90.0;

#[derive(Clone, Debug)]
pub struct Player {
    pub index: usize,
    pub character: CharacterId,
    pub human_slot: Option<u8>, // Some(0) = P1, Some(1) = P2, None = AI Bot
    pub pos: Vec3,
    pub vel: Vec3,
    pub facing: f32, // yaw radians (0 = +Z)
    pub hp: f32,
    pub stars: u32,
    pub kos: u32,
    pub deaths: u32,
    pub weapon: Option<(WeaponKind, u8)>,
    pub powerup: Option<(PowerupKind, f32)>,
    pub attack_timer: f32,
    pub attack_cooldown: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub stun_timer: f32,
    pub hit_flash: f32,
    pub invuln_timer: f32,
    pub grounded: bool,
    pub anim_phase: f32,
    pub squash: f32, // >1 stretched vertically, <1 squashed
    pub alive: bool,
    pub respawn_timer: f32,
    pub last_hit_by: Option<usize>,
    pub last_hit_timer: f32,
    pub has_bomb: bool,
    pub bomb_pass_cooldown: f32,
    pub jump_was_pressed: bool,
    pub attack_was_pressed: bool,
    pub dash_was_pressed: bool,
}

impl Player {
    pub fn new(index: usize, character: CharacterId, human_slot: Option<u8>, spawn: Vec3) -> Self {
        Self {
            index,
            character,
            human_slot,
            pos: spawn,
            vel: Vec3::ZERO,
            facing: 0.0,
            hp: 100.0,
            stars: 0,
            kos: 0,
            deaths: 0,
            weapon: None,
            powerup: None,
            attack_timer: 0.0,
            attack_cooldown: 0.0,
            dash_timer: 0.0,
            dash_cooldown: 0.0,
            stun_timer: 0.0,
            hit_flash: 0.0,
            invuln_timer: 1.5,
            grounded: false,
            anim_phase: index as f32 * 1.1,
            squash: 1.0,
            alive: true,
            respawn_timer: 0.0,
            last_hit_by: None,
            last_hit_timer: 0.0,
            has_bomb: false,
            bomb_pass_cooldown: 0.0,
            jump_was_pressed: false,
            attack_was_pressed: false,
            dash_was_pressed: false,
        }
    }

    pub fn has_shield(&self) -> bool {
        matches!(self.powerup, Some((PowerupKind::Shield, _)))
    }

    pub fn has_speed(&self) -> bool {
        matches!(self.powerup, Some((PowerupKind::SpeedBoost, _)))
    }

    pub fn has_magnet(&self) -> bool {
        matches!(self.powerup, Some((PowerupKind::StarMagnet, _)))
    }

    pub fn radius(&self) -> f32 {
        match self.character {
            CharacterId::Gloop => 0.72,
            CharacterId::Biff => 0.56,
            _ => 0.62,
        }
    }
}

#[derive(Clone, Debug)]
pub struct StarItem {
    pub pos: Vec3,
    pub vel: Vec3,
    pub value: u32, // 1 = gold star, 5 = mega rainbow star
    pub life: f32,
    pub bob_phase: f32,
    pub pickup_delay: f32,
}

#[derive(Clone, Debug)]
pub struct CrateItem {
    pub pos: Vec3,
    pub kind: PickupKind,
    pub bob_phase: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectileKind {
    Staple,
    CherryBomb,
    HomingDuck,
    BoxingGloveFist,
    BowlingBall,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub pos: Vec3,
    pub vel: Vec3,
    pub owner: usize,
    pub kind: ProjectileKind,
    pub radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub origin: Vec3,
}

#[derive(Clone, Debug)]
pub struct MatchConfig {
    pub mode: GameMode,
    pub arena: ArenaId,
    pub attract: bool, // title-screen battle with four bots; otherwise P1 human + 3 bots
    pub characters: [CharacterId; MAX_PLAYERS],
    pub time_limit: f32,
    pub star_target: u32,
    pub bot_difficulty: BotDifficulty,
}

impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            mode: GameMode::StarGrab,
            arena: ArenaId::StudioChaos,
            attract: false,
            characters: CharacterId::ALL,
            time_limit: MATCH_DURATION,
            star_target: STAR_WIN_TARGET,
            bot_difficulty: BotDifficulty::Normal,
        }
    }
}

pub struct GameState {
    pub config: MatchConfig,
    pub arena: Arena,
    pub players: Vec<Player>,
    pub stars: Vec<StarItem>,
    pub crates: Vec<CrateItem>,
    pub projectiles: Vec<Projectile>,
    pub particles: Vec<Particle>,
    pub sounds: Vec<SoundEvent>,
    pub phase: MatchPhase,
    pub match_time: f32,
    pub time_remaining: f32,
    pub intro_timer: f32,
    pub intro_banner_shown: bool,
    pub banner_text: String,
    pub banner_timer: f32,
    pub screen_shake: f32,
    pub bomb_timer: f32,
    pub bomb_tick_accum: f32,
    pub drop_light_last_hit: Vec<f32>,
    pub star_spawn_timer: f32,
    pub crate_spawn_timer: f32,
    pub winner: Option<usize>,
    pub sudden_death: bool,
    pub rng: Rng,
}

impl GameState {
    pub fn new(config: MatchConfig, seed: u64) -> Self {
        let time_limit = config.time_limit;
        let arena = Arena::new(config.arena);
        let drop_light_count = arena.drop_lights.len();
        let mut players = Vec::with_capacity(MAX_PLAYERS);
        for i in 0..MAX_PLAYERS {
            let human_slot = if !config.attract && i == 0 { Some(0) } else { None };
            players.push(Player::new(
                i,
                config.characters[i],
                human_slot,
                arena.spawn_points[i],
            ));
        }

        let mut rng = Rng::new(seed);
        let initial_bomb_holder = rng.range_usize(MAX_PLAYERS);
        if config.mode == GameMode::HotPotato {
            players[initial_bomb_holder].has_bomb = true;
        }

        let mut state = Self {
            config,
            arena,
            players,
            stars: Vec::new(),
            crates: Vec::new(),
            projectiles: Vec::new(),
            particles: Vec::new(),
            sounds: Vec::new(),
            phase: MatchPhase::Intro,
            match_time: 0.0,
            time_remaining: time_limit,
            intro_timer: 1.8,
            intro_banner_shown: false,
            banner_text: "GET READY TO CLACK!".to_string(),
            banner_timer: 1.8,
            screen_shake: 0.0,
            bomb_timer: 13.0,
            bomb_tick_accum: 0.0,
            drop_light_last_hit: vec![0.0; drop_light_count],
            star_spawn_timer: 0.4,
            crate_spawn_timer: 1.2,
            winner: None,
            sudden_death: false,
            rng,
        };

        // Pre-seed a few crates and stars so action starts immediately
        for _ in 0..3 {
            state.spawn_crate();
        }
        if state.config.mode == GameMode::StarGrab {
            for _ in 0..7 {
                state.spawn_star(false);
            }
        }
        state.sounds.push(SoundEvent::Whistle);
        state
    }

    pub fn set_banner(&mut self, text: impl Into<String>, duration: f32) {
        self.banner_text = text.into();
        self.banner_timer = duration;
    }

    pub fn tick(&mut self, dt: f32, input: &PlayerInput) {
        let dt = dt.clamp(0.001, 0.05);
        self.match_time += dt;
        self.screen_shake = (self.screen_shake - dt * 2.8).max(0.0);

        if self.banner_timer > 0.0 {
            self.banner_timer = (self.banner_timer - dt).max(0.0);
        }

        self.update_particles(dt);

        match self.phase {
            MatchPhase::Intro => {
                self.intro_timer -= dt;
                if !self.intro_banner_shown && self.intro_timer <= 0.95 {
                    self.intro_banner_shown = true;
                    let intro_line = match self.config.arena {
                        ArenaId::StudioChaos => "LIVE FROM STUDIO CHAOS!",
                        ArenaId::LavaFoundry => "WELCOME TO THE FOUNDRY!",
                        ArenaId::FrostbiteRink => "ICE-ICE, BABY!",
                    };
                    self.set_banner(intro_line, 1.0);
                    self.sounds.push(SoundEvent::Whistle);
                }
                if self.intro_timer <= 0.0 {
                    self.phase = MatchPhase::Playing;
                    let start_msg = match self.config.mode {
                        GameMode::StarGrab => "GRAB 25 STARS!",
                        GameMode::BattleRoyale => "CLACK 'EM OUT!",
                        GameMode::HotPotato => "PASS THE MEGA BOMB!",
                    };
                    self.set_banner(start_msg, 1.8);
                    self.sounds.push(SoundEvent::Whistle);
                }
                return;
            }
            MatchPhase::Finished => {
                // Keep stars/particles gently bobbing in background
                return;
            }
            MatchPhase::Playing => {}
        }

        // Countdown timer
        if !self.sudden_death {
            self.time_remaining -= dt;
            if self.time_remaining <= 0.0 {
                self.time_remaining = 0.0;
                self.resolve_time_up();
                if self.phase == MatchPhase::Finished {
                    return;
                }
            }
        }

        // Gather inputs for all 4 slots (humans + AI)
        let ai_players: Vec<AiTargetView> = self
            .players
            .iter()
            .map(|p| AiTargetView {
                index: p.index,
                pos_x: p.pos.x,
                pos_y: p.pos.y,
                pos_z: p.pos.z,
                vel_x: p.vel.x,
                vel_z: p.vel.z,
                stars: p.stars,
                alive: p.alive,
                has_bomb: p.has_bomb,
                weapon: p.weapon.map(|(w, _)| w),
                grounded: p.grounded,
                attack_cooldown: p.attack_cooldown,
                dash_cooldown: p.dash_cooldown,
            })
            .collect();

        let mut ai_items: Vec<AiItemView> = self
            .stars
            .iter()
            .map(|s| AiItemView {
                x: s.pos.x,
                z: s.pos.z,
                is_mega_star: s.value >= 5,
                is_crate: false,
            })
            .collect();
        for c in &self.crates {
            ai_items.push(AiItemView {
                x: c.pos.x,
                z: c.pos.z,
                is_mega_star: false,
                is_crate: true,
            });
        }

        let mut inputs = [PlayerInput::default(); MAX_PLAYERS];
        for i in 0..MAX_PLAYERS {
            if self.players[i].human_slot.is_some() {
                inputs[i] = *input;
            } else {
                inputs[i] = compute_bot_input(
                    i,
                    &ai_players,
                    &ai_items,
                    &self.arena,
                    self.config.mode,
                    self.match_time,
                    self.config.bot_difficulty,
                );
            }
        }

        // Update players
        for i in 0..MAX_PLAYERS {
            self.update_player(i, dt, inputs[i]);
        }

        // Player-to-player collisions & Hot Potato pass
        self.resolve_player_collisions();

        // Arena hazards (sweeper arm & lava geysers)
        self.update_hazards(dt);

        // Hot Potato bomb countdown
        if self.config.mode == GameMode::HotPotato {
            self.update_hot_potato(dt);
        }

        // Projectiles
        self.update_projectiles(dt);

        // Spawning & pickup updates
        self.update_items(dt);

        // Check Star Grab instant victory
        if self.config.mode == GameMode::StarGrab {
            if let Some(p) = self
                .players
                .iter()
                .find(|p| p.stars >= self.config.star_target)
            {
                self.finish_match(p.index);
                return;
            }
        }

        // In Sudden Death, finish as soon as a single player pulls ahead
        if self.sudden_death {
            self.check_sudden_death_leader();
        }
    }

    fn check_sudden_death_leader(&mut self) {
        let mut best_score = i32::MIN;
        let mut leaders = Vec::new();
        for p in &self.players {
            let s = self.score_for(p);
            if s > best_score {
                best_score = s;
                leaders.clear();
                leaders.push(p.index);
            } else if s == best_score {
                leaders.push(p.index);
            }
        }
        if leaders.len() == 1 {
            self.finish_match(leaders[0]);
        }
    }

    fn update_player(&mut self, idx: usize, dt: f32, input: PlayerInput) {
        if !self.players[idx].alive {
            self.players[idx].respawn_timer -= dt;
            if self.players[idx].respawn_timer <= 0.0 {
                let sp = self.arena.spawn_points[idx];
                let (pos, col) = {
                    let p = &mut self.players[idx];
                    p.alive = true;
                    p.pos = sp + Vec3::new(0.0, 2.5, 0.0);
                    p.vel = Vec3::ZERO;
                    p.hp = 100.0;
                    p.invuln_timer = 2.0;
                    p.stun_timer = 0.0;
                    p.last_hit_by = None;
                    (p.pos, p.character.stats().primary_color)
                };
                Self::emit_burst(&mut self.particles, &mut self.rng, pos, col, 12, ParticleKind::Spark);
            }
            return;
        }

        let stats = self.players[idx].character.stats();
        let p = &mut self.players[idx];
        p.attack_timer = (p.attack_timer - dt).max(0.0);
        p.attack_cooldown = (p.attack_cooldown - dt).max(0.0);
        p.dash_timer = (p.dash_timer - dt).max(0.0);
        p.dash_cooldown = (p.dash_cooldown - dt).max(0.0);
        p.stun_timer = (p.stun_timer - dt).max(0.0);
        p.hit_flash = (p.hit_flash - dt * 4.5).max(0.0);
        p.invuln_timer = (p.invuln_timer - dt).max(0.0);
        p.bomb_pass_cooldown = (p.bomb_pass_cooldown - dt).max(0.0);
        p.squash += (1.0 - p.squash) * (dt * 12.0).min(1.0);

        if p.last_hit_timer > 0.0 {
            p.last_hit_timer -= dt;
            if p.last_hit_timer <= 0.0 {
                p.last_hit_by = None;
            }
        }

        if let Some((_, ref mut t)) = p.powerup {
            *t -= dt;
            if *t <= 0.0 {
                p.powerup = None;
            }
        }

        let move_vec = Vec2::new(input.move_x, input.move_z);
        let move_len = move_vec.length();
        let move_dir = if move_len > 0.05 {
            move_vec / move_len.max(1.0)
        } else {
            Vec2::ZERO
        };

        let speed_mult = if p.has_speed() { 1.48 } else { 1.0 }
            * if p.has_bomb { 1.16 } else { 1.0 };

        // Ground query before applying movement
        let ground = self.arena.ground_at(p.pos.x, p.pos.z, p.pos.y);
        let friction = match ground {
            Some((_, SurfaceKind::Ice)) => 2.3,
            Some(_) => self.arena.base_friction,
            None => 2.8,
        };

        if p.stun_timer <= 0.0 {
            if move_dir.length_squared() > 0.001 {
                let target_yaw = move_dir.x.atan2(move_dir.y);
                let mut diff = target_yaw - p.facing;
                while diff > std::f32::consts::PI {
                    diff -= std::f32::consts::TAU;
                }
                while diff < -std::f32::consts::PI {
                    diff += std::f32::consts::TAU;
                }
                p.facing += diff * (dt * 16.0).min(1.0);
            }

            let accel = if p.grounded {
                stats.move_speed * speed_mult * friction
            } else {
                stats.move_speed * speed_mult * 5.0
            };
            p.vel.x += move_dir.x * accel * dt;
            p.vel.z += move_dir.y * accel * dt;

            // Clamp normal run velocity unless dashing/knocked back
            let horiz_speed = Vec2::new(p.vel.x, p.vel.z).length();
            let max_run = stats.move_speed * speed_mult;
            if p.dash_timer <= 0.0 && horiz_speed > max_run {
                let damp = 1.0 - (dt * friction * 0.7).min(0.9);
                p.vel.x *= damp;
                p.vel.z *= damp;
            }
        }

        // Apply ground damping
        let damp = (-friction * dt).exp();
        if move_dir.length_squared() < 0.01 || p.stun_timer > 0.0 {
            p.vel.x *= damp;
            p.vel.z *= damp;
        }

        // Conveyor belt push
        if p.grounded {
            if let Some((_, SurfaceKind::Conveyor(push))) = ground {
                p.vel.x += push.x * dt * 8.0;
                p.vel.z += push.y * dt * 8.0;
            }
        }

        // Edge-triggered Jump
        let jump_pressed = input.jump && !p.jump_was_pressed;
        p.jump_was_pressed = input.jump;
        if jump_pressed && p.grounded && p.stun_timer <= 0.0 {
            p.vel.y = stats.jump_vel;
            p.grounded = false;
            p.squash = 1.32;
            self.sounds.push(SoundEvent::Jump);
            let pos = p.pos;
            Self::emit_burst(
                &mut self.particles,
                &mut self.rng,
                pos,
                [0.9, 0.9, 0.95],
                5,
                ParticleKind::Smoke,
            );
        }

        // Edge-triggered Dash Tackle
        let dash_pressed = input.dash && !p.dash_was_pressed;
        p.dash_was_pressed = input.dash;
        if dash_pressed && p.dash_cooldown <= 0.0 && p.stun_timer <= 0.0 {
            let dir = if move_dir.length_squared() > 0.05 {
                move_dir
            } else {
                Vec2::new(p.facing.sin(), p.facing.cos())
            };
            p.vel.x = dir.x * stats.dash_speed * speed_mult;
            p.vel.z = dir.y * stats.dash_speed * speed_mult;
            p.dash_timer = 0.24;
            p.dash_cooldown = 1.15;
            p.squash = 0.78;
            self.sounds.push(SoundEvent::Dash);
            let pos = p.pos + Vec3::new(0.0, 0.5, 0.0);
            Self::emit_burst(
                &mut self.particles,
                &mut self.rng,
                pos,
                stats.accent_color,
                8,
                ParticleKind::Spark,
            );
        }

        // Gravity & integration
        p.vel.y -= 29.0 * dt;
        p.pos += p.vel * dt;

        // Walk cycle animation
        let horiz = Vec2::new(p.vel.x, p.vel.z).length();
        if p.grounded && horiz > 0.6 {
            p.anim_phase += horiz * dt * 1.45;
        }

        // Ground collision
        if let Some((gy, surface)) = self.arena.ground_at(p.pos.x, p.pos.z, p.pos.y) {
            if p.pos.y <= gy && p.vel.y <= 0.0 {
                let was_airborne = !p.grounded && p.vel.y < -4.0;
                p.pos.y = gy;
                if surface == SurfaceKind::BouncePad {
                    p.vel.y = 17.5;
                    p.grounded = false;
                    p.squash = 1.45;
                    self.sounds.push(SoundEvent::Bounce);
                    let pos = p.pos;
                    Self::emit_burst(
                        &mut self.particles,
                        &mut self.rng,
                        pos,
                        [1.0, 0.3, 0.7],
                        10,
                        ParticleKind::Ring,
                    );
                } else {
                    p.vel.y = 0.0;
                    p.grounded = true;
                    if was_airborne {
                        p.squash = 0.76;
                    }
                }
            } else if p.pos.y > gy + 0.08 {
                p.grounded = false;
            }
        } else {
            p.grounded = false;
        }

        // Bumper collisions
        let p_rad = p.radius();
        for b in &self.arena.bumpers {
            if p.pos.y < b.pos.y + b.height && p.pos.y + 1.4 > b.pos.y {
                let delta = Vec2::new(p.pos.x - b.pos.x, p.pos.z - b.pos.z);
                let dist = delta.length();
                let min_d = p_rad + b.radius;
                if dist < min_d {
                    let n = if dist > 0.001 {
                        delta / dist
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    p.pos.x = b.pos.x + n.x * min_d;
                    p.pos.z = b.pos.z + n.y * min_d;
                    p.vel.x = n.x * b.bounce_force;
                    p.vel.z = n.y * b.bounce_force;
                    p.vel.y = p.vel.y.max(4.5);
                    p.squash = 0.72;
                    self.sounds.push(SoundEvent::Bounce);
                    let hit_pos = Vec3::new(p.pos.x, p.pos.y + 0.7, p.pos.z);
                    Self::emit_burst(
                        &mut self.particles,
                        &mut self.rng,
                        hit_pos,
                        b.color,
                        8,
                        ParticleKind::Spark,
                    );
                }
            }
        }

        // Edge-triggered / rapid-fire Attack
        let allow_hold = matches!(
            self.players[idx].weapon,
            Some((WeaponKind::Stapler, _))
        );
        let attack_triggered = if allow_hold {
            input.attack
        } else {
            input.attack && !self.players[idx].attack_was_pressed
        };
        self.players[idx].attack_was_pressed = input.attack;

        if attack_triggered
            && self.players[idx].attack_cooldown <= 0.0
            && self.players[idx].stun_timer <= 0.0
        {
            self.perform_attack(idx);
        }

        // Ring out check!
        if self.players[idx].pos.y < self.arena.ring_out_y {
            self.handle_ring_out(idx);
        }
    }

    fn perform_attack(&mut self, attacker_idx: usize) {
        let weapon_opt = self.players[attacker_idx].weapon;
        let facing = self.players[attacker_idx].facing;
        let forward = Vec3::new(facing.sin(), 0.0, facing.cos());
        let origin = self.players[attacker_idx].pos + Vec3::new(0.0, 0.85, 0.0) + forward * 0.75;

        match weapon_opt {
            None => {
                // Standard punch!
                self.players[attacker_idx].attack_timer = 0.22;
                self.players[attacker_idx].attack_cooldown = 0.34;
                self.players[attacker_idx].vel += forward * 4.5;
                self.sounds.push(SoundEvent::Punch);
                self.melee_sweep(attacker_idx, origin, 1.85, 16.0, 12.5, false, false);
            }
            Some((WeaponKind::Mallet, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.36;
                self.players[attacker_idx].attack_cooldown = WeaponKind::Mallet.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::MalletHit);
                let slam_pos = origin + forward * 0.7;
                self.spawn_burst(slam_pos, [1.0, 0.35, 0.2], 14, ParticleKind::Ring);
                self.screen_shake = self.screen_shake.max(0.28);
                self.melee_sweep(attacker_idx, slam_pos, 2.75, 34.0, 21.0, true, true);
            }
            Some((WeaponKind::Flyswatter, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.20;
                self.players[attacker_idx].attack_cooldown = WeaponKind::Flyswatter.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::ZapHit);
                self.spawn_burst(origin + forward * 0.5, [0.3, 1.0, 0.6], 10, ParticleKind::Spark);
                self.melee_sweep(attacker_idx, origin + forward * 0.5, 2.35, 22.0, 15.5, false, true);
            }
            Some((WeaponKind::PowerRacket, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.30;
                self.players[attacker_idx].attack_cooldown = WeaponKind::PowerRacket.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::MalletHit);
                let smash_pos = origin + forward * 0.55;
                self.spawn_burst(smash_pos, [1.0, 0.62, 0.18], 12, ParticleKind::Ring);
                self.melee_sweep(attacker_idx, smash_pos, 3.1, 26.0, 19.0, true, true);
            }
            Some((WeaponKind::BowlingBall, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.32;
                self.players[attacker_idx].attack_cooldown = WeaponKind::BowlingBall.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::MalletHit);
                self.projectiles.push(Projectile {
                    pos: origin + Vec3::new(0.0, 0.18, 0.0),
                    vel: forward * 18.0 + Vec3::new(0.0, 2.2, 0.0),
                    owner: attacker_idx,
                    kind: ProjectileKind::BowlingBall,
                    radius: 0.62,
                    life: 3.0,
                    max_life: 3.0,
                    origin,
                });
            }
            Some((WeaponKind::ShockHorn, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.30;
                self.players[attacker_idx].attack_cooldown = WeaponKind::ShockHorn.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::HornBlast);
                let center = self.players[attacker_idx].pos + Vec3::new(0.0, 0.75, 0.0);
                self.spawn_burst(center, [0.8, 0.4, 1.0], 18, ParticleKind::Ring);
                self.screen_shake = self.screen_shake.max(0.24);
                self.melee_sweep(attacker_idx, center, 4.6, 20.0, 22.5, true, false);
            }
            Some((WeaponKind::BoxingGlove, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.25;
                self.players[attacker_idx].attack_cooldown = WeaponKind::BoxingGlove.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::Punch);
                self.projectiles.push(Projectile {
                    pos: origin,
                    vel: forward * 24.0,
                    owner: attacker_idx,
                    kind: ProjectileKind::BoxingGloveFist,
                    radius: 0.65,
                    life: 0.32,
                    max_life: 0.32,
                    origin: self.players[attacker_idx].pos + Vec3::new(0.0, 0.85, 0.0),
                });
            }
            Some((WeaponKind::Stapler, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.10;
                self.players[attacker_idx].attack_cooldown = WeaponKind::Stapler.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::Shoot);
                self.projectiles.push(Projectile {
                    pos: origin,
                    vel: forward * 26.0,
                    owner: attacker_idx,
                    kind: ProjectileKind::Staple,
                    radius: 0.35,
                    life: 0.95,
                    max_life: 0.95,
                    origin,
                });
            }
            Some((WeaponKind::CherryBomb, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.28;
                self.players[attacker_idx].attack_cooldown = WeaponKind::CherryBomb.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::Shoot);
                self.projectiles.push(Projectile {
                    pos: origin + Vec3::new(0.0, 0.4, 0.0),
                    vel: forward * 13.5 + Vec3::new(0.0, 7.5, 0.0),
                    owner: attacker_idx,
                    kind: ProjectileKind::CherryBomb,
                    radius: 0.45,
                    life: 1.45,
                    max_life: 1.45,
                    origin,
                });
            }
            Some((WeaponKind::HomingDuck, ammo)) => {
                self.players[attacker_idx].attack_timer = 0.28;
                self.players[attacker_idx].attack_cooldown = WeaponKind::HomingDuck.cooldown();
                self.consume_ammo(attacker_idx, ammo);
                self.sounds.push(SoundEvent::Shoot);
                self.projectiles.push(Projectile {
                    pos: origin + Vec3::new(0.0, 0.2, 0.0),
                    vel: forward * 13.0,
                    owner: attacker_idx,
                    kind: ProjectileKind::HomingDuck,
                    radius: 0.50,
                    life: 3.2,
                    max_life: 3.2,
                    origin,
                });
            }
        }
    }

    fn consume_ammo(&mut self, idx: usize, ammo: u8) {
        if ammo <= 1 {
            self.players[idx].weapon = None;
        } else if let Some((w, _)) = self.players[idx].weapon {
            self.players[idx].weapon = Some((w, ammo - 1));
        }
    }

    fn melee_sweep(
        &mut self,
        attacker_idx: usize,
        center: Vec3,
        radius: f32,
        damage: f32,
        knockback: f32,
        big_pop: bool,
        drop_extra_stars: bool,
    ) {
        for target_idx in 0..MAX_PLAYERS {
            if target_idx == attacker_idx || !self.players[target_idx].alive {
                continue;
            }
            let target_center = self.players[target_idx].pos + Vec3::new(0.0, 0.7, 0.0);
            let delta = target_center - center;
            let dist = delta.length();
            if dist <= radius + self.players[target_idx].radius() {
                let mut dir = Vec2::new(
                    self.players[target_idx].pos.x - self.players[attacker_idx].pos.x,
                    self.players[target_idx].pos.z - self.players[attacker_idx].pos.z,
                );
                if dir.length_squared() < 0.001 {
                    let f = self.players[attacker_idx].facing;
                    dir = Vec2::new(f.sin(), f.cos());
                } else {
                    dir = dir.normalize();
                }
                self.apply_hit(
                    target_idx,
                    Some(attacker_idx),
                    dir,
                    damage,
                    knockback,
                    big_pop,
                    drop_extra_stars,
                );
            }
        }
    }

    fn apply_hit(
        &mut self,
        target_idx: usize,
        attacker_idx: Option<usize>,
        dir_xz: Vec2,
        damage: f32,
        knockback: f32,
        big_pop: bool,
        drop_extra_stars: bool,
    ) {
        if !self.players[target_idx].alive || self.players[target_idx].invuln_timer > 0.0 {
            return;
        }

        if self.players[target_idx].has_shield() {
            // Shield absorbs the blow with a spark!
            let pos = self.players[target_idx].pos + Vec3::new(0.0, 0.8, 0.0);
            self.spawn_burst(pos, [1.0, 0.9, 0.2], 10, ParticleKind::Spark);
            self.sounds.push(SoundEvent::Bounce);
            return;
        }

        let mass = self.players[target_idx].character.stats().mass;
        let kb = knockback / mass;
        self.players[target_idx].vel.x += dir_xz.x * kb;
        self.players[target_idx].vel.z += dir_xz.y * kb;
        self.players[target_idx].vel.y =
            self.players[target_idx].vel.y.max(if big_pop { 8.5 } else { 5.2 });
        self.players[target_idx].grounded = false;
        self.players[target_idx].stun_timer = if big_pop { 0.38 } else { 0.20 };
        self.players[target_idx].hit_flash = 1.0;
        self.players[target_idx].squash = 0.68;
        self.players[target_idx].hp = (self.players[target_idx].hp - damage).max(0.0);

        if let Some(att) = attacker_idx {
            self.players[target_idx].last_hit_by = Some(att);
            self.players[target_idx].last_hit_timer = 5.0;
        }

        let hit_pos = self.players[target_idx].pos + Vec3::new(0.0, 0.8, 0.0);
        self.spawn_burst(
            hit_pos,
            if big_pop { [1.0, 0.4, 0.15] } else { [1.0, 0.9, 0.3] },
            if big_pop { 14 } else { 8 },
            ParticleKind::Spark,
        );

        // Star Grab: knock stars loose!
        if self.config.mode == GameMode::StarGrab && self.players[target_idx].stars > 0 {
            let drop_count = if big_pop || drop_extra_stars { 3 } else { 1 }
                .min(self.players[target_idx].stars);
            self.players[target_idx].stars -= drop_count;
            for _ in 0..drop_count {
                self.spawn_dropped_star(hit_pos);
            }
        }

        // Hot Potato: melee hits transfer the bomb!
        if self.config.mode == GameMode::HotPotato {
            if let Some(att) = attacker_idx {
                if self.players[att].has_bomb && self.players[target_idx].bomb_pass_cooldown <= 0.0
                {
                    self.transfer_bomb(att, target_idx);
                }
            }
        }

        // HP depletion KO in Battle Royale (or heavy damage)
        if self.players[target_idx].hp <= 0.0 {
            self.knockout_player(target_idx, true);
        }
    }

    fn resolve_player_collisions(&mut self) {
        for i in 0..MAX_PLAYERS {
            for j in (i + 1)..MAX_PLAYERS {
                if !self.players[i].alive || !self.players[j].alive {
                    continue;
                }
                let dy = (self.players[i].pos.y - self.players[j].pos.y).abs();
                if dy > 1.35 {
                    continue;
                }
                let delta = Vec2::new(
                    self.players[j].pos.x - self.players[i].pos.x,
                    self.players[j].pos.z - self.players[i].pos.z,
                );
                let dist = delta.length();
                let min_d = self.players[i].radius() + self.players[j].radius();
                if dist < min_d {
                    let n = if dist > 0.001 {
                        delta / dist
                    } else {
                        Vec2::new(1.0, 0.0)
                    };
                    let overlap = (min_d - dist) * 0.5;
                    self.players[i].pos.x -= n.x * overlap;
                    self.players[i].pos.z -= n.y * overlap;
                    self.players[j].pos.x += n.x * overlap;
                    self.players[j].pos.z += n.y * overlap;

                    // Dash tackle impact!
                    if self.players[i].dash_timer > 0.0 && self.players[j].dash_timer <= 0.0 {
                        self.apply_hit(j, Some(i), n, 12.0, 14.5, false, false);
                        self.sounds.push(SoundEvent::Punch);
                    } else if self.players[j].dash_timer > 0.0 && self.players[i].dash_timer <= 0.0
                    {
                        self.apply_hit(i, Some(j), -n, 12.0, 14.5, false, false);
                        self.sounds.push(SoundEvent::Punch);
                    } else {
                        // Gentle elastic separation
                        self.players[i].vel.x -= n.x * 2.2;
                        self.players[i].vel.z -= n.y * 2.2;
                        self.players[j].vel.x += n.x * 2.2;
                        self.players[j].vel.z += n.y * 2.2;
                    }

                    // Hot Potato touch pass
                    if self.config.mode == GameMode::HotPotato {
                        if self.players[i].has_bomb && self.players[j].bomb_pass_cooldown <= 0.0 {
                            self.transfer_bomb(i, j);
                        } else if self.players[j].has_bomb
                            && self.players[i].bomb_pass_cooldown <= 0.0
                        {
                            self.transfer_bomb(j, i);
                        }
                    }
                }
            }
        }
    }

    fn transfer_bomb(&mut self, from: usize, to: usize) {
        self.players[from].has_bomb = false;
        self.players[from].bomb_pass_cooldown = 0.85;
        self.players[to].has_bomb = true;
        self.players[to].bomb_pass_cooldown = 0.45;
        self.sounds.push(SoundEvent::ZapHit);
        let pos = self.players[to].pos + Vec3::new(0.0, 1.2, 0.0);
        self.spawn_burst(pos, [1.0, 0.25, 0.1], 10, ParticleKind::Spark);
    }

    fn update_hazards(&mut self, _dt: f32) {
        // Sweeper arm collision
        if let Some(sw) = self.arena.sweeper.clone() {
            let ang = sw.angle_at(self.match_time);
            let dir = Vec2::new(ang.cos(), ang.sin());
            let perp = Vec2::new(-dir.y, dir.x);
            for i in 0..MAX_PLAYERS {
                if !self.players[i].alive {
                    continue;
                }
                let p = &self.players[i];
                if p.pos.y > sw.pivot.y + sw.radius + 0.25 || p.pos.y + 1.3 < sw.pivot.y - sw.radius
                {
                    continue;
                }
                let rel = Vec2::new(p.pos.x - sw.pivot.x, p.pos.z - sw.pivot.z);
                let along = rel.dot(dir);
                let side = rel.dot(perp);
                let valid_along = if sw.double_ended {
                    along.abs() <= sw.length
                } else {
                    along >= 0.0 && along <= sw.length
                };
                if valid_along && side.abs() < sw.radius + p.radius() {
                    let sweep_dir = if along >= 0.0 {
                        perp * sw.angular_speed.signum()
                    } else {
                        -perp * sw.angular_speed.signum()
                    };
                    self.apply_hit(i, None, sweep_dir, 14.0, 17.0, true, true);
                    self.sounds.push(SoundEvent::MalletHit);
                }
            }
        }

        // Lava geysers
        for g in self.arena.geysers.clone() {
            let (_, erupting, _) = g.state(self.match_time);
            if !erupting {
                continue;
            }
            for i in 0..MAX_PLAYERS {
                if !self.players[i].alive || self.players[i].invuln_timer > 0.0 {
                    continue;
                }
                let rel = Vec2::new(self.players[i].pos.x - g.pos.x, self.players[i].pos.z - g.pos.y);
                let d = rel.length();
                if d < g.radius + 0.3 && self.players[i].pos.y < 3.5 {
                    let away = if d > 0.01 { rel / d } else { Vec2::new(1.0, 0.0) };
                    self.apply_hit(i, None, away, 22.0, 14.0, true, true);
                    self.players[i].vel.y = 13.5;
                    self.sounds.push(SoundEvent::Explosion);
                }
            }
        }

        // Falling stage lights: telegraph a circle, then slam down once
        for (light_idx, dl) in self.arena.drop_lights.clone().iter().enumerate() {
            let (_, falling, k) = dl.state(self.match_time);
            if !falling || k < 0.85 {
                continue;
            }
            if self.match_time - self.drop_light_last_hit[light_idx] < 2.0 {
                continue;
            }
            let mut struck = false;
            for i in 0..MAX_PLAYERS {
                if !self.players[i].alive || self.players[i].invuln_timer > 0.0 {
                    continue;
                }
                let rel = Vec2::new(
                    self.players[i].pos.x - dl.pos.x,
                    self.players[i].pos.z - dl.pos.y,
                );
                let d = rel.length();
                if d < dl.radius + 0.3 && self.players[i].pos.y < 6.0 {
                    let away = if d > 0.01 { rel / d } else { Vec2::new(1.0, 0.0) };
                    self.apply_hit(i, None, away, 24.0, 18.0, true, true);
                    struck = true;
                }
            }
            if struck {
                self.drop_light_last_hit[light_idx] = self.match_time;
                self.sounds.push(SoundEvent::MalletHit);
                self.screen_shake = self.screen_shake.max(0.34);
                self.spawn_burst(
                    Vec3::new(dl.pos.x, 0.4, dl.pos.y),
                    [1.0, 0.85, 0.3],
                    14,
                    ParticleKind::Ring,
                );
            }
        }
    }

    fn update_hot_potato(&mut self, dt: f32) {
        self.bomb_timer -= dt;
        let tick_rate = if self.bomb_timer < 3.5 { 0.25 } else { 0.7 };
        self.bomb_tick_accum += dt;
        if self.bomb_tick_accum >= tick_rate {
            self.bomb_tick_accum = 0.0;
            self.sounds.push(SoundEvent::BombTick);
        }

        if self.bomb_timer <= 0.0 {
            if let Some(holder_idx) = self.players.iter().position(|p| p.alive && p.has_bomb) {
                let boom_pos = self.players[holder_idx].pos + Vec3::new(0.0, 0.9, 0.0);
                self.explode_at(boom_pos, 4.8, None, 45.0, 22.0);
                self.players[holder_idx].has_bomb = false;
                self.knockout_player(holder_idx, true);
                self.set_banner(
                    format!("{} GOT BLOWN UP!", self.players[holder_idx].character.stats().name),
                    2.0,
                );
                // Award +1 survival point to all other alive players
                for p in &mut self.players {
                    if p.index != holder_idx && p.alive {
                        p.kos += 1;
                    }
                }
            }
            // Give next bomb to a random contestant
            let next = self.rng.range_usize(MAX_PLAYERS);
            self.players[next].has_bomb = true;
            self.bomb_timer = 12.0;
        }
    }

    fn update_projectiles(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.projectiles.len() {
            self.projectiles[i].life -= dt;
            let kind = self.projectiles[i].kind;
            let owner = self.projectiles[i].owner;

            match kind {
                ProjectileKind::CherryBomb => {
                    self.projectiles[i].vel.y -= 24.0 * dt;
                    let vel = self.projectiles[i].vel;
                    self.projectiles[i].pos += vel * dt;
                    if let Some((gy, _)) = self.arena.ground_at(
                        self.projectiles[i].pos.x,
                        self.projectiles[i].pos.z,
                        self.projectiles[i].pos.y,
                    ) {
                        if self.projectiles[i].pos.y <= gy + 0.35 && self.projectiles[i].vel.y < 0.0
                        {
                            self.projectiles[i].pos.y = gy + 0.35;
                            self.projectiles[i].vel.y *= -0.55;
                            self.projectiles[i].vel.x *= 0.72;
                            self.projectiles[i].vel.z *= 0.72;
                        }
                    }
                }
                ProjectileKind::BowlingBall => {
                    self.projectiles[i].vel.y -= 20.0 * dt;
                    let vel = self.projectiles[i].vel;
                    self.projectiles[i].pos += vel * dt;
                    if let Some((gy, _)) = self.arena.ground_at(
                        self.projectiles[i].pos.x,
                        self.projectiles[i].pos.z,
                        self.projectiles[i].pos.y,
                    ) {
                        if self.projectiles[i].pos.y <= gy + 0.6
                            && self.projectiles[i].vel.y < 0.0
                        {
                            self.projectiles[i].pos.y = gy + 0.6;
                            self.projectiles[i].vel.y *= -0.3;
                            self.projectiles[i].vel.x *= 0.94;
                            self.projectiles[i].vel.z *= 0.94;
                        }
                    }
                }
                ProjectileKind::HomingDuck => {
                    // Steer smoothly toward nearest rival
                    let p_pos = self.projectiles[i].pos;
                    let mut best_target: Option<Vec3> = None;
                    let mut best_d = f32::MAX;
                    for p in &self.players {
                        if p.index == owner || !p.alive {
                            continue;
                        }
                        let d = (p.pos - p_pos).length();
                        if d < best_d {
                            best_d = d;
                            best_target = Some(p.pos + Vec3::new(0.0, 0.75, 0.0));
                        }
                    }
                    if let Some(target) = best_target {
                        let desired = (target - p_pos).normalize_or_zero() * 14.5;
                        let steer = (desired - self.projectiles[i].vel) * (dt * 4.8).min(1.0);
                        self.projectiles[i].vel += steer;
                    }
                    let vel = self.projectiles[i].vel;
                    self.projectiles[i].pos += vel * dt;
                }
                _ => {
                    let vel = self.projectiles[i].vel;
                    self.projectiles[i].pos += vel * dt;
                }
            }

            let pos = self.projectiles[i].pos;
            let rad = self.projectiles[i].radius;
            let mut remove = self.projectiles[i].life <= 0.0 || pos.y < self.arena.ring_out_y;

            // Player hit check
            for p_idx in 0..MAX_PLAYERS {
                if p_idx == owner || !self.players[p_idx].alive {
                    continue;
                }
                let p_center = self.players[p_idx].pos + Vec3::new(0.0, 0.75, 0.0);
                if (p_center - pos).length() <= rad + self.players[p_idx].radius() {
                    let mut dir = Vec2::new(self.projectiles[i].vel.x, self.projectiles[i].vel.z);
                    if dir.length_squared() < 0.01 {
                        dir = Vec2::new(1.0, 0.0);
                    } else {
                        dir = dir.normalize();
                    }
                    match kind {
                        ProjectileKind::Staple => {
                            self.apply_hit(p_idx, Some(owner), dir, 9.0, 7.5, false, false);
                            self.sounds.push(SoundEvent::ZapHit);
                        }
                        ProjectileKind::BoxingGloveFist => {
                            self.apply_hit(p_idx, Some(owner), dir, 22.0, 22.0, true, true);
                            self.sounds.push(SoundEvent::MalletHit);
                        }
                        ProjectileKind::BowlingBall => {
                            self.apply_hit(p_idx, Some(owner), dir, 30.0, 26.0, true, true);
                            self.sounds.push(SoundEvent::MalletHit);
                            self.screen_shake = self.screen_shake.max(0.30);
                        }
                        ProjectileKind::CherryBomb | ProjectileKind::HomingDuck => {
                            self.explode_at(pos, 4.2, Some(owner), 36.0, 20.5);
                        }
                    }
                    remove = true;
                    break;
                }
            }

            if remove {
                if self.projectiles[i].life <= 0.0
                    && matches!(kind, ProjectileKind::CherryBomb | ProjectileKind::HomingDuck)
                {
                    self.explode_at(pos, 4.2, Some(owner), 36.0, 20.5);
                }
                self.projectiles.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn explode_at(
        &mut self,
        center: Vec3,
        radius: f32,
        owner: Option<usize>,
        damage: f32,
        knockback: f32,
    ) {
        self.sounds.push(SoundEvent::Explosion);
        self.screen_shake = self.screen_shake.max(0.42);
        self.spawn_burst(center, [1.0, 0.48, 0.10], 22, ParticleKind::Spark);
        self.spawn_burst(center, [1.0, 0.85, 0.25], 6, ParticleKind::Ring);
        self.spawn_burst(center, [0.35, 0.32, 0.32], 10, ParticleKind::Smoke);

        for p_idx in 0..MAX_PLAYERS {
            if !self.players[p_idx].alive {
                continue;
            }
            let p_center = self.players[p_idx].pos + Vec3::new(0.0, 0.75, 0.0);
            let d = (p_center - center).length();
            if d <= radius {
                let falloff = 1.0 - (d / radius) * 0.45;
                let mut dir = Vec2::new(p_center.x - center.x, p_center.z - center.z);
                if dir.length_squared() < 0.001 {
                    dir = Vec2::new(1.0, 0.0);
                } else {
                    dir = dir.normalize();
                }
                self.apply_hit(
                    p_idx,
                    owner,
                    dir,
                    damage * falloff,
                    knockback * falloff,
                    true,
                    true,
                );
            }
        }
    }

    fn handle_ring_out(&mut self, victim_idx: usize) {
        let was_bomb = self.players[victim_idx].has_bomb;
        self.players[victim_idx].has_bomb = false;
        self.knockout_player(victim_idx, false);
        if was_bomb && self.config.mode == GameMode::HotPotato {
            let next = self.rng.range_usize(MAX_PLAYERS);
            self.players[next].has_bomb = true;
            self.bomb_timer = 11.0;
        }
    }

    fn knockout_player(&mut self, victim_idx: usize, spawn_burst: bool) {
        if !self.players[victim_idx].alive {
            return;
        }
        let pos = self.players[victim_idx].pos;
        if spawn_burst {
            self.spawn_burst(pos + Vec3::new(0.0, 0.8, 0.0), [1.0, 0.5, 0.2], 18, ParticleKind::Spark);
        }

        // Drop half of stars in Star Grab!
        if self.config.mode == GameMode::StarGrab && self.players[victim_idx].stars > 0 {
            let drop = (self.players[victim_idx].stars / 2).max(1);
            self.players[victim_idx].stars -= drop;
            let drop_origin = if pos.y < -1.0 {
                self.arena.spawn_points[victim_idx] + Vec3::new(0.0, 1.0, 0.0)
            } else {
                pos + Vec3::new(0.0, 1.0, 0.0)
            };
            for _ in 0..drop {
                self.spawn_dropped_star(drop_origin);
            }
        }

        let killer = self.players[victim_idx].last_hit_by;
        self.players[victim_idx].alive = false;
        self.players[victim_idx].deaths += 1;
        self.players[victim_idx].respawn_timer = 2.1;
        self.players[victim_idx].weapon = None;
        self.players[victim_idx].powerup = None;

        if let Some(k) = killer {
            if k != victim_idx {
                self.players[k].kos += 1;
                if self.config.mode == GameMode::BattleRoyale {
                    self.set_banner(
                        format!(
                            "{} WHACKED {}!",
                            self.players[k].character.stats().name,
                            self.players[victim_idx].character.stats().name
                        ),
                        1.7,
                    );
                }
            }
        } else {
            self.set_banner(
                format!("{} RING OUT!", self.players[victim_idx].character.stats().name),
                1.5,
            );
        }

        self.sounds.push(SoundEvent::RingOut);
        self.screen_shake = self.screen_shake.max(0.30);
    }

    fn update_items(&mut self, dt: f32) {
        // Spawn crates periodically up to 4 on field
        self.crate_spawn_timer -= dt;
        if self.crate_spawn_timer <= 0.0 {
            self.crate_spawn_timer = 4.2;
            if self.crates.len() < 4 {
                self.spawn_crate();
            }
        }

        // Spawn stars in Star Grab mode
        if self.config.mode == GameMode::StarGrab {
            self.star_spawn_timer -= dt;
            if self.star_spawn_timer <= 0.0 {
                self.star_spawn_timer = 1.65;
                if self.stars.len() < 12 {
                    let is_mega = self.rng.chance(0.14);
                    self.spawn_star(is_mega);
                }
            }
        }

        // Update crates & pickup
        let mut c_idx = 0;
        while c_idx < self.crates.len() {
            self.crates[c_idx].bob_phase += dt * 3.0;
            self.crates[c_idx].life -= dt;
            let c_pos = self.crates[c_idx].pos;
            let mut picked_by: Option<usize> = None;
            for p_idx in 0..MAX_PLAYERS {
                if !self.players[p_idx].alive {
                    continue;
                }
                let p_center = self.players[p_idx].pos + Vec3::new(0.0, 0.7, 0.0);
                if (p_center - c_pos).length() < 1.35 {
                    picked_by = Some(p_idx);
                    break;
                }
            }
            if let Some(p_idx) = picked_by {
                let crate_item = self.crates.swap_remove(c_idx);
                match crate_item.kind {
                    PickupKind::Weapon(w) => {
                        self.players[p_idx].weapon = Some((w, w.default_ammo()));
                    }
                    PickupKind::Powerup(pw) => {
                        self.players[p_idx].powerup = Some((pw, pw.duration()));
                    }
                }
                self.sounds.push(SoundEvent::CratePickup);
                self.spawn_burst(c_pos, [0.3, 0.95, 1.0], 12, ParticleKind::StarBurst);
            } else if self.crates[c_idx].life <= 0.0 {
                self.crates.swap_remove(c_idx);
            } else {
                c_idx += 1;
            }
        }

        // Update stars (gravity, bounce, magnet pull, pickup)
        let mut s_idx = 0;
        while s_idx < self.stars.len() {
            self.stars[s_idx].bob_phase += dt * 4.5;
            self.stars[s_idx].life -= dt;
            self.stars[s_idx].pickup_delay = (self.stars[s_idx].pickup_delay - dt).max(0.0);
            self.stars[s_idx].vel.y -= 24.0 * dt;
            let s_vel = self.stars[s_idx].vel;
            self.stars[s_idx].pos += s_vel * dt;

            // Star Magnet pull!
            if self.stars[s_idx].pickup_delay <= 0.0 {
                let spos = self.stars[s_idx].pos;
                for p in &self.players {
                    if p.alive && p.has_magnet() {
                        let delta = (p.pos + Vec3::new(0.0, 0.7, 0.0)) - spos;
                        let d = delta.length();
                        if d < 8.5 && d > 0.1 {
                            self.stars[s_idx].pos += (delta / d) * dt * 11.0;
                        }
                    }
                }
            }

            if let Some((gy, _)) = self.arena.ground_at(
                self.stars[s_idx].pos.x,
                self.stars[s_idx].pos.z,
                self.stars[s_idx].pos.y,
            ) {
                if self.stars[s_idx].pos.y <= gy + 0.55 && self.stars[s_idx].vel.y < 0.0 {
                    self.stars[s_idx].pos.y = gy + 0.55;
                    self.stars[s_idx].vel.y *= -0.45;
                    self.stars[s_idx].vel.x *= 0.75;
                    self.stars[s_idx].vel.z *= 0.75;
                }
            }

            let s_pos = self.stars[s_idx].pos;
            let mut collected_by: Option<usize> = None;
            if self.stars[s_idx].pickup_delay <= 0.0 {
                for p_idx in 0..MAX_PLAYERS {
                    if !self.players[p_idx].alive {
                        continue;
                    }
                    let p_center = self.players[p_idx].pos + Vec3::new(0.0, 0.7, 0.0);
                    if (p_center - s_pos).length() < 1.35 {
                        collected_by = Some(p_idx);
                        break;
                    }
                }
            }

            if let Some(p_idx) = collected_by {
                let star = self.stars.swap_remove(s_idx);
                self.players[p_idx].stars += star.value;
                if star.value >= 5 {
                    self.sounds.push(SoundEvent::MegaStarPickup);
                    self.set_banner(
                        format!(
                            "{} SNAGGED A MEGA STAR (+5)!",
                            self.players[p_idx].character.stats().name
                        ),
                        1.8,
                    );
                    self.spawn_burst(s_pos, [1.0, 0.95, 0.25], 18, ParticleKind::StarBurst);
                } else {
                    self.sounds.push(SoundEvent::StarPickup);
                    self.spawn_burst(s_pos, [1.0, 0.85, 0.15], 7, ParticleKind::StarBurst);
                }
            } else if self.stars[s_idx].life <= 0.0 || s_pos.y < self.arena.ring_out_y {
                self.stars.swap_remove(s_idx);
            } else {
                s_idx += 1;
            }
        }
    }

    fn spawn_crate(&mut self) {
        if self.arena.item_points.is_empty() {
            return;
        }
        let pt_idx = self.rng.range_usize(self.arena.item_points.len());
        let mut pos = self.arena.item_points[pt_idx];
        pos.x += self.rng.range_f32(-1.2, 1.2);
        pos.z += self.rng.range_f32(-1.2, 1.2);
        if let Some((gy, _)) = self.arena.ground_at(pos.x, pos.z, 5.0) {
            pos.y = gy + 0.85;
        }
        let kind = if self.rng.chance(0.24) {
            let p_idx = self.rng.range_usize(PowerupKind::ALL.len());
            PickupKind::Powerup(PowerupKind::ALL[p_idx])
        } else {
            let w_idx = self.rng.range_usize(WeaponKind::ALL.len());
            PickupKind::Weapon(WeaponKind::ALL[w_idx])
        };
        self.crates.push(CrateItem {
            pos,
            kind,
            bob_phase: self.rng.range_f32(0.0, 6.28),
            life: 16.0,
        });
    }

    fn spawn_star(&mut self, is_mega: bool) {
        if self.arena.item_points.is_empty() {
            return;
        }
        let pt_idx = self.rng.range_usize(self.arena.item_points.len());
        let mut pos = self.arena.item_points[pt_idx];
        pos.x += self.rng.range_f32(-2.5, 2.5);
        pos.z += self.rng.range_f32(-2.5, 2.5);
        pos.y += 4.5;
        self.stars.push(StarItem {
            pos,
            vel: Vec3::new(
                self.rng.range_f32(-1.5, 1.5),
                self.rng.range_f32(1.0, 3.5),
                self.rng.range_f32(-1.5, 1.5),
            ),
            value: if is_mega { 5 } else { 1 },
            life: 22.0,
            bob_phase: self.rng.range_f32(0.0, 6.28),
            pickup_delay: 0.15,
        });
    }

    fn spawn_dropped_star(&mut self, origin: Vec3) {
        let ang = self.rng.range_f32(0.0, std::f32::consts::TAU);
        let spd = self.rng.range_f32(4.0, 7.5);
        self.stars.push(StarItem {
            pos: origin,
            vel: Vec3::new(ang.cos() * spd, self.rng.range_f32(5.5, 8.5), ang.sin() * spd),
            value: 1,
            life: 16.0,
            bob_phase: self.rng.range_f32(0.0, 6.28),
            pickup_delay: 0.45,
        });
    }

    fn spawn_burst(&mut self, pos: Vec3, color: [f32; 3], count: usize, kind: ParticleKind) {
        Self::emit_burst(&mut self.particles, &mut self.rng, pos, color, count, kind);
    }

    fn emit_burst(
        particles: &mut Vec<Particle>,
        rng: &mut Rng,
        pos: Vec3,
        color: [f32; 3],
        count: usize,
        kind: ParticleKind,
    ) {
        if kind == ParticleKind::Ring {
            particles.push(Particle {
                pos,
                vel: Vec3::ZERO,
                color,
                size: 0.6,
                life: 0.35,
                max_life: 0.35,
                kind,
            });
            return;
        }
        for _ in 0..count {
            let ang = rng.range_f32(0.0, std::f32::consts::TAU);
            let spd = rng.range_f32(2.5, 9.5);
            let vy = rng.range_f32(2.0, 9.0);
            let life = rng.range_f32(0.25, 0.55);
            particles.push(Particle {
                pos,
                vel: Vec3::new(ang.cos() * spd, vy, ang.sin() * spd),
                color,
                size: rng.range_f32(0.16, 0.34),
                life,
                max_life: life,
                kind,
            });
        }
    }

    fn update_particles(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.particles.len() {
            self.particles[i].life -= dt;
            if self.particles[i].life <= 0.0 {
                self.particles.swap_remove(i);
                continue;
            }
            if self.particles[i].kind == ParticleKind::Ring {
                self.particles[i].size += dt * 11.0;
            } else {
                self.particles[i].vel.y -= 16.0 * dt;
                let p_vel = self.particles[i].vel;
                self.particles[i].pos += p_vel * dt;
            }
            i += 1;
        }
    }

    pub fn score_for(&self, p: &Player) -> i32 {
        match self.config.mode {
            GameMode::StarGrab => p.stars as i32,
            GameMode::BattleRoyale => (p.kos as i32) * 2 - (p.deaths as i32),
            GameMode::HotPotato => p.kos as i32,
        }
    }

    fn resolve_time_up(&mut self) {
        let mut best_score = i32::MIN;
        let mut leaders = Vec::new();
        for p in &self.players {
            let s = self.score_for(p);
            if s > best_score {
                best_score = s;
                leaders.clear();
                leaders.push(p.index);
            } else if s == best_score {
                leaders.push(p.index);
            }
        }
        if leaders.len() == 1 {
            self.finish_match(leaders[0]);
        } else {
            self.sudden_death = true;
            self.set_banner("SUDDEN DEATH! NEXT POINT WINS!", 2.5);
            self.sounds.push(SoundEvent::Whistle);
            // In sudden death, award instant win on next score change? Keep playing until scores diverge!
            // Also check every tick in sudden death? Let's handle tie-breaking smoothly:
            // Spawn mega star or shrink bomb timer!
            if self.config.mode == GameMode::StarGrab {
                self.spawn_star(true);
            }
            if self.config.mode == GameMode::HotPotato {
                self.bomb_timer = self.bomb_timer.min(5.0);
            }
            // If sudden death already active and someone pulled ahead, resolve below:
        }
    }

    fn finish_match(&mut self, winner_idx: usize) {
        self.phase = MatchPhase::Finished;
        self.winner = Some(winner_idx);
        let name = self.players[winner_idx].character.stats().name;
        self.set_banner(format!("{name} WINS THE SHOW!"), 10.0);
        self.sounds.push(SoundEvent::Victory);
    }

    pub fn drain_sounds(&mut self) -> Vec<SoundEvent> {
        std::mem::take(&mut self.sounds)
    }
}
