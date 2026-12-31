//! Every five oranges killed, the boss gives a special object. Its stars roll dice until Igor picks it up.

use crate::geometry::Position;
use crate::stage::{Birth, Stage};

const ORANGES_PER_OBJECT: usize = 5;
const ORANGES_FOR_A_LIFE: usize = 30;
/// Objects of the same place replace each other.
const PLACES: [Position; 2] = [Position { x: 31.0, y: 80.0 }, Position { x: 369.0, y: 80.0 }];
const PLACE_OF_THE_LIFE: Position = Position { x: 214.0, y: 340.0 };
/// Close enough to pick it up, or almost.
const REACH: f64 = 45.0;

#[derive(Clone, Copy, Debug)]
struct Trophy {
    birth: Birth,
    place: Position,
}

#[derive(Clone, Debug, Default)]
pub struct Trophies {
    oranges_killed: usize,
    trophies: Vec<Trophy>,
}

impl Trophies {
    pub fn births(&self) -> impl Iterator<Item = Birth> {
        self.trophies.iter().map(|trophy| trophy.birth)
    }

    fn give(&mut self, birth: Birth, place: Position) {
        self.trophies.retain(|trophy| trophy.place != place);
        self.trophies.push(Trophy { birth, place });
    }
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
            let birth = stage.next_birth();
            stage.trophies.give(birth, PLACES[(killed / ORANGES_PER_OBJECT + 1) % PLACES.len()]);
        }
        if killed == ORANGES_FOR_A_LIFE {
            let birth = stage.next_birth();
            stage.trophies.give(birth, PLACE_OF_THE_LIFE);
        }
    }
}

pub fn is_igor_near_one(stage: &Stage) -> bool {
    let igor = stage.igor.body.position;
    stage.trophies.trophies.iter().any(|trophy| trophy.place.distance_to(igor) <= REACH)
}
