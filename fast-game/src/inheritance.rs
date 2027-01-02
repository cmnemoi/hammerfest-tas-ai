use crate::dice::Dice;
use crate::entrance::{Entrance, LockedKeys};
use crate::geometry::Position;
use crate::keys::Direction;
use crate::letters::Letters;
use crate::level::Level;
use crate::portal;
use crate::shaking::Shaking;

const FRAMES_WHILE_A_LEVEL_PUSHES_THE_ONE_ABOVE: usize = 50;
const FRAMES_WHILE_A_LEVEL_APPEARS_BEHIND_A_PORTAL: usize = 16;
const LAST_CYCLE_OF_A_SHIELD: f64 = 1.0;
/// The real game writes fewer digits than it uses.
const ROUNDING: f64 = 1e-6;

/// What a level gives to the next one, when Igor leaves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inheritance {
    pub x: f64,
    pub facing: Direction,
    pub falling_from: Option<f64>,
    pub is_shielded: bool,
    pub locked_keys: LockedKeys,
    pub dice: u32,
    /// How many letters of CRISTAL the next level draws, if it has a place for its objects.
    pub letters: usize,
    pub letters_collected: Letters,
    pub shaking: Shaking,
    /// How fast the portal that takes Igor pulls him up or down. He keeps this speed in the next level.
    pub pull_of_the_portal: Option<f64>,
}

impl Inheritance {
    /// How Igor enters the next level with this inheritance, from the entrance that the real game recorded
    /// after the usual one. What is the same in both stays as it was recorded.
    pub fn entrance_instead_of(self, usual: Inheritance, recorded: Entrance, next: &Level) -> Entrance {
        let mut entrance = recorded;
        if self.dice != usual.dice {
            entrance.dice = self.dice_at_the_start_of(next);
        }
        if recorded.letters_to_draw > 0 {
            entrance.letters_to_draw = self.letters;
        }
        if self.letters_collected != usual.letters_collected {
            entrance.letters_collected = self.letters_collected;
        }
        if self.shaking != usual.shaking {
            entrance.shaking = self.shaking;
        }
        entrance.locked_keys = self.locked_keys;
        if usual.keeps_igor_in_his_column(&recorded) {
            entrance.position = Position { x: self.x, ..recorded.position };
            entrance.facing = self.facing;
            entrance.falling_from = self.falling_from;
            if self.is_shielded != usual.is_shielded {
                entrance.shield_left = if self.is_shielded { LAST_CYCLE_OF_A_SHIELD } else { 0.0 };
            }
        }
        if let Some(pull) = self.pull_of_the_portal {
            entrance.facing = self.facing;
            if self.pull_of_the_portal != usual.pull_of_the_portal {
                entrance.velocity.y = pull;
            }
        }
        entrance
    }

    /// The portals of the next level already sparkle while it comes on the screen.
    pub fn dice_at_the_start_of(&self, next: &Level) -> u32 {
        let frames = if self.pull_of_the_portal.is_some() {
            FRAMES_WHILE_A_LEVEL_APPEARS_BEHIND_A_PORTAL
        } else {
            FRAMES_WHILE_A_LEVEL_PUSHES_THE_ONE_ABOVE
        };
        let mut dice = Dice::with_state(self.dice);
        for _ in 0..frames {
            portal::sparkle(next.portals(), &mut dice);
        }
        dice.state()
    }

    /// An umbrella or a door takes him to a place that does not depend on where he was.
    pub fn keeps_igor_in_his_column(&self, next: &Entrance) -> bool {
        (self.x - next.position.x).abs() < ROUNDING
    }
}
