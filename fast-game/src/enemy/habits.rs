use crate::level::EnemyKind;
use crate::shot::ShotKind;

/// What a kind of enemy knows how to do, besides walking on its platform.
#[derive(Clone, Copy, Debug)]
pub struct Habits {
    /// Compared with the other enemies.
    pub speed: f64,
    pub jumps_over_gaps: bool,
    /// How many cells high a step can be.
    pub highest_climb: i32,
    /// Chances out of 1000 each time the enemy meets a step.
    pub chance_to_climb: i32,
    pub shooting: Option<Shooting>,
    /// Chances out of 1000 each time the enemy enters a cell, if it ever does it.
    pub chance_to_jump_up: Option<i32>,
    pub chance_to_jump_down: Option<i32>,
    pub chance_to_drop_from_an_edge: Option<i32>,
}

/// How an enemy stops walking to shoot.
#[derive(Clone, Copy, Debug)]
pub struct Shooting {
    pub kind: ShotKind,
    /// Out of 1000, each frame.
    pub chance: i32,
    pub aiming: f64,
    pub rest: f64,
}

const ALWAYS: i32 = 1000;

const WALKS_ONLY: Habits = Habits {
    speed: 1.0,
    jumps_over_gaps: false,
    highest_climb: 0,
    chance_to_climb: ALWAYS,
    shooting: None,
    chance_to_jump_up: None,
    chance_to_jump_down: None,
    chance_to_drop_from_an_edge: None,
};

impl Habits {
    pub fn of(kind: EnemyKind) -> Habits {
        match kind {
            EnemyKind::Cherry | EnemyKind::Spear | EnemyKind::Saw => WALKS_ONLY,
            EnemyKind::Orange => Habits { jumps_over_gaps: true, ..WALKS_ONLY },
            EnemyKind::Apple => Habits {
                jumps_over_gaps: true,
                highest_climb: 1,
                shooting: Some(Shooting { kind: ShotKind::Pip, chance: 20, aiming: 20.0, rest: 12.0 }),
                chance_to_jump_up: Some(30),
                chance_to_drop_from_an_edge: Some(200),
                ..WALKS_ONLY
            },
            EnemyKind::Lemon => Habits {
                jumps_over_gaps: true,
                shooting: Some(Shooting { kind: ShotKind::Zest, chance: 30, aiming: 50.0, rest: 20.0 }),
                ..WALKS_ONLY
            },
            EnemyKind::Banana => Habits {
                jumps_over_gaps: true,
                highest_climb: 3,
                chance_to_jump_up: Some(50),
                chance_to_jump_down: Some(50),
                chance_to_drop_from_an_edge: Some(50),
                ..WALKS_ONLY
            },
            EnemyKind::Strawberry => Habits {
                shooting: Some(Shooting { kind: ShotKind::Ball, chance: 40, aiming: 0.0, rest: 10.0 }),
                ..WALKS_ONLY
            },
            EnemyKind::Litchi => Habits {
                speed: 0.8,
                jumps_over_gaps: true,
                highest_climb: 3,
                chance_to_climb: 250,
                chance_to_jump_up: Some(100),
                chance_to_jump_down: Some(60),
                chance_to_drop_from_an_edge: Some(250),
                ..WALKS_ONLY
            },
        }
    }
}
