//! How to do the order 54.12.1G.8: a wall cuts the level in two, and the only void is under the holes of its
//! bottom, two on each side. Igor freezes the next enemy with a bomb, and another blast pushes the ice into a
//! hole or onto somebody. A bomb would take the shell of the two litchis off, so a block of ice has to knock
//! them, and they slide into a hole. Between two enemies, he often has to cross the wall above its top.
//!
//! The ball of fire hunts Igor before the end: he takes the crystal in the same search, not to be caught first.
//!
//! With the other strategies, this is the only part of the search that knows a level.

use std::collections::BTreeMap;

use super::crystal::{REACH, crystal_after};
use super::deaths::Deaths;
use super::evolution::{Attempt, Evolution, Peak, pick};
use super::in_every_search;
use crate::dice::Dice;
use crate::enemy::{Condition, Enemy};
use crate::game::{Game, Outcome};
use crate::geometry::Position;
use crate::keys::Keys;

/// Twelve at first, then the two children of each apricot.
const ENEMIES: usize = 18;
const LITCHIS: [usize; 2] = [3, 4];
const CRAWLERS: [usize; 2] = [5, 6];
const LONGEST_ORDER: usize = 2_600;

const WALL: f64 = 210.0;
const TOP_OF_THE_WALL: Position = Position { x: WALL, y: 40.0 };
/// From left to right, where each hole begins and ends.
const HOLES: [(f64, f64); 4] = [(80.0, 120.0), (160.0, 200.0), (220.0, 260.0), (360.0, 400.0)];
/// Someone who stands on the bottom is lower.
const ABOVE_THE_BOTTOM: f64 = 425.0;
const BOTTOM: f64 = 440.0;
const IN_A_HOLE: f64 = 442.0;
/// Under the last platforms.
const NO_WAY_BACK: f64 = 456.0;

const MERIT_OF_A_DEATH: f64 = 300.0;
const EXTRA_MERIT_OF_THE_DEATH_OF_A_LITCHI: f64 = 500.0;
const MERIT_OF_ALL_THE_DEATHS: f64 =
    MERIT_OF_A_DEATH * ENEMIES as f64 + EXTRA_MERIT_OF_THE_DEATH_OF_A_LITCHI * LITCHIS.len() as f64;
const SHARE_OF_THE_ONE_AFTER_THE_NEXT: f64 = 0.2;
const COST_OF_IGOR_IN_A_HOLE: f64 = 200.0;
const PIXELS_PER_MERIT_OF_IGOR: f64 = 4.0;
const COST_OF_A_FRAME: f64 = 0.3;
/// Higher, because many ways are possible when Igor has not begun them.
const COST_OF_A_FRAME_FROM_THE_ENTRANCE: f64 = 1.0;

fn are_on_the_same_side(one: Position, other: Position) -> bool {
    (one.x < WALL) == (other.x < WALL)
}

/// In pixels, and negative beside the holes.
fn depth_in_a_hole(x: f64) -> f64 {
    HOLES.iter().map(|&(start, end)| (x - start).min(end - x)).fold(f64::MIN, f64::max)
}

const FALL_PER_PIXEL: f64 = 0.6;
const CLIMB_PER_PIXEL: f64 = 1.6;

/// Falling is quicker than walking, and climbing is slower.
fn way_of_igor(from: Position, to: Position) -> f64 {
    if !are_on_the_same_side(from, to) {
        return way_of_igor(from, Position { x: from.x, ..TOP_OF_THE_WALL })
            + (to.x - from.x).abs()
            + way_of_igor(Position { x: to.x, ..TOP_OF_THE_WALL }, to);
    }
    let descent = to.y - from.y;
    let height = if descent > 0.0 { FALL_PER_PIXEL * descent } else { -CLIMB_PER_PIXEL * descent };
    (to.x - from.x).abs() + height
}

/// Nothing can stop its fall any more. A healthy crawler holds on to the last platforms.
fn is_falling_out(enemy: &Enemy) -> bool {
    let holds_on = CRAWLERS.contains(&enemy.number()) && enemy.condition() == Condition::Healthy;
    !holds_on && enemy.position().is_some_and(|position| position.y > NO_WAY_BACK)
}

/// The one before can still die first, but only by a hit.
const LAST_CHANCE: f64 = 530.0;

/// How many are dead or fall out of the level in the right order, or nothing if one of them is too early.
fn count_the_lost_ones(enemies: &[Enemy], dead: usize) -> Option<usize> {
    let mut lost = dead;
    let mut height_of_the_last = f64::MAX;
    for enemy in enemies.iter().skip(dead).take_while(|enemy| is_falling_out(enemy)) {
        let height = enemy.position()?.y;
        if height > height_of_the_last {
            break;
        }
        height_of_the_last = height;
        lost += 1;
    }
    let is_too_early = |enemy: &Enemy| {
        is_falling_out(enemy) && enemy.position().is_some_and(|position| position.y > LAST_CHANCE)
    };
    (!enemies.iter().skip(lost).any(is_too_early)).then_some(lost)
}

const FRAMES_OF_A_SLIDE: f64 = 30.0;

/// Where a litchi is on its way to its death.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    Upstairs,
    AtTheBottom,
    Knocked,
    SlidingToAHole,
    Falling,
    Over,
}

impl Way {
    fn of(litchi: &Enemy) -> Way {
        let Some(position) = litchi.position() else { return Way::Over };
        let is_at_the_bottom = position.y > ABOVE_THE_BOTTOM;
        let is_knocked = matches!(litchi.condition(), Condition::Knocked { .. });
        if position.y > IN_A_HOLE {
            Way::Falling
        } else if is_knocked && is_at_the_bottom && depth_at_the_end_of_its_slide(litchi, position) > 0.0 {
            Way::SlidingToAHole
        } else if is_knocked {
            Way::Knocked
        } else if is_at_the_bottom {
            Way::AtTheBottom
        } else {
            Way::Upstairs
        }
    }
}

fn depth_at_the_end_of_its_slide(litchi: &Enemy, position: Position) -> f64 {
    depth_in_a_hole(position.x + FRAMES_OF_A_SLIDE * litchi.body.velocity.x)
}

const FARTHEST_THAT_MATTERS: f64 = 50.0;
const MERIT_UPSTAIRS: f64 = 90.0;
const MERIT_AT_THE_BOTTOM: f64 = 110.0;
const MERIT_PER_PIXEL_TO_THE_HOLE: f64 = 0.3;
const MERIT_KNOCKED_UPSTAIRS: f64 = 190.0;
const MERIT_PER_PIXEL_OF_DESCENT: f64 = 0.15;
const MERIT_KNOCKED_AT_THE_BOTTOM: f64 = 300.0;
const MERIT_SLIDING_TO_A_HOLE: f64 = 520.0;
const MERIT_FALLING: f64 = 650.0;

fn merit_of_the_way_to_a_hole(litchi: &Enemy) -> f64 {
    let Some(position) = litchi.position() else { return 0.0 };
    match Way::of(litchi) {
        Way::Over => 0.0,
        Way::Falling => MERIT_FALLING,
        Way::SlidingToAHole => MERIT_SLIDING_TO_A_HOLE,
        Way::Knocked if position.y > ABOVE_THE_BOTTOM => {
            MERIT_KNOCKED_AT_THE_BOTTOM
                + depth_at_the_end_of_its_slide(litchi, position).max(-FARTHEST_THAT_MATTERS)
        }
        Way::Knocked => MERIT_KNOCKED_UPSTAIRS + MERIT_PER_PIXEL_OF_DESCENT * position.y,
        Way::AtTheBottom => {
            MERIT_AT_THE_BOTTOM
                + MERIT_PER_PIXEL_TO_THE_HOLE * depth_in_a_hole(position.x).max(-FARTHEST_THAT_MATTERS)
        }
        Way::Upstairs => MERIT_UPSTAIRS * position.y / BOTTOM,
    }
}

/// Slower ice hurts nobody.
const SPEED_OF_ICE_THAT_HURTS: f64 = 4.0;
const SPEED_OF_ICE_THAT_ALMOST_HURTS: f64 = 2.0;
const SHARE_OF_FAIRLY_FAST_ICE: f64 = 0.6;
const SHARE_OF_SLOW_ICE: f64 = 0.3;
const FARTHEST_ICE: f64 = 140.0;

/// From 0 to 1: how much this block of ice threatens the target.
fn threat_of_the_ice(ice: &Enemy, target: Position) -> f64 {
    let Some(position) = ice.position().filter(|&position| are_on_the_same_side(position, target)) else {
        return 0.0;
    };
    let velocity = ice.body.velocity;
    let speed = velocity.x.hypot(velocity.y);
    let gets_closer = (target.x - position.x) * velocity.x + (target.y - position.y) * velocity.y > 0.0;
    let share = if speed >= SPEED_OF_ICE_THAT_HURTS && gets_closer {
        1.0
    } else if speed >= SPEED_OF_ICE_THAT_ALMOST_HURTS {
        SHARE_OF_FAIRLY_FAST_ICE
    } else {
        SHARE_OF_SLOW_ICE
    };
    share * (1.0 - position.distance_to(target) / FARTHEST_ICE).max(0.0)
}

fn is_frozen(enemy: &Enemy) -> bool {
    matches!(enemy.condition(), Condition::Frozen { .. })
}

const MERIT_OF_ICE_NEAR_A_LITCHI: f64 = 90.0;
const SHARE_OF_ICE_UPSTAIRS: f64 = 0.5;
const MERIT_OF_ICE_NEAR_THE_NEXT: f64 = 60.0;
const MERIT_ONCE_FROZEN: f64 = 60.0;
const MERIT_OF_FROZEN_ON_THE_WAY_DOWN: f64 = 120.0;
const MERIT_OF_A_BOMB: f64 = 80.0;
const FARTHEST_BOMB: f64 = 150.0;
const SHARE_BEFORE_THE_BLAST: f64 = 0.7;
const FUSE: f64 = 100.0;

const FARTHEST_HOLE: f64 = 100.0;
const SHARE_OF_THE_LOWNESS: f64 = 0.45;
const SHARE_OF_THE_NEAREST_HOLE: f64 = 0.25;
const SHARE_OF_THE_FALL: f64 = 0.3;

/// From 0 to 1, when it falls below the last platforms.
fn descent_to_the_void(position: Position) -> f64 {
    let lowness = (position.y / BOTTOM).clamp(0.0, 1.0);
    let distance_to_a_hole = (-depth_in_a_hole(position.x)).max(0.0);
    let closeness = (1.0 - distance_to_a_hole / FARTHEST_HOLE).max(0.0);
    let fall = if position.y > IN_A_HOLE { SHARE_OF_THE_FALL } else { 0.0 };
    SHARE_OF_THE_LOWNESS * lowness + SHARE_OF_THE_NEAREST_HOLE * closeness + fall
}

const MERIT_OF_THE_CRYSTAL: f64 = 300.0;
const PIXELS_PER_FRAME_OF_IGOR: f64 = 4.0;
/// The crystal has fallen to the bottom.
const LATEST_MEETING: usize = 115;

/// How long after the last death Igor could meet the crystal, at best.
fn earliest_meeting(igor: Position, frames_since_the_last_death: usize) -> usize {
    (frames_since_the_last_death..LATEST_MEETING)
        .find(|&frames| {
            let crystal = crystal_after(frames);
            let is_under_or_above_it = (crystal.x - igor.x).abs() < REACH;
            let from = if is_under_or_above_it { Position { x: crystal.x, ..igor } } else { igor };
            let frames_left = frames - frames_since_the_last_death;
            way_of_igor(from, crystal) - REACH <= PIXELS_PER_FRAME_OF_IGOR * frames_left as f64
        })
        .unwrap_or(LATEST_MEETING)
}

/// A game where nobody has died out of order.
#[derive(Clone, Debug)]
struct FrozenFalls<'level> {
    game: Game<'level>,
    deaths: Deaths,
    frames: usize,
    frames_since_the_last_death: Option<usize>,
    is_over: bool,
    peak: Peak,
}

impl<'level> FrozenFalls<'level> {
    fn from(beginning: &Beginning<'level>) -> FrozenFalls<'level> {
        FrozenFalls {
            game: beginning.game.clone(),
            deaths: beginning.deaths.clone(),
            frames: 0,
            frames_since_the_last_death: beginning.frames_since_the_last_death,
            is_over: false,
            peak: Peak::NONE,
        }
    }

    fn has_the_crystal(&self) -> bool {
        self.frames_since_the_last_death
            .is_some_and(|frames| crystal_after(frames).distance_to(self.game.igor_position()) < REACH)
    }

    fn lost_ones(&self) -> Option<usize> {
        count_the_lost_ones(self.game.enemies(), self.deaths.count())
    }

    fn is_spoiled(&self) -> bool {
        let has_lost_a_shell = self.game.enemies().iter().any(|enemy| enemy.child().is_some());
        has_lost_a_shell
            || !self.deaths.are_in_order()
            || self.lost_ones().is_none()
            || self.game.outcome() != Outcome::Playing
    }

    fn merit(&self) -> f64 {
        let next = self.lost_ones().unwrap_or(0);
        let lost_litchis = LITCHIS.iter().filter(|&&litchi| litchi < next).count();
        let igor = self.game.igor_position();
        let cost_of_a_hole = if igor.y > NO_WAY_BACK { COST_OF_IGOR_IN_A_HOLE } else { 0.0 };
        if next == ENEMIES {
            let meeting = earliest_meeting(igor, self.frames_since_the_last_death.unwrap_or(0));
            let crystal = if self.has_the_crystal() { MERIT_OF_THE_CRYSTAL } else { -(meeting as f64) };
            return MERIT_OF_ALL_THE_DEATHS + crystal - cost_of_a_hole;
        }
        let place_of_the_next = self.game.enemies().get(next).and_then(Enemy::position);
        let cost_of_the_way =
            place_of_the_next.map_or(0.0, |place| way_of_igor(igor, place) / PIXELS_PER_MERIT_OF_IGOR);
        MERIT_OF_A_DEATH * next as f64
            + EXTRA_MERIT_OF_THE_DEATH_OF_A_LITCHI * lost_litchis as f64
            + self.merit_of_the_attack_on(next)
            + SHARE_OF_THE_ONE_AFTER_THE_NEXT * self.merit_of_the_attack_on(next + 1)
            - cost_of_the_way
            - cost_of_a_hole
    }

    fn merit_of_the_attack_on(&self, number: usize) -> f64 {
        let Some(target) = self.game.enemies().get(number) else { return 0.0 };
        let Some(position) = target.position() else { return 0.0 };
        if LITCHIS.contains(&number) {
            let share = if position.y > ABOVE_THE_BOTTOM { 1.0 } else { SHARE_OF_ICE_UPSTAIRS };
            let is_knocked = matches!(target.condition(), Condition::Knocked { .. });
            let ice = if is_knocked { 0.0 } else { share * self.ice_near(number, position) };
            return merit_of_the_way_to_a_hole(target) + MERIT_OF_ICE_NEAR_A_LITCHI * ice;
        }
        let ice = if is_frozen(target) {
            MERIT_ONCE_FROZEN + MERIT_OF_FROZEN_ON_THE_WAY_DOWN * descent_to_the_void(position)
        } else {
            0.0
        };
        ice + MERIT_OF_ICE_NEAR_THE_NEXT * self.ice_near(number, position)
            + MERIT_OF_A_BOMB * self.bomb_near(position)
    }

    fn ice_near(&self, number: usize, target: Position) -> f64 {
        let others = self.game.enemies().iter().filter(|enemy| enemy.number() != number && is_frozen(enemy));
        others.map(|ice| threat_of_the_ice(ice, target)).fold(0.0, f64::max)
    }

    /// Bombs are worth something before they explode, and more when they do.
    fn bomb_near(&self, target: Position) -> f64 {
        let bombs = self.game.bombs().iter().filter(|bomb| bomb.is_from_igor());
        let on_its_side = bombs.filter(|bomb| are_on_the_same_side(bomb.position(), target));
        on_its_side
            .map(|bomb| {
                let closeness = (1.0 - bomb.position().distance_to(target) / FARTHEST_BOMB).max(0.0);
                let is_exploding = bomb.is_exploding();
                closeness
                    * if is_exploding {
                        1.0
                    } else {
                        SHARE_BEFORE_THE_BLAST * (1.0 - bomb.fuse_left() / FUSE)
                    }
            })
            .fold(0.0, f64::max)
    }
}

impl Attempt for FrozenFalls<'_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.frames += 1;
        self.deaths.look_at(&self.game);
        count_the_frames_since_the_last_death(&mut self.frames_since_the_last_death, &self.game);
        if self.is_spoiled() {
            self.is_over = true;
            return;
        }
        self.peak.rise_to(self.merit() - COST_OF_A_FRAME * self.frames as f64, self.frames);
        self.is_over = self.has_the_crystal();
    }

    fn is_over(&self) -> bool {
        self.is_over
    }

    fn peak(&self) -> Peak {
        self.peak
    }
}

fn count_the_frames_since_the_last_death(frames: &mut Option<usize>, game: &Game) {
    *frames = match *frames {
        Some(frames) => Some(frames + 1),
        None => game.is_clear().then_some(0),
    };
}

/// The deaths, then the way of the next one if it is a litchi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Progress {
    lost: usize,
    next_litchi: Option<Way>,
}

/// A game from which Igor can go on, and the keys that lead there.
#[derive(Clone, Debug)]
struct Beginning<'level> {
    game: Game<'level>,
    deaths: Deaths,
    keys: Vec<Keys>,
    frames_since_the_last_death: Option<usize>,
    /// How many searches have gone on from here.
    tries: usize,
}

const POPULATION: usize = 16;
const PATIENCE: usize = 1_500;
const LENGTHS: [usize; 3] = [200, 300, 420];
const SHORTEST_GAME: usize = 30;
const FRAMES_BETWEEN_BEGINNINGS: usize = 40;

impl<'level> Beginning<'level> {
    fn at_the_entrance(start: &Game<'level>) -> Beginning<'level> {
        Beginning {
            game: start.clone(),
            deaths: Deaths::default(),
            keys: Vec::new(),
            frames_since_the_last_death: None,
            tries: 0,
        }
    }

    fn falls(&self) -> FrozenFalls<'level> {
        FrozenFalls::from(self)
    }

    fn progress(&self) -> Progress {
        let lost = self.falls().lost_ones().unwrap_or(0);
        let next_litchi = LITCHIS.contains(&lost).then(|| Way::of(&self.game.enemies()[lost]));
        Progress { lost, next_litchi }
    }

    fn merit(&self) -> f64 {
        let Progress { lost, next_litchi } = self.progress();
        let falls = self.falls();
        // A litchi that wakes up before a hole has gained nothing.
        let vain_knock = if next_litchi == Some(Way::Knocked) {
            merit_of_the_way_to_a_hole(&self.game.enemies()[lost]) - MERIT_UPSTAIRS
        } else {
            0.0
        };
        falls.merit() - vain_knock - COST_OF_A_FRAME_FROM_THE_ENTRANCE * self.keys.len() as f64
    }

    fn is_the_order(&self) -> bool {
        self.falls().has_the_crystal()
    }

    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.keys.push(keys);
        self.deaths.look_at(&self.game);
        count_the_frames_since_the_last_death(&mut self.frames_since_the_last_death, &self.game);
    }

    /// Those met on the best way found from here: at each progress, and now and then.
    fn next_ones(&self, dice: &mut Dice) -> Vec<Beginning<'level>> {
        let length = pick(&LENGTHS, dice).copied().unwrap_or_default();
        let longest = length.min(LONGEST_ORDER.saturating_sub(self.keys.len()));
        if longest < SHORTEST_GAME {
            return Vec::new();
        }
        let evolution =
            Evolution { population: POPULATION, patience: PATIENCE, longest, frames_after_the_peak: longest };
        let best = evolution.run(&self.falls(), &[], dice);
        self.beginnings_on_the_way(best.keys_until_the_peak())
    }

    fn beginnings_on_the_way(&self, way: &[Keys]) -> Vec<Beginning<'level>> {
        let mut now = Beginning { tries: 0, ..self.clone() };
        let mut progress = now.progress();
        let mut beginnings = Vec::new();
        for (frame, &keys) in (1..).zip(way) {
            now.play(keys);
            let new_progress = now.progress();
            let is_the_end = frame == way.len();
            if new_progress > progress || is_the_end || frame.is_multiple_of(FRAMES_BETWEEN_BEGINNINGS) {
                beginnings.push(now.clone());
            }
            progress = new_progress;
        }
        beginnings
    }
}

const BEGINNINGS_KEPT: usize = 24;
const LEAST_FRAMES_BETWEEN_TWO: usize = 5;
const MERIT_THAT_MATTERS: f64 = 150.0;
const BOREDOM: f64 = 1.5;
const FACES: i32 = 1_000_000;

/// The best ones of each progress, from the best one: the best progress of the moment may lead nowhere.
#[derive(Clone, Debug, Default)]
struct Beginnings<'level>(BTreeMap<Progress, Vec<Beginning<'level>>>);

/// Where to find a beginning again.
type Place = (Progress, usize);

impl<'level> Beginnings<'level> {
    fn add(&mut self, beginning: Beginning<'level>) {
        let peers = self.0.entry(beginning.progress()).or_default();
        let is_close =
            |other: &Beginning| other.keys.len().abs_diff(beginning.keys.len()) < LEAST_FRAMES_BETWEEN_TWO;
        let merit = beginning.merit();
        if peers.iter().any(|other| is_close(other) && other.merit() >= merit) {
            return;
        }
        peers.retain(|other| !is_close(other));
        peers.push(beginning);
        peers.sort_by(|one, other| other.merit().total_cmp(&one.merit()));
        peers.truncate(BEGINNINGS_KEPT);
    }

    /// The best ones come more often, but each try from one of them makes it less likely.
    fn appeals(&self) -> Vec<(Place, f64)> {
        let places = self.0.iter().flat_map(|(&progress, peers)| {
            peers.iter().enumerate().map(move |(rank, beginning)| ((progress, rank), beginning))
        });
        let merits: Vec<(Place, usize, f64)> =
            places.map(|(place, beginning)| (place, beginning.tries, beginning.merit())).collect();
        let best = merits.iter().map(|&(_, _, merit)| merit).fold(f64::MIN, f64::max);
        let appeal = |tries: usize, merit: f64| {
            ((merit - best) / MERIT_THAT_MATTERS).exp() / (1.0 + tries as f64).powf(BOREDOM)
        };
        merits.into_iter().map(|(place, tries, merit)| (place, appeal(tries, merit))).collect()
    }

    fn at(&self, (progress, rank): Place) -> &Beginning<'level> {
        &self.0[&progress][rank]
    }

    fn count_a_try_from(&mut self, (progress, rank): Place) {
        if let Some(beginning) = self.0.get_mut(&progress).and_then(|peers| peers.get_mut(rank)) {
            beginning.tries += 1;
        }
    }
}

fn pick_a_place(appeals: &[(Place, f64)], dice: &mut Dice) -> Option<Place> {
    let total: f64 = appeals.iter().map(|&(_, appeal)| appeal).sum();
    let mut left = total * f64::from(dice.roll(FACES)) / f64::from(FACES);
    let chosen = appeals.iter().find(|&&(_, appeal)| {
        left -= appeal;
        left <= 0.0
    });
    chosen.map(|&(place, _)| place)
}

/// Keys that do the whole order and take the crystal. Each round goes on from what the previous ones have found.
pub fn find_orders(start: &Game, rounds: usize, dice: &mut Dice) -> Vec<Vec<Keys>> {
    let mut beginnings = Beginnings::default();
    beginnings.add(Beginning::at_the_entrance(start));
    let mut orders = Vec::new();
    for _ in 0..rounds {
        let appeals = beginnings.appeals();
        let found = in_every_search(dice, |mut dice| {
            let place = pick_a_place(&appeals, &mut dice)?;
            Some((place, beginnings.at(place).next_ones(&mut dice)))
        });
        for &(place, _) in &found {
            beginnings.count_a_try_from(place);
        }
        for beginning in found.into_iter().flat_map(|(_, next_ones)| next_ones) {
            if beginning.is_the_order() {
                orders.push(beginning.keys);
            } else if beginning.falls().lost_ones().is_some() {
                beginnings.add(beginning);
            }
        }
    }
    orders
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::OnceLock;

    use super::*;
    use crate::level::Level;

    const LEVEL: &str = "../hammerfest-tas/games/derniers-ordres/src/levels/deepnight/54.12.1G.8/01.lvl";
    const RECORDING: &str = include_str!("../../../tests/recordings/the_order_54_12_1G_8.txt");

    fn start() -> Game<'static> {
        static THE_LEVEL: OnceLock<Level> = OnceLock::new();
        let level = THE_LEVEL.get_or_init(|| Level::load(Path::new(LEVEL)).unwrap());
        let (entrance, _) = RECORDING.split_once(" bombs ").unwrap();
        Game::start(level, entrance.parse().unwrap())
    }

    fn keys_played() -> Vec<Keys> {
        let frames = RECORDING.lines().skip(1);
        frames.map(|frame| frame.split(' ').next().unwrap().parse().unwrap()).collect()
    }

    fn beginning_after(keys: &[Keys]) -> Beginning<'static> {
        let mut beginning = Beginning::at_the_entrance(&start());
        for &keys in keys {
            beginning.play(keys);
        }
        beginning
    }

    fn enemies_with_one_at(number: usize, position: Position) -> Vec<Enemy> {
        let mut enemies = start().enemies().to_vec();
        enemies[number].body.position = position;
        enemies
    }

    #[test]
    fn the_order_played_in_the_real_game_is_done() {
        let keys = keys_played();
        let (_, before_the_last_frame) = keys.split_last().unwrap();

        assert!(beginning_after(&keys).is_the_order());
        assert!(!beginning_after(before_the_last_frame).is_the_order());
    }

    #[test]
    fn every_progress_on_the_way_is_a_beginning() {
        let keys = keys_played();

        let beginnings = beginning_after(&[]).beginnings_on_the_way(&keys);

        let lost: Vec<usize> = beginnings.iter().map(|beginning| beginning.progress().lost).collect();
        assert!(lost.is_sorted());
        assert!([0, 1, 3, 4, 5, ENEMIES].iter().all(|count| lost.contains(count)), "{lost:?}");
        assert_eq!(beginnings.last().unwrap().keys, keys);
    }

    #[test]
    fn a_litchi_is_knocked_then_slides_into_a_hole() {
        let mut beginning = beginning_after(&[]);
        let mut ways = Vec::new();
        for keys in keys_played() {
            beginning.play(keys);
            ways.push(Way::of(&beginning.game.enemies()[LITCHIS[0]]));
        }
        ways.dedup();

        assert_eq!(ways.last(), Some(&Way::Over));
        assert!([Way::Upstairs, Way::Knocked, Way::Falling].iter().all(|way| ways.contains(way)), "{ways:?}");
    }

    #[test]
    fn the_next_one_is_lost_once_under_the_last_platforms() {
        let first = 0;
        let under_a_hole = Position { x: 100.0, y: NO_WAY_BACK + 1.0 };

        assert_eq!(count_the_lost_ones(&enemies_with_one_at(first, under_a_hole), 0), Some(1));
    }

    #[test]
    fn another_one_can_fall_first_only_for_a_while() {
        let second = 1;
        let just_under_a_hole = Position { x: 240.0, y: NO_WAY_BACK + 1.0 };
        let almost_dead = Position { x: 240.0, y: LAST_CHANCE + 1.0 };

        assert_eq!(count_the_lost_ones(&enemies_with_one_at(second, just_under_a_hole), 0), Some(0));
        assert_eq!(count_the_lost_ones(&enemies_with_one_at(second, almost_dead), 0), None);
    }

    #[test]
    fn igor_goes_above_the_wall_to_the_other_side() {
        let left = Position { x: 190.0, y: 440.0 };
        let right = Position { x: 230.0, y: 440.0 };
        let left_too = Position { x: 150.0, y: 440.0 };

        assert!(way_of_igor(left, right) > 10.0 * way_of_igor(left, left_too));
    }

    #[test]
    fn igor_meets_the_crystal_later_from_the_bottom_than_from_the_top() {
        let from_the_top = earliest_meeting(Position { x: 190.0, y: 40.0 }, 0);
        let from_the_bottom = earliest_meeting(Position { x: 190.0, y: 440.0 }, 0);

        assert!(from_the_top < from_the_bottom);
        assert!(from_the_bottom < LATEST_MEETING);
    }

    #[test]
    fn a_beginning_tried_many_times_gives_way_to_another_one() {
        let keys = keys_played();
        let mut beginnings = Beginnings::default();
        beginnings.add(beginning_after(&keys[..100]));
        beginnings.add(beginning_after(&keys[..120]));
        let place_of_the_best = |beginnings: &Beginnings| {
            let appeals = beginnings.appeals();
            appeals.into_iter().max_by(|one, other| one.1.total_cmp(&other.1)).unwrap().0
        };
        let best = place_of_the_best(&beginnings);

        for _ in 0..5 {
            beginnings.count_a_try_from(best);
        }

        assert_ne!(place_of_the_best(&beginnings), best);
    }
}
