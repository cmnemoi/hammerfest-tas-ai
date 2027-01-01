//! Objects that fall, and whose stars roll dice until Igor picks them up.
//!
//! With the option `noeffect`, those that the game draws at random do nothing. Those of the scripts and
//! of Tuberculoz keep their effect.

mod pictures;

use crate::body::{Body, Traveller, advance};
use crate::dice::Dice;
use crate::geometry::{Position, Size};
use crate::igor::Igor;
use crate::letters::Letter;
use crate::stage::{Birth, Stage};

use pictures::PICTURES;

const ROLLS_OF_A_STAR: usize = 4;
const KNOCK_OF_A_TRINKET: f64 = 320.0;
/// The game puts the objects just above the ground, and lets them fall.
const HEIGHT_AT_FIRST: f64 = 1.0;
/// An object that falls out of the level comes back there.
const ABOVE_THE_SCREEN: f64 = -31.0;

pub const LAMP: u32 = 4;
pub const GREAT_LAMP: u32 = 5;
/// All the letters have this number and this size.
const LETTER: u32 = 0;
const RED_UMBRELLA: u32 = 11;
const SILVER_TRINKET: u32 = 28;
pub const IGOR_DOLL: u32 = 36;

/// What an object looks like.
#[derive(Debug)]
pub struct Picture {
    number: u32,
    /// One size per frame, again and again.
    sizes: &'static [(f64, f64)],
}

impl Picture {
    /// The table has every object that the game gives.
    fn numbered(number: u32) -> &'static Picture {
        PICTURES.iter().find(|picture| picture.number == number).unwrap_or(&PICTURES[0])
    }

    fn size_after(&self, frames: usize) -> Size {
        let (width, height) = self.sizes[frames % self.sizes.len()];
        Size { width, height }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Unknown,
    /// It shines, and only makes the next levels harder.
    GivesALife,
    KnocksEveryEnemy,
    /// It takes Igor to the next level, whoever is still alive.
    SkipsLevels(u32),
    /// Igor can then have this many bombs at the same time.
    GivesBombs(usize),
    /// It does not shine.
    GivesALetter(Letter),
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
            RED_UMBRELLA => Effect::SkipsLevels(1),
            SILVER_TRINKET => Effect::KnocksEveryEnemy,
            IGOR_DOLL => Effect::GivesALife,
            _ => return None,
        };
        Some(ObjectKind { picture: Picture::numbered(number), effect })
    }

    pub fn umbrella(number: u32, levels_skipped: u32) -> ObjectKind {
        ObjectKind { picture: Picture::numbered(number), effect: Effect::SkipsLevels(levels_skipped) }
    }

    pub fn with_an_unknown_effect(number: u32) -> ObjectKind {
        ObjectKind { picture: Picture::numbered(number), effect: Effect::Unknown }
    }

    pub fn letter(letter: Letter) -> ObjectKind {
        ObjectKind { picture: Picture::numbered(LETTER), effect: Effect::GivesALetter(letter) }
    }

    pub fn without_effect(number: u32) -> ObjectKind {
        ObjectKind { picture: Picture::numbered(number), effect: Effect::None }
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
        let birth = stage.next_birth();
        stage.special_objects.push(SpecialObject::born_at(birth, kind, place, life));
    }

    pub fn put_before_the_enemies(kind: ObjectKind, place: Position, stage: &mut Stage) {
        stage.special_objects.push(SpecialObject::born_at(Birth::AT_THE_START, kind, place, f64::INFINITY));
    }

    fn born_at(birth: Birth, kind: ObjectKind, place: Position, life: f64) -> SpecialObject {
        SpecialObject {
            kind,
            birth,
            body: Body::at(place.lowered(-HEIGHT_AT_FIRST)),
            age_in_frames: 0,
            life_left: life,
            is_gone: false,
        }
    }

    pub fn is_a_trinket(&self) -> bool {
        self.kind.effect == Effect::KnocksEveryEnemy
    }

    pub fn letter(&self) -> Option<Letter> {
        match self.kind.effect {
            Effect::GivesALetter(letter) => Some(letter),
            _ => None,
        }
    }

    pub fn position(&self) -> Position {
        self.body.position
    }

    fn update(&mut self, stage: &mut Stage) {
        if self.letter().is_none() {
            sparkle(&mut stage.dice);
        }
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
            Effect::Unknown => stage.breaks_an_unknown_rule = true,
            Effect::GivesALife => sparkle(&mut stage.dice),
            Effect::KnocksEveryEnemy => knock_every_enemy(stage),
            Effect::SkipsLevels(levels) => stage.levels_skipped = Some(levels),
            Effect::GivesBombs(bombs) => stage.most_bombs_of_igor = stage.most_bombs_of_igor.max(bombs),
            Effect::GivesALetter(letter) => stage.collect(letter),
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

/// Of an object that does not move on itself.
pub fn size_of(number: u32) -> Size {
    Picture::numbered(number).size_after(0)
}

pub fn sparkle(dice: &mut Dice) {
    if dice.roll(4) == 0 {
        dice.skip(ROLLS_OF_A_STAR);
    }
}

/// Gives how many there are.
pub fn update_those_before_the_enemies(stage: &mut Stage) -> usize {
    let are_before = |object: &&SpecialObject| object.birth == Birth::AT_THE_START;
    let count = stage.special_objects.iter().take_while(are_before).count();
    (0..count).for_each(|index| update(index, stage));
    count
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
