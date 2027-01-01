use crate::game::{Game, Outcome};
use crate::keys::Keys;
use crate::search::order::{Attempt, CrystalCatch};
use crate::search::polish::{LONGEST_CHANGE, Playable};

/// What ends a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    LeaveTheLastLevel,
    /// Once its enemies have died in order.
    TakeTheCrystal,
}

/// A game played for its goal.
#[derive(Clone, Debug)]
pub enum Pursuit<'level> {
    OfTheExit(Game<'level>),
    OfTheCrystal(CrystalCatch<'level>),
}

impl<'level> Pursuit<'level> {
    pub fn starting(game: Game<'level>, goal: Goal) -> Pursuit<'level> {
        match goal {
            Goal::LeaveTheLastLevel => Pursuit::OfTheExit(game),
            Goal::TakeTheCrystal => Pursuit::OfTheCrystal(CrystalCatch::after(game)),
        }
    }

    pub fn game(&self) -> &Game<'level> {
        match self {
            Pursuit::OfTheExit(game) => game,
            Pursuit::OfTheCrystal(catch) => &catch.game,
        }
    }

    pub fn has_succeeded(&self) -> bool {
        match self {
            Pursuit::OfTheExit(game) => game.outcome() == Outcome::Left,
            Pursuit::OfTheCrystal(catch) => catch.is_caught,
        }
    }

    fn has_failed(&self) -> bool {
        match self {
            Pursuit::OfTheExit(game) => matches!(game.outcome(), Outcome::Died | Outcome::Unknown),
            Pursuit::OfTheCrystal(catch) => catch.is_over() && !catch.is_caught,
        }
    }

    /// The keys until the goal, and the game then. The last keys are held on for a while when there are too
    /// few of them.
    pub fn follow(&self, keys: &[Keys], most_frames: usize) -> Option<(Vec<Keys>, Pursuit<'level>)> {
        let last = *keys.last()?;
        let held_on = std::iter::repeat_n(last, LONGEST_CHANGE as usize);
        let mut pursuit = self.clone();
        let mut played = Vec::with_capacity(keys.len());
        for keys in keys.iter().copied().chain(held_on).take(most_frames) {
            pursuit.play(keys);
            played.push(keys);
            if pursuit.has_succeeded() {
                return Some((played, pursuit));
            }
            if pursuit.has_failed() {
                return None;
            }
        }
        None
    }
}

impl Playable for Pursuit<'_> {
    fn play(&mut self, keys: Keys) {
        match self {
            Pursuit::OfTheExit(game) => game.play(keys),
            Pursuit::OfTheCrystal(catch) => catch.play(keys),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::order::the_order_in_the_real_game::{keys_played, start};

    const FRAMES_UNTIL_THE_CRYSTAL: usize = 632;

    #[test]
    fn an_order_ends_when_igor_takes_its_crystal() {
        let order = Pursuit::starting(start(), Goal::TakeTheCrystal);

        let (keys, _) = order.follow(&keys_played(), usize::MAX).unwrap();

        assert_eq!(keys.len(), FRAMES_UNTIL_THE_CRYSTAL);
        assert!(order.follow(&keys_played(), FRAMES_UNTIL_THE_CRYSTAL - 1).is_none());
    }
}
