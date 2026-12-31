//! The keys held since the start of a level. Thousands of games begin with the same ones, so they share them.

use std::iter::{repeat_n, successors};
use std::rc::Rc;

use crate::keys::Keys;

#[derive(Clone, Debug, Default)]
pub struct History {
    last_hold: Option<Rc<Hold>>,
}

#[derive(Debug)]
struct Hold {
    before: History,
    keys: Keys,
    frames: usize,
    frames_since_the_start: usize,
}

impl History {
    pub fn of(all_keys: &[Keys]) -> History {
        all_keys.iter().fold(History::default(), |history, &keys| history.then(keys, 1))
    }

    pub fn then(&self, keys: Keys, frames: usize) -> History {
        let frames_since_the_start = self.frames() + frames;
        History {
            last_hold: Some(Rc::new(Hold { before: self.clone(), keys, frames, frames_since_the_start })),
        }
    }

    pub fn frames(&self) -> usize {
        self.last_hold.as_ref().map_or(0, |hold| hold.frames_since_the_start)
    }

    pub fn to_keys(&self) -> Vec<Keys> {
        let from_the_last_one = successors(self.last_hold.as_ref(), |hold| hold.before.last_hold.as_ref());
        let mut all_keys: Vec<Keys> =
            from_the_last_one.flat_map(|hold| repeat_n(hold.keys, hold.frames)).collect();
        all_keys.reverse();
        all_keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str) -> Keys {
        text.parse().unwrap()
    }

    #[test]
    fn it_gives_the_keys_back_in_the_order_in_which_they_were_held() {
        let history = History::of(&[keys("L"), keys("U")]).then(keys("S"), 2).then(keys("-"), 1);

        assert_eq!(history.to_keys(), ["L", "U", "S", "S", "-"].map(keys));
        assert_eq!(history.frames(), 5);
    }

    #[test]
    fn two_games_that_begin_alike_do_not_change_each_other() {
        let beginning = History::of(&[keys("L")]);

        let (one, other) = (beginning.then(keys("U"), 1), beginning.then(keys("D"), 1));

        assert_eq!(one.to_keys(), ["L", "U"].map(keys));
        assert_eq!(other.to_keys(), ["L", "D"].map(keys));
    }
}
