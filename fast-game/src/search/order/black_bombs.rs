//! How to do the order 54.6: Igor goes through the black ray at the bottom, because black bombs kill without
//! any ice, then everybody dies by his bombs but the two litchis. Nothing but a fall kills them with their shell,
//! and the only hole is beyond the wall at the left. So he waits until they walk beside this wall at the bottom:
//! a blast then lifts them into the ceiling, and they come out at the other side of the wall.
//!
//! With `strawberry_throw` and `kiwi_throws`, this is the only part of the search that knows a level.

use std::collections::BTreeMap;

use super::deaths::Deaths;
use super::evolution::{Attempt, Evolution, Peak, pick};
use super::in_every_search;
use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::enemy::Enemy;
use crate::game::{Game, Outcome};
use crate::geometry::Position;
use crate::keys::Keys;

const ENEMIES: usize = 11;
const LITCHIS: [usize; 2] = [6, 7];
/// The ball of fire comes soon after.
const LONGEST_ORDER: usize = 1_650;

const WALL: f64 = 100.0;
const HOLE: f64 = 60.0;
const BOTTOM: f64 = 480.0;
const FLOOR_ABOVE_THE_BOTTOM: f64 = 420.0;
const FARTHEST_BESIDE_THE_WALL: f64 = 160.0;
/// Where a blast can push a litchi through the wall.
const FARTHEST_AGAINST_THE_WALL: f64 = 130.0;
/// The black ray is there, and the litchis fall through it.
const TRAPDOOR: Position = Position { x: 140.0, y: 420.0 };

const MERIT_OF_A_DEATH: f64 = 300.0;
const MERIT_OF_THE_DEATH_OF_A_LITCHI: f64 = 700.0;
const MERIT_ABOVE_THE_TRAPDOOR: f64 = 150.0;
const MERIT_BESIDE_THE_WALL: f64 = 300.0;
const PIXELS_PER_MERIT_ON_THE_WAY: f64 = 3.0;
const MERIT_PER_PIXEL_OF_A_LIFT: f64 = 3.0;
const MERIT_BEYOND_THE_WALL: f64 = 520.0;
const MERIT_ABOVE_THE_HOLE: f64 = 80.0;
/// A litchi that falls before its turn spoils the order.
const SHARE_OF_A_LITCHI_BEFORE_ITS_TURN: f64 = 0.3;
/// At the right of a litchi, to send it to the left.
const PLACE_OF_A_BOMB_THAT_PUSHES: f64 = 15.0;
const FARTHEST_BOMB: f64 = 180.0;
const PIXELS_PER_MERIT_OF_A_BOMB: f64 = 5.0;
const PIXELS_PER_MERIT_OF_IGOR: f64 = 10.0;
const SHARE_BEFORE_THE_BLAST: f64 = 0.7;
const FUSE: f64 = 100.0;
const COST_OF_A_FRAME: f64 = 0.3;
/// Higher, because many ways are possible when Igor has not begun them.
const COST_OF_A_FRAME_FROM_THE_ENTRANCE: f64 = 1.0;

/// Where a litchi is, from the worst place to the best one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Upstairs,
    AtTheBottom,
    BesideTheWall,
    BeyondTheWall,
    Dead,
}

impl Place {
    fn of(litchi: &Enemy) -> Place {
        match litchi.position() {
            None => Place::Dead,
            Some(position) if position.x < WALL => Place::BeyondTheWall,
            Some(position) if position.y <= FLOOR_ABOVE_THE_BOTTOM => Place::Upstairs,
            Some(position) if position.x < FARTHEST_BESIDE_THE_WALL => Place::BesideTheWall,
            Some(_) => Place::AtTheBottom,
        }
    }
}

/// The deaths and the places of the litchis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Progress {
    deaths: usize,
    litchis: [Place; LITCHIS.len()],
}

/// A game where nobody has died out of order.
#[derive(Clone, Debug)]
struct Bombing<'level> {
    game: Game<'level>,
    deaths: Deaths,
    frames: usize,
    is_over: bool,
    peak: Peak,
}

impl<'level> Bombing<'level> {
    fn from(game: Game<'level>, deaths: Deaths) -> Bombing<'level> {
        Bombing { game, deaths, frames: 0, is_over: false, peak: Peak::NONE }
    }

    fn is_done(&self) -> bool {
        self.deaths.are_in_order() && self.deaths.count() == ENEMIES
    }

    fn progress(&self) -> Progress {
        let enemies = self.game.enemies();
        Progress { deaths: self.deaths.count(), litchis: LITCHIS.map(|number| Place::of(&enemies[number])) }
    }

    fn merit(&self) -> f64 {
        let deaths = self.deaths.count();
        let dead_litchis = LITCHIS.iter().filter(|&&litchi| litchi < deaths).count();
        MERIT_OF_A_DEATH * (deaths - dead_litchis) as f64
            + MERIT_OF_THE_DEATH_OF_A_LITCHI * dead_litchis as f64
            + LITCHIS.iter().map(|&litchi| self.merit_of_a_litchi(litchi)).sum::<f64>()
    }

    fn merit_of_a_litchi(&self, number: usize) -> f64 {
        let litchi = &self.game.enemies()[number];
        let is_its_turn = self.deaths.count() == number;
        let share = if is_its_turn { 1.0 } else { SHARE_OF_A_LITCHI_BEFORE_ITS_TURN };
        share
            * litchi
                .position()
                .map_or(0.0, |position| merit_of_the_way_to_the_hole(position, litchi.body.velocity.x))
    }

    /// Where a bomb should explode now.
    fn targets(&self) -> impl Iterator<Item = Position> {
        let next = self.deaths.count();
        let only_easy_ones_are_left = next > LITCHIS[1];
        let last = if only_easy_ones_are_left { ENEMIES } else { ENEMIES.min(next + 1) };
        (next..last).filter_map(|number| {
            let Position { x, y } = self.game.enemies()[number].position()?;
            let push = if LITCHIS.contains(&number) { PLACE_OF_A_BOMB_THAT_PUSHES } else { 0.0 };
            Some(Position { x: x + push, y })
        })
    }

    /// Igor has a long way to go between two targets.
    fn cost_of_the_way_to_the_next(&self) -> f64 {
        let next = self.game.enemies().get(self.deaths.count()).and_then(Enemy::position);
        next.map_or(0.0, |next| next.distance_to(self.game.igor_position()) / PIXELS_PER_MERIT_OF_IGOR)
    }

    /// Bombs near their targets are worth something before they explode, and more when they do.
    fn merit_of_the_bombs(&self) -> f64 {
        let bombs = self.game.bombs().iter().filter(|bomb| bomb.is_from_igor());
        bombs
            .map(|bomb| {
                let distances = self.targets().map(|target| target.distance_to(bomb.position()));
                let closeness = FARTHEST_BOMB - distances.fold(FARTHEST_BOMB, f64::min);
                let share = if bomb.is_exploding() {
                    1.0
                } else {
                    SHARE_BEFORE_THE_BLAST * (1.0 - bomb.fuse_left() / FUSE)
                };
                share * closeness / PIXELS_PER_MERIT_OF_A_BOMB
            })
            .sum()
    }
}

impl Attempt for Bombing<'_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.frames += 1;
        self.deaths.look_at(&self.game);
        let goes_back_to_its_beginning = has_lost_a_shell(&self.game) || !self.deaths.are_in_order();
        if goes_back_to_its_beginning || self.game.outcome() != Outcome::Playing {
            self.is_over = true;
            return;
        }
        let costs = self.cost_of_the_way_to_the_next() + COST_OF_A_FRAME * self.frames as f64;
        let merit = self.merit() + self.merit_of_the_bombs() - costs;
        self.peak.rise_to(merit, self.frames);
        self.is_over = self.is_done();
    }

    fn is_over(&self) -> bool {
        self.is_over
    }

    fn peak(&self) -> Peak {
        self.peak
    }
}

fn has_lost_a_shell(game: &Game) -> bool {
    game.enemies().iter().any(|enemy| enemy.child().is_some())
}

fn merit_of_the_way_to_the_hole(litchi: Position, drift: f64) -> f64 {
    if litchi.x < HOLE {
        return MERIT_BEYOND_THE_WALL + MERIT_ABOVE_THE_HOLE;
    }
    if litchi.x < WALL {
        return MERIT_BEYOND_THE_WALL;
    }
    let is_upstairs = litchi.y <= FLOOR_ABOVE_THE_BOTTOM;
    if is_upstairs {
        return MERIT_ABOVE_THE_TRAPDOOR - litchi.distance_to(TRAPDOOR) / PIXELS_PER_MERIT_ON_THE_WAY;
    }
    let is_pushed_against_the_wall = litchi.x < FARTHEST_AGAINST_THE_WALL && drift < 0.0;
    let lift = if is_pushed_against_the_wall { MERIT_PER_PIXEL_OF_A_LIFT * (BOTTOM - litchi.y) } else { 0.0 };
    MERIT_BESIDE_THE_WALL - (litchi.x - WALL) / PIXELS_PER_MERIT_ON_THE_WAY + lift
}

const WAY_TO_THE_BLACK_BOMBS: Evolution =
    Evolution { population: 24, patience: 3_000, longest: 260, frames_after_the_peak: 260 };
const MERIT_OF_LANDING_WITH_THEM: f64 = 3_000.0;
const MERIT_OF_THE_BLACK_BOMBS: f64 = 2_000.0;
const MERIT_BEYOND_THE_TELEPORTERS: f64 = 1_000.0;
const PIXELS_OF_A_JUMP_PER_MERIT: f64 = 4.0;
const BLACK_RAY: Position = Position { x: 140.0, y: 430.0 };

/// He falls into the shaft at the left, goes through the teleporters, then jumps through the ray and lands above it.
#[derive(Clone, Debug)]
struct WayToTheBlackBombs<'level> {
    game: Game<'level>,
    frames: usize,
    peak: Peak,
}

impl WayToTheBlackBombs<'_> {
    fn has_black_bombs(&self) -> bool {
        self.game.igor_bombs() == BombKind::Black
    }

    fn stands_above_the_ray(&self) -> bool {
        self.game.igor_stands() && self.game.igor_position().y < BLACK_RAY.y
    }

    fn is_done(&self) -> bool {
        self.has_black_bombs() && self.stands_above_the_ray()
    }
}

impl Attempt for WayToTheBlackBombs<'_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.frames += 1;
        let Position { x, y } = self.game.igor_position();
        let merit = if self.is_done() {
            MERIT_OF_LANDING_WITH_THEM
        } else if self.has_black_bombs() {
            MERIT_OF_THE_BLACK_BOMBS - y
        } else if x > WALL && y > BLACK_RAY.y {
            MERIT_BEYOND_THE_TELEPORTERS
                - (x - BLACK_RAY.x).abs()
                - (y - BLACK_RAY.y) / PIXELS_OF_A_JUMP_PER_MERIT
        } else {
            y
        };
        self.peak.rise_to(merit - self.frames as f64, self.frames);
    }

    fn is_over(&self) -> bool {
        self.is_done() || self.game.outcome() != Outcome::Playing
    }

    fn peak(&self) -> Peak {
        self.peak
    }
}

/// A game from which Igor can go on, and the keys that lead there.
#[derive(Clone, Debug)]
struct Beginning<'level> {
    game: Game<'level>,
    deaths: Deaths,
    keys: Vec<Keys>,
}

const POPULATION: usize = 16;
const PATIENCE: usize = 1_500;
const LENGTHS: [usize; 3] = [200, 300, 420];
const SHORTEST_GAME: usize = 30;
const FRAMES_BETWEEN_BEGINNINGS: usize = 40;

impl<'level> Beginning<'level> {
    fn with_black_bombs(entrance: &Game<'level>, dice: &mut Dice) -> Option<Beginning<'level>> {
        let start = WayToTheBlackBombs { game: entrance.clone(), frames: 0, peak: Peak::NONE };
        let best = WAY_TO_THE_BLACK_BOMBS.run(&start, &[], dice);
        best.end.is_done().then(|| Beginning {
            keys: best.keys_until_the_peak().to_vec(),
            game: best.end.game,
            deaths: Deaths::default(),
        })
    }

    fn bombing(&self) -> Bombing<'level> {
        Bombing::from(self.game.clone(), self.deaths.clone())
    }

    fn progress(&self) -> Progress {
        self.bombing().progress()
    }

    fn merit(&self) -> f64 {
        self.bombing().merit() - COST_OF_A_FRAME_FROM_THE_ENTRANCE * self.keys.len() as f64
    }

    fn is_the_order(&self) -> bool {
        self.bombing().is_done()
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
        let best = evolution.run(&self.bombing(), &[], dice);
        self.beginnings_on_the_way(best.keys_until_the_peak())
    }

    fn beginnings_on_the_way(&self, way: &[Keys]) -> Vec<Beginning<'level>> {
        let mut now = self.clone();
        let mut progress = now.progress();
        let mut beginnings = Vec::new();
        for (frame, &keys) in (1..).zip(way) {
            now.game.play(keys);
            now.keys.push(keys);
            now.deaths.look_at(&now.game);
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
const TRIES_BEFORE_IT_BORES: f64 = 6.0;
const MERIT_THAT_MATTERS: f64 = 250.0;
const FACES: i32 = 1_000_000;

/// The best beginnings with the same progress.
#[derive(Clone, Debug, Default)]
struct Peers<'level> {
    tries: usize,
    from_the_best: Vec<Beginning<'level>>,
}

impl<'level> Peers<'level> {
    fn add(&mut self, beginning: Beginning<'level>) {
        let is_close =
            |other: &Beginning| other.keys.len().abs_diff(beginning.keys.len()) < LEAST_FRAMES_BETWEEN_TWO;
        let merit = beginning.merit();
        if self.from_the_best.iter().any(|other| is_close(other) && other.merit() >= merit) {
            return;
        }
        self.from_the_best.retain(|other| !is_close(other));
        self.from_the_best.push(beginning);
        self.from_the_best.sort_by(|one, other| other.merit().total_cmp(&one.merit()));
        self.from_the_best.truncate(BEGINNINGS_KEPT);
    }

    fn best_merit(&self) -> f64 {
        self.from_the_best.first().map_or(f64::MIN, Beginning::merit)
    }

    fn appeal(&self, best_merit: f64) -> f64 {
        let boredom = 1.0 + self.tries as f64 / TRIES_BEFORE_IT_BORES;
        ((self.best_merit() - best_merit) / MERIT_THAT_MATTERS).exp() / boredom
    }

    /// The best ones come more often.
    fn pick(&self, dice: &mut Dice) -> Option<&Beginning<'level>> {
        let count = self.from_the_best.len() as i32;
        let place = dice.roll(count).min(dice.roll(count));
        self.from_the_best.get(place as usize)
    }
}

/// Every progress stays there: the best one of the moment may lead nowhere.
type Beginnings<'level> = BTreeMap<Progress, Peers<'level>>;

fn pick_a_progress(beginnings: &Beginnings, dice: &mut Dice) -> Option<Progress> {
    let best_merit = beginnings.values().map(Peers::best_merit).fold(f64::MIN, f64::max);
    let appeals = || beginnings.iter().map(|(&progress, peers)| (progress, peers.appeal(best_merit)));
    let total: f64 = appeals().map(|(_, appeal)| appeal).sum();
    let mut left = total * f64::from(dice.roll(FACES)) / f64::from(FACES);
    let chosen = appeals().find(|&(_, appeal)| {
        left -= appeal;
        left <= 0.0
    });
    chosen.map(|(progress, _)| progress)
}

/// Keys that do the whole order. Each round goes on from what the previous ones have found.
pub fn find_orders(start: &Game, rounds: usize, dice: &mut Dice) -> Vec<Vec<Keys>> {
    let mut beginnings = Beginnings::new();
    for beginning in in_every_search(dice, |mut dice| Beginning::with_black_bombs(start, &mut dice)) {
        beginnings.entry(beginning.progress()).or_default().add(beginning);
    }
    let mut orders = Vec::new();
    for _ in 0..rounds {
        let found = in_every_search(dice, |mut dice| {
            let progress = pick_a_progress(&beginnings, &mut dice)?;
            let beginning = beginnings[&progress].pick(&mut dice)?;
            Some((progress, beginning.next_ones(&mut dice)))
        });
        for (progress, next_ones) in found {
            beginnings.entry(progress).or_default().tries += 1;
            for beginning in next_ones {
                if beginning.is_the_order() {
                    orders.push(beginning.keys);
                } else {
                    beginnings.entry(beginning.progress()).or_default().add(beginning);
                }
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
    use crate::search::FIRST_DICE;

    const LEVEL: &str = "../hammerfest-tas/games/derniers-ordres/src/levels/deepnight/54.6/01.lvl";
    const RECORDING: &str = include_str!("../../../tests/recordings/the_order_54_6.txt");

    const TO_THE_LEFT: f64 = -9.0;

    fn start() -> Game<'static> {
        static THE_LEVEL: OnceLock<Level> = OnceLock::new();
        let level = THE_LEVEL.get_or_init(|| Level::load(Path::new(LEVEL)).unwrap());
        Game::start(level, RECORDING.lines().next().unwrap().parse().unwrap())
    }

    fn keys_played() -> Vec<Keys> {
        let frames = RECORDING.lines().skip(1);
        frames.map(|frame| frame.split(' ').next().unwrap().parse().unwrap()).collect()
    }

    fn beginning_after(keys: &[Keys]) -> Beginning<'static> {
        let mut beginning = Beginning { game: start(), deaths: Deaths::default(), keys: keys.to_vec() };
        for &keys in keys {
            beginning.game.play(keys);
            beginning.deaths.look_at(&beginning.game);
        }
        beginning
    }

    #[test]
    fn the_order_played_in_the_real_game_is_done() {
        assert!(beginning_after(&keys_played()).is_the_order());
    }

    #[test]
    fn a_litchi_is_worth_more_and_more_on_its_way_to_the_hole() {
        let way = [
            (330.0, 180.0),
            (150.0, 420.0),
            (330.0, 480.0),
            (120.0, 480.0),
            (110.0, 435.0),
            (90.0, 427.0),
            (50.0, 430.0),
        ];

        let merits = way.map(|(x, y)| merit_of_the_way_to_the_hole(Position { x, y }, TO_THE_LEFT));

        assert!(merits.is_sorted_by(|before, after| before < after), "{merits:?}");
    }

    #[test]
    fn a_litchi_beyond_the_wall_is_worth_less_than_a_dead_one() {
        assert!(
            merit_of_the_way_to_the_hole(Position { x: 50.0, y: 430.0 }, TO_THE_LEFT)
                < MERIT_OF_THE_DEATH_OF_A_LITCHI
        );
        assert!(Place::BeyondTheWall < Place::Dead);
    }

    #[test]
    fn the_same_keys_lead_to_the_same_beginning() {
        let mut dice = Dice::with_state(FIRST_DICE);
        let found = (0..10).find_map(|_| Beginning::with_black_bombs(&start(), &mut dice)).unwrap();

        let replayed = beginning_after(&found.keys);

        assert_eq!(replayed.game.igor_bombs(), BombKind::Black);
        assert_eq!(replayed.game.igor_position(), found.game.igor_position());
    }

    #[test]
    fn every_progress_on_the_way_is_a_beginning() {
        let keys = keys_played();

        let beginnings = beginning_after(&[]).beginnings_on_the_way(&keys);

        let deaths: Vec<usize> = beginnings.iter().map(|beginning| beginning.deaths.count()).collect();
        assert!(deaths.is_sorted());
        assert!([0, 2, 6, 8, 10, 11].iter().all(|count| deaths.contains(count)), "{deaths:?}");
        assert_eq!(beginnings.last().unwrap().keys, keys);
    }

    #[test]
    fn a_quicker_beginning_with_the_same_progress_comes_first() {
        let keys = keys_played();
        let (slow, quick) = (beginning_after(&keys[..120]), beginning_after(&keys[..100]));
        let mut peers = Peers::default();

        peers.add(slow);
        peers.add(quick);

        let lengths: Vec<usize> = peers.from_the_best.iter().map(|beginning| beginning.keys.len()).collect();
        assert_eq!(lengths, [100, 120]);
    }
}
