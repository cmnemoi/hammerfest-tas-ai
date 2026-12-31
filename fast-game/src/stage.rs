use crate::ball_of_fire::BallOfFire;
use crate::bat::{self, Bat, fireball};
use crate::bomb::{self, Bomb};
use crate::clock::Clock;
use crate::combos::Combos;
use crate::crowd::{self, LoneLook};
use crate::dice::Dice;
use crate::elevator::Elevator;
use crate::enemy::{self, Enemy};
use crate::geometry::Position;
use crate::gifts::Gifts;
use crate::glasses::{self, Glasses};
use crate::glint::Glint;
use crate::hurry_up::HurryUps;
use crate::igor::Igor;
use crate::level::Level;
use crate::options::Options;
use crate::particle::{self, Particles};
use crate::piece::Piece;
use crate::portal::WayOut;
use crate::saw::Saw;
use crate::scripted_objects::ScriptedObjects;
use crate::shaking::Shaking;
use crate::shot::Shot;
use crate::special_object::SpecialObjects;
use crate::torch::Torch;
use crate::tuberculoz::trophies::{self, Trophies};
use crate::tuberculoz::{self, Tuberculoz};

/// The game moves enemies and bombs in the order of their birth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Birth(u32);

impl Birth {
    pub const AT_THE_START: Birth = Birth(0);
}

/// Everything there is in a level being played.
///
/// Whoever is being updated is taken out of the stage, changed, then put back: until then the
/// stage shows them as they were.
#[derive(Clone, Debug)]
pub struct Stage<'level> {
    pub level: &'level Level,
    pub options: Options,
    /// How many Igor had when he entered: the more he has, the less time the game leaves him.
    pub lives: u32,
    pub clock: Clock,
    pub dice: Dice,
    pub last_birth: Birth,
    pub hurry_ups: HurryUps,
    pub shaking: Shaking,
    pub igor: Igor,
    pub enemies: Vec<Enemy>,
    pub spears_that_have_not_looked_for_igor: Vec<LoneLook>,
    pub saws: Vec<Saw>,
    pub bat: Option<Bat>,
    pub tuberculoz: Option<Tuberculoz>,
    pub trophies: Trophies,
    /// The script gives them before the enemies appear.
    pub glasses: Vec<Glasses>,
    pub special_objects: SpecialObjects,
    pub scripted_objects: ScriptedObjects,
    pub elevator: Elevator,
    pub bombs: Vec<Bomb>,
    pub bombs_for_nothing: usize,
    pub combos: Combos,
    pub particles: Particles,
    pub shots: Vec<Shot>,
    /// Of the raspberries that go somewhere else.
    pub pieces: Vec<Piece>,
    /// Once the game has lost its patience.
    pub ball_of_fire: Option<BallOfFire>,
    /// Some levels have none.
    pub gifts: Option<Gifts>,
    pub glint: Option<Glint>,
    pub torches: Vec<Torch>,
    pub is_portal_open: bool,
    pub way_out: WayOut,
    /// Something happened whose effects have not been written yet: what follows would be wrong.
    pub breaks_an_unknown_rule: bool,
}

impl<'level> Stage<'level> {
    /// Enemies choose their target among the players at random, even when Igor is alone.
    pub fn choose_igor(&mut self) -> Position {
        let _only_player = self.dice.roll(1);
        self.igor.body.position
    }

    pub fn next_birth(&mut self) -> Birth {
        self.last_birth = Birth(self.last_birth.0 + 1);
        self.last_birth
    }

    pub fn update_enemies_and_bombs(&mut self) {
        glasses::sparkle(self);
        crowd::start_a_frame(self);
        crowd::update_those_after(0, self);
        bat::update(self);
        tuberculoz::update(self);
        trophies::count_the_dead(self);
        let mut has_the_fire_burnt = false;
        let (mut next_enemy, mut next_bomb) = (0, 0);
        let mut last_sparkle = Birth::AT_THE_START;
        loop {
            let enemy_birth = self.enemies.get(next_enemy).map(|enemy| enemy.birth);
            let bomb_birth = self.bombs.get(next_bomb).map(|bomb| bomb.birth);
            let next_birth = match (enemy_birth, bomb_birth) {
                (Some(enemy_birth), Some(bomb_birth)) => Some(enemy_birth.min(bomb_birth)),
                (only_enemy, only_bomb) => only_enemy.or(only_bomb),
            };
            if let Some(birth) = self.first_sparkle_after(last_sparkle)
                && next_birth.is_none_or(|next| birth < next)
            {
                Gifts::sparkle(&mut self.dice);
                last_sparkle = birth;
                continue;
            }
            let is_next = |birth: Birth| next_birth.is_none_or(|next| birth < next);
            if !has_the_fire_burnt && fireball::birth(self).is_some_and(is_next) {
                fireball::update(self);
                has_the_fire_burnt = true;
                continue;
            }
            match (enemy_birth, bomb_birth) {
                (Some(enemy_birth), Some(bomb_birth)) if bomb_birth < enemy_birth => {
                    bomb::update(next_bomb, self);
                    next_bomb += 1;
                }
                (Some(_), _) => {
                    enemy::update(next_enemy, self);
                    next_enemy += 1;
                    crowd::update_those_after(next_enemy, self);
                }
                (None, Some(_)) => {
                    bomb::update(next_bomb, self);
                    next_bomb += 1;
                }
                (None, None) => break,
            }
            trophies::count_the_dead(self);
        }
    }

    fn first_sparkle_after(&self, birth: Birth) -> Option<Birth> {
        let treasure = self.gifts.and_then(|gifts| gifts.birth_of_the_treasure());
        treasure.into_iter().chain(self.special_objects.births()).filter(|&sparkling| sparkling > birth).min()
    }

    pub fn is_clear(&self) -> bool {
        self.enemies.iter().all(|enemy| enemy.is_gone)
            && self.bat.as_ref().is_none_or(|bat| bat.is_gone)
            && self.tuberculoz.as_ref().is_none_or(|boss| boss.is_defeated)
    }

    /// The game gives no more of them once the enemies of the level are dead.
    pub fn can_have_objects(&self) -> bool {
        self.level.enemies().is_empty() || !self.is_clear()
    }

    /// The platforms may move once the enemies are gone, or because of where Igor is.
    pub fn move_the_platforms(&mut self) {
        let level = if self.is_clear() { self.level.once_cleared() } else { self.level };
        self.change_level(level);
        while let Some((passage, level)) = self.level.passage_near(self.igor.body.position.cell()) {
            self.change_level(level);
            crowd::ambush(&passage.ambush, self);
        }
    }

    fn change_level(&mut self, level: &'level Level) {
        if !std::ptr::eq(self.level, level) {
            particle::fall_anew(self);
            self.level = level;
        }
    }
}
