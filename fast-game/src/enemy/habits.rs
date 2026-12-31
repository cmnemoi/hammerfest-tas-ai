use crate::level::EnemyKind;

/// What a kind of enemy knows how to do, besides walking on its platform.
#[derive(Clone, Copy, Debug)]
pub struct Habits {
    pub speed: f64,
    /// How much of its speed the enemy gains each time it gets angrier.
    pub extra_speed_per_anger: f64,
    pub flies: bool,
    /// Around the platforms, on every side of them.
    pub crawls: bool,
    /// Its leaps shake the ground.
    pub stomps: bool,
    /// To go somewhere else.
    pub falls_to_pieces: bool,
    pub jumps_over_gaps: bool,
    /// How many cells high a step can be.
    pub highest_climb: i32,
    /// Out of 1000, each time the enemy could climb.
    pub chance_to_climb: i32,
    pub shooting: Option<Shooting>,
    pub end: End,
    pub starts_to_the_left: bool,
    /// Chances out of 1000 each time the enemy enters a cell, if it ever does it.
    pub chance_to_jump_up: Option<i32>,
    pub chance_to_jump_down: Option<i32>,
    pub chance_to_drop_from_an_edge: Option<i32>,
}

/// What happens to an enemy that should freeze or die.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// It freezes or dies.
    Ordinary,
    /// It overheats, then explodes, instead.
    Explosion,
    /// It freezes or dies, and leaves two small ones when it falls out of the level.
    TwoSmallOnes,
    /// It gets out of its peel instead of freezing, and is only knocked instead of dying.
    NewSkin,
}

/// How an enemy stops walking to shoot.
#[derive(Clone, Copy, Debug)]
pub struct Shooting {
    pub projectile: Projectile,
    /// How long before the first shot, at least.
    pub truce: f64,
    /// Out of 1000, each frame.
    pub chance: i32,
    pub aiming: f64,
    pub rest: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Projectile {
    /// Straight ahead.
    Pip,
    /// Straight up or down, towards Igor.
    Zest,
    PearBomb,
    Mine,
    /// There is only one ball, that the enemies of this kind throw to each other.
    Ball,
    /// It throws itself, far away.
    Itself,
}

const LONG_TRUCE: f64 = 96.0;

const WALKS_ONLY: Habits = Habits {
    speed: 2.0,
    extra_speed_per_anger: 0.7,
    flies: false,
    crawls: false,
    stomps: false,
    falls_to_pieces: false,
    jumps_over_gaps: false,
    highest_climb: 0,
    chance_to_climb: 1000,
    shooting: None,
    end: End::Ordinary,
    starts_to_the_left: false,
    chance_to_jump_up: None,
    chance_to_jump_down: None,
    chance_to_drop_from_an_edge: None,
};

const SMALL_APRICOT: Habits = Habits {
    jumps_over_gaps: true,
    highest_climb: 3,
    chance_to_jump_up: Some(50),
    chance_to_drop_from_an_edge: Some(200),
    starts_to_the_left: true,
    ..WALKS_ONLY
};

const PEELED_LYCHEE: Habits = Habits {
    jumps_over_gaps: true,
    highest_climb: 3,
    chance_to_climb: 250,
    chance_to_jump_up: Some(100),
    chance_to_jump_down: Some(60),
    chance_to_drop_from_an_edge: Some(250),
    ..WALKS_ONLY
};

const RASPBERRY: Habits = Habits {
    falls_to_pieces: true,
    jumps_over_gaps: true,
    highest_climb: 3,
    shooting: Some(Shooting {
        projectile: Projectile::Itself,
        truce: LONG_TRUCE,
        chance: 7,
        aiming: 20.0,
        rest: 12.0,
    }),
    chance_to_jump_up: Some(30),
    chance_to_jump_down: Some(60),
    chance_to_drop_from_an_edge: Some(200),
    ..WALKS_ONLY
};

impl Habits {
    pub fn plays_ball(&self) -> bool {
        matches!(self.shooting, Some(Shooting { projectile: Projectile::Ball, .. }))
    }

    pub fn of(kind: EnemyKind) -> Habits {
        match kind {
            EnemyKind::Cherry | EnemyKind::Spear | EnemyKind::Saw => WALKS_ONLY,
            EnemyKind::Orange => Habits { jumps_over_gaps: true, ..WALKS_ONLY },
            EnemyKind::Apple => Habits {
                jumps_over_gaps: true,
                highest_climb: 1,
                shooting: Some(Shooting {
                    projectile: Projectile::Pip,
                    truce: LONG_TRUCE,
                    chance: 20,
                    aiming: 20.0,
                    rest: 12.0,
                }),
                chance_to_jump_up: Some(30),
                chance_to_drop_from_an_edge: Some(200),
                ..WALKS_ONLY
            },
            EnemyKind::Lemon => Habits {
                jumps_over_gaps: true,
                shooting: Some(Shooting {
                    projectile: Projectile::Zest,
                    truce: LONG_TRUCE,
                    chance: 30,
                    aiming: 50.0,
                    rest: 20.0,
                }),
                ..WALKS_ONLY
            },
            EnemyKind::Pear => Habits {
                jumps_over_gaps: true,
                highest_climb: 1,
                shooting: Some(Shooting {
                    projectile: Projectile::PearBomb,
                    truce: LONG_TRUCE,
                    chance: 40,
                    aiming: 50.0,
                    rest: 8.0,
                }),
                ..WALKS_ONLY
            },
            EnemyKind::Strawberry => Habits {
                shooting: Some(Shooting {
                    projectile: Projectile::Ball,
                    truce: LONG_TRUCE,
                    chance: 40,
                    aiming: 0.0,
                    rest: 10.0,
                }),
                ..WALKS_ONLY
            },
            EnemyKind::Whale => Habits { speed: 4.0, extra_speed_per_anger: 0.5, flies: true, ..WALKS_ONLY },
            EnemyKind::Raspberry => RASPBERRY,
            EnemyKind::Crawler => Habits { extra_speed_per_anger: 0.5, crawls: true, ..WALKS_ONLY },
            EnemyKind::Pineapple => Habits { speed: 1.6, stomps: true, jumps_over_gaps: true, ..WALKS_ONLY },
            EnemyKind::Kiwi => Habits {
                speed: 1.4,
                extra_speed_per_anger: 1.75,
                jumps_over_gaps: true,
                highest_climb: 3,
                shooting: Some(Shooting {
                    projectile: Projectile::Mine,
                    truce: 0.0,
                    chance: 30,
                    aiming: 32.0,
                    rest: 19.2,
                }),
                chance_to_jump_up: Some(100),
                chance_to_jump_down: Some(200),
                ..WALKS_ONLY
            },
            EnemyKind::Apricot => Habits { end: End::TwoSmallOnes, ..SMALL_APRICOT },
            EnemyKind::SmallApricot => SMALL_APRICOT,
            EnemyKind::Lychee => Habits { speed: 1.6, end: End::NewSkin, ..PEELED_LYCHEE },
            EnemyKind::PeeledLychee => PEELED_LYCHEE,
            EnemyKind::WalkingBomb => Habits {
                jumps_over_gaps: true,
                highest_climb: 3,
                end: End::Explosion,
                chance_to_jump_up: Some(100),
                chance_to_jump_down: Some(60),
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
        }
    }
}
