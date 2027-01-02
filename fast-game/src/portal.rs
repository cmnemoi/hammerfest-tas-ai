//! A portal that floats in the level. Something opens it, then it takes Igor away once every enemy is dead.

use crate::body::stop_if_slow;
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Cell, Position, Velocity};
use crate::particle::{Splinters, scatter};
use crate::stage::Stage;

const REACH: f64 = 1.0;
/// Each pixel between Igor and the middle of the portal adds as much to his speed.
const PULL: f64 = 0.018;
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
    WhenABombExplodesNear(Cell),
    AfterTheLastEnemy,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gateway {
    #[default]
    Closed,
    /// At the next frame.
    AboutToOpen,
    Open,
}

impl FloatingPortal {
    pub fn is_opened_by(&self, igor: Cell, is_level_clear: bool) -> bool {
        match self.opening {
            Opening::WhenIgorIsNear { cell, reach } => cell.distance_to(igor) <= reach,
            Opening::WhenABombExplodesNear(_) => false,
            Opening::AfterTheLastEnemy => is_level_clear,
        }
    }

    pub fn is_opened_by_a_blast(&self, center: Position, radius: f64) -> bool {
        match self.opening {
            Opening::WhenABombExplodesNear(cell) => cell.standing_position().distance_to(center) <= radius,
            Opening::WhenIgorIsNear { .. } | Opening::AfterTheLastEnemy => false,
        }
    }

    pub fn is_near(&self, cell: Cell) -> bool {
        self.place.distance_to(cell) <= REACH
    }

    fn middle(&self) -> Position {
        self.place.standing_position().lowered(-CELL_SIZE / 2.0)
    }

    fn pull_on(&self, igor: Position) -> Velocity {
        let middle = self.middle();
        Velocity { x: stop_if_slow((middle.x - igor.x) * PULL), y: stop_if_slow((middle.y - igor.y) * PULL) }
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

pub fn undergo_a_blast(center: Position, radius: f64, stage: &mut Stage) {
    let is_opened =
        stage.level.floating_portal().is_some_and(|portal| portal.is_opened_by_a_blast(center, radius));
    if is_opened && stage.gateway == Gateway::Closed {
        stage.gateway = Gateway::AboutToOpen;
    }
}

pub fn takes_igor(stage: &mut Stage) -> bool {
    let Some(portal) = stage.level.floating_portal() else { return false };
    let igor = stage.igor.body.position.cell();
    let opens = match stage.gateway {
        Gateway::Closed => portal.is_opened_by(igor, stage.is_clear()),
        Gateway::AboutToOpen => true,
        Gateway::Open => false,
    };
    if opens {
        open(portal, stage);
    }
    let is_taken = stage.gateway == Gateway::Open && stage.is_clear() && portal.is_near(igor);
    stage.breaks_an_unknown_rule |= is_taken && stage.way_out != WayOut::Portal;
    let takes_him_where_he_wants_to_go = is_taken && stage.way_out == WayOut::Portal;
    if takes_him_where_he_wants_to_go {
        stage.igor.body.velocity = portal.pull_on(stage.igor.body.position);
    }
    takes_him_where_he_wants_to_go
}

fn open(portal: FloatingPortal, stage: &mut Stage) {
    stage.gateway = Gateway::Open;
    scatter(Splinters::Fire, portal.middle(), SPARKS_OF_ITS_OPENING, stage);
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
