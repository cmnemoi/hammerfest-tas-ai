//! Objects that fall, and whose stars roll dice until Igor picks them up.
//!
//! With the option `noeffect`, those that the game draws at random do nothing. Those of the scripts and
//! of Tuberculoz keep their effect.

mod pictures;

use crate::body::{Body, Traveller, advance};
use crate::dice::Dice;
use crate::geometry::{Position, Size};
use crate::igor::Igor;
use crate::stage::{Birth, Stage};

use pictures::PICTURES;

const ROLLS_OF_A_STAR: usize = 4;
const KNOCK_OF_A_TRINKET: f64 = 320.0;
/// How likely an object is, by its rarity.
const WEIGHTS: [i32; 7] = [0, 2000, 1000, 300, 100, 10, 1];
/// The game puts the objects just above the ground, and lets them fall.
const HEIGHT_AT_FIRST: f64 = 1.0;
/// An object that falls out of the level comes back there.
const ABOVE_THE_SCREEN: f64 = -31.0;

pub const LAMP: u32 = 4;
pub const GREAT_LAMP: u32 = 5;
const RED_UMBRELLA: u32 = 11;
const SILVER_TRINKET: u32 = 28;
pub const IGOR_DOLL: u32 = 36;

/// What an object looks like, and how rare it is.
#[derive(Debug)]
pub struct Picture {
    number: u32,
    rarity: usize,
    /// One size per frame, again and again.
    sizes: &'static [(f64, f64)],
}

impl Picture {
    fn numbered(number: u32) -> Option<&'static Picture> {
        PICTURES.iter().find(|picture| picture.number == number)
    }

    fn weight(&self) -> i32 {
        WEIGHTS[self.rarity]
    }

    fn size_after(&self, frames: usize) -> Size {
        let (width, height) = self.sizes[frames % self.sizes.len()];
        Size { width, height }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    /// It shines, and only makes the next levels harder.
    GivesALife,
    KnocksEveryEnemy,
    /// It takes Igor to the next level, whoever is still alive.
    LeavesTheLevel,
    /// Igor can then have this many bombs at the same time.
    GivesBombs(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct ObjectKind {
    picture: &'static Picture,
    effect: Effect,
}

impl PartialEq for ObjectKind {
    fn eq(&self, other: &ObjectKind) -> bool {
        self.picture.number == other.picture.number && self.effect == other.effect
    }
}

impl ObjectKind {
    /// Nothing when nobody has measured what this object does.
    pub fn with_an_effect(number: u32) -> Option<ObjectKind> {
        let effect = match number {
            LAMP => Effect::GivesBombs(3),
            GREAT_LAMP => Effect::GivesBombs(6),
            RED_UMBRELLA => Effect::LeavesTheLevel,
            SILVER_TRINKET => Effect::KnocksEveryEnemy,
            IGOR_DOLL => Effect::GivesALife,
            _ => return None,
        };
        Some(ObjectKind { picture: Picture::numbered(number)?, effect })
    }

    pub fn drawn_by(dice: &mut Dice) -> ObjectKind {
        let total = PICTURES.iter().map(Picture::weight).sum();
        let mut left = dice.roll(total);
        let is_drawn = |picture: &&Picture| {
            left -= picture.weight();
            left < 0
        };
        let picture = PICTURES.iter().find(is_drawn).unwrap_or(&PICTURES[0]);
        ObjectKind { picture, effect: Effect::None }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SpecialObject {
    pub kind: ObjectKind,
    pub birth: Birth,
    body: Body,
    age_in_frames: usize,
    life_left: f64,
    is_gone: bool,
}

impl SpecialObject {
    pub fn put(kind: ObjectKind, place: Position, life: f64, stage: &mut Stage) {
        let object = SpecialObject {
            kind,
            birth: stage.next_birth(),
            body: Body::at(place.lowered(-HEIGHT_AT_FIRST)),
            age_in_frames: 0,
            life_left: life,
            is_gone: false,
        };
        stage.special_objects.push(object);
    }

    pub fn is_a_trinket(&self) -> bool {
        self.kind.effect == Effect::KnocksEveryEnemy
    }

    pub fn position(&self) -> Position {
        self.body.position
    }

    fn update(&mut self, stage: &mut Stage) {
        sparkle(&mut stage.dice);
        self.age_in_frames += 1;
        advance(self, stage);
        if self.body.is_below_the_screen() {
            let position = Position { y: ABOVE_THE_SCREEN, ..self.body.position };
            self.body = Body { ignores_next_gravity: false, ..Body::at(position) };
        }
        self.life_left -= stage.clock.cycles_per_frame();
        self.is_gone |= self.life_left <= 0.0;
    }

    fn size(&self) -> Size {
        self.kind.picture.size_after(self.age_in_frames)
    }

    fn be_picked_up(&mut self, stage: &mut Stage) {
        self.is_gone = true;
        match self.kind.effect {
            Effect::None => {}
            Effect::GivesALife => sparkle(&mut stage.dice),
            Effect::KnocksEveryEnemy => knock_every_enemy(stage),
            Effect::LeavesTheLevel => stage.has_taken_the_umbrella = true,
            Effect::GivesBombs(bombs) => stage.most_bombs_of_igor = stage.most_bombs_of_igor.max(bombs),
        }
    }
}

impl Traveller for SpecialObject {
    fn body(&mut self) -> &mut Body {
        &mut self.body
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        let igor = &stage.igor;
        let meets_igor =
            igor.occupies(self.body.position.cell()) && igor.overlaps(self.body.position, self.size());
        if meets_igor && !self.is_gone {
            self.be_picked_up(stage);
        }
    }
}

pub fn sparkle(dice: &mut Dice) {
    if dice.roll(4) == 0 {
        dice.skip(ROLLS_OF_A_STAR);
    }
}

pub fn update(index: usize, stage: &mut Stage) {
    let mut object = stage.special_objects[index];
    object.update(stage);
    stage.special_objects[index] = object;
}

pub fn meet_igor(igor: &Igor, stage: &mut Stage) {
    for index in 0..stage.special_objects.len() {
        let mut object = stage.special_objects[index];
        if !object.is_gone && igor.touches_an_object(object.body.position, object.size()) {
            object.be_picked_up(stage);
            stage.special_objects[index] = object;
        }
    }
}

/// Those that Igor has just picked up still shine once.
pub fn clean_up(objects: &mut Vec<SpecialObject>) {
    objects.retain(|object| !object.is_gone);
}

fn knock_every_enemy(stage: &mut Stage) {
    for enemy in &mut stage.enemies {
        enemy.knock_for(KNOCK_OF_A_TRINKET);
    }
}
