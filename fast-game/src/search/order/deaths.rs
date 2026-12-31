use crate::enemy::Condition;
use crate::game::Game;

/// The enemies that have died, from the first one. Their order must be the one in which they appear.
#[derive(Clone, Debug, Default)]
pub struct Deaths(Vec<usize>);

impl Deaths {
    pub fn look_at(&mut self, game: &Game) {
        for (number, enemy) in game.enemies().iter().enumerate() {
            let is_dead = enemy.position().is_none() || enemy.condition() == Condition::Dying;
            if is_dead && !self.0.contains(&number) {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
