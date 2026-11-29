use glam::Vec2;

use crate::arena::Arena;
use crate::types::{BotDifficulty, GameMode, PlayerInput, WeaponKind};

pub struct AiTargetView {
    pub index: usize,
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_z: f32,
    pub vel_x: f32,
    pub vel_z: f32,
    pub stars: u32,
    pub alive: bool,
    pub has_bomb: bool,
    pub weapon: Option<WeaponKind>,
    pub grounded: bool,
    pub attack_cooldown: f32,
    pub dash_cooldown: f32,
}

pub struct AiItemView {
    pub x: f32,
    pub z: f32,
    pub is_mega_star: bool,
    pub is_crate: bool,
}

/// Computes smart, lively bot input for `self_idx` given arena and current world snapshot.
pub fn compute_bot_input(
    self_idx: usize,
    players: &[AiTargetView],
    items: &[AiItemView],
    arena: &Arena,
    mode: GameMode,
    time: f32,
    difficulty: BotDifficulty,
) -> PlayerInput {
    let skill = difficulty.skill();
    let engage_scale = difficulty.engage_range();
    let wobble_strength = match difficulty {
        BotDifficulty::Chill => 0.32,
        BotDifficulty::Normal => 0.15,
        BotDifficulty::Mean => 0.07,
    };
    let me = &players[self_idx];
    if !me.alive {
        return PlayerInput::default();
    }

    let my_xz = Vec2::new(me.pos_x, me.pos_z);
    let mut desired_dir = Vec2::ZERO;
    let mut want_jump = false;
    let mut want_attack = false;
    let mut want_dash = false;

    // 1. Edge / pit recovery: check lookahead ground
    let vel_xz = Vec2::new(me.vel_x, me.vel_z);
    let probe = my_xz + vel_xz * 0.35;
    let standing_safe = arena.has_ground(my_xz.x, my_xz.y);
    let ahead_safe = arena.has_ground(probe.x, probe.y);

    if !standing_safe || !ahead_safe {
        // Steer strongly toward center
        let to_center = -my_xz;
        if to_center.length_squared() > 0.01 {
            desired_dir += to_center.normalize() * 2.5;
        }
        if !standing_safe && me.grounded {
            want_jump = true;
        }
        if !standing_safe && me.dash_cooldown <= 0.0 && to_center.length() > 2.0 {
            want_dash = true;
        }
    }

    // 2. Avoid active/telegraphing lava geysers
    for g in &arena.geysers {
        let (telegraph, erupt, _) = g.state(time);
        if telegraph || erupt {
            let d = my_xz - g.pos;
            let dist = d.length();
            if dist < g.radius + 1.6 {
                let away = if dist > 0.01 {
                    d / dist
                } else {
                    Vec2::new(1.0, 0.0)
                };
                desired_dir += away * 3.0;
                if erupt && me.grounded {
                    want_jump = true;
                }
            }
        }
    }

    // 2b. Dodge telegraphed / falling stage lights
    for dl in &arena.drop_lights {
        let (telegraph, falling, _) = dl.state(time);
        if telegraph || falling {
            let d = my_xz - dl.pos;
            let dist = d.length();
            if dist < dl.radius + 1.4 {
                let away = if dist > 0.01 {
                    d / dist
                } else {
                    Vec2::new(1.0, 0.0)
                };
                desired_dir += away * 2.6;
                if falling && me.grounded {
                    want_jump = true;
                }
            }
        }
    }

    // 3. Jump over approaching sweeper arm
    if let Some(sw) = &arena.sweeper {
        let ang = sw.angle_at(time);
        let dir = Vec2::new(ang.cos(), ang.sin());
        let dist_from_center = my_xz.length();
        if dist_from_center < sw.length + 0.8 && dist_from_center > 1.2 {
            let perp = Vec2::new(-dir.y, dir.x);
            let along = my_xz.dot(dir);
            let side = my_xz.dot(perp);
            let arm_match = if sw.double_ended {
                along.abs() < sw.length
            } else {
                along > 0.0 && along < sw.length
            };
            if arm_match && side.abs() < 2.1 {
                if me.grounded {
                    want_jump = true;
                }
            }
        }
    }

    // 4. Mode-specific goal selection
    let bomb_carrier = players.iter().find(|p| p.alive && p.has_bomb);

    let mut nearest_enemy: Option<&AiTargetView> = None;
    let mut nearest_enemy_dist = f32::MAX;
    for p in players {
        if p.index == self_idx || !p.alive {
            continue;
        }
        let d = Vec2::new(p.pos_x - me.pos_x, p.pos_z - me.pos_z).length();
        if d < nearest_enemy_dist {
            nearest_enemy_dist = d;
            nearest_enemy = Some(p);
        }
    }

    if mode == GameMode::HotPotato {
        if me.has_bomb {
            // Hunt nearest enemy aggressively!
            if let Some(target) = nearest_enemy {
                let to_target = Vec2::new(target.pos_x - me.pos_x, target.pos_z - me.pos_z);
                if to_target.length_squared() > 0.01 {
                    desired_dir += to_target.normalize() * (1.8 * skill);
                }
                if nearest_enemy_dist < 4.5 * engage_scale && me.dash_cooldown <= 0.0 {
                    want_dash = true;
                }
                if nearest_enemy_dist < 2.6 * engage_scale && me.attack_cooldown <= 0.0 {
                    want_attack = true;
                }
            }
        } else if let Some(carrier) = bomb_carrier {
            // Flee from bomb carrier while staying on platform
            let away = Vec2::new(me.pos_x - carrier.pos_x, me.pos_z - carrier.pos_z);
            let dist = away.length();
            if dist < 9.0 * engage_scale && dist > 0.01 {
                desired_dir += (away / dist) * (1.9 * skill);
                if dist < 3.5 * engage_scale && me.dash_cooldown <= 0.0 {
                    want_dash = true;
                }
            }
        }
    } else {
        // Seek stars / crates
        let mut best_item_score = -999.0_f32;
        let mut best_item_dir = Vec2::ZERO;
        for it in items {
            let delta = Vec2::new(it.x - me.pos_x, it.z - me.pos_z);
            let d = delta.length().max(0.5);
            if !arena.has_ground(it.x, it.z) {
                continue;
            }
            let weight = if it.is_crate {
                if me.weapon.is_none() {
                    22.0
                } else {
                    8.0
                }
            } else if it.is_mega_star {
                30.0
            } else {
                12.0
            };
            let score = weight / d;
            if score > best_item_score {
                best_item_score = score;
                best_item_dir = delta / d;
            }
        }

        if best_item_score > 0.5 && (mode == GameMode::StarGrab || me.weapon.is_none()) {
            desired_dir += best_item_dir * (1.4 * skill);
        } else if let Some(target) = nearest_enemy {
            let to_target = Vec2::new(target.pos_x - me.pos_x, target.pos_z - me.pos_z);
            if to_target.length_squared() > 0.01 {
                desired_dir += to_target.normalize() * (1.25 * skill);
            }
        }

        // Combat check
        if let Some(target) = nearest_enemy {
            let ranged = matches!(
                me.weapon,
                Some(
                    WeaponKind::Stapler
                        | WeaponKind::CherryBomb
                        | WeaponKind::HomingDuck
                        | WeaponKind::BoxingGlove
                )
            );
            let engage_dist = (if ranged { 9.5 } else { 2.7 }) * engage_scale;
            if nearest_enemy_dist < engage_dist && me.attack_cooldown <= 0.0 {
                // Aim slightly toward enemy by steering briefly
                let to_target = Vec2::new(target.pos_x - me.pos_x, target.pos_z - me.pos_z);
                if to_target.length_squared() > 0.01 {
                    desired_dir = to_target.normalize();
                }
                want_attack = true;
            }
            if !ranged
                && nearest_enemy_dist > 3.2 * engage_scale
                && nearest_enemy_dist < 6.0 * engage_scale
                && me.dash_cooldown <= 0.0
            {
                want_dash = true;
            }
        }
    }

    // Small sinusoidal wander so bots don't get deadlocked at center
    let wobble = Vec2::new(
        (time * 1.3 + self_idx as f32 * 2.1).cos(),
        (time * 1.7 + self_idx as f32 * 1.4).sin(),
    );
    if desired_dir.length_squared() < 0.05 {
        desired_dir = wobble;
    } else {
        desired_dir += wobble * wobble_strength;
    }

    let final_dir = if desired_dir.length_squared() > 1.0 {
        desired_dir.normalize()
    } else {
        desired_dir
    };

    PlayerInput {
        move_x: final_dir.x,
        move_z: final_dir.y,
        jump: want_jump,
        attack: want_attack,
        dash: want_dash,
    }
}
