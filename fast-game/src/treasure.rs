//! The special object that a level hides: the dice choose it as soon as Igor enters.

use crate::dice::Dice;
use crate::geometry::Position;
use crate::letters::Bag;
use crate::level::Level;

/// How likely each object is, by its number, for a player who has unlocked everything.
pub const ODDS: [(u32, i32); 78] = [
    (1, 2000),
    (2, 300),
    (3, 1000),
    (4, 2000),
    (5, 1000),
    (6, 2000),
    (7, 2000),
    (8, 1000),
    (9, 300),
    (11, 2000),
    (12, 1000),
    (13, 2000),
    (14, 1000),
    (15, 100),
    (16, 10),
    (17, 1),
    (18, 1000),
    (19, 300),
    (20, 2000),
    (21, 1000),
    (22, 1000),
    (23, 2000),
    (24, 300),
    (25, 300),
    (27, 1000),
    (28, 1000),
    (29, 300),
    (30, 1000),
    (31, 1000),
    (32, 2000),
    (33, 1000),
    (34, 10),
    (35, 1),
    (36, 300),
    (37, 1000),
    (38, 300),
    (39, 300),
    (64, 1000),
    (65, 1000),
    (66, 300),
    (67, 1000),
    (69, 1000),
    (70, 2000),
    (71, 2000),
    (72, 300),
    (73, 1000),
    (74, 2000),
    (75, 1000),
    (76, 300),
    (77, 1000),
    (78, 1000),
    (79, 300),
    (80, 2000),
    (81, 1000),
    (82, 1000),
    (83, 300),
    (84, 300),
    (85, 300),
    (86, 100),
    (87, 2000),
    (88, 300),
    (89, 300),
    (90, 300),
    (91, 300),
    (92, 100),
    (93, 300),
    (94, 300),
    (95, 10),
    (96, 100),
    (97, 10),
    (98, 1),
    (99, 10),
    (100, 100),
    (106, 10),
    (107, 10),
    (108, 1000),
    (112, 1),
    (114, 100),
];

/// One for the place, and one for the object.
pub const ROLLS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Treasure {
    pub number: u32,
    /// Among the places that the level has for it.
    pub place: usize,
}

impl Treasure {
    /// Rolls nothing in a level without any place for it.
    pub fn draw(level: &Level, dice: &mut Dice) -> Option<Treasure> {
        let places = level.places_for_the_treasure().len();
        (places > 0)
            .then(|| Treasure { place: dice.roll(places as i32) as usize, number: draw_an_object(dice) })
    }

    pub fn position_in(self, level: &Level) -> Position {
        level.places_for_the_treasure()[self.place]
    }

    /// Only umbrellas skip levels.
    pub fn levels_skipped(self) -> Option<u32> {
        match self.number {
            11 => Some(1),
            12 => Some(2),
            108 => Some(3),
            _ => None,
        }
    }
}

/// What a level will hide if Igor enters it with these dice.
pub fn treasure_of(level: &Level, letters_to_draw: usize, dice: u32) -> Option<Treasure> {
    let mut dice = Dice::with_state(dice);
    Bag::draw(letters_to_draw, &mut dice);
    Treasure::draw(level, &mut dice)
}

fn draw_an_object(dice: &mut Dice) -> u32 {
    let total_weight = ODDS.iter().map(|&(_, weight)| weight).sum();
    let mut left = dice.roll(total_weight);
    let is_reached = |&&(_, weight): &&(u32, i32)| {
        left -= weight;
        left < 0
    };
    ODDS.iter().find(is_reached).map_or(0, |&(number, _)| number)
}
