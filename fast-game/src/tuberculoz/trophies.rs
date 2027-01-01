//! Every five oranges killed, the boss gives a special object.

use crate::geometry::Position;
use crate::special_object::{GREAT_LAMP, IGOR_DOLL, LAMP, ObjectKind, SpecialObject};
use crate::stage::Stage;

const ORANGES_PER_OBJECT: usize = 5;
const ORANGES_FOR_A_LIFE: usize = 30;
/// The boss gives them in turn. They fall from there.
const LAMPS: [(u32, Position); 2] =
    [(LAMP, Position { x: 31.0, y: 0.0 }), (GREAT_LAMP, Position { x: 369.0, y: 0.0 })];
const PLACE_OF_THE_LIFE: Position = Position { x: 214.0, y: 340.0 };

#[derive(Clone, Copy, Debug, Default)]
pub struct Trophies {
    oranges_killed: usize,
}

/// Called after each move, because the birth of the objects gives their turn.
pub fn count_the_dead(stage: &mut Stage) {
    if stage.tuberculoz.is_none() {
        return;
    }
    let dead = stage.enemies.iter().filter(|enemy| enemy.is_dying() || enemy.is_gone).count();
    while stage.trophies.oranges_killed < dead {
        stage.trophies.oranges_killed += 1;
        let killed = stage.trophies.oranges_killed;
        if killed.is_multiple_of(ORANGES_PER_OBJECT) {
            let (number, place) = LAMPS[(killed / ORANGES_PER_OBJECT + 1) % LAMPS.len()];
            give(number, place, stage);
        }
        if killed == ORANGES_FOR_A_LIFE {
            give(IGOR_DOLL, PLACE_OF_THE_LIFE, stage);
        }
    }
}

/// An object replaces the last one of its kind.
fn give(number: u32, place: Position, stage: &mut Stage) {
    let Some(kind) = ObjectKind::with_an_effect(number) else { return };
    stage.special_objects.retain(|object| object.kind != kind);
    SpecialObject::put(kind, place, f64::INFINITY, stage);
}
