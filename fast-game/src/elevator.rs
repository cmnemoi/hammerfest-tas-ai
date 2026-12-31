//! The way out of the last level. A bomb frees the fruits, which bring the elevator, and Igor leaves as soon as he is
//! in front of it. He can no longer move once the fruits are free: he had better be there already.

use crate::geometry::Position;
use crate::stage::Stage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Elevator {
    #[default]
    Away,
    /// It comes at the next frame.
    Called,
    Open,
}

pub fn undergo_a_blast(center: Position, radius: f64, stage: &mut Stage) {
    if stage.elevator == Elevator::Away && stage.level.has_a_prison_to_blow_up(center, radius) {
        stage.elevator = Elevator::Called;
    }
}

pub fn takes_igor(stage: &mut Stage) -> bool {
    let is_igor_there = stage.level.is_near_the_elevator(stage.igor.body.position.cell());
    match stage.elevator {
        Elevator::Away => false,
        Elevator::Called => {
            stage.elevator = Elevator::Open;
            stage.igor.body.velocity.x = 0.0;
            false
        }
        Elevator::Open => {
            let stays_there_for_long = stage.igor.body.is_stable && !is_igor_there;
            stage.breaks_an_unknown_rule |= stays_there_for_long;
            is_igor_there
        }
    }
}
