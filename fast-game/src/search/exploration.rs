use std::collections::HashMap;
use std::iter::repeat_n;

use super::archive::{Archive, Situation};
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
    pub fills_the_archive: bool,
}

#[derive(Debug, Default)]
pub struct Findings {
    /// They all take about as long.
    pub routes: Vec<Route>,
    pub archive: Archive,
}

#[derive(Clone, Debug)]
struct Attempt<'level> {
    game: Game<'level>,
    keys: Vec<Keys>,
}

impl Exploration<'_> {
    /// Goes on until the first routes leave.
    pub fn run(&self, start: &Game) -> Findings {
        let mut archive = Archive::default();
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
                let routes =
                    over.into_iter().map(|attempt| Route::ending_like(&attempt.game, attempt.keys)).collect();
                return Findings { routes, archive };
            }
            attempts = self.keep_the_most_promising(going_on, choices_made);
            choices_made += 1;
            if self.fills_the_archive {
                for attempt in &attempts {
                    if let Some(situation) = Situation::of(&attempt.game) {
                        archive.remember(situation, &attempt.keys);
                    }
                }
            }
        }
        Findings { routes: Vec::new(), archive }
    }

    fn continuations<'game>(&self, attempt: &Attempt<'game>) -> Vec<Attempt<'game>> {
        let mut continuations = Vec::with_capacity(CHOICES.len());
        let mut useless_jumps = Vec::new();
        for keys in CHOICES.iter().filter_map(|choice| choice.parse::<Keys>().ok()) {
            if useless_jumps.contains(&keys) {
                continue;
            }
            let held = hold(attempt, keys, self.taste.frames_between_choices);
            if !held.igor_has_stood {
                useless_jumps.push(Keys { jump: true, ..keys });
            }
            continuations.extend(held.attempt);
        }
        continuations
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

struct Held<'level> {
    /// Nothing when Igor dies.
    attempt: Option<Attempt<'level>>,
    /// Whether a jump would have changed something.
    igor_has_stood: bool,
}

fn hold<'level>(attempt: &Attempt<'level>, keys: Keys, frames: usize) -> Held<'level> {
    let mut game = attempt.game.clone();
    let mut frames_held = 0;
    let mut igor_has_stood = false;
    while frames_held < frames && game.outcome() == Outcome::Playing {
        igor_has_stood |= game.igor_stands();
        game.play(keys);
        frames_held += 1;
    }
    let is_over = matches!(game.outcome(), Outcome::Died | Outcome::Unknown);
    let attempt = (!is_over).then(|| {
        let keys = attempt.keys.iter().copied().chain(repeat_n(keys, frames_held)).collect();
        Attempt { game, keys }
    });
    Held { attempt, igor_has_stood }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;
    use crate::level::Level;
    use crate::search::Heuristics;
    use std::path::Path;

    const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.800328458614617 friction 0.800746282009275 dice 1662076203 letters 1 rolls 5 shake 2.3892508140906 1.5 11.2";

    fn jumps_tried(igor_stands: bool) -> usize {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = Game::start(&level, ENTRANCE.parse().unwrap());
        while game.igor_stands() != igor_stands {
            game.play(Keys::default());
        }
        let mut taste = Taste::pick(Heuristics::NONE, &mut Dice::with_state(1));
        taste.frames_between_choices = 3;
        let exploration = Exploration {
            paths: &Paths::of(&level, true),
            taste,
            games_kept: 1,
            longest_route: 900,
            first_keys: Vec::new(),
            deadline: Deadline::NEVER,
            fills_the_archive: false,
        };
        let continuations = exploration.continuations(&Attempt { game, keys: Vec::new() });
        continuations.iter().filter(|attempt| attempt.keys[0].jump).count()
    }

    #[test]
    fn a_jump_in_the_air_changes_nothing_so_it_is_not_tried() {
        assert_eq!(jumps_tried(false), 0);
    }

    #[test]
    fn every_jump_from_the_ground_is_tried() {
        let every_jump = CHOICES.iter().filter(|choice| choice.contains('U')).count();

        assert_eq!(jumps_tried(true), every_jump);
    }
}
