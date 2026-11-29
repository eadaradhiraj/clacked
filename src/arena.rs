use glam::{Vec2, Vec3};

use crate::types::ArenaId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfaceKind {
    Normal,
    Ice,
    BouncePad,
    Conveyor(Vec2),
}

#[derive(Clone, Debug)]
pub struct Platform {
    pub center: Vec3, // center.y is the top surface y
    pub half_extents: Vec2,
    pub thickness: f32,
    pub is_circle: bool,
    pub radius: f32,
    pub surface: SurfaceKind,
    pub color: [f32; 3],
    pub pattern: u8, // 0=solid, 1=checker, 2=stripes
}

impl Platform {
    pub fn contains_xz(&self, x: f32, z: f32) -> bool {
        if self.is_circle {
            let dx = x - self.center.x;
            let dz = z - self.center.z;
            dx * dx + dz * dz <= self.radius * self.radius
        } else {
            (x - self.center.x).abs() <= self.half_extents.x
                && (z - self.center.z).abs() <= self.half_extents.y
        }
    }
}

#[derive(Clone, Debug)]
pub struct Bumper {
    pub pos: Vec3,
    pub radius: f32,
    pub height: f32,
    pub bounce_force: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct LavaGeyser {
    pub pos: Vec2,
    pub radius: f32,
    pub period: f32,
    pub phase_offset: f32,
}

impl LavaGeyser {
    /// Returns (is_telegraphing, is_erupting, intensity 0..1)
    pub fn state(&self, time: f32) -> (bool, bool, f32) {
        let t = (time + self.phase_offset) % self.period;
        // Telegraph from 2.6..4.0, erupt from 4.0..5.2, total period 6.0
        if t >= 4.0 && t < 5.2 {
            let k = ((t - 4.0) / 1.2 * std::f32::consts::PI).sin().max(0.1);
            (false, true, k)
        } else if t >= 2.6 && t < 4.0 {
            let k = (t - 2.6) / 1.4;
            (true, false, k)
        } else {
            (false, false, 0.0)
        }
    }
}

#[derive(Clone, Debug)]
pub struct DropLight {
    pub pos: Vec2,
    pub radius: f32,
    pub period: f32,
    pub phase_offset: f32,
}

impl DropLight {
    /// Returns (is_telegraphing, is_falling, progress 0..1).
    /// Warning circle, then a stage light slams down onto the marked spot.
    pub fn state(&self, time: f32) -> (bool, bool, f32) {
        let t = (time + self.phase_offset) % self.period;
        if t >= 3.6 && t < 4.25 {
            (false, true, (t - 3.6) / 0.65)
        } else if t >= 2.5 && t < 3.6 {
            (true, false, (t - 2.5) / 1.1)
        } else {
            (false, false, 0.0)
        }
    }
}

#[derive(Clone, Debug)]
pub struct SweeperArm {
    pub pivot: Vec3,
    pub length: f32,
    pub radius: f32,
    pub angular_speed: f32,
    pub double_ended: bool,
}

impl SweeperArm {
    pub fn angle_at(&self, time: f32) -> f32 {
        time * self.angular_speed
    }
}

#[derive(Clone, Debug)]
pub struct Arena {
    pub id: ArenaId,
    pub platforms: Vec<Platform>,
    pub bumpers: Vec<Bumper>,
    pub geysers: Vec<LavaGeyser>,
    pub drop_lights: Vec<DropLight>,
    pub sweeper: Option<SweeperArm>,
    pub spawn_points: [Vec3; 4],
    pub item_points: Vec<Vec3>,
    pub ring_out_y: f32,
    pub base_friction: f32,
    pub sky_top: [f32; 3],
    pub sky_bottom: [f32; 3],
    pub has_lava_floor: bool,
}

impl Arena {
    pub fn new(id: ArenaId) -> Self {
        match id {
            ArenaId::StudioChaos => Self::studio_chaos(),
            ArenaId::LavaFoundry => Self::lava_foundry(),
            ArenaId::FrostbiteRink => Self::frostbite_rink(),
        }
    }

    fn studio_chaos() -> Self {
        let mut platforms = vec![
            // Main circular studio stage
            Platform {
                center: Vec3::new(0.0, 0.0, 0.0),
                half_extents: Vec2::ZERO,
                thickness: 1.4,
                is_circle: true,
                radius: 13.0,
                surface: SurfaceKind::Normal,
                color: [0.22, 0.25, 0.42],
                pattern: 1,
            },
            // Central raised prize dais
            Platform {
                center: Vec3::new(0.0, 0.6, 0.0),
                half_extents: Vec2::ZERO,
                thickness: 0.65,
                is_circle: true,
                radius: 3.4,
                surface: SurfaceKind::Normal,
                color: [0.92, 0.72, 0.16],
                pattern: 2,
            },
        ];

        // 4 corner catwalks + spring bounce pads
        let dirs = [
            Vec2::new(1.0, 1.0).normalize(),
            Vec2::new(-1.0, 1.0).normalize(),
            Vec2::new(-1.0, -1.0).normalize(),
            Vec2::new(1.0, -1.0).normalize(),
        ];
        for d in dirs {
            let pad_pos = d * 14.5;
            platforms.push(Platform {
                center: Vec3::new(pad_pos.x, 0.22, pad_pos.y),
                half_extents: Vec2::ZERO,
                thickness: 0.5,
                is_circle: true,
                radius: 2.3,
                surface: SurfaceKind::BouncePad,
                color: [0.95, 0.22, 0.55],
                pattern: 0,
            });
        }

        Self {
            id: ArenaId::StudioChaos,
            platforms,
            bumpers: vec![],
            geysers: vec![],
            drop_lights: vec![
                DropLight { pos: Vec2::new(-5.5, 0.0), radius: 2.0, period: 6.5, phase_offset: 0.0 },
                DropLight { pos: Vec2::new(5.5, 0.0), radius: 2.0, period: 6.5, phase_offset: 3.25 },
            ],
            sweeper: Some(SweeperArm {
                pivot: Vec3::new(0.0, 1.05, 0.0),
                length: 10.5,
                radius: 0.48,
                angular_speed: 1.25,
                double_ended: true,
            }),
            spawn_points: [
                Vec3::new(-6.5, 2.0, -6.5),
                Vec3::new(6.5, 2.0, -6.5),
                Vec3::new(-6.5, 2.0, 6.5),
                Vec3::new(6.5, 2.0, 6.5),
            ],
            item_points: vec![
                Vec3::new(0.0, 1.8, 0.0),
                Vec3::new(7.5, 1.2, 0.0),
                Vec3::new(-7.5, 1.2, 0.0),
                Vec3::new(0.0, 1.2, 7.5),
                Vec3::new(0.0, 1.2, -7.5),
                Vec3::new(9.5, 1.2, 9.5),
                Vec3::new(-9.5, 1.2, -9.5),
            ],
            ring_out_y: -6.0,
            base_friction: 10.5,
            sky_top: [0.10, 0.06, 0.24],
            sky_bottom: [0.34, 0.12, 0.45],
            has_lava_floor: false,
        }
    }

    fn lava_foundry() -> Self {
        let mut platforms = vec![
            // Central foundry deck
            Platform {
                center: Vec3::new(0.0, 0.0, 0.0),
                half_extents: Vec2::new(8.2, 8.2),
                thickness: 1.6,
                is_circle: false,
                radius: 0.0,
                surface: SurfaceKind::Normal,
                color: [0.24, 0.22, 0.25],
                pattern: 1,
            },
            // Conveyor strips on left and right edges pushing outward/inward
            Platform {
                center: Vec3::new(-6.2, 0.06, 0.0),
                half_extents: Vec2::new(1.6, 5.5),
                thickness: 0.14,
                is_circle: false,
                radius: 0.0,
                surface: SurfaceKind::Conveyor(Vec2::new(0.0, 5.5)),
                color: [0.85, 0.45, 0.12],
                pattern: 2,
            },
            Platform {
                center: Vec3::new(6.2, 0.06, 0.0),
                half_extents: Vec2::new(1.6, 5.5),
                thickness: 0.14,
                is_circle: false,
                radius: 0.0,
                surface: SurfaceKind::Conveyor(Vec2::new(0.0, -5.5)),
                color: [0.85, 0.45, 0.12],
                pattern: 2,
            },
        ];

        // 4 outer treasure islands + bridges
        let islands = [
            (Vec2::new(0.0, -13.0), Vec2::new(0.0, -9.8), Vec2::new(1.8, 2.2)),
            (Vec2::new(0.0, 13.0), Vec2::new(0.0, 9.8), Vec2::new(1.8, 2.2)),
            (Vec2::new(-13.0, 0.0), Vec2::new(-9.8, 0.0), Vec2::new(2.2, 1.8)),
            (Vec2::new(13.0, 0.0), Vec2::new(9.8, 0.0), Vec2::new(2.2, 1.8)),
        ];
        for (isle, bridge, bridge_half) in islands {
            platforms.push(Platform {
                center: Vec3::new(bridge.x, -0.05, bridge.y),
                half_extents: bridge_half,
                thickness: 0.8,
                is_circle: false,
                radius: 0.0,
                surface: SurfaceKind::Normal,
                color: [0.35, 0.28, 0.26],
                pattern: 2,
            });
            platforms.push(Platform {
                center: Vec3::new(isle.x, 0.2, isle.y),
                half_extents: Vec2::ZERO,
                thickness: 1.4,
                is_circle: true,
                radius: 3.0,
                surface: SurfaceKind::Normal,
                color: [0.32, 0.25, 0.28],
                pattern: 1,
            });
        }

        // Corner bounce pads
        for (x, z) in [(-6.8, -6.8), (6.8, 6.8)] {
            platforms.push(Platform {
                center: Vec3::new(x, 0.18, z),
                half_extents: Vec2::ZERO,
                thickness: 0.35,
                is_circle: true,
                radius: 1.4,
                surface: SurfaceKind::BouncePad,
                color: [1.0, 0.35, 0.10],
                pattern: 0,
            });
        }

        Self {
            id: ArenaId::LavaFoundry,
            platforms,
            bumpers: vec![Bumper {
                pos: Vec3::new(0.0, 0.0, 0.0),
                radius: 1.35,
                height: 1.8,
                bounce_force: 16.0,
                color: [1.0, 0.42, 0.10],
            }],
            geysers: vec![
                LavaGeyser {
                    pos: Vec2::new(0.0, -4.4),
                    radius: 1.85,
                    period: 6.0,
                    phase_offset: 0.0,
                },
                LavaGeyser {
                    pos: Vec2::new(0.0, 4.4),
                    radius: 1.85,
                    period: 6.0,
                    phase_offset: 3.0,
                },
            ],
            drop_lights: vec![DropLight {
                pos: Vec2::new(3.6, 0.0),
                radius: 1.9,
                period: 7.0,
                phase_offset: 1.5,
            }],
            sweeper: None,
            spawn_points: [
                Vec3::new(-4.5, 2.0, -4.5),
                Vec3::new(4.5, 2.0, -4.5),
                Vec3::new(-4.5, 2.0, 4.5),
                Vec3::new(4.5, 2.0, 4.5),
            ],
            item_points: vec![
                Vec3::new(0.0, 1.4, -13.0),
                Vec3::new(0.0, 1.4, 13.0),
                Vec3::new(-13.0, 1.4, 0.0),
                Vec3::new(13.0, 1.4, 0.0),
                Vec3::new(-3.6, 1.2, 0.0),
                Vec3::new(3.6, 1.2, 0.0),
            ],
            ring_out_y: -3.2,
            base_friction: 10.0,
            sky_top: [0.16, 0.04, 0.04],
            sky_bottom: [0.55, 0.16, 0.04],
            has_lava_floor: true,
        }
    }

    fn frostbite_rink() -> Self {
        let mut platforms = vec![
            // Wide icy rink
            Platform {
                center: Vec3::new(0.0, 0.0, 0.0),
                half_extents: Vec2::new(13.5, 10.5),
                thickness: 1.5,
                is_circle: false,
                radius: 0.0,
                surface: SurfaceKind::Ice,
                color: [0.68, 0.89, 0.98],
                pattern: 1,
            },
            // Grippy snow island in center
            Platform {
                center: Vec3::new(0.0, 0.35, 0.0),
                half_extents: Vec2::ZERO,
                thickness: 0.5,
                is_circle: true,
                radius: 3.8,
                surface: SurfaceKind::Normal,
                color: [0.94, 0.97, 1.0],
                pattern: 0,
            },
        ];

        // Corner bounce pads
        for (x, z) in [(-11.2, -8.2), (11.2, -8.2), (-11.2, 8.2), (11.2, 8.2)] {
            platforms.push(Platform {
                center: Vec3::new(x, 0.18, z),
                half_extents: Vec2::ZERO,
                thickness: 0.36,
                is_circle: true,
                radius: 1.5,
                surface: SurfaceKind::BouncePad,
                color: [0.15, 0.85, 0.95],
                pattern: 0,
            });
        }

        Self {
            id: ArenaId::FrostbiteRink,
            platforms,
            bumpers: vec![
                Bumper {
                    pos: Vec3::new(-6.8, 0.0, 0.0),
                    radius: 1.15,
                    height: 1.5,
                    bounce_force: 17.5,
                    color: [0.22, 0.72, 1.0],
                },
                Bumper {
                    pos: Vec3::new(6.8, 0.0, 0.0),
                    radius: 1.15,
                    height: 1.5,
                    bounce_force: 17.5,
                    color: [0.22, 0.72, 1.0],
                },
                Bumper {
                    pos: Vec3::new(0.0, 0.0, -6.2),
                    radius: 1.15,
                    height: 1.5,
                    bounce_force: 17.5,
                    color: [0.22, 0.72, 1.0],
                },
                Bumper {
                    pos: Vec3::new(0.0, 0.0, 6.2),
                    radius: 1.15,
                    height: 1.5,
                    bounce_force: 17.5,
                    color: [0.22, 0.72, 1.0],
                },
            ],
            geysers: vec![],
            drop_lights: vec![
                DropLight { pos: Vec2::new(-4.0, 0.0), radius: 2.1, period: 7.0, phase_offset: 0.5 },
                DropLight { pos: Vec2::new(4.0, 0.0), radius: 2.1, period: 7.0, phase_offset: 4.0 },
            ],
            sweeper: Some(SweeperArm {
                pivot: Vec3::new(0.0, 0.85, 0.0),
                length: 9.2,
                radius: 0.45,
                angular_speed: -1.45,
                double_ended: false,
            }),
            spawn_points: [
                Vec3::new(-7.5, 2.0, -5.5),
                Vec3::new(7.5, 2.0, -5.5),
                Vec3::new(-7.5, 2.0, 5.5),
                Vec3::new(7.5, 2.0, 5.5),
            ],
            item_points: vec![
                Vec3::new(0.0, 1.5, 0.0),
                Vec3::new(-9.5, 1.2, 0.0),
                Vec3::new(9.5, 1.2, 0.0),
                Vec3::new(-4.5, 1.2, -7.5),
                Vec3::new(4.5, 1.2, 7.5),
                Vec3::new(-4.5, 1.2, 7.5),
                Vec3::new(4.5, 1.2, -7.5),
            ],
            ring_out_y: -6.0,
            base_friction: 4.5,
            sky_top: [0.05, 0.14, 0.28],
            sky_bottom: [0.42, 0.74, 0.92],
            has_lava_floor: false,
        }
    }

    /// Returns the highest valid platform top surface under `(x, z)` at or below `feet_y + tolerance`.
    pub fn ground_at(&self, x: f32, z: f32, feet_y: f32) -> Option<(f32, SurfaceKind)> {
        let mut best: Option<(f32, SurfaceKind)> = None;
        for plat in &self.platforms {
            if plat.contains_xz(x, z) && plat.center.y <= feet_y + 0.55 {
                match best {
                    None => best = Some((plat.center.y, plat.surface)),
                    Some((by, _)) if plat.center.y > by => {
                        best = Some((plat.center.y, plat.surface));
                    }
                    _ => {}
                }
            }
        }
        best
    }

    /// Checks whether `(x, z)` is over solid ground anywhere (used by AI to avoid pits).
    pub fn has_ground(&self, x: f32, z: f32) -> bool {
        self.platforms.iter().any(|p| p.contains_xz(x, z))
    }
}
