use crate::enemy::{Condition, Enemy};
use crate::game::Game;

/// The enemies that have died, from the first one. Their order must be the one in which they appear.
#[derive(Clone, Debug, Default)]
pub struct Deaths(Vec<usize>);

impl Deaths {
    pub fn look_at(&mut self, game: &Game) {
        for (number, enemy) in game.enemies().iter().enumerate() {
            if is_dead(enemy) && !self.0.contains(&number) {
                self.0.push(number);
            }
        }
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    pub fn are_in_order(&self) -> bool {
        self.0.iter().enumerate().all(|(rank, &number)| rank == number)
    }
}

/// The shell of a litchi vanishes when it comes out of it: another enemy takes its place.
fn is_dead(enemy: &Enemy) -> bool {
    let has_left_its_shell = enemy.child().is_some();
    let has_vanished = enemy.position().is_none() && !has_left_its_shell;
    has_vanished || enemy.condition() == Condition::Dying
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::keys::Keys;
    use crate::level::Level;

    const LEVEL: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level058.lvl";
    const A_LITCHI_LOSING_ITS_SHELL: &str =
        include_str!("../../../tests/recordings/a_lychee_losing_its_peel.txt");

    #[test]
    fn nobody_dead_is_a_good_beginning() {
        assert!(Deaths::default().are_in_order());
    }

    #[test]
    fn the_enemies_must_die_as_they_appear() {
        assert!(Deaths(vec![0, 1, 2]).are_in_order());
        assert!(!Deaths(vec![0, 2]).are_in_order());
        assert!(!Deaths(vec![1]).are_in_order());
    }

    #[test]
    fn a_litchi_that_loses_its_shell_is_not_dead() {
        let level = Level::load(Path::new(LEVEL)).unwrap();
        let (entrance, _) = A_LITCHI_LOSING_ITS_SHELL.split_once(" bombs ").unwrap();
        let mut game = Game::start(&level, entrance.parse().unwrap());
        let mut deaths = Deaths::default();

        for frame in A_LITCHI_LOSING_ITS_SHELL.lines().skip(1) {
            let keys: Keys = frame.split(' ').next().unwrap().parse().unwrap();
            game.play(keys);
            deaths.look_at(&game);
        }

        assert!(game.enemies().iter().any(|enemy| enemy.child().is_some()));
        assert_eq!(deaths.count(), 0);
    }
}
