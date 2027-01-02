//! The quickest way found to each kind of situation, so that an exploration that ends badly is not lost:
//! the next ones may start again from the middle of it.

use std::collections::BTreeMap;

use super::history::History;
use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::enemy::Condition;
use crate::game::Game;
use crate::keys::Keys;

const COLUMNS_IN_A_ZONE: i32 = 4;
const ROWS_IN_A_ZONE: i32 = 5;

/// Games that look the same from afar. The first field is how much is left to do.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Situation {
    enemies_left: usize,
    healthy_enemies: usize,
    bombs: usize,
    igor_bombs: BombKind,
    zone_of_igor: (i32, i32),
}

impl Situation {
    /// Nothing once every enemy is doomed: only the way out is left, and any exploration finds it.
    pub fn of(game: &Game) -> Option<Situation> {
        let left = || game.enemies_to_kill().filter(|enemy| enemy.position().is_some());
        let enemies_left = left().filter(|enemy| enemy.condition() != Condition::Dying).count();
        let igor = game.igor_position().cell();
        (enemies_left > 0).then(|| Situation {
            enemies_left,
            healthy_enemies: left().filter(|enemy| enemy.condition() == Condition::Healthy).count(),
            bombs: game.bombs().len(),
            igor_bombs: game.igor_bombs(),
            zone_of_igor: (igor.column.div_euclid(COLUMNS_IN_A_ZONE), igor.row.div_euclid(ROWS_IN_A_ZONE)),
        })
    }
}

#[derive(Clone, Debug)]
struct Beginning {
    keys: Vec<Keys>,
    explorations_from_it: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Archive {
    beginnings: BTreeMap<Situation, Beginning>,
}

impl Archive {
    pub fn remember(&mut self, situation: Situation, history: &History) {
        self.keep_if_it_is_quicker(situation, history.frames(), || history.to_keys());
    }

    pub fn learn(&mut self, other: Archive) {
        for (situation, Beginning { keys, .. }) in other.beginnings {
            self.keep_if_it_is_quicker(situation, keys.len(), || keys);
        }
    }

    fn keep_if_it_is_quicker(
        &mut self,
        situation: Situation,
        frames: usize,
        keys: impl FnOnce() -> Vec<Keys>,
    ) {
        match self.beginnings.get_mut(&situation) {
            Some(known) if known.keys.len() <= frames => {}
            Some(known) => known.keys = keys(),
            None => {
                self.beginnings.insert(situation, Beginning { keys: keys(), explorations_from_it: 0 });
            }
        }
    }

    /// Every number of enemies left has the same chance, so that the start of the level does not hide
    /// its end. Then comes the situation from which the fewest explorations have started.
    pub fn pick(&mut self, dice: &mut Dice) -> Option<Vec<Keys>> {
        let mut enemies_left: Vec<usize> =
            self.beginnings.keys().map(|situation| situation.enemies_left).collect();
        enemies_left.dedup();
        if enemies_left.is_empty() {
            return None;
        }
        let chosen = enemies_left[dice.roll(enemies_left.len() as i32) as usize];
        let as_advanced =
            self.beginnings.iter_mut().filter(|(situation, _)| situation.enemies_left == chosen);
        let (_, beginning) = as_advanced
            .min_by_key(|(_, beginning)| (beginning.explorations_from_it, beginning.keys.len()))?;
        beginning.explorations_from_it += 1;
        Some(beginning.keys.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn situation(enemies_left: usize, column: i32) -> Situation {
        Situation {
            enemies_left,
            healthy_enemies: 0,
            bombs: 0,
            igor_bombs: BombKind::Classic,
            zone_of_igor: (column, 0),
        }
    }

    fn waiting(frames: usize) -> History {
        History::default().then(Keys::default(), frames)
    }

    fn frames_picked(archive: &mut Archive, times: usize) -> Vec<usize> {
        let mut dice = Dice::with_state(1);
        (0..times).filter_map(|_| archive.pick(&mut dice)).map(|keys| keys.len()).collect()
    }

    #[test]
    fn an_empty_archive_has_nothing_to_give() {
        assert_eq!(Archive::default().pick(&mut Dice::with_state(1)), None);
    }

    #[test]
    fn only_the_quickest_way_to_a_situation_is_kept() {
        let mut archive = Archive::default();
        for frames in [30, 20, 25] {
            archive.remember(situation(1, 0), &waiting(frames));
        }

        assert_eq!(frames_picked(&mut archive, 2), [20, 20]);
    }

    #[test]
    fn the_situations_least_explored_come_first() {
        let mut archive = Archive::default();
        for (column, frames) in [(0, 30), (1, 20), (2, 25)] {
            archive.remember(situation(1, column), &waiting(frames));
        }

        assert_eq!(frames_picked(&mut archive, 4), [20, 25, 30, 20]);
    }

    #[test]
    fn a_rare_situation_near_the_end_is_picked_as_often_as_the_many_ones_of_the_beginning() {
        let mut archive = Archive::default();
        archive.remember(situation(1, 0), &waiting(200));
        (0..20).for_each(|column| archive.remember(situation(4, column), &waiting(10)));

        let near_the_end = frames_picked(&mut archive, 200).iter().filter(|&&frames| frames == 200).count();

        assert!((70..130).contains(&near_the_end), "{near_the_end}");
    }
}
