use crate::level::EnemyKind;

/// What a kind of enemy knows how to do, besides walking on its platform.
#[derive(Clone, Copy, Debug)]
pub struct Habits {
    pub jumps_over_gaps: bool,
    pub climbs_steps: bool,
    pub spits_pips: bool,
    /// Chances out of 1000 each time the enemy enters a cell, if it ever does it.
    pub chance_to_jump_up: Option<i32>,
    pub chance_to_drop_from_an_edge: Option<i32>,
}

const WALKS_ONLY: Habits = Habits {
    jumps_over_gaps: false,
    climbs_steps: false,
    spits_pips: false,
    chance_to_jump_up: None,
    chance_to_drop_from_an_edge: None,
};

impl Habits {
    pub fn of(kind: EnemyKind) -> Habits {
        match kind {
            EnemyKind::Cherry => WALKS_ONLY,
            EnemyKind::Orange => Habits { jumps_over_gaps: true, ..WALKS_ONLY },
            EnemyKind::Apple => Habits {
                jumps_over_gaps: true,
                climbs_steps: true,
                spits_pips: true,
                chance_to_jump_up: Some(30),
                chance_to_drop_from_an_edge: Some(200),
            },
        }
    }
}
