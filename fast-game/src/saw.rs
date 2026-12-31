use crate::bomb::{Bomb, BombKind};
use crate::dice::Dice;
use crate::enemy::{DEADLY_REACH, Enemy};
use crate::geometry::{Cell, Position, Size};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::level::Level;
use crate::particle::{Splinters, scatter, scatter_towards};
use crate::stage::Stage;

const SPEED: f64 = 3.0;
const REACH_BELOW: f64 = 28.0;
/// It turns on itself, so its size keeps changing between these two.
const SMALLEST_SIZE: Size = Size { width: 38.0, height: 38.0 };
const LARGEST_SIZE: Size = Size { width: 54.0, height: 54.0 };
const STUN: f64 = 96.0;
const SPLINTERS_WHEN_STUNNED: usize = 5;
const SPLINTERS_WHEN_AWAKE: usize = 3;
const FEWEST_SPARKS: usize = 3;
const MOST_EXTRA_SPARKS: i32 = 5;
const ROLLS_FOR_THE_SHAKING_PICTURE: usize = 4;

/// Goes round the platforms and kills Igor. The level can end without it.
#[derive(Clone, Copy, Debug)]
pub struct Saw {
    /// It acts just after them.
    enemies_before_it: usize,
    pub position: Position,
    /// The last one where a platform supported it: it goes back there when it recovers.
    supported_position: Position,
    way: Way,
    /// Where the platform is.
    support: Way,
    reach: f64,
    has_looked_for_igor: bool,
    /// In cycles.
    stun_left: f64,
}

/// One cell further, in one of the four directions.
#[derive(Clone, Copy, Debug)]
struct Way {
    columns: i32,
    rows: i32,
}

const UP: Way = Way { columns: 0, rows: -1 };
const DOWN: Way = Way { columns: 0, rows: 1 };
const LEFT: Way = Way { columns: -1, rows: 0 };
const RIGHT: Way = Way { columns: 1, rows: 0 };

/// The way and the support, in the order in which the game considers them.
const POSSIBLE_STARTS: [(Way, Way); 8] = [
    (RIGHT, DOWN),
    (LEFT, DOWN),
    (RIGHT, UP),
    (LEFT, UP),
    (DOWN, RIGHT),
    (UP, RIGHT),
    (DOWN, LEFT),
    (UP, LEFT),
];

impl Way {
    fn from(self, cell: Cell) -> Cell {
        cell.shifted(self.columns, self.rows)
    }

    fn opposite(self) -> Way {
        Way { columns: -self.columns, rows: -self.rows }
    }
}

impl Saw {
    /// Nothing when there is no platform to go round.
    pub fn appear(cell: Cell, enemies_before_it: usize, level: &Level, dice: &mut Dice) -> Option<Saw> {
        let is_possible = |(way, support): &(Way, Way)| {
            !level.is_solid(way.from(cell)) && level.is_solid(support.from(cell))
        };
        let starts: Vec<(Way, Way)> = POSSIBLE_STARTS.into_iter().filter(is_possible).collect();
        let &(way, support) = starts.get(dice.roll(starts.len() as i32) as usize)?;
        Some(Saw {
            enemies_before_it,
            position: cell.standing_position(),
            supported_position: cell.standing_position(),
            way,
            support,
            reach: DEADLY_REACH,
            has_looked_for_igor: false,
            stun_left: 0.0,
        })
    }

    pub fn is_stunned(&self) -> bool {
        self.stun_left > 0.0
    }

    /// What kills the others only stops it for a while.
    fn stun(&mut self, stage: &mut Stage) {
        if !self.is_stunned() {
            let side = if self.way.columns < 0 { Direction::Left } else { Direction::Right };
            scatter_towards(Some(side), Splinters::Metal, self.position, SPLINTERS_WHEN_STUNNED, stage);
            let pebbles = stage.dice.roll(4) as usize;
            scatter_towards(Some(side), Splinters::Stone, self.position, pebbles, stage);
        }
        self.stun_left = STUN;
    }

    fn recover(&mut self, stage: &mut Stage) {
        if stage.dice.roll(10) == 0 {
            scatter(Splinters::Fire, self.position, 1, stage);
        }
        self.stun_left -= stage.clock.cycles_per_frame();
        if !self.is_stunned() {
            self.position = self.supported_position;
            scatter(Splinters::Stone, self.position, SPLINTERS_WHEN_AWAKE, stage);
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        if self.is_stunned() {
            self.recover(stage);
        }
        let is_igor_below = stage.choose_igor().y > self.position.y;
        self.reach = if is_igor_below { REACH_BELOW } else { DEADLY_REACH };
        if !self.has_looked_for_igor {
            stage.choose_igor();
            self.has_looked_for_igor = true;
        }
        if !self.is_stunned() {
            self.advance(stage);
        }
        if self.is_stunned() {
            stage.dice.skip(ROLLS_FOR_THE_SHAKING_PICTURE);
        }
    }

    /// The ice it runs into can stun it on its way.
    fn advance(&mut self, stage: &mut Stage) {
        let left = self.position.cell();
        let stride = SPEED * stage.clock.cycles_per_frame();
        self.position.x += f64::from(self.way.columns) * stride;
        self.position.y += f64::from(self.way.rows) * stride;
        let entered = self.position.cell();
        if entered != left {
            self.meet_everyone(entered, stage);
            if !self.is_stunned() {
                self.follow_the_platform(entered, stage.level);
            }
        }
        if stage.level.is_solid(self.support.from(entered)) {
            self.supported_position = self.position;
        }
    }

    fn meet_everyone(&mut self, cell: Cell, stage: &mut Stage) {
        if stage.igor.occupies(cell) {
            let mut igor = stage.igor;
            self.meet_igor(&mut igor, stage);
            stage.igor = igor;
        }
        let disturbs_a_bomb =
            stage.bombs.iter().any(|bomb| bomb.occupies(cell) && self.may_touch(bomb.position()));
        stage.breaks_an_unknown_rule |= disturbs_a_bomb;
        for index in 0..stage.enemies.len() {
            let enemy = stage.enemies[index];
            if enemy.occupies(cell) {
                self.meet_enemy(&enemy, stage);
            }
        }
    }

    fn meet_igor(&self, igor: &mut Igor, stage: &mut Stage) {
        self.throw_sparks_on(igor, stage);
        if self.is_deadly_at(igor.body.position) {
            igor.die();
        }
    }

    /// Even when his shield protects him.
    fn throw_sparks_on(&self, igor: &Igor, stage: &mut Stage) {
        if self.is_stunned() {
            return;
        }
        if igor.overlaps(self.position, SMALLEST_SIZE) {
            let sparks = stage.dice.roll(MOST_EXTRA_SPARKS) as usize + FEWEST_SPARKS;
            scatter(Splinters::Bomb, self.position, sparks, stage);
        } else if igor.overlaps(self.position, LARGEST_SIZE) {
            stage.breaks_an_unknown_rule = true;
        }
    }

    /// Only a block of ice with some speed disturbs it.
    fn meet_enemy(&mut self, enemy: &Enemy, stage: &mut Stage) {
        if !enemy.strikes() {
            return;
        }
        let position = enemy.body.position;
        if self.position.overlaps(SMALLEST_SIZE, position, enemy.size()) {
            self.stun(stage);
        } else if self.position.overlaps(LARGEST_SIZE, position, enemy.size()) {
            stage.breaks_an_unknown_rule = true;
        }
    }

    fn follow_the_platform(&mut self, cell: Cell, level: &Level) {
        if !level.is_solid(self.support.from(cell)) {
            let around_the_corner = self.support;
            self.support = self.way.opposite();
            self.turn(around_the_corner, cell);
        }
        for _ in 0..4 {
            if !level.is_solid(self.way.from(cell)) {
                return;
            }
            let away_from_the_platform = self.support.opposite();
            self.support = self.way;
            self.turn(away_from_the_platform, cell);
        }
    }

    fn turn(&mut self, way: Way, cell: Cell) {
        self.way = way;
        self.position = cell.standing_position();
    }

    pub fn is_deadly_at(&self, position: Position) -> bool {
        !self.is_stunned() && self.position.distance_to(position) <= self.reach
    }

    pub fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen()
            && [center, center.left(), center.right(), center.above(), center.below()].contains(&cell)
    }

    fn may_touch(&self, position: Position) -> bool {
        self.position.overlaps(LARGEST_SIZE, position, LARGEST_SIZE)
    }
}

pub fn update_those_after(enemies: usize, stage: &mut Stage) {
    change_those(|saw| saw.enemies_before_it == enemies, stage, Saw::update);
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &mut Stage) {
    let cell = igor.body.position.cell();
    for index in 0..stage.saws.len() {
        let saw = stage.saws[index];
        if saw.occupies(cell) {
            saw.meet_igor(igor, stage);
        }
    }
}

pub fn meet_enemy(enemy: &Enemy, stage: &mut Stage) {
    let cell = enemy.body.position.cell();
    change_those(|saw| saw.occupies(cell), stage, |saw, stage| saw.meet_enemy(enemy, stage));
}

pub fn undergo_a_blast(bomb: &Bomb, kind: BombKind, stage: &mut Stage) {
    change_those(
        |saw| bomb.blows(saw.position),
        stage,
        |saw, stage| {
            saw.stun(stage);
            kind.roll_for_the_leap_of_someone_who_stays(&mut stage.dice);
        },
    );
}

fn change_those(are_chosen: impl Fn(&Saw) -> bool, stage: &mut Stage, change: impl Fn(&mut Saw, &mut Stage)) {
    for index in 0..stage.saws.len() {
        let mut saw = stage.saws[index];
        if are_chosen(&saw) {
            change(&mut saw, stage);
            stage.saws[index] = saw;
        }
    }
}

/// A saw that is awake throws bombs away: this rule has not been written yet.
pub fn may_be_disturbed_from(position: Position, stage: &Stage) -> bool {
    stage.saws.iter().any(|saw| !saw.is_stunned() && saw.occupies(position.cell()) && saw.may_touch(position))
}
