use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CharacterId {
    Rivet = 0, // Toy Robot (balanced)
    Biff = 1,  // Stuffed Bunny (agile)
    Gloop = 2, // Lab Mutant (heavyweight)
    Toots = 3, // Chaos Mascot (bouncy striker)
}

impl CharacterId {
    pub const ALL: [CharacterId; 4] = [
        CharacterId::Rivet,
        CharacterId::Biff,
        CharacterId::Gloop,
        CharacterId::Toots,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::Rivet,
            1 => Self::Biff,
            2 => Self::Gloop,
            _ => Self::Toots,
        }
    }

    pub fn stats(self) -> CharacterStats {
        match self {
            CharacterId::Rivet => CharacterStats {
                name: "RIVET",
                tagline: "Wind-Up Tin Bot",
                primary_color: [0.20, 0.58, 0.96],
                secondary_color: [0.85, 0.90, 0.96],
                accent_color: [1.0, 0.80, 0.15],
                move_speed: 9.8,
                mass: 1.0,
                jump_vel: 11.8,
                dash_speed: 18.0,
            },
            CharacterId::Biff => CharacterStats {
                name: "BIFF",
                tagline: "Hyper Plush Bunny",
                primary_color: [0.95, 0.30, 0.62],
                secondary_color: [0.98, 0.82, 0.90],
                accent_color: [0.45, 0.95, 0.85],
                move_speed: 11.0,
                mass: 0.85,
                jump_vel: 12.8,
                dash_speed: 20.0,
            },
            CharacterId::Gloop => CharacterStats {
                name: "GLOOP",
                tagline: "Bio-Sludge Tank",
                primary_color: [0.35, 0.88, 0.28],
                secondary_color: [0.68, 0.98, 0.45],
                accent_color: [0.75, 0.25, 0.95],
                move_speed: 8.8,
                mass: 1.32,
                jump_vel: 11.2,
                dash_speed: 16.5,
            },
            CharacterId::Toots => CharacterStats {
                name: "TOOTS",
                tagline: "Prime-Time Menace",
                primary_color: [1.0, 0.52, 0.12],
                secondary_color: [1.0, 0.86, 0.25],
                accent_color: [0.95, 0.20, 0.20],
                move_speed: 10.2,
                mass: 0.95,
                jump_vel: 12.2,
                dash_speed: 19.0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CharacterStats {
    pub name: &'static str,
    pub tagline: &'static str,
    pub primary_color: [f32; 3],
    pub secondary_color: [f32; 3],
    pub accent_color: [f32; 3],
    pub move_speed: f32,
    pub mass: f32,
    pub jump_vel: f32,
    pub dash_speed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GameMode {
    StarGrab = 0,
    BattleRoyale = 1,
    HotPotato = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BotDifficulty {
    Chill = 0,
    Normal = 1,
    Mean = 2,
}

impl BotDifficulty {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Chill,
            2 => Self::Mean,
            _ => Self::Normal,
        }
    }

    /// Steering strength: Chill bots drift, Mean bots track targets tightly.
    pub fn skill(self) -> f32 {
        match self {
            Self::Chill => 0.62,
            Self::Normal => 1.0,
            Self::Mean => 1.35,
        }
    }

    /// How close a bot must be before it commits to an attack.
    pub fn engage_range(self) -> f32 {
        match self {
            Self::Chill => 0.78,
            Self::Normal => 1.0,
            Self::Mean => 1.22,
        }
    }
}

impl GameMode {
    pub fn from_u8(v: u8) -> Self {
        match v % 3 {
            0 => Self::StarGrab,
            1 => Self::BattleRoyale,
            _ => Self::HotPotato,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::StarGrab => "STAR GRAB",
            Self::BattleRoyale => "CLACK FEST",
            Self::HotPotato => "HOT POTATO",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ArenaId {
    StudioChaos = 0,
    LavaFoundry = 1,
    FrostbiteRink = 2,
}

impl ArenaId {
    pub fn from_u8(v: u8) -> Self {
        match v % 3 {
            0 => Self::StudioChaos,
            1 => Self::LavaFoundry,
            _ => Self::FrostbiteRink,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::StudioChaos => "STUDIO CHAOS",
            Self::LavaFoundry => "LAVA FOUNDRY",
            Self::FrostbiteRink => "FROSTBITE RINK",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    Mallet,
    BoxingGlove,
    Stapler,
    CherryBomb,
    HomingDuck,
    ShockHorn,
    Flyswatter,
    PowerRacket,
    BowlingBall,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 9] = [
        WeaponKind::Mallet,
        WeaponKind::BoxingGlove,
        WeaponKind::Stapler,
        WeaponKind::CherryBomb,
        WeaponKind::HomingDuck,
        WeaponKind::ShockHorn,
        WeaponKind::Flyswatter,
        WeaponKind::PowerRacket,
        WeaponKind::BowlingBall,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mallet => "MEGA MALLET",
            Self::BoxingGlove => "SPRING GLOVE",
            Self::Stapler => "RAPID STAPLER",
            Self::CherryBomb => "CHERRY BOMB",
            Self::HomingDuck => "HOMING DUCK",
            Self::ShockHorn => "BLAST HORN",
            Self::Flyswatter => "ZAP SWATTER",
            Self::PowerRacket => "POWER RACKET",
            Self::BowlingBall => "STRIKE BALL",
        }
    }

    pub fn default_ammo(self) -> u8 {
        match self {
            Self::Mallet => 5,
            Self::BoxingGlove => 6,
            Self::Stapler => 14,
            Self::CherryBomb => 4,
            Self::HomingDuck => 3,
            Self::ShockHorn => 4,
            Self::Flyswatter => 7,
            Self::PowerRacket => 6,
            Self::BowlingBall => 3,
        }
    }

    pub fn cooldown(self) -> f32 {
        match self {
            Self::Mallet => 0.48,
            Self::BoxingGlove => 0.36,
            Self::Stapler => 0.14,
            Self::CherryBomb => 0.45,
            Self::HomingDuck => 0.55,
            Self::ShockHorn => 0.50,
            Self::Flyswatter => 0.25,
            Self::PowerRacket => 0.32,
            Self::BowlingBall => 0.75,
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            Self::Mallet => [0.95, 0.22, 0.22],
            Self::BoxingGlove => [0.95, 0.45, 0.12],
            Self::Stapler => [0.30, 0.78, 0.98],
            Self::CherryBomb => [0.85, 0.12, 0.30],
            Self::HomingDuck => [1.0, 0.88, 0.15],
            Self::ShockHorn => [0.72, 0.35, 1.0],
            Self::Flyswatter => [0.25, 0.95, 0.55],
            Self::PowerRacket => [1.0, 0.58, 0.18],
            Self::BowlingBall => [0.18, 0.22, 0.38],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerupKind {
    SpeedBoost,
    Shield,
    StarMagnet,
}

impl PowerupKind {
    pub const ALL: [PowerupKind; 3] = [
        PowerupKind::SpeedBoost,
        PowerupKind::Shield,
        PowerupKind::StarMagnet,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::SpeedBoost => "TURBO JUICE",
            Self::Shield => "STAR SHIELD",
            Self::StarMagnet => "STAR MAGNET",
        }
    }

    pub fn duration(self) -> f32 {
        match self {
            Self::SpeedBoost => 8.0,
            Self::Shield => 7.0,
            Self::StarMagnet => 9.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickupKind {
    Weapon(WeaponKind),
    Powerup(PowerupKind),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerInput {
    pub move_x: f32,
    pub move_z: f32,
    pub jump: bool,
    pub attack: bool,
    pub dash: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
    Punch,
    MalletHit,
    ZapHit,
    Jump,
    Bounce,
    Dash,
    StarPickup,
    MegaStarPickup,
    CratePickup,
    Shoot,
    Explosion,
    RingOut,
    HornBlast,
    BombTick,
    Whistle,
    Victory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleKind {
    Spark,
    Smoke,
    StarBurst,
    Ring,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub color: [f32; 3],
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
    pub kind: ParticleKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchPhase {
    Intro,
    Playing,
    Finished,
}
