//! The enemies that die because of the same bomb: those it touched, and those that its blocks of ice ran into.

use crate::stage::Birth;

#[derive(Clone, Debug, Default)]
pub struct Combos {
    deaths: Vec<(Birth, usize)>,
}

impl Combos {
    pub fn count_a_death(&mut self, bomb: Option<Birth>) {
        let Some(bomb) = bomb else { return };
        match self.deaths.iter_mut().find(|(known, _)| *known == bomb) {
            Some((_, deaths)) => *deaths += 1,
            None => self.deaths.push((bomb, 1)),
        }
    }

    pub fn best(&self) -> usize {
        self.deaths.iter().map(|&(_, deaths)| deaths).max().unwrap_or(0)
    }
}
