//! Objects whose stars roll dice, until Igor picks them up.

use crate::geometry::Position;
use crate::stage::{Birth, Stage};

/// Close enough to pick one up, or almost.
const REACH: f64 = 45.0;

#[derive(Clone, Copy, Debug)]
struct SpecialObject {
    birth: Birth,
    place: Position,
}

#[derive(Clone, Debug, Default)]
pub struct SpecialObjects(Vec<SpecialObject>);

impl SpecialObjects {
    pub fn older_than_the_enemies(places: impl Iterator<Item = Position>) -> SpecialObjects {
        SpecialObjects(places.map(|place| SpecialObject { birth: Birth::AT_THE_START, place }).collect())
    }

    pub fn count_the_older_than_the_enemies(&self) -> usize {
        self.births().filter(|&birth| birth == Birth::AT_THE_START).count()
    }

    pub fn births(&self) -> impl Iterator<Item = Birth> {
        self.0.iter().map(|object| object.birth)
    }

    pub fn put(&mut self, birth: Birth, place: Position) {
        self.0.push(SpecialObject { birth, place });
    }

    pub fn remove_from(&mut self, place: Position) {
        self.0.retain(|object| object.place != place);
    }
}

pub fn is_igor_near_one(stage: &Stage) -> bool {
    let igor = stage.igor.body.position;
    stage.special_objects.0.iter().any(|object| object.place.distance_to(igor) <= REACH)
}
