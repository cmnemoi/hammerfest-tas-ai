//! The big crystal that the game gives when the enemies die in the order in which they appear. It falls from the top
//! of the screen, and bursts when Igor touches it.

use crate::enemy::Enemy;
use crate::geometry::Position;
use crate::particle::{Splinters, scatter};
use crate::stage::Stage;

const WHERE_IT_APPEARS: Position = Position { x: 200.0, y: -51.0 };
const SPEED: f64 = 5.0;
const MIDDLE_BELOW_ITS_PLACE: f64 = 30.0;
const REACH: f64 = 50.0;
const SPLINTERS: usize = 15;

#[derive(Clone, Copy, Debug)]
pub enum Crystal {
    /// Nobody has died before an older one yet.
    Deserved,
    /// Someone has.
    Lost,
    Falling(Position),
    Taken,
}

/// Once everyone has moved.
pub fn update(stage: &mut Stage) {
    match stage.crystal {
        Crystal::Deserved if !die_in_order(&stage.enemies) => stage.crystal = Crystal::Lost,
        Crystal::Deserved if stage.is_clear() && !stage.enemies.is_empty() => {
            stage.crystal = Crystal::Falling(WHERE_IT_APPEARS);
        }
        Crystal::Falling(place) => stage.crystal = fall(place, stage),
        Crystal::Deserved | Crystal::Lost | Crystal::Taken => {}
    }
}

fn fall(place: Position, stage: &mut Stage) -> Crystal {
    let middle = place.lowered(MIDDLE_BELOW_ITS_PLACE);
    if stage.igor.body.position.is_within(REACH, middle) {
        scatter(Splinters::Bomb, middle, SPLINTERS, stage);
        return Crystal::Taken;
    }
    Crystal::Falling(place.lowered(SPEED * stage.clock.cycles_per_frame()))
}

fn die_in_order(enemies: &[Enemy]) -> bool {
    enemies.iter().skip_while(|enemy| enemy.is_dead()).all(|enemy| !enemy.is_dead())
}
