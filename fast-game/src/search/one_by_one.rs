//! Looks for a way to finish a hard level, one fruit after the other.
//!
//! A search of the whole level keeps the games that are ahead at the start, and may find no route at all when
//! the last fruits are hard to reach. This one keeps the best beginnings up to each death, and goes on from
//! them, more often from the beginnings that led to the quickest next deaths.

mod ambush;
mod errand;
mod footsteps;
mod leap;
mod scouting;

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use scouting::{Purpose, Scouting};

use super::deadline::Deadline;
use super::exploration::Exploration;
use super::pace::{frames_between_choices, games_kept, other_dice};
use super::paths::Paths;
use super::taste::{Resemblance, Taste, resemblance};
use super::{FIRST_DICE, Heuristics, Route, in_parallel, keep_the_quickest, without_needless_bombs};
use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::enemy::Condition;
use crate::entrance::Entrance;
use crate::game::Game;
use crate::geometry::Position;
use crate::keys::Keys;
use crate::level::Level;

/// A death that comes later may leave the others in an easier place.
const FRAMES_AFTER_THE_FIRST_DEATH: usize = 12;
const BEGINNINGS_KEPT_FROM_AN_EXPLORATION: usize = 10;
const BEGINNINGS_ALIKE: usize = 2;
/// The other passes only go on from the last steps: the last fruits are those that resist.
const PASSES_BETWEEN_TWO_NEW_STARTS: usize = 6;
const LAST_STEPS: usize = 2;
const MOST_ATTEMPTS_AT_A_STEP: usize = 4;
const ERRANDS_FROM_A_STEP: usize = 8;
const PASSES_BEFORE_AN_AMBUSH: usize = 2;
/// Some fruits only die by a quick dodge.
const SHORTEST_HOLD: i32 = 2;
const CROWD: usize = 80;

#[derive(Clone, Copy, Debug)]
pub struct HuntEffort {
    /// How many times to go from the entrance to the last fruit, unless a way out is found before that.
    pub passes: usize,
    pub explorations_from_a_step: usize,
    /// Every exploration keeps many games and tries all the keys, which takes about 10 times as long. Some deaths
    /// only come out of a crowd. Otherwise the explorations have all sizes, and most of them are small.
    pub explores_in_crowds: bool,
    /// For each number of fruits left.
    pub beginnings_kept: usize,
    /// In frames.
    pub longest_step: usize,
    pub longest_route: usize,
    pub routes_wanted: usize,
    /// Another seed finds other ways.
    pub seed: u32,
    /// Plays all the passes, each from the entrance. Otherwise the hunt stops as soon as it finds a way out.
    pub keeps_looking_for_quicker_ways: bool,
    pub tricks: Tricks,
}

/// What only some levels need, because it takes long to look for.
#[derive(Clone, Copy, Debug)]
pub struct Tricks {
    pub leaps_to_far_ledges: bool,
    /// Against the fruits that outlive the others.
    pub ambushes: bool,
}

impl Tricks {
    pub const NONE: Tricks = Tricks { leaps_to_far_ledges: false, ambushes: false };
}

/// The quickest ways found to kill every fruit and leave. The same effort always finds the same ones.
pub fn kill_one_by_one(
    level: &Level,
    entrance: Entrance,
    effort: HuntEffort,
    mut tell: impl FnMut(&str),
) -> Vec<Route> {
    let start = Game::start(level, entrance);
    let scouting = Scouting::of(level, entrance, effort.tricks);
    let mut hunt = Hunt::starting(&start, &scouting, effort);
    for pass in 1..=effort.passes {
        let begins_again = effort.keeps_looking_for_quicker_ways || pass % PASSES_BETWEEN_TWO_NEW_STARTS == 1;
        let first_step = if begins_again { hunt.steps.len() - 1 } else { hunt.fewest_left() + LAST_STEPS };
        (1..hunt.steps.len()).rev().filter(|&left| left <= first_step).for_each(|left| hunt.insist_on(left));
        hunt.leave();
        hunt.learn_who_resists();
        tell(&format!("pass {pass}: {}", hunt.describe()));
        if !hunt.routes.is_empty() && !effort.keeps_looking_for_quicker_ways {
            break;
        }
        if effort.tricks.ambushes && pass % PASSES_BEFORE_AN_AMBUSH == 0 {
            tell(&hunt.ambush_the_stubborn());
        }
    }
    without_needless_bombs(hunt.routes, &start)
}

/// The keys from the entrance to the death of a fruit.
#[derive(Clone, Debug)]
struct Beginning {
    keys: Vec<Keys>,
    dice: u32,
    bombs: BombKind,
    is_disarmed: bool,
    looks_like: Resemblance,
    is_on_a_far_ledge: bool,
    survivors: Vec<usize>,
    /// What Igor already went away for from there.
    errands: Vec<Purpose>,
    tries: usize,
    next_death: Option<usize>,
}

impl Beginning {
    fn leading_to(game: &Game, keys: Vec<Keys>) -> Beginning {
        Beginning {
            keys,
            dice: game.dice(),
            bombs: game.igor_bombs(),
            is_disarmed: game.igor_is_disarmed(),
            looks_like: resemblance(game),
            is_on_a_far_ledge: false,
            survivors: survivors_of(game).map(|(rank, _)| rank).collect(),
            errands: Vec::new(),
            tries: 0,
            next_death: None,
        }
    }

    fn sent_for(self, purpose: Purpose) -> Beginning {
        Beginning { is_on_a_far_ledge: matches!(purpose, Purpose::FarLedge(_)), ..self }
    }

    fn needs(&self, purpose: Purpose) -> bool {
        let is_useful = match purpose {
            Purpose::OtherBombs(bombs) => self.is_disarmed || self.bombs != bombs,
            Purpose::FarLedge(_) => !self.is_on_a_far_ledge,
        };
        is_useful && !self.errands.contains(&purpose)
    }

    /// Those of a kind only compete with each other.
    fn kind(&self, ambushed: &[usize]) -> Kind {
        let has_killed_by_ambush = ambushed.iter().any(|prey| !self.survivors.contains(prey));
        Kind { bombs: self.bombs, is_on_a_far_ledge: self.is_on_a_far_ledge, has_killed_by_ambush }
    }

    fn rank_of_what_follows(&self) -> usize {
        self.next_death.unwrap_or(usize::MAX)
    }

    fn learn(&mut self, death: usize) {
        self.next_death = Some(self.rank_of_what_follows().min(death));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Kind {
    bombs: BombKind,
    is_on_a_far_ledge: bool,
    has_killed_by_ambush: bool,
}

struct Hunt<'start, 'level> {
    start: &'start Game<'level>,
    scouting: &'start Scouting,
    effort: HuntEffort,
    dice: Dice,
    /// The best beginnings for each number of fruits left.
    steps: Vec<Vec<Beginning>>,
    routes: Vec<Route>,
    /// For each fruit, how many times it was among the last ones.
    resistance: HashMap<usize, usize>,
    ambushed: Vec<usize>,
}

impl<'start, 'level> Hunt<'start, 'level> {
    fn starting(
        start: &'start Game<'level>,
        scouting: &'start Scouting,
        effort: HuntEffort,
    ) -> Hunt<'start, 'level> {
        let mut steps = vec![Vec::new(); work_left(start, &scouting.paths) + 1];
        steps[work_left(start, &scouting.paths)].push(Beginning::leading_to(start, Vec::new()));
        Hunt {
            start,
            scouting,
            effort,
            dice: Dice::with_state(FIRST_DICE + effort.seed),
            steps,
            routes: Vec::new(),
            resistance: HashMap::new(),
            ambushed: Vec::new(),
        }
    }

    fn learn_who_resists(&mut self) {
        let last_step = self.steps.iter().find(|step| !step.is_empty());
        for &rank in last_step.into_iter().flatten().flat_map(|beginning| &beginning.survivors) {
            *self.resistance.entry(rank).or_default() += 1;
        }
    }

    /// Tells what came out of it.
    fn ambush_the_stubborn(&mut self) -> String {
        let others = self.resistance.iter().filter(|(rank, _)| !self.ambushed.contains(rank));
        let stubborn = others.max_by_key(|&(&rank, &times)| (times, Reverse(rank)));
        let Some((&prey, _)) = stubborn else { return "nobody is left to be ambushed".to_owned() };
        let deaths = ambush::lie_in_wait_for(prey, self.start, self.scouting, self.effort.seed);
        let told = format!("ambush against the enemy {prey}: {} ways to kill it", deaths.len());
        if !deaths.is_empty() {
            self.ambushed.push(prey);
        }
        for (game, keys) in deaths {
            let left = work_left(&game, &self.scouting.paths);
            if let Some(step) = self.steps.get_mut(left) {
                step.push(Beginning::leading_to(&game, keys));
                keep_the_best(step, self.effort.beginnings_kept, &self.ambushed);
            }
        }
        told
    }

    fn fewest_left(&self) -> usize {
        self.steps.iter().position(|step| !step.is_empty()).unwrap_or_default()
    }

    /// Until some fruit dies.
    fn insist_on(&mut self, left: usize) {
        for _ in 0..MOST_ATTEMPTS_AT_A_STEP {
            self.go_on_from(left);
            if self.steps[..left].iter().any(|step| !step.is_empty()) {
                break;
            }
        }
    }

    fn go_on_from(&mut self, left: usize) {
        if self.steps[left].is_empty() {
            return;
        }
        self.run_errands(left);
        let chosen = self.choose_explorations(left);
        let found = in_parallel(&chosen, |(place, exploration)| {
            let place = *place;
            self.next_deaths(exploration, left).into_iter().map(move |next| (place, next))
        });
        for &(place, _) in &chosen {
            self.steps[left][place].tries += 1;
        }
        for (place, (left_after, beginning)) in found {
            self.steps[left][place].learn(beginning.keys.len());
            if left_after < self.steps.len() {
                self.steps[left_after].push(beginning);
            }
        }
        for step in &mut self.steps[..left] {
            keep_the_best(step, self.effort.beginnings_kept, &self.ambushed);
        }
    }

    /// A level may be impossible without them, and a hunt would not do them by chance.
    fn run_errands(&mut self, left: usize) {
        let purposes: Vec<Purpose> = self.scouting.errands().collect();
        for purpose in purposes {
            let senders: Vec<usize> = (0..self.steps[left].len())
                .filter(|&place| self.steps[left][place].needs(purpose))
                .take(ERRANDS_FROM_A_STEP)
                .collect();
            let found = in_parallel(&senders, |&place| {
                let keys = &self.steps[left][place].keys;
                let mut game = self.start.clone();
                for &keys in keys {
                    game.play(keys);
                }
                let ways = self.scouting.run(purpose, game, keys).into_iter();
                ways.map(|(game, keys)| {
                    let beginning = Beginning::leading_to(&game, keys).sent_for(purpose);
                    (work_left(&game, &self.scouting.paths), beginning)
                })
            });
            for &place in &senders {
                self.steps[left][place].errands.push(purpose);
            }
            for (left_after, beginning) in found {
                if left_after < self.steps.len() {
                    self.steps[left_after].push(beginning);
                }
            }
            for step in &mut self.steps[..=left] {
                keep_the_best(step, self.effort.beginnings_kept, &self.ambushed);
            }
        }
    }

    fn choose_explorations(&mut self, left: usize) -> Vec<(usize, Exploration<'start>)> {
        (0..self.effort.explorations_from_a_step)
            .map(|_| {
                let place = choose(&self.steps[left], &self.ambushed, &mut self.dice);
                (place, self.exploration_from(self.steps[left][place].keys.clone()))
            })
            .collect()
    }

    fn exploration_from(&mut self, first_keys: Vec<Keys>) -> Exploration<'start> {
        let HuntEffort { longest_step, longest_route, .. } = self.effort;
        let in_a_crowd = self.effort.explores_in_crowds;
        let frames_between_choices = frames_between_choices(SHORTEST_HOLD, &mut self.dice);
        let taste = Taste::pick(Heuristics::PROVEN, &mut self.dice);
        Exploration {
            paths: &self.scouting.paths,
            taste: if in_a_crowd { taste } else { taste.choosing_every(frames_between_choices) },
            games_kept: if in_a_crowd { CROWD } else { games_kept(&mut self.dice) },
            longest_route: longest_route.min(first_keys.len() + longest_step),
            first_keys,
            deadline: Deadline::NEVER,
            fills_the_archive: false,
            coin: (!in_a_crowd).then(|| other_dice(&mut self.dice)),
            resemblance: if self.dice.roll(2) == 0 { resemblance } else { resemblance_of_igor },
        }
    }

    /// Each with the number of fruits that are left.
    fn next_deaths(&self, exploration: &Exploration, left: usize) -> Vec<(usize, Beginning)> {
        let has_killed = |game: &Game| work_left(game, &self.scouting.paths) < left;
        let found = exploration.ways_to(&has_killed, FRAMES_AFTER_THE_FIRST_DEATH, self.start);
        let mut by_step: HashMap<usize, Vec<Beginning>> = HashMap::new();
        for (game, keys) in found {
            by_step
                .entry(work_left(&game, &self.scouting.paths))
                .or_default()
                .push(Beginning::leading_to(&game, keys));
        }
        let mut deaths: Vec<(usize, Beginning)> = Vec::new();
        for (left_after, mut beginnings) in by_step {
            keep_the_best(&mut beginnings, BEGINNINGS_KEPT_FROM_AN_EXPLORATION, &self.ambushed);
            deaths.extend(beginnings.into_iter().map(|beginning| (left_after, beginning)));
        }
        deaths.sort_by_key(|(left_after, beginning)| (*left_after, beginning.keys.len(), beginning.dice));
        deaths
    }

    fn leave(&mut self) {
        if self.steps[0].is_empty() {
            return;
        }
        let explorations = self.choose_explorations(0);
        for (place, _) in &explorations {
            self.steps[0][*place].tries += 1;
        }
        self.routes.extend(in_parallel(&explorations, |(_, exploration)| exploration.run(self.start).routes));
        keep_the_quickest(&mut self.routes, self.effort.routes_wanted);
    }

    fn describe(&self) -> String {
        let quickest = |(left, step): (usize, &Vec<Beginning>)| {
            step.first().map(|beginning| format!("{left} left {}", beginning.keys.len()))
        };
        let steps: Vec<String> = self.steps.iter().enumerate().rev().filter_map(quickest).collect();
        let route =
            self.routes.first().map_or("no way out".to_owned(), |route| format!("out {}", route.frames()));
        format!("{}, {route}{}", steps.join(", "), self.those_that_resist())
    }

    /// Where are the last fruits?
    fn those_that_resist(&self) -> String {
        let last_step = self.steps.iter().find(|step| !step.is_empty());
        let Some(beginning) = last_step.and_then(|step| step.first()) else { return String::new() };
        let mut game = self.start.clone();
        beginning.keys.iter().for_each(|&keys| game.play(keys));
        let cells = survivors_of(&game).map(|(_, place)| place.cell());
        let places: Vec<String> = cells.map(|cell| format!("{} {}", cell.column, cell.row)).collect();
        format!("; still alive at {}", places.join(", "))
    }
}

/// Half of the time it was never tried. Otherwise, the quicker the death it led to, the more often. All the
/// kinds have the same chances.
fn choose(beginnings: &[Beginning], ambushed: &[usize], dice: &mut Dice) -> usize {
    let mut kinds: Vec<Kind> = Vec::new();
    for kind in beginnings.iter().map(|beginning| beginning.kind(ambushed)) {
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    let kind = kinds[dice.roll(kinds.len() as i32) as usize];
    let (mut tried, untried): (Vec<usize>, Vec<usize>) = (0..beginnings.len())
        .filter(|&place| beginnings[place].kind(ambushed) == kind)
        .partition(|&place| beginnings[place].tries > 0);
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

/// They must differ, or else a single good death would take all the places. Each kind has its own.
fn keep_the_best(beginnings: &mut Vec<Beginning>, count: usize, ambushed: &[usize]) {
    beginnings.sort_by_key(|beginning| beginning.keys.len());
    let mut dice_known = HashSet::new();
    let mut alike: HashMap<Resemblance, usize> = HashMap::new();
    let mut with_each_kind: HashMap<Kind, usize> = HashMap::new();
    beginnings.retain(|beginning| {
        let with_this_kind = with_each_kind.entry(beginning.kind(ambushed)).or_default();
        *with_this_kind < count && dice_known.insert(beginning.dice) && {
            let alike = alike.entry(beginning.looks_like.clone()).or_default();
            *alike += 1;
            *with_this_kind += usize::from(*alike <= BEGINNINGS_ALIKE);
            *alike <= BEGINNINGS_ALIKE
        }
    });
}

/// Games in which Igor is at the same place, wherever the enemies are, as long as as many are frozen.
fn resemblance_of_igor(game: &Game) -> Resemblance {
    let mut resemblance = resemblance(game);
    resemblance.enemies.iter_mut().for_each(|(cell, _)| *cell = None);
    resemblance
}

/// A fruit that is dying only has to fall. The others count once, and once more for each platform that a blue
/// bomb will drop them through.
fn work_left(game: &Game, paths: &Paths) -> usize {
    survivors_of(game).map(|(_, place)| 1 + paths.floors_to_fall_through(place.cell())).sum()
}

/// Each with its rank among the enemies of the level.
fn survivors_of(game: &Game) -> impl Iterator<Item = (usize, Position)> {
    let alive = game.enemies().iter().enumerate().filter(|(_, enemy)| enemy.condition() != Condition::Dying);
    alive.filter_map(|(rank, enemy)| Some((rank, enemy.position()?)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Outcome;
    use crate::geometry::{COLUMNS, ROWS};

    const ENTRANCE: &str = "level 1 options - igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 0 rolls 0 shake 0.0 0.0 0.0 bombs_at_once 3";
    const LITTLE_EFFORT: HuntEffort = HuntEffort {
        passes: 4,
        explorations_from_a_step: 16,
        explores_in_crowds: false,
        beginnings_kept: 20,
        longest_step: 200,
        longest_route: 900,
        routes_wanted: 2,
        seed: 0,
        keeps_looking_for_quicker_ways: false,
        tricks: Tricks::NONE,
    };

    /// Two cherries walk in a corridor that ends above a shaft.
    fn corridor_with_two_cherries() -> Level {
        let symbol = |column: i32, row: i32| match (column, row) {
            (0..=14, 6..=9) | (13..=14, _) | (_, 0..=4) => '0',
            _ => '1',
        };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row)))
            .collect();
        let cherry = |column: u32| format!("<bad id=\"fruit_cerise\" x=\"{column}.00\" y=\"9.00\" />");
        Level::parse(&format!(
            "<badlist>{}{}</badlist><plateformes>{tiles}</plateformes>",
            cherry(8),
            cherry(11)
        ))
        .unwrap()
    }

    #[test]
    fn igor_kills_everybody_then_leaves() {
        let level = corridor_with_two_cherries();
        assert_eq!(level.enemies().len(), 2);
        let mut news = Vec::new();

        let routes = kill_one_by_one(&level, ENTRANCE.parse().unwrap(), LITTLE_EFFORT, |line| {
            news.push(line.to_owned());
        });

        assert!(!routes.is_empty(), "{news:?}");
        for route in routes {
            let mut game = Game::start(&level, ENTRANCE.parse().unwrap());
            route.keys.iter().for_each(|&keys| game.play(keys));
            assert_eq!(game.outcome(), Outcome::Left);
        }
    }

    #[test]
    fn a_hunt_that_wants_to_be_quick_does_not_stop_at_the_first_way_out() {
        let level = corridor_with_two_cherries();
        let hunt = |effort: HuntEffort| {
            let mut passes = 0;
            let routes = kill_one_by_one(&level, ENTRANCE.parse().unwrap(), effort, |_| passes += 1);
            (passes, routes[0].frames())
        };

        let (passes_to_finish, frames_of_the_first_way) = hunt(LITTLE_EFFORT);
        let (passes_to_be_quick, frames) =
            hunt(HuntEffort { keeps_looking_for_quicker_ways: true, ..LITTLE_EFFORT });

        assert!(passes_to_finish < LITTLE_EFFORT.passes);
        assert_eq!(passes_to_be_quick, LITTLE_EFFORT.passes);
        assert!(frames <= frames_of_the_first_way, "{frames} against {frames_of_the_first_way}");
    }

    #[test]
    fn a_hunt_in_crowds_makes_no_small_exploration() {
        let level = corridor_with_two_cherries();
        let start = Game::start(&level, ENTRANCE.parse().unwrap());
        let sizes = |explores_in_crowds: bool| -> HashSet<usize> {
            let scouting = Scouting::of(&level, ENTRANCE.parse().unwrap(), Tricks::NONE);
            let effort = HuntEffort { explores_in_crowds, explorations_from_a_step: 50, ..LITTLE_EFFORT };
            let mut hunt = Hunt::starting(&start, &scouting, effort);
            hunt.choose_explorations(2).iter().map(|(_, exploration)| exploration.games_kept).collect()
        };

        assert_eq!(sizes(true), HashSet::from([CROWD]));
        assert!(sizes(false).len() > 1);
    }
}
