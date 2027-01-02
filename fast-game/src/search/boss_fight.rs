//! Looks for quick fights against Tuberculoz, one wound after the other.
//!
//! It stays out of reach for 120 frames after each wound, so a perfect fight hurts it again right then. This
//! needs an orange ready each time. The boss throws the bombs they come out of when the dice say so, and
//! where the dice say so. As Igor can change the dice all along, any entrance leads to good fights.
//!
//! A search of the whole level would keep the games that are ahead at the start, and lose the other ones. This
//! one keeps the best beginnings up to each wound, and goes on from them. Each pass climbs all the steps
//! again: it starts more often from the beginnings that led to the quickest next wounds.

use std::collections::{HashMap, HashSet};

use super::deadline::Deadline;
use super::exploration::Exploration;
use super::paths::Paths;
use super::taste::{Resemblance, Taste, resemblance};
use super::{
    CHOICES, FIRST_DICE, Heuristics, LARGEST_DICE, Route, in_parallel, keep_the_quickest,
    without_needless_bombs,
};
use crate::dice::Dice;
use crate::enemy::Condition;
use crate::entrance::Entrance;
use crate::game::{Game, Outcome};
use crate::keys::Keys;
use crate::level::Level;
use crate::portal::WayOut;
use crate::tuberculoz::BOMBS_PER_THROW;

const WOUNDS: usize = 10;
/// The boss gets ready for 282 frames.
const LONGEST_WAIT_FOR_A_THROW: usize = 300;
const LONGEST_HOLD_BEFORE_THE_THROW: i32 = 12;
const WAITS_TRIED_BY_A_WORKER: usize = 75;
const WORKERS_THAT_WAIT: usize = 16;
/// The first bombs fall anywhere: many ways to start are needed for a quick first wound.
const BEGINNINGS_BEFORE_THE_THROW: usize = 20;
const EXPLORATIONS_BEFORE_THE_FIRST_WOUND: usize = 5;
const LONGEST_STEP: usize = 260;
/// A wound that comes later may leave more oranges for the next ones.
const FRAMES_AFTER_THE_FIRST_WOUND_FOUND: usize = 12;
const BEGINNINGS_KEPT_FROM_AN_EXPLORATION: usize = 10;
const BEGINNINGS_ALIKE: usize = 2;
/// How much later the next wound comes with no orange left, with one, and so on.
const FRAMES_LOST_PER_ORANGES_LEFT: [usize; 3] = [70, 8, 3];
const LONGEST_WAY_OUT: usize = 400;
const EXPLORATIONS_TO_LEAVE: usize = 4;

#[derive(Clone, Copy, Debug)]
pub struct FightEffort {
    /// How many times to climb from the entrance to the last wound.
    pub passes: usize,
    pub explorations_from_a_step: usize,
    /// How many games of an exploration go on after each choice.
    pub games_kept: usize,
    /// For each wound.
    pub beginnings_kept: usize,
    pub routes_wanted: usize,
    /// Another seed finds other fights.
    pub seed: u32,
}

/// The quickest ways found to defeat the boss and leave. The same effort always finds the same ones.
pub fn find_fights(level: &Level, entrance: Entrance, effort: FightEffort) -> Vec<Route> {
    let start = Game::start(level, entrance);
    let mut fight = Fight::starting(&start, effort);
    for _ in 0..effort.passes {
        fight.look_for_throws();
        (0..WOUNDS).for_each(|wounds| fight.go_on_from(wounds));
    }
    without_needless_bombs(fight.ways_out(), &start)
}

/// The keys from the entrance to a step of the fight.
#[derive(Clone, Debug)]
struct Beginning {
    keys: Vec<Keys>,
    /// The frames it takes, and those that it will cost later.
    merit: usize,
    dice: u32,
    looks_like: Resemblance,
    tries: usize,
    best_wound_after_it: Option<usize>,
}

impl Beginning {
    fn leading_to(game: &Game, keys: Vec<Keys>) -> Beginning {
        let wounds_left = WOUNDS - wounds_given(game);
        Beginning {
            merit: keys.len() + frames_lost_for_lack_of_oranges(oranges_left(game), wounds_left),
            keys,
            dice: game.dice(),
            looks_like: resemblance(game),
            tries: 0,
            best_wound_after_it: None,
        }
    }

    fn rank_of_what_follows(&self) -> usize {
        self.best_wound_after_it.unwrap_or(usize::MAX)
    }

    fn learn(&mut self, wound: usize) {
        self.best_wound_after_it = Some(self.rank_of_what_follows().min(wound));
    }
}

struct Fight<'start, 'level> {
    start: &'start Game<'level>,
    paths: Paths,
    effort: FightEffort,
    dice: Dice,
    /// The best beginnings for each number of wounds given. The first ones end with a throw of bombs.
    steps: Vec<Vec<Beginning>>,
}

impl<'start, 'level> Fight<'start, 'level> {
    fn starting(start: &'start Game<'level>, effort: FightEffort) -> Fight<'start, 'level> {
        Fight {
            start,
            paths: Paths::of(start.level(), WayOut::Bottom, true),
            effort,
            dice: Dice::with_state(FIRST_DICE + effort.seed),
            steps: vec![Vec::new(); WOUNDS + 1],
        }
    }

    /// Nothing else counts before the first throw: Igor moves and drops bombs at random to change the dice.
    fn look_for_throws(&mut self) {
        let workers: Vec<Dice> = (0..WORKERS_THAT_WAIT)
            .map(|_| Dice::with_state(self.dice.roll(LARGEST_DICE) as u32 + 1))
            .collect();
        let throws = in_parallel(&workers, |dice| {
            let mut dice = *dice;
            (0..WAITS_TRIED_BY_A_WORKER)
                .filter_map(|_| wait_for_a_throw(self.start, &mut dice))
                .collect::<Vec<_>>()
        });
        let beginnings = &mut self.steps[0];
        beginnings.extend(throws);
        beginnings.sort_by_key(|beginning| {
            (beginning.rank_of_what_follows(), beginning.tries, beginning.keys.len())
        });
        let mut known = HashSet::new();
        beginnings.retain(|beginning| known.insert((beginning.dice, beginning.looks_like.clone())));
        beginnings.truncate(BEGINNINGS_BEFORE_THE_THROW * self.effort.beginnings_kept);
    }

    fn go_on_from(&mut self, wounds: usize) {
        if self.steps[wounds].is_empty() {
            return;
        }
        let explorations = match wounds {
            0 => EXPLORATIONS_BEFORE_THE_FIRST_WOUND * self.effort.explorations_from_a_step,
            _ => self.effort.explorations_from_a_step,
        };
        let latest_wound = self.latest_wound_worth_finding(wounds + 1);
        let chosen: Vec<(usize, Exploration)> = (0..explorations)
            .map(|_| {
                let place = choose(&self.steps[wounds], &mut self.dice);
                let keys = &self.steps[wounds][place].keys;
                let longest_route = latest_wound.min(keys.len() + LONGEST_STEP);
                (
                    place,
                    explore_from(keys, longest_route, self.effort.games_kept, &self.paths, &mut self.dice),
                )
            })
            .collect();
        let found = in_parallel(&chosen, |(place, exploration)| {
            let place = *place;
            self.next_wounds(exploration, wounds + 1).into_iter().map(move |beginning| (place, beginning))
        });
        for &(place, _) in &chosen {
            self.steps[wounds][place].tries += 1;
        }
        for (place, beginning) in found {
            self.steps[wounds][place].learn(beginning.merit);
            self.steps[wounds + 1].push(beginning);
        }
        keep_the_best(&mut self.steps[wounds + 1], self.effort.beginnings_kept);
    }

    /// A later one would not be kept.
    fn latest_wound_worth_finding(&self, wounds: usize) -> usize {
        let known = &self.steps[wounds];
        let is_full = known.len() == self.effort.beginnings_kept;
        known.last().filter(|_| is_full).map_or(usize::MAX, |worst| worst.merit)
    }

    fn next_wounds(&self, exploration: &Exploration, wounds: usize) -> Vec<Beginning> {
        let is_hurt = |game: &Game| wounds_given(game) >= wounds;
        let hurt = exploration.ways_to(&is_hurt, FRAMES_AFTER_THE_FIRST_WOUND_FOUND, self.start);
        let mut beginnings =
            hurt.into_iter().map(|(game, keys)| Beginning::leading_to(&game, keys)).collect();
        keep_the_best(&mut beginnings, BEGINNINGS_KEPT_FROM_AN_EXPLORATION);
        beginnings
    }

    /// The boss takes as long to die whatever Igor does: he only has to be in front of the door in time.
    fn ways_out(&mut self) -> Vec<Route> {
        let Fight { start, paths, effort, dice, steps } = self;
        let explorations: Vec<Exploration> = steps[WOUNDS]
            .iter()
            .take(effort.routes_wanted)
            .flat_map(|beginning| [&beginning.keys; EXPLORATIONS_TO_LEAVE])
            .map(|keys| explore_from(keys, keys.len() + LONGEST_WAY_OUT, effort.games_kept, paths, dice))
            .collect();
        let mut routes = in_parallel(&explorations, |exploration| exploration.run(start).routes);
        keep_the_quickest(&mut routes, effort.routes_wanted);
        routes
    }
}

fn explore_from<'level>(
    keys: &[Keys],
    longest_route: usize,
    games_kept: usize,
    paths: &'level Paths,
    dice: &mut Dice,
) -> Exploration<'level> {
    Exploration {
        paths,
        taste: Taste::pick(Heuristics::PROVEN, dice),
        games_kept,
        longest_route,
        first_keys: keys.to_vec(),
        deadline: Deadline::NEVER,
        fills_the_archive: false,
        coin: None,
        resemblance,
    }
}

fn wait_for_a_throw(start: &Game, dice: &mut Dice) -> Option<Beginning> {
    let mut game = start.clone();
    let mut all_keys = Vec::new();
    while all_keys.len() < LONGEST_WAIT_FOR_A_THROW {
        let keys = CHOICES[dice.roll(CHOICES.len() as i32) as usize].parse().ok()?;
        for _ in 0..=dice.roll(LONGEST_HOLD_BEFORE_THE_THROW) {
            game.play(keys);
            all_keys.push(keys);
            if game.outcome() != Outcome::Playing {
                return None;
            }
            if is_throwing(&game) {
                return Some(Beginning::leading_to(&game, all_keys));
            }
        }
    }
    None
}

/// Half of the time it was never tried. Otherwise, the quicker the wound it led to, the more often.
fn choose(beginnings: &[Beginning], dice: &mut Dice) -> usize {
    let (mut tried, untried): (Vec<usize>, Vec<usize>) =
        (0..beginnings.len()).partition(|&place| beginnings[place].tries > 0);
    let prefers_a_new_one = dice.roll(2) == 0;
    if tried.is_empty() || !untried.is_empty() && prefers_a_new_one {
        return untried[one_of_the_first(untried.len(), 2, dice)];
    }
    tried.sort_by_key(|&place| beginnings[place].rank_of_what_follows());
    tried[one_of_the_first(tried.len(), 4, dice)]
}

/// The more rolls, the closer to the first one.
fn one_of_the_first(count: usize, rolls: usize, dice: &mut Dice) -> usize {
    (0..rolls).map(|_| dice.roll(count as i32) as usize).min().unwrap_or_default()
}

/// They must differ, or else a single good wound would take all the places.
fn keep_the_best(beginnings: &mut Vec<Beginning>, count: usize) {
    beginnings.sort_by_key(|beginning| beginning.merit);
    let mut dice_known = HashSet::new();
    let mut alike: HashMap<Resemblance, usize> = HashMap::new();
    beginnings.retain(|beginning| {
        dice_known.insert(beginning.dice) && {
            let count = alike.entry(beginning.looks_like.clone()).or_default();
            *count += 1;
            *count <= BEGINNINGS_ALIKE
        }
    });
    beginnings.truncate(count);
}

fn wounds_given(game: &Game) -> usize {
    game.tuberculoz().map_or(0, |boss| WOUNDS - boss.wounds_left())
}

fn is_throwing(game: &Game) -> bool {
    game.tuberculoz().is_some_and(|boss| boss.cycles_before_its_bombs_fly().is_some())
}

/// Those that are still in their bombs count too.
fn oranges_left(game: &Game) -> usize {
    let oranges = game.enemies().iter().filter(|orange| orange.position().is_some());
    let alive = oranges.filter(|orange| orange.condition() != Condition::Dying).count();
    let hatching = game.bombs().iter().filter(|bomb| !bomb.is_from_igor() && !bomb.is_exploding()).count();
    alive + hatching + if is_throwing(game) { BOMBS_PER_THROW } else { 0 }
}

fn frames_lost_for_lack_of_oranges(oranges_left: usize, wounds_left: usize) -> usize {
    if oranges_left >= wounds_left {
        return 0;
    }
    FRAMES_LOST_PER_ORANGES_LEFT.get(oranges_left).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const LEVEL: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level101.lvl";
    const ENTRANCE: &str = "level 101 options nightmare,boost igor 11.2680547826952 -201.0 speed 0.0 0.0 facing -1.0 falling_from 2.15792780570485 shield 0.0 cycles 0.800000000000001 friction 0.800000000000001 dice 426235414 letters 0 rolls 0 shake 46.4 5.0 48.0";
    const SMALL_EFFORT: FightEffort = FightEffort {
        passes: 1,
        explorations_from_a_step: 10,
        games_kept: 10,
        beginnings_kept: 20,
        routes_wanted: 2,
        seed: 0,
    };

    fn level() -> Level {
        Level::load(Path::new(LEVEL)).unwrap()
    }

    fn start(level: &Level) -> Game<'_> {
        Game::start(level, ENTRANCE.parse().unwrap())
    }

    #[test]
    fn each_step_ends_as_the_boss_is_hurt() {
        let level = level();
        let start = start(&level);
        let mut fight = Fight::starting(&start, SMALL_EFFORT);

        fight.look_for_throws();
        fight.go_on_from(0);
        fight.go_on_from(1);

        assert!(!fight.steps[2].is_empty());
        for (wounds, beginnings) in fight.steps.iter().enumerate().skip(1) {
            for Beginning { keys, .. } in beginnings {
                let before_the_last_frame = after(&keys[..keys.len() - 1], &start);
                assert_eq!(wounds_given(&before_the_last_frame), wounds - 1);
                assert_eq!(wounds_given(&after(keys, &start)), wounds);
            }
        }
    }

    #[test]
    fn the_first_step_ends_as_the_boss_throws_its_bombs() {
        let level = level();
        let start = start(&level);
        let mut fight = Fight::starting(&start, SMALL_EFFORT);

        fight.look_for_throws();

        assert!(!fight.steps[0].is_empty());
        for Beginning { keys, .. } in &fight.steps[0] {
            assert!(!is_throwing(&after(&keys[..keys.len() - 1], &start)));
            assert!(is_throwing(&after(keys, &start)));
        }
    }

    #[test]
    fn a_wound_is_worth_less_when_no_orange_is_left_for_the_next_one() {
        let frames_lost = [0, 1, 2, 3, 4].map(|oranges| frames_lost_for_lack_of_oranges(oranges, 5));

        assert!(frames_lost.is_sorted_by(|fewer, more| fewer >= more), "{frames_lost:?}");
        assert!(frames_lost[0] > frames_lost[1]);
    }

    #[test]
    fn nobody_needs_more_oranges_than_wounds_left() {
        assert_eq!(frames_lost_for_lack_of_oranges(0, 0), 0);
        assert_eq!(frames_lost_for_lack_of_oranges(1, 1), 0);
    }

    fn after<'level>(keys: &[Keys], start: &Game<'level>) -> Game<'level> {
        let mut game = start.clone();
        for &keys in keys {
            game.play(keys);
        }
        game
    }

    fn beginning(frames: usize, tries: usize, best_wound_after_it: Option<usize>) -> Beginning {
        let level = level();
        let keys = vec![Keys::default(); frames];
        Beginning { tries, best_wound_after_it, ..Beginning::leading_to(&start(&level), keys) }
    }

    #[test]
    fn a_beginning_that_led_to_a_quick_wound_is_chosen_more_often() {
        let beginnings =
            [beginning(400, 1, None), beginning(410, 1, Some(530)), beginning(405, 1, Some(560))];
        let mut dice = Dice::with_state(1);

        let mut times = [0; 3];
        (0..1000).for_each(|_| times[choose(&beginnings, &mut dice)] += 1);

        assert!(times[1] > times[2] && times[2] > times[0], "{times:?}");
    }

    #[test]
    fn a_beginning_never_tried_has_its_chance() {
        let beginnings = [beginning(400, 1, Some(530)), beginning(450, 0, None)];
        let mut dice = Dice::with_state(1);

        let times_of_the_new_one = (0..1000).filter(|_| choose(&beginnings, &mut dice) == 1).count();

        assert!((400..600).contains(&times_of_the_new_one), "{times_of_the_new_one}");
    }

    #[test]
    fn igor_leaves_the_boss_dead_and_the_same_effort_finds_the_same_routes() {
        let level = level();
        let entrance = ENTRANCE.parse().unwrap();

        let routes = find_fights(&level, entrance, SMALL_EFFORT);

        assert_ne!(routes, []);
        for route in &routes {
            assert_eq!(after(&route.keys, &start(&level)).outcome(), Outcome::Left);
        }
        assert_eq!(routes, find_fights(&level, entrance, SMALL_EFFORT));
    }
}
