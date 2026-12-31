//! Objects whose stars roll dice, until Igor picks them up.

use crate::geometry::{Position, Size};
use crate::igor::Igor;
use crate::stage::{Birth, Stage};

/// Close enough to pick one up, or almost.
const REACH: f64 = 45.0;
const KNOCK_OF_A_TRINKET: f64 = 320.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    /// It knocks every enemy.
    SilverTrinket,
    /// It takes Igor to the next level, whoever is still alive.
    RedUmbrella,
    WithUnknownEffects,
}

impl ObjectKind {
    pub fn numbered(number: f64) -> ObjectKind {
        match number {
            11.0 => ObjectKind::RedUmbrella,
            28.0 => ObjectKind::SilverTrinket,
            _ => ObjectKind::WithUnknownEffects,
        }
    }

    /// Nothing when it has not been measured.
    fn size(self) -> Option<Size> {
        match self {
            ObjectKind::SilverTrinket => Some(Size { width: 17.55, height: 30.0 }),
            ObjectKind::RedUmbrella => Some(Size { width: 37.65, height: 33.25 }),
            ObjectKind::WithUnknownEffects => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct SpecialObject {
    kind: ObjectKind,
    birth: Birth,
    place: Position,
    is_taken: bool,
}

impl SpecialObject {
    fn is_within_reach_of(&self, igor: &Igor) -> bool {
        !self.is_taken && self.kind.size().is_some_and(|size| igor.touches_an_object(self.place, size))
    }
}

#[derive(Clone, Debug, Default)]
pub struct SpecialObjects(Vec<SpecialObject>);

impl SpecialObjects {
    pub fn births(&self) -> impl Iterator<Item = Birth> {
        self.0.iter().map(|object| object.birth)
    }

    pub fn put(&mut self, kind: ObjectKind, birth: Birth, place: Position) {
        self.0.push(SpecialObject { kind, birth, place, is_taken: false });
    }

    pub fn remove_from(&mut self, place: Position) {
        self.0.retain(|object| object.place != place);
    }

    /// Those that Igor has just taken shine once more.
    pub fn clean_up(&mut self) {
        self.0.retain(|object| !object.is_taken);
    }

    pub fn trinkets(&self) -> impl Iterator<Item = Position> {
        self.0.iter().filter(|object| object.kind == ObjectKind::SilverTrinket).map(|object| object.place)
    }
}

pub fn meet_igor(igor: &Igor, stage: &mut Stage) {
    for index in 0..stage.special_objects.0.len() {
        let object = stage.special_objects.0[index];
        if !object.is_within_reach_of(igor) {
            continue;
        }
        stage.special_objects.0[index].is_taken = true;
        match object.kind {
            ObjectKind::SilverTrinket => knock_every_enemy(stage),
            ObjectKind::RedUmbrella => stage.has_taken_the_umbrella = true,
            ObjectKind::WithUnknownEffects => {}
        }
    }
}

fn knock_every_enemy(stage: &mut Stage) {
    for enemy in &mut stage.enemies {
        enemy.knock_for(KNOCK_OF_A_TRINKET);
    }
}

pub fn is_igor_near_an_unknown_one(stage: &Stage) -> bool {
    let igor = stage.igor.body.position;
    let mut unknown_ones =
        stage.special_objects.0.iter().filter(|object| object.kind == ObjectKind::WithUnknownEffects);
    unknown_ones.any(|object| object.place.distance_to(igor) <= REACH)
}
