//! A portal that floats in the level. Something opens it, then it takes Igor away once every enemy is dead.

use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Cell};
use crate::particle::{Splinters, scatter};
use crate::stage::Stage;

const REACH: f64 = 1.0;
const SPARKS_OF_ITS_OPENING: usize = 5;
const ROLLS_OF_THE_SHINE: usize = 1;
const ROLLS_OF_A_STAR: usize = 5;

#[derive(Clone, Copy, Debug)]
pub struct FloatingPortal {
    pub place: Cell,
    pub opening: Opening,
}

#[derive(Clone, Copy, Debug)]
pub enum Opening {
    WhenIgorIsNear { cell: Cell, reach: f64 },
    AfterTheLastEnemy,
}

impl FloatingPortal {
    pub fn is_opened_by(&self, igor: Cell, is_level_clear: bool) -> bool {
        match self.opening {
            Opening::WhenIgorIsNear { cell, reach } => cell.distance_to(igor) <= reach,
            Opening::AfterTheLastEnemy => is_level_clear,
        }
    }

    pub fn is_near(&self, cell: Cell) -> bool {
        self.place.distance_to(cell) <= REACH
    }
}

/// Which way Igor leaves the level. The other ones lead elsewhere than where he wants to go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WayOut {
    #[default]
    Bottom,
    /// The next level then hides an umbrella.
    LeftOfTheBottom,
    Portal,
    /// The special object of the level, when it is one.
    Umbrella,
}

pub fn takes_igor(stage: &mut Stage) -> bool {
    let Some(portal) = stage.level.floating_portal() else { return false };
    let igor = stage.igor.body.position.cell();
    if !stage.is_portal_open && portal.is_opened_by(igor, stage.is_clear()) {
        open(portal, stage);
    }
    let is_taken = stage.is_portal_open && stage.is_clear() && portal.is_near(igor);
    stage.breaks_an_unknown_rule |= is_taken && stage.way_out != WayOut::Portal;
    is_taken && stage.way_out == WayOut::Portal
}

fn open(portal: FloatingPortal, stage: &mut Stage) {
    stage.is_portal_open = true;
    let center = portal.place.standing_position().lowered(-CELL_SIZE / 2.0);
    scatter(Splinters::Fire, center, SPARKS_OF_ITS_OPENING, stage);
    stage.dice.skip(ROLLS_OF_THE_SHINE);
}

/// Nobody touches the stars around the portals, but they roll dice at each frame.
pub fn sparkle(portals: usize, dice: &mut Dice) {
    for _ in 0..portals {
        if dice.roll(5) == 0 {
            dice.skip(ROLLS_OF_A_STAR);
        }
    }
}
