use std::collections::HashMap;
use std::iter::repeat_n;

use super::deadline::Deadline;
use super::paths::Paths;
use super::taste::{Resemblance, Taste, resemblance};
use super::{CHOICES, Route};
use crate::game::{Game, Outcome};
use crate::keys::Keys;

const GAMES_ALIKE: usize = 3;
/// Looking ahead is slow: only the most promising games deserve it.
const GAMES_FORESEEN_FOR_ONE_KEPT: usize = 2;
const CHOICES_BETWEEN_FORESIGHTS: usize = 2;

pub struct Exploration<'level> {
    pub paths: &'level Paths,
    pub taste: Taste,
    pub games_kept: usize,
    pub longest_route: usize,
    pub first_keys: Vec<Keys>,
    pub deadline: Deadline,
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
        let mut choices_made = 0;
        while !attempts.is_empty()
            && attempts[0].keys.len() < self.longest_route
            && !self.deadline.has_passed()
        {
            for attempt in &mut attempts {
                attempt.game.prepare_to_be_continued();
            }
            let next = attempts.iter().flat_map(|attempt| self.continuations(attempt));
            let (over, going_on): (Vec<Attempt>, Vec<Attempt>) =
                next.partition(|attempt| attempt.game.outcome() == Outcome::Left);
            if !over.is_empty() {
                return over
                    .into_iter()
                    .map(|attempt| Route::ending_like(&attempt.game, attempt.keys))
                    .collect();
            }
            attempts = self.keep_the_most_promising(going_on, choices_made);
            choices_made += 1;
        }
        Vec::new()
    }

    fn continuations<'game>(&self, attempt: &Attempt<'game>) -> Vec<Attempt<'game>> {
        let choices = CHOICES.iter().filter_map(|choice| choice.parse().ok());
        choices.filter_map(|keys| hold(attempt, keys, self.taste.frames_between_choices)).collect()
    }

    fn keep_the_most_promising<'game>(
        &self,
        attempts: Vec<Attempt<'game>>,
        choices_made: usize,
    ) -> Vec<Attempt<'game>> {
        let looks_ahead = self.taste.looks_ahead() && choices_made.is_multiple_of(CHOICES_BETWEEN_FORESIGHTS);
        let mut ranked: Vec<(f64, Attempt)> = attempts
            .into_iter()
            .map(|attempt| (self.taste.frames_to_go(&attempt.game, self.paths), attempt))
            .collect();
        ranked.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        let mut already_kept: HashMap<Resemblance, usize> = HashMap::new();
        let promising = ranked
            .into_iter()
            .map(|(_, attempt)| attempt)
            .filter(|attempt| {
                let alike = already_kept.entry(resemblance(&attempt.game)).or_default();
                *alike += 1;
                *alike <= GAMES_ALIKE
            })
            .take(if looks_ahead { GAMES_FORESEEN_FOR_ONE_KEPT * self.games_kept } else { self.games_kept })
            .collect();
        if looks_ahead { self.keep_those_with_the_best_future(promising) } else { promising }
    }

    fn keep_those_with_the_best_future<'game>(&self, attempts: Vec<Attempt<'game>>) -> Vec<Attempt<'game>> {
        let mut ranked: Vec<(f64, Attempt)> = attempts
            .into_iter()
            .map(|attempt| (self.taste.frames_to_go_foreseen(&attempt.game, self.paths), attempt))
            .collect();
        ranked.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        ranked.into_iter().map(|(_, attempt)| attempt).take(self.games_kept).collect()
    }
}

fn hold<'level>(attempt: &Attempt<'level>, keys: Keys, frames: usize) -> Option<Attempt<'level>> {
    let mut game = attempt.game.clone();
    let mut frames_held = 0;
    while frames_held < frames && game.outcome() == Outcome::Playing {
        game.play(keys);
        frames_held += 1;
    }
    if matches!(game.outcome(), Outcome::Died | Outcome::Unknown) {
        return None;
    }
    let all_keys = attempt.keys.iter().copied().chain(repeat_n(keys, frames_held)).collect();
    Some(Attempt { game, keys: all_keys })
}
