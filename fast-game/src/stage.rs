use crate::bomb::Bomb;
use crate::clock::Clock;
use crate::dice::Dice;
use crate::enemy::Enemy;
use crate::geometry::Position;
use crate::igor::Igor;
use crate::level::Level;
use crate::options::Options;
use crate::particle::{self, Particles};
use crate::saw::Saw;
use crate::shaking::Shaking;
use crate::shot::Shot;

/// Everything there is in a level being played.
///
/// Whoever is being updated is taken out of the stage, changed, then put back: until then the
/// stage shows them as they were.
#[derive(Clone, Debug)]
pub struct Stage<'level> {
    pub level: &'level Level,
    pub options: Options,
    pub clock: Clock,
    pub dice: Dice,
    /// Then the enemies get angrier, in a way that has not been written yet.
    pub cycles_before_the_hurry_up: f64,
    pub shaking: Shaking,
    pub igor: Igor,
    pub enemies: Vec<Enemy>,
    /// Each of them rolls dice for that at its first frame.
    pub have_spears_looked_for_igor: bool,
    pub saws: Vec<Saw>,
    pub bombs: Vec<Bomb>,
    pub bombs_for_nothing: usize,
    pub particles: Particles,
    pub shots: Vec<Shot>,
    /// Something happened whose effects have not been written yet: what follows would be wrong.
    pub breaks_an_unknown_rule: bool,
}

impl Stage<'_> {
    /// Enemies choose their target among the players at random, even when Igor is alone.
    pub fn choose_igor(&mut self) -> Position {
        let _only_player = self.dice.roll(1);
        self.igor.body.position
    }

    pub fn is_clear(&self) -> bool {
        self.enemies.iter().all(|enemy| enemy.is_gone)
    }

    pub fn open_the_end_of_the_level(&mut self) {
        let open_level = self.level.once_cleared();
        if !std::ptr::eq(self.level, open_level) {
            particle::catch_up(self);
            self.level = open_level;
        }
    }
}
