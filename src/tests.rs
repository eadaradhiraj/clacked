use glam::Vec3;

use crate::arena::{Arena, SurfaceKind};
use crate::game::{GameState, MatchConfig, Projectile, ProjectileKind, STAR_WIN_TARGET};
use crate::types::{ArenaId, CharacterId, GameMode, MatchPhase, PlayerInput, WeaponKind};

#[test]
fn all_arenas_have_valid_spawn_ground() {
    for arena_id in [
        ArenaId::StudioChaos,
        ArenaId::LavaFoundry,
        ArenaId::FrostbiteRink,
    ] {
        let arena = Arena::new(arena_id);
        for (idx, sp) in arena.spawn_points.iter().enumerate() {
            assert!(
                arena.has_ground(sp.x, sp.z),
                "Arena {:?} spawn {} should be over solid ground",
                arena_id,
                idx
            );
        }
    }
}

#[test]
fn bounce_pad_launches_player_upward() {
    let cfg = MatchConfig {
        mode: GameMode::BattleRoyale,
        arena: ArenaId::StudioChaos,
        attract: false,
        characters: CharacterId::ALL,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 42);
    game.phase = MatchPhase::Playing;
    // Place player 0 right over a corner bounce pad
    let pad = game
        .arena
        .platforms
        .iter()
        .find(|p| p.surface == SurfaceKind::BouncePad)
        .expect("StudioChaos has bounce pads")
        .center;
    game.players[0].pos = Vec3::new(pad.x, pad.y + 0.05, pad.z);
    game.players[0].vel = Vec3::new(0.0, -5.0, 0.0);

    let input = PlayerInput::default();
    game.tick(0.016, &input);
    assert!(
        game.players[0].vel.y > 10.0,
        "Expected bounce pad to launch player upward, got vel.y = {}",
        game.players[0].vel.y
    );
}

#[test]
fn star_grab_wins_when_target_reached() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::StudioChaos,
        attract: false,
        characters: CharacterId::ALL,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 99);
    game.phase = MatchPhase::Playing;
    game.players[1].stars = STAR_WIN_TARGET;
    let input = PlayerInput::default();
    game.tick(0.016, &input);
    assert_eq!(game.phase, MatchPhase::Finished);
    assert_eq!(game.winner, Some(1));
}

#[test]
fn melee_mallet_knocks_stars_out_of_target() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::StudioChaos,
        attract: false,
        characters: CharacterId::ALL,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 7);
    game.phase = MatchPhase::Playing;
    game.stars.clear();

    game.players[0].pos = Vec3::new(0.0, 0.6, 0.0);
    game.players[0].facing = 0.0; // facing +Z
    game.players[0].invuln_timer = 0.0;
    game.players[0].weapon = Some((WeaponKind::Mallet, 3));

    game.players[1].pos = Vec3::new(0.0, 0.6, 1.5);
    game.players[1].invuln_timer = 0.0;
    game.players[1].stars = 6;

    let mut input = PlayerInput::default();
    input.attack = true;
    game.tick(0.016, &input);

    assert!(
        game.players[1].stars < 6,
        "Victim should lose stars when hit by mallet"
    );
    assert!(
        !game.stars.is_empty(),
        "Knocked-out stars should spawn into the arena"
    );
}

#[test]
fn hot_potato_transfers_bomb_on_contact() {
    let cfg = MatchConfig {
        mode: GameMode::HotPotato,
        arena: ArenaId::FrostbiteRink,
        attract: false,
        characters: CharacterId::ALL,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 123);
    game.phase = MatchPhase::Playing;
    for p in &mut game.players {
        p.has_bomb = false;
        p.bomb_pass_cooldown = 0.0;
        p.invuln_timer = 0.0;
    }
    game.players[0].has_bomb = true;
    game.players[0].pos = Vec3::new(0.0, 0.35, 0.0);
    game.players[1].pos = Vec3::new(0.4, 0.35, 0.0);

    let input = PlayerInput::default();
    game.tick(0.016, &input);

    assert!(!game.players[0].has_bomb);
    assert!(game.players[1].has_bomb);
}

#[test]
fn ai_simulation_runs_cleanly_for_hundreds_of_ticks() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::LavaFoundry,
        attract: true,
        characters: CharacterId::ALL,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 2026);
    let input = PlayerInput::default();
    for _ in 0..600 {
        game.tick(1.0 / 60.0, &input);
    }
    assert!(game.match_time > 9.0);
    for p in &game.players {
        assert!(p.pos.x.is_finite() && p.pos.y.is_finite() && p.pos.z.is_finite());
    }
}

#[test]
fn power_racket_sweep_knocks_stars_loose() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::StudioChaos,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 11);
    game.phase = MatchPhase::Playing;
    game.stars.clear();
    game.players[0].pos = Vec3::new(0.0, 0.6, 0.0);
    game.players[0].facing = 0.0; // facing +Z
    game.players[0].invuln_timer = 0.0;
    game.players[0].weapon = Some((WeaponKind::PowerRacket, 3));
    game.players[1].pos = Vec3::new(0.0, 0.6, 1.6);
    game.players[1].invuln_timer = 0.0;
    game.players[1].stars = 5;

    let mut input = PlayerInput::default();
    input.attack = true;
    game.tick(0.016, &input);

    assert!(game.players[1].stars < 5, "Racket should scatter rival stars");
    assert!(!game.stars.is_empty(), "Knocked-out stars should spawn into the arena");
}

#[test]
fn bowling_ball_impact_hits_and_scatters_stars() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::StudioChaos,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 19);
    game.phase = MatchPhase::Playing;
    game.stars.clear();
    game.players[1].pos = Vec3::new(0.0, 0.6, 0.0);
    game.players[1].invuln_timer = 0.0;
    game.players[1].stars = 5;
    game.projectiles.push(Projectile {
        pos: game.players[1].pos + Vec3::new(0.0, 0.75, 0.0),
        vel: Vec3::new(0.0, 0.0, 6.0),
        owner: 0,
        kind: ProjectileKind::BowlingBall,
        radius: 0.62,
        life: 1.0,
        max_life: 1.0,
        origin: Vec3::ZERO,
    });

    let input = PlayerInput::default();
    game.tick(0.016, &input);
    assert!(game.players[1].stars < 5, "Bowling ball should scatter stars");
    assert!(!game.stars.is_empty(), "Knocked-out stars should spawn");
}

#[test]
fn falling_stage_light_slams_player() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::StudioChaos,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 23);
    game.phase = MatchPhase::Playing;
    let light = game.arena.drop_lights[0].clone();
    // Just before the lamp reaches the floor (k >= 0.85)
    game.match_time = light.phase_offset + 4.2;
    game.players[0].pos = Vec3::new(light.pos.x, 0.6, light.pos.y);
    game.players[0].invuln_timer = 0.0;
    game.stars.clear();
    game.players[0].stars = 5;

    let input = PlayerInput::default();
    game.tick(0.016, &input);
    assert!(
        game.players[0].hp < 100.0 || game.players[0].stars < 5,
        "Falling stage light should damage the contestant in its target zone"
    );
}

#[test]
fn stage_intro_banner_names_the_arena() {
    let cfg = MatchConfig {
        mode: GameMode::StarGrab,
        arena: ArenaId::LavaFoundry,
        ..Default::default()
    };
    let mut game = GameState::new(cfg, 5);
    let input = PlayerInput::default();
    for _ in 0..70 {
        game.tick(1.0 / 60.0, &input);
    }
    assert!(
        game.banner_text.contains("FOUNDRY"),
        "expected arena intro banner, got {:?}",
        game.banner_text
    );
}
