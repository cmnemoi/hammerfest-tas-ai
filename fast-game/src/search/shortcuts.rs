//! Makes a recorded run shorter without searching it again.
//!
//! A level left sooner usually changes the luck and the place of Igor in the next one, so that the rest of
//! the run is lost. A shortcut is a quicker way through a level after which nothing changes: Igor leaves it
//! with the same dice, close enough to the same place, and the recorded keys of the next levels still work.
//!
//! The search walks at random around the recorded keys. Once it is quicker, it comes closer and closer to
//! the recorded exit.

mod attention;
mod pursuit;
mod recorded_run;
mod target;

use std::collections::BTreeMap;

use super::polish::{Checkpoints, change};
use super::{FIRST_DICE, LARGEST_DICE, Route, in_parallel};
use crate::dice::Dice;
use crate::inheritance::Inheritance;
use crate::keys::Keys;
use attention::Attention;
pub use pursuit::Goal;
use pursuit::Pursuit;
pub use recorded_run::RecordedLevel;
use recorded_run::{KnownLevel, RecordedRun};
use target::Target;

/// How many changes in a row may bring nothing before a walk stops.
const PATIENCE: usize = 400;
/// Each walk accepts worse exits more or less easily: 0 never does.
const TOLERANCES: [f64; 3] = [0.0, 1.0, 4.0];
/// A round knows what the ones before have found. Larger ones keep more cores busy.
const FEWEST_SEARCHES_IN_A_ROUND: usize = 4;
const MOST_SEARCHES_IN_A_ROUND: usize = 64;
const QUICK_ROUTES_KEPT: usize = 100;
const PERCENT_FROM_THE_RECORDED_KEYS: i32 = 33;
/// The dice and the place are easier to choose once the enemies are dead.
const PERCENT_CHANGED_NEAR_THE_END: i32 = 75;
const FRAMES_ALWAYS_NEAR_THE_END: usize = 20;
const MOST_OTHER_FRAMES_NEAR_THE_END: i32 = 100;
const PRECISION_OF_LUCK: i32 = 10_000;

#[derive(Clone, Copy, Debug)]
pub struct ShortcutEffort {
    /// In each level on average: the levels that promise the most get more of them.
    pub searches: usize,
    pub changes_in_a_search: usize,
    /// Another seed finds other shortcuts.
    pub seed: u32,
}

/// Other keys for one level. Those of all the others stay the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// The number of the level in the run, from 0.
    pub place: usize,
    pub route: Route,
}

/// Shortcuts that can all be taken in the same run, one per level at most. The same effort always finds the
/// same ones.
///
/// The levels that the fast game does not know are `None`.
pub fn find_shortcuts(
    levels: Vec<Option<RecordedLevel>>,
    goal: Goal,
    effort: ShortcutEffort,
) -> Vec<Shortcut> {
    find_more_shortcuts(levels, goal, &[], effort)
}

/// The same search from a run that takes first the shortcuts that other searches have found, on other machines
/// for example. Those that do not work in this run are left out.
pub fn find_more_shortcuts(
    levels: Vec<Option<RecordedLevel>>,
    goal: Goal,
    known: &[Shortcut],
    effort: ShortcutEffort,
) -> Vec<Shortcut> {
    let mut shortened = ShortenedRun { run: RecordedRun::of(levels, goal), quickest: BTreeMap::new() };
    shortened.take_known(known);
    let mut dice = Dice::with_state(FIRST_DICE + effort.seed);
    let searched = shortened.run.known_places();
    let searches_in_a_round = searched.len().clamp(FEWEST_SEARCHES_IN_A_ROUND, MOST_SEARCHES_IN_A_ROUND);
    let mut searches_left = effort.searches * searched.len();
    let mut attention = Attention::between(searched);
    while searches_left > 0 {
        let chosen = attention.choose(searches_in_a_round.min(searches_left));
        searches_left -= chosen.len();
        let detours = find_detours(&shortened.run, &chosen, effort, &mut dice, &mut attention);
        shortened.take(detours);
    }
    let shortcut = |(place, keys)| Shortcut { place, route: Route { keys, bombs_for_nothing: 0 } };
    shortened.quickest.into_iter().map(shortcut).collect()
}

struct ShortenedRun<'level> {
    run: RecordedRun<'level>,
    /// By the place of their level.
    quickest: BTreeMap<usize, Vec<Keys>>,
}

impl ShortenedRun<'_> {
    fn take(&mut self, detours: Vec<Detour>) {
        for Detour { place, keys, .. } in detours {
            self.run.take(place, keys.clone());
            self.quickest.insert(place, keys);
        }
    }

    /// Some of them only work once others are taken: the search that found them had several rounds.
    fn take_known(&mut self, known: &[Shortcut]) {
        loop {
            let detours = in_parallel(known, |shortcut| detour_along(shortcut, &self.run));
            if detours.is_empty() {
                return;
            }
            self.take(without_overlaps(detours));
        }
    }
}

/// Nothing if the shortcut is not quicker than the run, or if it does not join it.
fn detour_along(shortcut: &Shortcut, run: &RecordedRun) -> Option<Detour> {
    let place = shortcut.place;
    let known = run.levels.get(place)?.as_ref()?;
    let (keys, end) = known.start.follow(&shortcut.route.keys, known.keys.len() - 1)?;
    Some(Detour {
        place,
        joins_at: run.level_that_joins(place, end.game().inheritance())?,
        frames_saved: known.keys.len() - keys.len(),
        keys,
    })
}

/// A shortcut, and the levels that it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Detour {
    place: usize,
    keys: Vec<Keys>,
    frames_saved: usize,
    /// From this level on, the run is exactly as it was recorded.
    joins_at: usize,
}

/// One search in each of these places.
fn find_detours(
    run: &RecordedRun,
    places: &[usize],
    effort: ShortcutEffort,
    dice: &mut Dice,
    attention: &mut Attention,
) -> Vec<Detour> {
    let searches: Vec<(usize, Dice)> =
        places.iter().map(|&place| (place, Dice::with_state(dice.roll(LARGEST_DICE) as u32 + 1))).collect();
    let findings = in_parallel(&searches, |&(place, dice)| {
        let search = Search {
            run,
            place,
            known: run.levels[place].as_ref()?,
            target: Target::after(place, run),
            dice,
            changes_left: effort.changes_in_a_search,
            quick_routes: Vec::new(),
            closest_of_all_walks: Distance::TooManyFrames(usize::MAX),
        };
        Some(search.findings())
    });
    for finding in &findings {
        if let Distance::InLuckAndPlace(distance) = finding.closest {
            attention.came_within(finding.place, distance);
        }
    }
    let detours = without_overlaps(findings.into_iter().filter_map(|finding| finding.detour).collect());
    for detour in &detours {
        attention.gave_a_shortcut(detour.place);
    }
    detours
}

struct Findings {
    place: usize,
    /// The quickest one.
    detour: Option<Detour>,
    closest: Distance,
}

/// Between its level and the one where it joins the recorded run, a detour needs the recorded keys.
fn without_overlaps(mut detours: Vec<Detour>) -> Vec<Detour> {
    detours.sort_by_key(|detour| (usize::MAX - detour.frames_saved, detour.place));
    let mut kept: Vec<Detour> = Vec::new();
    for detour in detours {
        if kept.iter().all(|other| detour.joins_at <= other.place || other.joins_at <= detour.place) {
            kept.push(detour);
        }
    }
    kept.sort_by_key(|detour| detour.place);
    kept
}

struct Search<'run, 'level> {
    run: &'run RecordedRun<'level>,
    place: usize,
    known: &'run KnownLevel<'level>,
    /// Nothing in the last level: any end is a good one.
    target: Option<Target<'level>>,
    dice: Dice,
    changes_left: usize,
    /// Routes quicker than the recorded one, which do not join it.
    quick_routes: Vec<Vec<Keys>>,
    closest_of_all_walks: Distance,
}

/// A way out of the level.
struct Exit {
    keys: Vec<Keys>,
    inheritance: Inheritance,
    distance: Distance,
}

/// From an exit to the recorded one. The quickest routes come first.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Distance {
    InLuckAndPlace(f64),
    TooManyFrames(usize),
}

impl Search<'_, '_> {
    fn findings(mut self) -> Findings {
        let mut quickest: Option<Detour> = None;
        while self.changes_left > 0 {
            let frames_to_beat = quickest.as_ref().map_or(self.known.keys.len(), |known| known.keys.len());
            quickest = self.walk(frames_to_beat).or(quickest);
        }
        Findings { place: self.place, detour: quickest, closest: self.closest_of_all_walks }
    }

    /// Changes keys at random, as long as it comes closer from time to time. It stops at the first detour that joins
    /// the recorded run.
    fn walk(&mut self, frames_to_beat: usize) -> Option<Detour> {
        let mut checkpoints = Checkpoints::of(&self.known.start);
        let mut keys = self.first_keys_of_a_walk();
        let mut distance = Distance::TooManyFrames(usize::MAX);
        let mut closest = distance;
        let tolerance = TOLERANCES[self.dice.roll(TOLERANCES.len() as i32) as usize];
        let mut changes_for_nothing = 0;
        while changes_for_nothing < PATIENCE && self.changes_left > 0 {
            self.changes_left -= 1;
            changes_for_nothing += 1;
            let changed = self.change(&keys, distance);
            let shared = keys.iter().zip(&changed).take_while(|(before, after)| before == after).count();
            if shared == keys.len() || changed.is_empty() {
                continue;
            }
            // The last key is always played again: it may have to be held on.
            let (frame, checkpoint) = checkpoints.last_before(shared.min(changed.len() - 1), &keys);
            let longest = frames_to_beat.max(keys.len()) - frame;
            let Some((end_of_the_keys, end)) = checkpoint.follow(&changed[frame..], longest) else {
                continue;
            };
            let exit = self.exit([&changed[..frame], &end_of_the_keys].concat(), &end, frames_to_beat);
            if exit.distance < self.closest_of_all_walks {
                self.closest_of_all_walks = exit.distance;
            }
            if let Some(detour) = self.detour_through(&exit) {
                return Some(detour);
            }
            if exit.distance < closest {
                changes_for_nothing = 0;
                closest = exit.distance;
                self.remember_if_quick(&exit);
            }
            if self.accepts(exit.distance, distance, tolerance) {
                checkpoints.forget_after(frame);
                distance = exit.distance;
                keys = exit.keys;
            }
        }
        None
    }

    fn first_keys_of_a_walk(&mut self) -> Vec<Keys> {
        if self.quick_routes.is_empty() || self.dice.roll(100) < PERCENT_FROM_THE_RECORDED_KEYS {
            return self.known.keys.clone();
        }
        self.quick_routes[self.dice.roll(self.quick_routes.len() as i32) as usize].clone()
    }

    fn change(&mut self, keys: &[Keys], distance: Distance) -> Vec<Keys> {
        let is_quick = matches!(distance, Distance::InLuckAndPlace(_));
        let first_change = if is_quick && self.dice.roll(100) < PERCENT_CHANGED_NEAR_THE_END {
            let frames = FRAMES_ALWAYS_NEAR_THE_END + self.dice.roll(MOST_OTHER_FRAMES_NEAR_THE_END) as usize;
            keys.len().saturating_sub(frames)
        } else {
            0
        };
        [&keys[..first_change], &change(&keys[first_change..], &mut self.dice)].concat()
    }

    fn exit(&self, keys: Vec<Keys>, end: &Pursuit, frames_to_beat: usize) -> Exit {
        let inheritance = end.game().inheritance();
        let distance = if keys.len() < frames_to_beat {
            let away = self.target.as_ref().map_or(0.0, |target| target.distance_to(inheritance));
            Distance::InLuckAndPlace(away)
        } else {
            Distance::TooManyFrames(keys.len())
        };
        Exit { keys, inheritance, distance }
    }

    fn detour_through(&self, exit: &Exit) -> Option<Detour> {
        let has_the_right_dice =
            self.target.as_ref().is_none_or(|target| target.has_the_dice_of(exit.inheritance));
        if matches!(exit.distance, Distance::TooManyFrames(_)) || !has_the_right_dice {
            return None;
        }
        Some(Detour {
            place: self.place,
            joins_at: self.run.level_that_joins(self.place, exit.inheritance)?,
            frames_saved: self.known.keys.len() - exit.keys.len(),
            keys: exit.keys.clone(),
        })
    }

    fn remember_if_quick(&mut self, exit: &Exit) {
        if matches!(exit.distance, Distance::TooManyFrames(_)) {
            return;
        }
        if self.quick_routes.len() < QUICK_ROUTES_KEPT {
            self.quick_routes.push(exit.keys.clone());
        } else {
            let replaced = self.dice.roll(QUICK_ROUTES_KEPT as i32) as usize;
            self.quick_routes[replaced].clone_from(&exit.keys);
        }
    }

    /// A walk that never goes away from its target would soon be stuck.
    fn accepts(&mut self, next: Distance, current: Distance, tolerance: f64) -> bool {
        match (next, current) {
            (Distance::InLuckAndPlace(next), Distance::InLuckAndPlace(current)) if next > current => {
                let luck = f64::from(self.dice.roll(PRECISION_OF_LUCK)) / f64::from(PRECISION_OF_LUCK);
                tolerance > 0.0 && luck < ((current - next) / tolerance).exp()
            }
            _ => next <= current,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detour(place: usize, joins_at: usize, frames_saved: usize) -> Detour {
        Detour { place, joins_at, frames_saved, keys: Vec::new() }
    }

    #[test]
    fn the_shortcut_that_saves_the_most_frames_keeps_the_levels_that_it_needs() {
        let long = detour(3, 6, 10);
        let on_its_way = detour(5, 6, 4);

        assert_eq!(without_overlaps(vec![on_its_way, long.clone()]), [long]);
    }

    #[test]
    fn two_shortcuts_can_follow_each_other() {
        let (one, other) = (detour(3, 4, 1), detour(4, 7, 5));

        assert_eq!(without_overlaps(vec![other.clone(), one.clone()]), [one, other]);
    }

    #[test]
    fn two_searches_in_the_same_level_give_one_detour() {
        let (slow, quick) = (detour(3, 4, 1), detour(3, 4, 2));

        assert_eq!(without_overlaps(vec![slow, quick.clone()]), [quick]);
    }
}
