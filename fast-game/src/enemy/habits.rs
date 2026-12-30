use crate::level::EnemyKind;

/// What a kind of enemy knows how to do, besides walking on its platform.
#[derive(Clone, Copy, Debug)]
pub struct Habits {
    pub jumps_over_gaps: bool,
    /// How many cells high a step can be.
    pub highest_climb: i32,
    pub spits_pips: bool,
    /// Chances out of 1000 each time the enemy enters a cell, if it ever does it.
    pub chance_to_jump_up: Option<i32>,
    pub chance_to_jump_down: Option<i32>,
    pub chance_to_drop_from_an_edge: Option<i32>,
}

const WALKS_ONLY: Habits = Habits {
    jumps_over_gaps: false,
    highest_climb: 0,
    spits_pips: false,
    chance_to_jump_up: None,
    chance_to_jump_down: None,
    chance_to_drop_from_an_edge: None,
};

impl Habits {
    pub fn of(kind: EnemyKind) -> Habits {
        match kind {
            EnemyKind::Cherry => WALKS_ONLY,
            EnemyKind::Orange => Habits { jumps_over_gaps: true, ..WALKS_ONLY },
            EnemyKind::Apple => Habits {
                jumps_over_gaps: true,
                highest_climb: 1,
                spits_pips: true,
                chance_to_jump_up: Some(30),
                chance_to_drop_from_an_edge: Some(200),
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
