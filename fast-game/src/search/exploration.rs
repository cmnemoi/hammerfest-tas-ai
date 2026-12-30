use std::collections::HashMap;

use super::paths::Paths;
use super::taste::{Resemblance, Taste, resemblance};
use super::{CHOICES, Route};
use crate::game::{Game, Outcome};
use crate::keys::Keys;

const GAMES_ALIKE: usize = 3;

pub struct Exploration<'level> {
    pub paths: &'level Paths,
    pub taste: Taste,
    pub games_kept: usize,
    pub longest_route: usize,
    pub first_keys: Vec<Keys>,
}

#[derive(Clone, Debug)]
struct Attempt<'level> {
    game: Game<'level>,
    keys: Vec<Keys>,
}

impl Exploration<'_> {
    /// The routes that leave first. They all take about as long.
    pub fn run(&self, start: &Game) -> Vec<Route> {
        let mut game = start.clone();
        self.first_keys.iter().for_each(|&keys| game.play(keys));
        let mut attempts = vec![Attempt { game, keys: self.first_keys.clone() }];
        while !attempts.is_empty() && attempts[0].keys.len() < self.longest_route {
            let next = attempts.iter().flat_map(|attempt| self.continuations(attempt));
            let (over, going_on): (Vec<Attempt>, Vec<Attempt>) =
                next.partition(|attempt| attempt.game.outcome() == Outcome::Left);
            if !over.is_empty() {
                return over.into_iter().map(|attempt| Route { keys: attempt.keys }).collect();
            }
            attempts = self.keep_the_most_promising(going_on);
        }
        Vec::new()
    }

    fn continuations<'game>(&self, attempt: &Attempt<'game>) -> Vec<Attempt<'game>> {
        let choices = CHOICES.iter().filter_map(|choice| choice.parse().ok());
        choices.filter_map(|keys| hold(attempt, keys, self.taste.frames_between_choices)).collect()
    }

    fn keep_the_most_promising<'game>(&self, attempts: Vec<Attempt<'game>>) -> Vec<Attempt<'game>> {
        let mut ranked: Vec<(f64, Attempt)> = attempts
            .into_iter()
            .map(|attempt| (self.taste.frames_to_go(&attempt.game, self.paths), attempt))
            .collect();
        ranked.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        let mut already_kept: HashMap<Resemblance, usize> = HashMap::new();
        ranked
            .into_iter()
            .map(|(_, attempt)| attempt)
            .filter(|attempt| {
                let alike = already_kept.entry(resemblance(&attempt.game)).or_default();
                *alike += 1;
                *alike <= GAMES_ALIKE
            })
            .take(self.games_kept)
            .collect()
    }
}

fn hold<'level>(attempt: &Attempt<'level>, keys: Keys, frames: usize) -> Option<Attempt<'level>> {
    let mut next = attempt.clone();
    for _ in 0..frames {
        next.game.play(keys);
        next.keys.push(keys);
        match next.game.outcome() {
            Outcome::Playing => {}
            Outcome::Left => break,
            Outcome::Died | Outcome::Unknown => return None,
        }
    }
    Some(next)
}
