//! Does any order, without knowing its level. It only knows the order of the deaths, the rules of the game, and
//! the map.

use std::collections::BTreeMap;

use super::crystal::{REACH, crystal_after};
use super::deaths::Deaths;
use super::evolution::{Attempt, Evolution, Peak, pick};
use super::in_every_search;
use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::enemy::{Condition, Enemy};
use crate::entrance::Entrance;
use crate::game::{Game, Outcome};
use crate::geometry::{CELL_SIZE, COLUMNS, Cell, Position, ROWS};
use crate::keys::Keys;
use crate::level::Level;
use crate::search::Tricks;
use crate::search::one_by_one::scouting::{Purpose, Scouting};
use crate::search::paths::{NO_WAY, every_cell};

fn knob(name: &str, otherwise: f64) -> f64 {
    std::env::var(name).map_or(otherwise, |value| value.parse().unwrap())
}

const LONGEST_ORDER: usize = 2_600;
const LAST_CHANCE: f64 = ROWS as f64 * CELL_SIZE + 30.0;

const MERIT_OF_A_DEATH: f64 = 300.0;
const EXTRA_MERIT_OF_THE_DEATH_OF_A_LITCHI: f64 = 500.0;
const SHARE_OF_THE_ONE_AFTER_THE_NEXT: f64 = 0.2;
const COST_OF_IGOR_IN_A_HOLE: f64 = 900.0;
const COST_OF_A_FALL_TOO_EARLY: f64 = 400.0;
const COST_OF_A_FRAME: f64 = 0.3;
const COST_OF_A_FRAME_FROM_THE_ENTRANCE: f64 = 1.0;
const COST_OF_A_FRAME_OF_THE_WAY: f64 = 0.7;

/// What the map says, once for all the games.
struct Map<'level> {
    level: &'level Level,
    scouting: Scouting,
    mouths: Vec<Position>,
    /// Its row.
    lowest_ledge: i32,
}

impl<'level> Map<'level> {
    fn of(level: &'level Level, entrance: Entrance) -> Map<'level> {
        let mut map = Map {
            level,
            scouting: Scouting::of(level, entrance, Tricks::NONE),
            mouths: Vec::new(),
            lowest_ledge: ROWS as i32,
        };
        map.lowest_ledge = every_cell()
            .filter(|&cell| !map.is_open(cell) && map.is_open(cell.above()))
            .map(|cell| cell.row)
            .max()
            .unwrap_or(ROWS as i32);
        let can_stand =
            |cell: Cell| cell.is_on_the_screen() && map.is_open(cell) && !map.is_open(cell.below());
        map.mouths = every_cell()
            .filter(|&cell| {
                map.is_above_the_void(cell) && (can_stand(cell.left()) || can_stand(cell.right()))
            })
            .map(Cell::standing_position)
            .collect();
        map
    }

    fn is_open(&self, cell: Cell) -> bool {
        cell.column < 0 || cell.column >= COLUMNS as i32 || !self.level.is_solid(cell)
    }

    /// Whoever falls there meets no platform.
    fn is_above_the_void(&self, cell: Cell) -> bool {
        (cell.row.max(0)..ROWS as i32).all(|row| self.is_open(Cell { row, ..cell }))
    }

    /// Nothing can stop a fall any more.
    fn is_under_everything(&self, position: Position) -> bool {
        let cell = position.cell();
        if cell.row > self.lowest_ledge {
            return true;
        }
        cell.row > ROWS as i32 / 2
            && self.is_above_the_void(cell)
            && (-2..=2).all(|shift| !self.has_a_ledge_below(Cell { column: cell.column + shift, ..cell }))
    }

    /// The side of a wall stops nobody.
    fn has_a_ledge_below(&self, cell: Cell) -> bool {
        (cell.row..ROWS as i32)
            .map(|row| Cell { row, ..cell })
            .any(|ledge| !self.is_open(ledge) && self.is_open(ledge.above()))
    }

    /// From 0 to 1.
    fn closeness_to_the_void(&self, position: Position) -> f64 {
        let cell = position.cell();
        let fall = self.scouting.paths.frames_to_fall_out(cell);
        if fall < f64::from(NO_WAY) {
            return 0.5 + 0.5 * (1.0 - fall / 160.0).max(0.0);
        }
        let nearest = self.mouths.iter().map(|mouth| mouth.distance_to(position)).fold(f64::MAX, f64::min);
        0.5 * (1.0 - nearest / 400.0).max(0.0)
    }

    fn is_a_wall(&self, cell: Cell) -> bool {
        self.level.is_solid(cell) && (self.level.is_solid(cell.above()) || self.level.is_solid(cell.below()))
    }

    fn is_a_wall_between(&self, one: Position, other: Position) -> bool {
        let steps = (one.distance_to(other) / 10.0) as i32;
        (1..steps).any(|step| {
            let share = f64::from(step) / f64::from(steps);
            let between =
                Position { x: one.x + share * (other.x - one.x), y: one.y + share * (other.y - one.y) - 5.0 };
            between.cell().is_on_the_screen() && self.is_a_wall(between.cell())
        })
    }

    fn way_of_igor(&self, igor: Position, to: Position) -> f64 {
        let walk = self.scouting.paths.frames_to_threaten(igor.cell(), to.cell());
        walk.min(f64::from(NO_WAY)) + igor.distance_to(to) / 20.0
    }

    /// How many are dead or fall out of the level in the right order, or nothing if one of them is too early.
    fn count_the_lost_ones(&self, enemies: &[Enemy], dead: usize) -> Option<usize> {
        let is_falling_out = |enemy: &Enemy| {
            !enemy.holds_on_to_the_platforms()
                && enemy.position().is_some_and(|position| self.is_under_everything(position))
        };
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
}

const FRAMES_OF_A_SLIDE: f64 = 30.0;

/// Where an enemy with a peel is on its way to its death.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    Free,
    Low,
    Knocked,
    Sliding,
    Falling,
    Over,
}

const LOW: f64 = 0.8;

fn is_knocked(enemy: &Enemy) -> bool {
    matches!(enemy.condition(), Condition::Knocked { .. })
}

fn is_frozen(enemy: &Enemy) -> bool {
    matches!(enemy.condition(), Condition::Frozen { .. })
}

impl Map<'_> {
    fn way_of(&self, litchi: &Enemy) -> Way {
        let Some(position) = litchi.position() else { return Way::Over };
        if self.is_under_everything(position) {
            Way::Falling
        } else if is_knocked(litchi) && self.slides_to_the_void(litchi, position) {
            Way::Sliding
        } else if is_knocked(litchi) {
            Way::Knocked
        } else if self.closeness_to_the_void(position) > LOW {
            Way::Low
        } else {
            Way::Free
        }
    }

    fn slides_to_the_void(&self, litchi: &Enemy, position: Position) -> bool {
        self.closeness_to_the_void(position) > LOW
            && (0..=3).any(|step| {
                let x = position.x + FRAMES_OF_A_SLIDE * f64::from(step) / 3.0 * litchi.body.velocity.x;
                self.is_above_the_void(Position { x, ..position }.cell())
            })
    }

    fn merit_of_the_way(&self, litchi: &Enemy) -> f64 {
        let Some(position) = litchi.position() else { return 0.0 };
        let closeness = self.closeness_to_the_void(position);
        match self.way_of(litchi) {
            Way::Over => 0.0,
            Way::Falling => 650.0,
            Way::Sliding => 520.0,
            Way::Knocked => 150.0 + 200.0 * closeness,
            Way::Low | Way::Free => 200.0 * closeness,
        }
    }
}

const SPEED_OF_ICE_THAT_HURTS: f64 = 4.0;
const SPEED_OF_ICE_THAT_ALMOST_HURTS: f64 = 2.0;
const FARTHEST_ICE: f64 = 140.0;
const REACH_OF_A_DANGEROUS_BOMB: f64 = 75.0;
const SHARE_IN_DANGER: f64 = 0.3;
const FARTHEST_BOMB: f64 = 150.0;
const FUSE: f64 = 100.0;
const SHARE_BEHIND_A_WALL: f64 = 0.1;

const MERIT_OF_THE_CRYSTAL: f64 = 300.0;
const PIXELS_PER_FRAME_OF_IGOR: f64 = 4.0;
const LATEST_MEETING: usize = 115;

#[derive(Clone)]
struct Fight<'map, 'level> {
    map: &'map Map<'level>,
    game: Game<'level>,
    deaths: Deaths,
    frames: usize,
    frames_since_the_last_death: Option<usize>,
    cost_of_a_frame: f64,
    is_over: bool,
    peak: Peak,
}

impl<'map, 'level> Fight<'map, 'level> {
    fn from(beginning: &Beginning<'level>, map: &'map Map<'level>) -> Fight<'map, 'level> {
        Fight {
            map,
            game: beginning.game.clone(),
            deaths: beginning.deaths.clone(),
            frames: 0,
            frames_since_the_last_death: beginning.frames_since_the_last_death,
            cost_of_a_frame: COST_OF_A_FRAME,
            is_over: false,
            peak: Peak::NONE,
        }
    }

    fn has_the_crystal(&self) -> bool {
        self.frames_since_the_last_death
            .is_some_and(|frames| crystal_after(frames).distance_to(self.game.igor_position()) < REACH)
    }

    fn lost_ones(&self) -> Option<usize> {
        let dead = self.deaths.count();
        let lost = self.map.count_the_lost_ones(self.game.enemies(), dead)?;
        // A blast can still take the peel off a litchi that falls.
        let in_danger = (dead..lost).find(|&number| {
            self.game.enemies().get(number).is_some_and(|enemy| self.is_about_to_lose_its_peel(enemy))
        });
        let lost = in_danger.unwrap_or(lost);
        // The last one that can be ice is still needed until it is dead.
        let last_ice = self.game.enemies().iter().rposition(|enemy| !enemy.has_a_peel());
        let is_still_needed = |ice: usize| {
            (dead..lost).contains(&ice)
                && self.last_victims(ice).any(|litchi| self.map.way_of(litchi) < Way::Knocked)
        };
        Some(last_ice.filter(|&ice| is_still_needed(ice)).unwrap_or(lost))
    }

    fn is_about_to_lose_its_peel(&self, enemy: &Enemy) -> bool {
        enemy.has_a_peel()
            && self.game.igor_bombs() != BombKind::Black
            && enemy.position().is_some_and(|place| {
                self.game.bombs_of_igor().any(|bomb| {
                    !bomb.is_exploding() && bomb.position().distance_to(place) < REACH_OF_A_DANGEROUS_BOMB
                })
            })
    }

    /// Black bombs push a litchi without taking its peel off. Otherwise, only the ice of somebody else knocks it.
    fn can_knock_without_ice(&self) -> bool {
        self.game.igor_bombs() == BombKind::Black
            || self.map.scouting.paths.bombs_to_go_and_get().any(|bombs| bombs == BombKind::Black)
    }

    /// Those that must be knocked before the next one dies, because nobody else can become ice.
    fn last_victims(&self, next: usize) -> impl Iterator<Item = &Enemy> {
        let after = self.game.enemies().get(next + 1..).unwrap_or_default();
        let is_the_last_ice = self.game.enemies().get(next).is_some_and(|enemy| !enemy.has_a_peel())
            && after.iter().all(Enemy::has_a_peel)
            && !self.can_knock_without_ice();
        after.iter().filter(move |_| is_the_last_ice)
    }

    fn is_spoiled(&self) -> bool {
        let Some(lost) = self.lost_ones() else { return true };
        let enemies = self.game.enemies();
        let left = enemies.get(lost..).unwrap_or_default();
        let has_no_ice_left = !left.is_empty()
            && left.iter().all(Enemy::has_a_peel)
            && !self.can_knock_without_ice()
            && left.iter().any(|litchi| self.map.way_of(litchi) < Way::Knocked);
        has_no_ice_left
            || enemies.iter().any(|enemy| enemy.child().is_some())
            || !self.deaths.are_in_order()
            || self.game.outcome() != Outcome::Playing
    }

    fn merit(&self) -> f64 {
        let next = self.lost_ones().unwrap_or(0);
        let enemies = self.game.enemies();
        let lost_litchis = enemies.iter().take(next).filter(|enemy| enemy.has_a_peel()).count();
        let igor = self.game.igor_position();
        let cost_of_a_hole = if self.map.is_under_everything(igor) { COST_OF_IGOR_IN_A_HOLE } else { 0.0 };
        let deaths =
            MERIT_OF_A_DEATH * next as f64 + EXTRA_MERIT_OF_THE_DEATH_OF_A_LITCHI * lost_litchis as f64;
        let too_early = enemies
            .iter()
            .skip(next + 1)
            .filter(|enemy| enemy.position().is_some_and(|position| self.map.is_under_everything(position)))
            .filter(|enemy| !enemy.holds_on_to_the_platforms())
            .count();
        let deaths = deaths - COST_OF_A_FALL_TOO_EARLY * too_early as f64;
        let Some(target) = enemies.get(next) else {
            let meeting = self.earliest_meeting(self.frames_since_the_last_death.unwrap_or(0));
            let crystal = if self.has_the_crystal() { MERIT_OF_THE_CRYSTAL } else { -(meeting as f64) };
            return deaths + 1000.0 + crystal - cost_of_a_hole;
        };
        let cost_of_the_way = target
            .position()
            .map_or(0.0, |place| COST_OF_A_FRAME_OF_THE_WAY * self.map.way_of_igor(igor, place));
        let victims: f64 = self.last_victims(next).map(|litchi| self.attack_on(litchi)).sum();
        let second = if self.last_victims(next).next().is_some() {
            0.0
        } else {
            enemies.get(next + 1).map_or(0.0, |enemy| SHARE_OF_THE_ONE_AFTER_THE_NEXT * self.attack_on(enemy))
        };
        deaths + self.attack_on(target) + victims + second - cost_of_the_way - cost_of_a_hole
    }

    fn attack_on(&self, target: &Enemy) -> f64 {
        let Some(position) = target.position() else { return 0.0 };
        let has_black_bombs = self.game.igor_bombs() == BombKind::Black;
        if target.has_a_peel() {
            let ice = if is_knocked(target) { 0.0 } else { self.ice_near(target, position) };
            let bomb = if has_black_bombs { self.bomb_near(position, true) } else { 0.0 };
            let share = 0.3 + 0.7 * self.map.closeness_to_the_void(position);
            let way = if is_knocked(target) && self.is_about_to_lose_its_peel(target) {
                SHARE_IN_DANGER
            } else {
                1.0
            };
            return way * self.map.merit_of_the_way(target) + 90.0 * share * ice + 90.0 * share * bomb;
        }
        let ice =
            if is_frozen(target) { 60.0 + 120.0 * self.map.closeness_to_the_void(position) } else { 0.0 };
        ice + 60.0 * self.ice_near(target, position) + 80.0 * self.bomb_near(position, false)
    }

    fn share_through_walls(&self, from: Position, to: Position) -> f64 {
        if self.map.is_a_wall_between(from, to) { SHARE_BEHIND_A_WALL } else { 1.0 }
    }

    fn ice_near(&self, target: &Enemy, place: Position) -> f64 {
        let others =
            self.game.enemies().iter().filter(|enemy| enemy.number() != target.number() && is_frozen(enemy));
        others
            .filter_map(|ice| {
                let position = ice.position().filter(|ice| ice.distance_to(place) < FARTHEST_ICE)?;
                let velocity = ice.body.velocity;
                let speed = velocity.x.hypot(velocity.y);
                let gets_closer =
                    (place.x - position.x) * velocity.x + (place.y - position.y) * velocity.y > 0.0;
                let share = if speed >= SPEED_OF_ICE_THAT_HURTS && gets_closer {
                    1.0
                } else if speed >= SPEED_OF_ICE_THAT_ALMOST_HURTS {
                    0.6
                } else {
                    0.3
                };
                Some(
                    share
                        * self.share_through_walls(position, place)
                        * (1.0 - position.distance_to(place) / FARTHEST_ICE),
                )
            })
            .fold(0.0, f64::max)
    }

    /// Bombs are worth something before they explode, and more when they do. One that must push somebody into the
    /// void is better on the other side.
    fn bomb_near(&self, target: Position, must_push: bool) -> f64 {
        let bombs = self.game.bombs().iter().filter(|bomb| bomb.is_from_igor());
        bombs
            .filter(|bomb| bomb.position().distance_to(target) < FARTHEST_BOMB)
            .map(|bomb| {
                let place = bomb.position();
                let closeness = (1.0 - place.distance_to(target) / FARTHEST_BOMB).max(0.0);
                let ripeness = if bomb.is_exploding() { 1.0 } else { 0.7 * (1.0 - bomb.fuse_left() / FUSE) };
                let pushed = Position { x: target.x + (target.x - place.x).signum() * 40.0, ..target };
                let side = if must_push && self.map.nearest_mouth(pushed) > self.map.nearest_mouth(target) {
                    0.3
                } else {
                    1.0
                };
                side * closeness * ripeness * self.share_through_walls(place, target)
            })
            .fold(0.0, f64::max)
    }

    fn earliest_meeting(&self, frames_since_the_last_death: usize) -> usize {
        let igor = self.game.igor_position();
        (frames_since_the_last_death..LATEST_MEETING)
            .find(|&frames| {
                let crystal = crystal_after(frames);
                let frames_left = (frames - frames_since_the_last_death) as f64;
                let straight = (igor.distance_to(crystal) - REACH) / PIXELS_PER_FRAME_OF_IGOR;
                let walk = self.map.scouting.paths.frames_to_walk(igor.cell(), crystal.cell())
                    - REACH / PIXELS_PER_FRAME_OF_IGOR;
                straight.max(walk) <= frames_left
            })
            .unwrap_or(LATEST_MEETING)
    }
}

impl Map<'_> {
    fn nearest_mouth(&self, position: Position) -> f64 {
        self.mouths.iter().map(|mouth| mouth.distance_to(position)).fold(f64::MAX, f64::min)
    }
}

impl Attempt for Fight<'_, '_> {
    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.frames += 1;
        self.deaths.look_at(&self.game);
        count_the_frames_since_the_last_death(&mut self.frames_since_the_last_death, &self.game);
        if self.is_spoiled() {
            self.is_over = true;
            return;
        }
        self.peak.rise_to(self.merit() - self.cost_of_a_frame * self.frames as f64, self.frames);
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Progress {
    lost: usize,
    next_litchi: Option<Way>,
    victims_knocked: usize,
    bombs: usize,
    age: usize,
}

#[derive(Clone)]
struct Beginning<'level> {
    game: Game<'level>,
    deaths: Deaths,
    keys: Vec<Keys>,
    frames_since_the_last_death: Option<usize>,
    tries: usize,
    /// The same for the whole life of a beginning, so it is measured once.
    score: f64,
}

const POPULATION: usize = 16;
const PATIENCE: usize = 1_500;
const LENGTHS: [usize; 3] = [200, 300, 420];
const SHORTEST_GAME: usize = 30;
const FRAMES_OF_A_KNOCK: usize = 90;
const FRAMES_OF_A_FALL: usize = 50;
const FRAMES_TO_REACT: usize = 25;
const SHORTEST_REWIND: i32 = 40;
const LONGEST_REWIND: i32 = 240;
const FRAMES_BETWEEN_BEGINNINGS: usize = 40;

impl<'level> Beginning<'level> {
    fn after(game: Game<'level>, keys: Vec<Keys>) -> Beginning<'level> {
        Beginning {
            game,
            deaths: Deaths::default(),
            keys,
            frames_since_the_last_death: None,
            tries: 0,
            score: 0.0,
        }
    }

    fn progress(&self, map: &Map<'level>) -> Progress {
        let fight = Fight::from(self, map);
        let lost = fight.lost_ones().unwrap_or(0);
        let next = self.game.enemies().get(lost).filter(|enemy| enemy.has_a_peel());
        Progress {
            lost,
            next_litchi: next.map(|enemy| map.way_of(enemy)),
            victims_knocked: fight
                .last_victims(lost)
                .filter(|litchi| map.way_of(litchi) >= Way::Knocked)
                .count(),
            bombs: BombKind::ALL.iter().position(|&kind| kind == self.game.igor_bombs()).unwrap_or(0),
            age: self.keys.len() / knob("AGE", 100.0) as usize,
        }
    }

    /// When Igor does nothing more.
    fn those_who_miss_the_void(&self, knocked: &[usize], map: &Map<'level>) -> impl Iterator<Item = usize> {
        let mut left = knocked.to_vec();
        let mut game = self.game.clone();
        for _ in 0..FRAMES_OF_A_KNOCK {
            if left.is_empty() {
                break;
            }
            game.play(Keys::default());
            left.retain(|&number| {
                game.enemies().get(number).is_some_and(|enemy| {
                    enemy.child().is_some()
                        || enemy.position().is_some_and(|position| !map.is_under_everything(position))
                })
            });
        }
        left.into_iter()
    }

    /// It is too late to prevent it: even when Igor does nothing, somebody dies before its turn.
    fn is_about_to_break_the_order(&self) -> bool {
        let mut game = self.game.clone();
        let mut deaths = self.deaths.clone();
        for _ in 0..FRAMES_TO_REACT {
            game.play(Keys::default());
            deaths.look_at(&game);
            if !deaths.are_in_order() {
                return true;
            }
            if game.outcome() != Outcome::Playing {
                break;
            }
        }
        false
    }

    /// Whatever Igor does next: he falls out himself, or a blast takes the peel off a litchi that falls.
    fn is_doomed(&self, map: &Map<'level>) -> bool {
        if self.is_about_to_break_the_order() {
            return true;
        }
        let falls = |position: Position| map.is_under_everything(position);
        let igor_falls = falls(self.game.igor_position()) && !self.game.is_clear();
        let falling: Vec<usize> = self
            .game
            .enemies()
            .iter()
            .filter(|enemy| enemy.has_a_peel() && enemy.position().is_some_and(falls))
            .map(Enemy::number)
            .collect();
        if !igor_falls && falling.is_empty() {
            return false;
        }
        let mut game = self.game.clone();
        for _ in 0..FRAMES_OF_A_FALL {
            game.play(Keys::default());
            if falling
                .iter()
                .any(|&number| game.enemies().get(number).is_some_and(|enemy| enemy.child().is_some()))
            {
                return true;
            }
            if game.outcome() == Outcome::Died {
                return igor_falls;
            }
        }
        false
    }

    fn merit(&self, map: &Map<'level>) -> f64 {
        let fight = Fight::from(self, map);
        let lost = fight.lost_ones().unwrap_or(0);
        // A litchi that does not reach a hole by itself has gained nothing.
        let last_victims = fight.last_victims(lost).map(Enemy::number);
        let knocked: Vec<usize> = std::iter::once(lost)
            .chain(last_victims)
            .filter(|&number| {
                self.game.enemies().get(number).is_some_and(|enemy| {
                    enemy.has_a_peel() && matches!(map.way_of(enemy), Way::Knocked | Way::Sliding)
                })
            })
            .collect();
        let merit_in_vain: f64 = self
            .those_who_miss_the_void(&knocked, map)
            .filter_map(|number| self.game.enemies().get(number))
            .map(|enemy| map.merit_of_the_way(enemy) - 150.0)
            .sum();
        fight.merit() - merit_in_vain
    }

    fn score_at(&self, cost_of_a_frame: f64) -> f64 {
        self.score - cost_of_a_frame * self.keys.len() as f64
    }

    fn play(&mut self, keys: Keys) {
        self.game.play(keys);
        self.keys.push(keys);
        self.deaths.look_at(&self.game);
        count_the_frames_since_the_last_death(&mut self.frames_since_the_last_death, &self.game);
    }

    /// What has just happened happens again in many other ways: a throw that almost works is worth it.
    fn others_by_rewinding(
        &self,
        start: &Game<'level>,
        map: &Map<'level>,
        dice: &mut Dice,
    ) -> Vec<Beginning<'level>> {
        let back = (SHORTEST_REWIND + dice.roll(LONGEST_REWIND - SHORTEST_REWIND)) as usize;
        let (way, again) = self.keys.split_at(self.keys.len().saturating_sub(back));
        let mut earlier = Beginning::after(start.clone(), Vec::new());
        for &keys in way {
            earlier.play(keys);
        }
        earlier.goes_on_from(&[again.to_vec()], map, dice)
    }

    fn next_ones(&self, map: &Map<'level>, dice: &mut Dice) -> Vec<Beginning<'level>> {
        self.goes_on_from(&[], map, dice)
    }

    fn goes_on_from(
        &self,
        known: &[Vec<Keys>],
        map: &Map<'level>,
        dice: &mut Dice,
    ) -> Vec<Beginning<'level>> {
        let length = pick(&LENGTHS, dice).copied().unwrap_or_default();
        let longest = length.min(LONGEST_ORDER.saturating_sub(self.keys.len()));
        if longest < SHORTEST_GAME {
            return Vec::new();
        }
        let evolution = Evolution {
            population: knob("POP", POPULATION as f64) as usize,
            patience: knob("PAT", PATIENCE as f64) as usize,
            longest,
            frames_after_the_peak: longest,
        };
        let cost_of_a_frame =
            if dice.roll(100) < knob("PATIENT", 50.0) as i32 { 0.02 } else { COST_OF_A_FRAME };
        let best = evolution.run(&Fight { cost_of_a_frame, ..Fight::from(self, map) }, known, dice);
        self.beginnings_on_the_way(best.keys_until_the_peak(), map)
    }

    fn beginnings_on_the_way(&self, way: &[Keys], map: &Map<'level>) -> Vec<Beginning<'level>> {
        let mut now = Beginning { tries: 0, ..self.clone() };
        let mut progress = now.progress(map);
        let mut beginnings = Vec::new();
        for (frame, &keys) in (1..).zip(way) {
            now.play(keys);
            let new_progress = now.progress(map);
            let is_the_end = frame == way.len();
            if new_progress > progress || is_the_end || frame.is_multiple_of(FRAMES_BETWEEN_BEGINNINGS) {
                beginnings.push(Beginning { score: now.merit(map), ..now.clone() });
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

#[derive(Default)]
struct Beginnings<'level>(BTreeMap<Progress, Vec<Beginning<'level>>>);

type Place = (Progress, usize);

impl<'level> Beginnings<'level> {
    fn add(&mut self, beginning: Beginning<'level>, map: &Map<'level>) {
        let peers = self.0.entry(beginning.progress(map)).or_default();
        let is_close =
            |other: &Beginning| other.keys.len().abs_diff(beginning.keys.len()) < LEAST_FRAMES_BETWEEN_TWO;
        if peers.iter().any(|other| {
            is_close(other)
                && other.score_at(COST_OF_A_FRAME_FROM_THE_ENTRANCE)
                    >= beginning.score_at(COST_OF_A_FRAME_FROM_THE_ENTRANCE)
        }) {
            return;
        }
        peers.retain(|other| !is_close(other));
        peers.push(beginning);
        peers.sort_by(|one, other| {
            other
                .score_at(COST_OF_A_FRAME_FROM_THE_ENTRANCE)
                .total_cmp(&one.score_at(COST_OF_A_FRAME_FROM_THE_ENTRANCE))
        });
        peers.truncate(BEGINNINGS_KEPT);
    }

    fn appeals(&self, cost_of_a_frame: f64) -> Vec<(Place, f64)> {
        let places = || {
            self.0.iter().flat_map(|(&progress, peers)| {
                peers.iter().enumerate().map(move |(rank, beginning)| ((progress, rank), beginning))
            })
        };
        let best =
            places().map(|(_, beginning)| beginning.score_at(cost_of_a_frame)).fold(f64::MIN, f64::max);
        let matters = knob("MATTERS", MERIT_THAT_MATTERS);
        places()
            .map(|(place, beginning)| {
                let appeal = ((beginning.score_at(cost_of_a_frame) - best) / matters).exp()
                    / (1.0 + beginning.tries as f64).powf(BOREDOM);
                (place, appeal)
            })
            .collect()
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

pub fn find_orders<'level>(
    level: &'level Level,
    entrance: Entrance,
    start: &Game<'level>,
    rounds: usize,
    dice: &mut Dice,
) -> Vec<Vec<Keys>> {
    let clock = std::time::Instant::now();
    let map = Map::of(level, entrance);
    let mut beginnings = Beginnings::default();
    let first = Beginning::after(start.clone(), Vec::new());
    beginnings.add(Beginning { score: first.merit(&map), ..first }, &map);
    let errands: Vec<Purpose> = map.scouting.errands().collect();
    for purpose in errands {
        for (game, keys) in map.scouting.run(purpose, start.clone(), &[]) {
            let beginning = Beginning::after(game, keys);
            eprintln!("errand {purpose:?} {}", beginning.keys.len());
            beginnings.add(Beginning { score: beginning.merit(&map), ..beginning }, &map);
        }
    }
    eprintln!("ready at {:.1}, mouths {:?}", clock.elapsed().as_secs_f64(), map.mouths.len());
    let mut orders: Vec<Vec<Keys>> = Vec::new();
    let seconds = knob("SECONDS_MAX", f64::MAX);
    let mut told = 0;
    for round in 0..rounds {
        if clock.elapsed().as_secs_f64() > seconds {
            break;
        }
        let appeals = [1.0, 0.3, 0.0].map(|cost| beginnings.appeals(cost));
        let found = in_every_search(dice, |mut dice| {
            let place = pick_a_place(&appeals[dice.roll(3) as usize], &mut dice)?;
            let chosen = &beginnings.0[&place.0][place.1];
            let rewinds = f64::from(dice.roll(100)) < knob("REWIND", 50.0);
            let found = if rewinds {
                chosen.others_by_rewinding(start, &map, &mut dice)
            } else {
                chosen.next_ones(&map, &mut dice)
            };
            Some((place, found))
        });
        for &((progress, rank), _) in &found {
            if let Some(beginning) = beginnings.0.get_mut(&progress).and_then(|peers| peers.get_mut(rank)) {
                beginning.tries += 1;
            }
        }
        for beginning in found.into_iter().flat_map(|(_, next_ones)| next_ones) {
            if Fight::from(&beginning, &map).has_the_crystal() {
                if orders.iter().all(|keys| keys.len() > beginning.keys.len()) {
                    eprintln!("ORDER {} at {:.1}", beginning.keys.len(), clock.elapsed().as_secs_f64());
                }
                orders.push(beginning.keys);
            } else if Fight::from(&beginning, &map).lost_ones().is_some() && !beginning.is_doomed(&map) {
                beginnings.add(beginning, &map);
            }
        }
        if round % 10 == 9 {
            let mut best: BTreeMap<String, (i64, usize)> = BTreeMap::new();
            for (p, peers) in &beginnings.0 {
                for peer in peers {
                    let entry = best
                        .entry(format!("{:02}{:?}v{}b{}", p.lost, p.next_litchi, p.victims_knocked, p.bombs))
                        .or_insert((i64::MIN, 0));
                    *entry = (*entry).max((peer.score as i64, peer.keys.len()));
                }
            }
            let summary: Vec<String> =
                best.into_iter().map(|(name, (score, frames))| format!("{name}:{score}@{frames}")).collect();
            told += 1;
            if told % knob("TELL", 1.0) as usize == 0 {
                eprintln!("round {round} at {:.1}: {}", clock.elapsed().as_secs_f64(), summary.join(" "));
            }
        }
    }
    tell_what_follows(&beginnings, &map);
    orders
}

/// Scratch: what happens after the best beginnings with a progress when Igor does nothing.
fn tell_what_follows<'level>(beginnings: &Beginnings<'level>, map: &Map<'level>) {
    if let Ok(wanted) = std::env::var("AFTER") {
        for (progress, peers) in
            beginnings.0.iter().filter(|(p, _)| format!("{}{:?}", p.lost, p.next_litchi) == wanted)
        {
            for peer in peers.iter().take(1) {
                println!(
                    "-- {progress:?} score {} frames {} tries {}",
                    peer.score,
                    peer.keys.len(),
                    peer.tries
                );
                let mut now = peer.clone();
                for frame in 0..90 {
                    if frame % 3 == 0 && frame < 45 {
                        let fight = Fight::from(&now, map);
                        let tell = |e: &Enemy| {
                            format!(
                                "{}:{:?} {:?} v{:.0},{:.0}",
                                e.number(),
                                e.condition(),
                                e.position().map(|p| (p.x as i64, p.y as i64)),
                                e.body.velocity.x,
                                e.body.velocity.y
                            )
                        };
                        let some: Vec<String> =
                            now.game.enemies().iter().skip(progress.lost).take(2).map(tell).collect();
                        println!(
                            "{frame} lost {:?} spoiled {} merit {:.0} igor {:?} {:?} {}",
                            fight.lost_ones(),
                            fight.is_spoiled(),
                            fight.merit(),
                            now.game.igor_position().cell(),
                            now.game.outcome(),
                            some.join(" | ")
                        );
                    }
                    now.play(Keys::default());
                }
            }
        }
    }
}

/// Scratch: what the merit says along an order known.
pub fn tell_the_merit<'level>(level: &'level Level, entrance: Entrance, start: &Game<'level>, keys: &[Keys]) {
    let map = Map::of(level, entrance);
    let mut now = Beginning::after(start.clone(), Vec::new());
    let mut best = f64::MIN;
    let mut best_before = 0;
    for (frame, &key) in keys.iter().enumerate() {
        now.play(key);
        let fight = Fight::from(&now, &map);
        let merit = fight.merit();
        if merit > best {
            best = merit;
            best_before = frame;
        }
        if frame % 5 == 0 || fight.is_spoiled() {
            let p = now.progress(&map);
            println!(
                "{frame} merit {merit:.0} best {best:.0}@{best_before} {}{:?}v{} spoiled {} crystal {} doomed {} place {:?}",
                p.lost,
                p.next_litchi,
                p.victims_knocked,
                fight.is_spoiled(),
                fight.has_the_crystal(),
                now.is_doomed(&map),
                now.game.igor_position()
            );
        }
    }
}
