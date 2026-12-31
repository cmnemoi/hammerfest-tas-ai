//! What is about to happen if Igor only waits: where the enemies walk, and what the burning bombs do.
//!
//! The enemies do not know the future either: they follow the dice. So this is exact as long as
//! Igor does nothing that changes the dice, and must be done again after each choice.

use crate::bomb::BLAST_RADIUS;
use crate::enemy::{Condition, Enemy};
use crate::game::{Game, Outcome};
use crate::keys::Keys;

const FRAMES_BETWEEN_CHECKPOINTS: usize = 16;

pub struct Foresight<'level> {
    /// The game at the end, or just before Igor dies.
    pub later: Game<'level>,
    /// The enemies that a bomb dropped right now would touch.
    pub enemies_that_come_to_igor: usize,
}

impl<'level> Foresight<'level> {
    /// Looks ahead for as long as the fuse of a bomb dropped now would burn.
    pub fn of(game: &Game<'level>, frames: usize) -> Foresight<'level> {
        let mut checkpoint = game.clone();
        let mut later = game.clone();
        for frames_waited in 0..frames {
            let frames_since_the_checkpoint = frames_waited % FRAMES_BETWEEN_CHECKPOINTS;
            if frames_since_the_checkpoint == 0 && frames_waited > 0 {
                checkpoint = later.clone();
            }
            later.play(Keys::default());
            if later.outcome() != Outcome::Playing {
                (0..frames_since_the_checkpoint).for_each(|_| checkpoint.play(Keys::default()));
                return Foresight { later: checkpoint, enemies_that_come_to_igor: 0 };
            }
        }
        let enemies_that_come_to_igor = if game.igor_stands() { enemies_around_igor(&later) } else { 0 };
        Foresight { later, enemies_that_come_to_igor }
    }
}

fn enemies_around_igor(game: &Game) -> usize {
    let igor = game.igor_position();
    let healthy = game.enemies().iter().filter(|enemy| enemy.condition() == Condition::Healthy);
    healthy
        .filter_map(Enemy::position)
        .filter(|place| place.y <= igor.y + 1.0 && place.distance_to(igor) <= BLAST_RADIUS)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;
    use std::path::Path;

    const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.800328458614617 friction 0.800746282009275 dice 1662076203 letters 1 rolls 5 shake 2.3892508140906 1.5 11.2";
    const FUSE: usize = 57;

    #[test]
    fn it_is_the_future_of_a_game_in_which_igor_waits() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let game = Game::start(&level, ENTRANCE.parse().unwrap());
        let mut waited = game.clone();
        (0..FUSE).for_each(|_| waited.play(Keys::default()));

        let foresight = Foresight::of(&game, FUSE);

        assert_eq!(foresight.later.dice(), waited.dice());
    }

    #[test]
    fn enemies_that_stay_far_from_igor_do_not_come_to_him() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let game = Game::start(&level, ENTRANCE.parse().unwrap());

        assert_eq!(Foresight::of(&game, FUSE).enemies_that_come_to_igor, 0);
    }

    #[test]
    fn a_bomb_dropped_when_enemies_are_coming_touches_as_many_as_foreseen() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game =
            Game::start(&level, ENTRANCE.replace("igor 70.0 139.0", "igor 290.0 399.0").parse().unwrap());
        while Foresight::of(&game, FUSE).enemies_that_come_to_igor == 0 {
            assert_eq!(game.outcome(), Outcome::Playing, "no enemy ever comes");
            game.play(Keys::default());
        }

        game.play("S".parse().unwrap());
        (0..FUSE + 2).for_each(|_| game.play(Keys::default()));

        assert_eq!(game.bombs_for_nothing(), 0);
    }
}
