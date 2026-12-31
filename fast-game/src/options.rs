use std::{fmt, str::FromStr};

use crate::clock::CYCLES_PER_SECOND;

const WALKING_SPEED: f64 = 4.3;
pub const HURRY_UPS: usize = 2;
const SECONDS_BEFORE_EACH_HURRY_UP: [f64; HURRY_UPS] = [35.0, 25.0];
/// The game gets harder with each life that the player has beyond these ones.
const LIVES_OF_AN_EASY_GAME: u32 = 3;
const DIFFICULTY_OF_A_LIFE: f64 = 0.05;
const DIFFICULTY_OF_NIGHTMARE: f64 = 1.4;

/// What the player chooses before the run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Cauchemar: Igor is faster, but so are the enemies.
    pub nightmare: bool,
    /// Tornade: Igor is faster.
    pub boost: bool,
}

impl Options {
    pub fn igor_speed(self) -> f64 {
        let factor = match (self.nightmare, self.boost) {
            (false, false) => 1.0,
            (true, false) | (false, true) => 1.3,
            (true, true) => 1.6,
        };
        WALKING_SPEED * factor
    }

    pub fn makes_igor_run(self) -> bool {
        self.nightmare || self.boost
    }

    pub fn anger_of_the_enemies_at_first(self) -> u32 {
        u32::from(self.nightmare)
    }

    /// The first one makes the enemies angrier, and the second one calls a ball of fire.
    pub fn cycles_before_the_hurry_up(self, lives: u32, hurry_ups_so_far: usize) -> f64 {
        SECONDS_BEFORE_EACH_HURRY_UP[hurry_ups_so_far] * CYCLES_PER_SECOND / self.difficulty(lives)
    }

    pub fn difficulty(self, lives: u32) -> f64 {
        let extra_lives = lives.saturating_sub(LIVES_OF_AN_EASY_GAME);
        let nightmare = if self.nightmare { DIFFICULTY_OF_NIGHTMARE } else { 1.0 };
        (1.0 + DIFFICULTY_OF_A_LIFE * f64::from(extra_lives)) * nightmare
    }
}

/// The names that the game gives to the options, such as `nightmare,boost,noeffect`.
impl FromStr for Options {
    type Err = RefusedOptions;

    fn from_str(text: &str) -> Result<Options, RefusedOptions> {
        let mut options = Options::default();
        let mut has_objects_that_help_igor = true;
        for name in text.split(',').filter(|&name| name != "-") {
            match name {
                "nightmare" => options.nightmare = true,
                "boost" => options.boost = true,
                "noeffect" => has_objects_that_help_igor = false,
                unknown => return Err(RefusedOptions::UnknownOption(unknown.to_owned())),
            }
        }
        if has_objects_that_help_igor {
            return Err(RefusedOptions::ObjectsThatHelpIgor);
        }
        Ok(options)
    }
}

/// A run with these options would need rules that have not been written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusedOptions {
    UnknownOption(String),
    ObjectsThatHelpIgor,
}

impl fmt::Display for RefusedOptions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RefusedOptions::UnknownOption(name) => {
                write!(formatter, "the rules of the option {name} are not known")
            }
            RefusedOptions::ObjectsThatHelpIgor => formatter
                .write_str("the objects that help Igor are not known: the option noeffect must remove them"),
        }
    }
}

impl std::error::Error for RefusedOptions {}
