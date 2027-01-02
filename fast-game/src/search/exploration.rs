pub mod mission;

use std::collections::HashMap;

use super::archive::{Archive, Situation};
use super::deadline::Deadline;
use super::history::History;
use super::paths::Paths;
use super::taste::{Resemblance, Taste};
use super::{CHOICES, Route};
use crate::dice::Dice;
use crate::game::{Game, Outcome};
use crate::igor::UsefulKeys;
use crate::keys::Keys;

const GAMES_ALIKE: usize = 3;
/// Looking ahead is slow: only the most promising games deserve it.
const GAMES_FORESEEN_FOR_ONE_KEPT: usize = 2;
const CHOICES_BETWEEN_FORESIGHTS: usize = 2;
const SIDES_OF_A_COIN: i32 = 2;

pub struct Exploration<'level> {
    pub paths: &'level Paths,
    pub taste: Taste,
    pub games_kept: usize,
    pub longest_route: usize,
    pub first_keys: Vec<Keys>,
    pub deadline: Deadline,
    pub fills_the_archive: bool,
    /// Tries each choice half of the time. The other ones hardly differ from it, and a game that misses
    /// one this time soon gets another chance.
    pub coin: Option<Dice>,
    /// Which games are too much alike to all go on.
    pub resemblance: fn(&Game) -> Resemblance,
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
    history: History,
}

impl Exploration<'_> {
    /// Goes on until the first routes leave.
    pub fn run(&self, start: &Game) -> Findings {
        let mut archive = Archive::default();
        let has_left = |game: &Game| game.outcome() == Outcome::Left;
        let over = self.go_on_until(&has_left, 0, start, |attempts| {
            if self.fills_the_archive {
                for attempt in attempts {
                    if let Some(situation) = Situation::of(&attempt.game) {
                        archive.remember(situation, &attempt.history);
                    }
                }
            }
        });
        let routes = over
            .into_iter()
            .map(|attempt| Route::ending_like(&attempt.game, attempt.history.to_keys()))
            .collect();
        Findings { routes, archive }
    }

    /// The games that reach the goal first, or soon after, each with all its keys from the start.
    pub fn ways_to<'game>(
        &self,
        is_reached: &impl Fn(&Game) -> bool,
        frames_after_the_first_one: usize,
        start: &Game<'game>,
    ) -> Vec<(Game<'game>, Vec<Keys>)> {
        let over = self.go_on_until(is_reached, frames_after_the_first_one, start, |_| {});
        over.into_iter().map(|attempt| (attempt.game, attempt.history.to_keys())).collect()
    }

    fn go_on_until<'game>(
        &self,
        is_reached: &impl Fn(&Game) -> bool,
        frames_after_the_first_one: usize,
        start: &Game<'game>,
        mut look_at_those_kept: impl FnMut(&[Attempt<'game>]),
    ) -> Vec<Attempt<'game>> {
        let mut game = start.clone();
        self.first_keys.iter().for_each(|&keys| game.play(keys));
        let mut attempts = vec![Attempt { game, history: History::of(&self.first_keys) }];
        let mut over: Vec<Attempt> = Vec::new();
        let mut last_frame = self.longest_route;
        let mut choices_made = 0;
        let mut coin = self.coin;
        while !attempts.is_empty()
            && attempts[0].history.frames() < self.longest_route
            && !self.deadline.has_passed()
        {
            let next = attempts.iter().flat_map(|attempt| self.continuations(attempt, is_reached, &mut coin));
            let (just_over, going_on): (Vec<Attempt>, Vec<Attempt>) =
                next.partition(|attempt| is_reached(&attempt.game));
            if over.is_empty()
                && let Some(first) = just_over.iter().map(|attempt| attempt.history.frames()).min()
            {
                last_frame = first + frames_after_the_first_one;
            }
            over.extend(just_over);
            let frame = attempts[0].history.frames() + self.taste.frames_between_choices;
            if !over.is_empty() && frame >= last_frame {
                break;
            }
            attempts = self.keep_the_most_promising(going_on, choices_made);
            choices_made += 1;
            look_at_those_kept(&attempts);
        }
        over
    }

    /// The choices that change nothing are not tried: they would take the place of different games.
    fn continuations<'game>(
        &self,
        attempt: &Attempt<'game>,
        is_reached: &impl Fn(&Game) -> bool,
        coin: &mut Option<Dice>,
    ) -> Vec<Attempt<'game>> {
        let mut continuations = Vec::with_capacity(CHOICES.len());
        let mut tried: Vec<(Keys, Option<UsefulKeys>)> = Vec::with_capacity(CHOICES.len());
        let mut is_tried = |_: &Keys| coin.as_mut().is_none_or(|coin| coin.roll(SIDES_OF_A_COIN) == 0);
        for keys in CHOICES.iter().filter_map(|choice| choice.parse().ok()).filter(&mut is_tried) {
            if tried.iter().any(|&(other_keys, useful_keys)| adds_nothing(keys, other_keys, useful_keys)) {
                continue;
            }
            let held = hold(attempt, keys, self.taste.frames_between_choices, is_reached);
            tried.push((keys, held.useful_keys));
            continuations.extend(held.attempt);
        }
        continuations
    }

    fn keep_the_most_promising<'game>(
        &self,
        attempts: Vec<Attempt<'game>>,
        choices_made: usize,
    ) -> Vec<Attempt<'game>> {
        self.keep_the_closest(attempts, self.looks_ahead_after(choices_made), |game| {
            self.taste.frames_to_go(game, self.paths)
        })
    }

    fn looks_ahead_after(&self, choices_made: usize) -> bool {
        self.taste.looks_ahead() && choices_made.is_multiple_of(CHOICES_BETWEEN_FORESIGHTS)
    }

    /// The closest to a goal that may not be the exit.
    fn keep_the_closest<'game>(
        &self,
        attempts: Vec<Attempt<'game>>,
        looks_ahead: bool,
        frames_to_go: impl Fn(&Game) -> f64,
    ) -> Vec<Attempt<'game>> {
        let ranked = from_the_least(attempts, |attempt| frames_to_go(&attempt.game));
        let mut already_kept: HashMap<Resemblance, usize> = HashMap::new();
        let promising = ranked
            .filter(|attempt| {
                let alike = already_kept.entry((self.resemblance)(&attempt.game)).or_default();
                *alike += 1;
                *alike <= GAMES_ALIKE
            })
            .take(if looks_ahead { GAMES_FORESEEN_FOR_ONE_KEPT * self.games_kept } else { self.games_kept })
            .collect();
        if looks_ahead { self.keep_those_with_the_best_future(promising, frames_to_go) } else { promising }
    }

    fn keep_those_with_the_best_future<'game>(
        &self,
        attempts: Vec<Attempt<'game>>,
        frames_to_go: impl Fn(&Game) -> f64,
    ) -> Vec<Attempt<'game>> {
        let ranked = from_the_least(attempts, |attempt| self.taste.foreseen(&attempt.game, &frames_to_go));
        ranked.take(self.games_kept).collect()
    }
}

/// Games are big: they stay where they are while their places are sorted.
fn from_the_least<Item>(items: Vec<Item>, estimate: impl Fn(&Item) -> f64) -> impl Iterator<Item = Item> {
    let mut ranking: Vec<(f64, usize)> = items.iter().map(estimate).zip(0..).collect();
    ranking.sort_by(|(one, _), (other, _)| one.total_cmp(other));
    let mut items: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    ranking.into_iter().filter_map(move |(_, place)| items[place].take())
}

/// Whether these keys give the same game as other ones, during which only some keys were useful.
fn adds_nothing(keys: Keys, other_keys: Keys, useful_keys: Option<UsefulKeys>) -> bool {
    useful_keys.is_none_or(|useful| {
        let what_counts = Keys {
            direction: keys.direction,
            jump: keys.jump && useful.jump,
            bomb: keys.bomb && useful.bomb,
            down: keys.down && useful.down,
        };
        what_counts == other_keys
    })
}

struct Held<'level> {
    /// Nothing when Igor dies.
    attempt: Option<Attempt<'level>>,
    /// Nothing when no key at all would have changed anything.
    useful_keys: Option<UsefulKeys>,
}

fn hold<'level>(
    attempt: &Attempt<'level>,
    keys: Keys,
    frames: usize,
    is_reached: &impl Fn(&Game) -> bool,
) -> Held<'level> {
    let mut game = attempt.game.clone();
    let mut frames_held = 0;
    let mut useful_keys: Option<UsefulKeys> = None;
    while frames_held < frames && game.outcome() == Outcome::Playing && !is_reached(&game) {
        useful_keys = useful_during_the_hold(useful_keys, game.useful_keys());
        game.play(keys);
        frames_held += 1;
    }
    let is_over = matches!(game.outcome(), Outcome::Died | Outcome::Unknown);
    let history = attempt.history.then(keys, frames_held);
    let attempt = (!is_over).then_some(Attempt { game, history });
    Held { attempt, useful_keys }
}

/// A key held jumps as soon as Igor lands, but the other ones only count when they are pressed.
fn useful_during_the_hold(so_far: Option<UsefulKeys>, now: Option<UsefulKeys>) -> Option<UsefulKeys> {
    match (so_far, now) {
        (Some(so_far), Some(now)) => Some(UsefulKeys { jump: so_far.jump || now.jump, ..so_far }),
        _ => so_far.or(now),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;
    use crate::portal::WayOut;
    use crate::search::Heuristics;
    use crate::search::taste::resemblance;
    use std::path::Path;

    const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.800328458614617 friction 0.800746282009275 dice 1662076203 letters 1 rolls 5 shake 2.3892508140906 1.5 11.2";

    const LEVELS_WITH_PEARS_KIWIS_AND_WHALES: [&str; 5] = ["050", "070", "080", "089", "093"];

    fn entering(level: &Level) -> Game<'_> {
        Game::start(level, ENTRANCE.parse().unwrap())
    }

    fn play_until_igor_stands(game: &mut Game) {
        while !game.igor_stands() {
            game.play(Keys::default());
        }
    }

    fn play(game: &mut Game, choice: &str, frames: usize) {
        (0..frames).for_each(|_| game.play(choice.parse().unwrap()));
    }

    fn choices_tried(game: &Game) -> Vec<String> {
        choices_tried_with(None, game)
    }

    fn choices_tried_with(mut coin: Option<Dice>, game: &Game) -> Vec<String> {
        let mut taste = Taste::pick(Heuristics::NONE, &mut Dice::with_state(1));
        taste.frames_between_choices = 3;
        let exploration = Exploration {
            paths: &Paths::of(game.level(), WayOut::Bottom, true),
            taste,
            games_kept: 1,
            longest_route: 900,
            first_keys: Vec::new(),
            deadline: Deadline::NEVER,
            fills_the_archive: false,
            coin: None,
            resemblance,
        };
        let attempt = Attempt { game: game.clone(), history: History::default() };
        let continuations = exploration.continuations(&attempt, &|_| false, &mut coin);
        continuations.iter().map(|attempt| attempt.history.to_keys()[0].to_string()).collect()
    }

    #[test]
    fn nothing_is_worth_trying_before_igor_is_on_the_screen() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut above_the_screen = ENTRANCE.parse::<crate::entrance::Entrance>().unwrap();
        above_the_screen.position.y = -100.0;

        assert_eq!(choices_tried(&Game::start(&level, above_the_screen)), ["-"]);
    }

    #[test]
    fn without_a_bomb_nearby_igor_only_moves_jumps_or_drops_one() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = entering(&level);
        play_until_igor_stands(&mut game);

        assert_eq!(choices_tried(&game), ["-", "L", "R", "U", "LU", "RU", "S", "LS", "RS", "LUS", "RUS"]);
    }

    #[test]
    fn a_coin_leaves_out_half_of_the_choices() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = entering(&level);
        play_until_igor_stands(&mut game);
        let all = choices_tried(&game).len();

        let tried: usize =
            (0..100).map(|seed| choices_tried_with(Some(Dice::with_state(seed)), &game).len()).sum();

        assert!((40..60).contains(&(tried / all)), "{tried} choices tried out of {}", 100 * all);
    }

    #[test]
    fn a_jump_in_the_air_changes_nothing_so_it_is_not_tried() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = entering(&level);
        play(&mut game, "-", 1);
        assert!(!game.igor_stands());

        assert_eq!(choices_tried(&game), ["-", "L", "R", "S", "LS", "RS"]);
    }

    #[test]
    fn a_bomb_nearby_can_be_sent_upwards() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = entering(&level);
        play_until_igor_stands(&mut game);
        play(&mut game, "S", 1);
        play(&mut game, "-", 1);

        assert_eq!(choices_tried(&game), CHOICES);
    }

    #[test]
    fn a_key_still_held_does_nothing_more() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = entering(&level);
        play_until_igor_stands(&mut game);
        play(&mut game, "S", 1);

        assert_eq!(choices_tried(&game), ["-", "L", "R", "U", "LU", "RU", "D", "LD", "RD"]);
    }

    #[test]
    fn keys_that_add_nothing_give_the_same_game_whatever_the_enemies_do() {
        let mut dice = Dice::with_state(7);
        for number in LEVELS_WITH_PEARS_KIWIS_AND_WHALES {
            let file = LEVEL_10.replace("010", number);
            let level = Level::load(Path::new(&file)).unwrap();
            for _ in 0..8 {
                let mut game = entering(&level);
                while game.outcome() == Outcome::Playing {
                    every_choice_that_adds_nothing_is_like_another_one(&game);
                    let keys = CHOICES[dice.roll(CHOICES.len() as i32) as usize];
                    play(&mut game, keys, 1 + dice.roll(8) as usize);
                }
            }
        }
    }

    fn every_choice_that_adds_nothing_is_like_another_one(game: &Game) {
        let attempt = Attempt { game: game.clone(), history: History::default() };
        let held: Vec<(Keys, Held)> = CHOICES
            .iter()
            .map(|choice| choice.parse().unwrap())
            .map(|keys| (keys, hold(&attempt, keys, 4, &|_| false)))
            .collect();
        let seen = |held: &Held| {
            held.attempt.as_ref().map(|attempt| (attempt.game.dice(), attempt.game.igor_position()))
        };
        for (keys, one) in &held {
            for (other_keys, other) in &held {
                if adds_nothing(*keys, *other_keys, other.useful_keys) {
                    assert_eq!(seen(one), seen(other), "{keys} and {other_keys}");
                }
            }
        }
    }

    #[test]
    fn a_bomb_thrown_from_the_air_cannot_be_kicked_again_yet() {
        let level = Level::load(Path::new(LEVEL_10)).unwrap();
        let mut game = entering(&level);
        play_until_igor_stands(&mut game);
        play(&mut game, "U", 2);
        play(&mut game, "S", 1);
        play(&mut game, "-", 1);

        assert_eq!(choices_tried(&game), ["-", "L", "R"]);
    }
}
