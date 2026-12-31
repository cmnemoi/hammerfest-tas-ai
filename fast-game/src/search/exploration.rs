use std::collections::HashMap;
use std::iter::repeat_n;

use super::deadline::Deadline;
use super::guide::Guide;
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
    /// The plan of the level, when this exploration follows it.
    pub guide: Option<&'level Guide<'level>>,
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
    /// How many steps of the plan are behind.
    steps_reached: usize,
}

impl Exploration<'_> {
    /// The routes that leave first. They all take about as long.
    pub fn run(&self, start: &Game) -> Vec<Route> {
        let mut game = start.clone();
        let mut steps_reached = 0;
        for &keys in &self.first_keys {
            game.play(keys);
            steps_reached = self.steps_reached(steps_reached, &game);
        }
        let mut attempts = vec![Attempt { game, keys: self.first_keys.clone(), steps_reached }];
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
        let mut continuations = Vec::with_capacity(CHOICES.len());
        let mut useless_jumps = Vec::new();
        for keys in CHOICES.iter().filter_map(|choice| choice.parse::<Keys>().ok()) {
            if useless_jumps.contains(&keys) {
                continue;
            }
            let held = self.hold(attempt, keys);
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
            .map(|attempt| {
                (
                    self.taste.frames_to_go(&attempt.game, self.paths) + self.cost_of_the_plan(&attempt),
                    attempt,
                )
            })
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
            .map(|attempt| {
                (
                    self.taste.frames_to_go_foreseen(&attempt.game, self.paths)
                        + self.cost_of_the_plan(&attempt),
                    attempt,
                )
            })
            .collect();
        ranked.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        ranked.into_iter().map(|(_, attempt)| attempt).take(self.games_kept).collect()
    }

    fn hold<'game>(&self, attempt: &Attempt<'game>, keys: Keys) -> Held<'game> {
        let mut game = attempt.game.clone();
        let mut steps_reached = attempt.steps_reached;
        let mut frames_held = 0;
        let mut igor_has_stood = false;
        while frames_held < self.taste.frames_between_choices && game.outcome() == Outcome::Playing {
            igor_has_stood |= game.igor_stands();
            game.play(keys);
            steps_reached = self.steps_reached(steps_reached, &game);
            frames_held += 1;
        }
        let is_over = matches!(game.outcome(), Outcome::Died | Outcome::Unknown);
        let attempt = (!is_over).then(|| {
            let keys = attempt.keys.iter().copied().chain(repeat_n(keys, frames_held)).collect();
            Attempt { game, keys, steps_reached }
        });
        Held { attempt, igor_has_stood }
    }

    fn steps_reached(&self, already: usize, game: &Game) -> usize {
        self.guide.map_or(already, |guide| guide.steps_reached(already, game))
    }

    fn cost_of_the_plan(&self, attempt: &Attempt) -> f64 {
        self.guide.map_or(0.0, |guide| {
            let frames_to_go = guide.frames_to_go(attempt.steps_reached, attempt.game.igor_position());
            self.taste.weight_of_the_plan * frames_to_go
        })
    }
}

struct Held<'level> {
    /// Nothing when Igor dies.
    attempt: Option<Attempt<'level>>,
    /// Whether a jump would have changed something.
    igor_has_stood: bool,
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
            guide: None,
            taste,
            games_kept: 1,
            longest_route: 900,
            first_keys: Vec::new(),
            deadline: Deadline::NEVER,
        };
        let continuations = exploration.continuations(&Attempt { game, keys: Vec::new(), steps_reached: 0 });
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
