//! Every five oranges killed, the boss gives a special object.

use crate::geometry::Position;
use crate::special_object::ObjectKind;
use crate::stage::Stage;

const ORANGES_PER_OBJECT: usize = 5;
const ORANGES_FOR_A_LIFE: usize = 30;
/// Objects of the same place replace each other.
const PLACES: [Position; 2] = [Position { x: 31.0, y: 80.0 }, Position { x: 369.0, y: 80.0 }];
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
            give(PLACES[(killed / ORANGES_PER_OBJECT + 1) % PLACES.len()], stage);
        }
        if killed == ORANGES_FOR_A_LIFE {
            give(PLACE_OF_THE_LIFE, stage);
        }
    }
}

fn give(place: Position, stage: &mut Stage) {
    let birth = stage.next_birth();
    stage.special_objects.remove_from(place);
    stage.special_objects.put(ObjectKind::WithUnknownEffects, birth, place);
}
