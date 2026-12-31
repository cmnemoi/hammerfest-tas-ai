//! Goes round the platforms like a saw, stops to spit fire away from them, and dies like the others.

use super::{DEADLY_REACH, Enemy};
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Cell, Position, Velocity};
use crate::keys::Direction;
use crate::level::{EnemySpawn, Level};
use crate::particle::{Splinters, scatter_towards};
use crate::shot;
use crate::stage::Stage;

const REACH_BELOW: f64 = 28.0;
const TRUCE: f64 = 96.0;
const CYCLES_BETWEEN_ATTACKS: f64 = 64.0;
const TAKING_AIM: f64 = 16.0;
/// How long its picture takes to come back to normal: measured in the real game.
const RECOVERY: f64 = 16.0;
/// Out of 1000, at each frame.
const CHANCE_TO_ATTACK: i32 = 10;
const EAGERNESS_WHEN_IGOR_IS_IN_SIGHT: i32 = 8;
const HURRY_WHEN_IGOR_IS_IN_SIGHT: f64 = 4.0;
const HALF_WIDTH_OF_ITS_SIGHT: f64 = CELL_SIZE * 2.0;
const ROLLS_FOR_THE_SHAKING_PICTURE: usize = 8;
/// Its picture stretches and shrinks, so nobody knows exactly when ice touches it.
const DISTANCE_WHERE_ICE_MAY_TOUCH_IT: f64 = 60.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Crawl {
    course: Course,
    /// The game applies the velocity of each turn a second time at the next frame, even if an attack has begun.
    velocity_to_come: Option<Velocity>,
    last_support: Support,
    reach: f64,
    cycles_before_attacking: f64,
    attack: Option<Attack>,
}

/// Where it comes back after an attack.
#[derive(Clone, Copy, Debug)]
struct Support {
    position: Position,
    course: Course,
}

#[derive(Clone, Copy, Debug)]
enum Attack {
    TakingAim { left: f64 },
    Recovering { left: f64 },
}

#[derive(Clone, Copy, Debug)]
struct Course {
    way: Way,
    /// Where the platform is.
    support: Way,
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

/// In the order in which the game considers them.
const POSSIBLE_STARTS: [Course; 8] = [
    Course { way: RIGHT, support: DOWN },
    Course { way: LEFT, support: DOWN },
    Course { way: RIGHT, support: UP },
    Course { way: LEFT, support: UP },
    Course { way: DOWN, support: RIGHT },
    Course { way: UP, support: RIGHT },
    Course { way: DOWN, support: LEFT },
    Course { way: UP, support: LEFT },
];

impl Way {
    fn from(self, cell: Cell) -> Cell {
        cell.shifted(self.columns, self.rows)
    }

    fn opposite(self) -> Way {
        Way { columns: -self.columns, rows: -self.rows }
    }

    fn at(self, speed: f64) -> Velocity {
        Velocity { x: f64::from(self.columns) * speed, y: f64::from(self.rows) * speed }
    }

    fn side(self) -> Option<Direction> {
        match self.columns {
            0 => None,
            columns if columns < 0 => Some(Direction::Left),
            _ => Some(Direction::Right),
        }
    }
}

impl Course {
    fn start(cell: Cell, level: &Level, dice: &mut Dice) -> Option<Course> {
        let is_possible = |course: &Course| {
            !level.is_solid(course.way.from(cell)) && level.is_solid(course.support.from(cell))
        };
        let starts: Vec<Course> = POSSIBLE_STARTS.into_iter().filter(is_possible).collect();
        starts.get(dice.roll(starts.len() as i32) as usize).copied()
    }

    /// Nothing when it goes straight on.
    fn turn_in(self, cell: Cell, level: &Level) -> Option<Course> {
        let mut course = self;
        let mut has_turned = false;
        if !level.is_solid(course.support.from(cell)) {
            course = Course { way: course.support, support: course.way.opposite() };
            has_turned = true;
        }
        for _ in 0..4 {
            if !level.is_solid(course.way.from(cell)) {
                break;
            }
            course = Course { way: course.support.opposite(), support: course.way };
            has_turned = true;
        }
        has_turned.then_some(course)
    }

    /// It looks straight away from its platform.
    fn has_in_sight(self, igor: Position, own: Position) -> bool {
        let Way { columns, rows } = self.support;
        let (across, down) = (igor.x - own.x, igor.y - own.y);
        rows != 0 && across.abs() <= HALF_WIDTH_OF_ITS_SIGHT && down * f64::from(rows) < 0.0
            || columns != 0 && down.abs() <= HALF_WIDTH_OF_ITS_SIGHT && across * f64::from(columns) < 0.0
    }
}

/// Nothing when there is no platform to go round.
pub fn appear(number: usize, spawn: EnemySpawn, anger: u32, level: &Level, dice: &mut Dice) -> Option<Enemy> {
    let course = Course::start(spawn.cell, level, dice)?;
    let position = spawn.cell.standing_position();
    let mut crawler =
        Enemy::born_at(position, spawn.kind, number, course.way.side().unwrap_or(Direction::Right));
    crawler.crawl = Some(Crawl {
        course,
        velocity_to_come: Some(course.way.at(crawler.speed())),
        last_support: Support { position, course },
        reach: DEADLY_REACH,
        cycles_before_attacking: TRUCE,
        attack: None,
    });
    crawler.anger = anger;
    crawler.crawl_at_its_speed();
    Some(crawler)
}

impl Enemy {
    pub(super) fn is_crawling(&self) -> bool {
        self.crawl.is_some()
    }

    pub(super) fn reach(&self) -> f64 {
        self.crawl.map_or(DEADLY_REACH, |crawl| crawl.reach)
    }

    pub(super) fn crawl_at_its_speed(&mut self) {
        if let Some(Crawl { course, attack: None, .. }) = self.crawl {
            self.body.velocity = course.way.at(self.speed());
        }
    }

    pub(super) fn update_the_crawl(&mut self, cycles: f64, stage: &mut Stage) {
        self.lower_its_reach_when_igor_is_below(stage);
        self.look_for_igor(stage);
        self.start_crawling_again(cycles);
        self.slide_along_the_platform(cycles, stage);
        self.remember_its_support(stage.level);
        self.attack_if_wanted(cycles, stage);
        self.shake_while_attacking(stage);
        stage.breaks_an_unknown_rule |= !self.is_healthy() || self.may_be_touched_by_ice(stage);
    }

    fn lower_its_reach_when_igor_is_below(&mut self, stage: &mut Stage) {
        let is_igor_below = stage.choose_igor().y > self.body.position.y;
        if let Some(crawl) = &mut self.crawl {
            crawl.reach = if is_igor_below { REACH_BELOW } else { DEADLY_REACH };
        }
    }

    fn start_crawling_again(&mut self, cycles: f64) {
        let Some(crawl) = &mut self.crawl else { return };
        if crawl.attack.is_some() {
            self.body.velocity = Velocity::NONE;
        }
        if let Some(velocity) = crawl.velocity_to_come.take() {
            self.body.velocity = velocity;
        }
        let Some(Attack::Recovering { left }) = &mut crawl.attack else { return };
        *left -= cycles;
        if *left <= 0.0 {
            crawl.attack = None;
            crawl.course = crawl.last_support.course;
            self.body.position = crawl.last_support.position;
            self.crawl_at_its_speed();
        }
    }

    fn slide_along_the_platform(&mut self, cycles: f64, stage: &mut Stage) {
        self.body.ignores_next_gravity = false;
        let left = self.body.position.cell();
        self.body.position.x += self.body.velocity.x * cycles;
        self.body.position.y += self.body.velocity.y * cycles;
        let entered = self.body.position.cell();
        if entered == left {
            return;
        }
        self.meet_everyone(stage);
        let Some(crawl) = &mut self.crawl else { return };
        if crawl.attack.is_some() {
            return;
        }
        if let Some(course) = crawl.course.turn_in(entered, stage.level) {
            crawl.course = course;
            self.body.position = entered.standing_position();
            self.crawl_at_its_speed();
            let velocity = self.body.velocity;
            self.crawl = self.crawl.map(|crawl| Crawl { velocity_to_come: Some(velocity), ..crawl });
        }
    }

    fn remember_its_support(&mut self, level: &Level) {
        let position = self.body.position;
        if let Some(crawl) = &mut self.crawl
            && level.is_solid(crawl.course.support.from(position.cell()))
        {
            crawl.last_support = Support { position, course: crawl.course };
        }
    }

    fn attack_if_wanted(&mut self, cycles: f64, stage: &mut Stage) {
        let position = self.body.position;
        let is_healthy = self.is_healthy();
        let Some(crawl) = &mut self.crawl else { return };
        if crawl.cycles_before_attacking > 0.0 {
            crawl.cycles_before_attacking -= cycles;
        }
        if crawl.attack.is_none() {
            let mut chance = CHANCE_TO_ATTACK;
            if crawl.course.has_in_sight(stage.igor.body.position, position) {
                crawl.cycles_before_attacking -= cycles * HURRY_WHEN_IGOR_IS_IN_SIGHT;
                chance *= EAGERNESS_WHEN_IGOR_IS_IN_SIGHT;
            }
            let wants_to_attack =
                is_healthy && crawl.cycles_before_attacking <= 0.0 && stage.dice.roll(1000) < chance;
            if wants_to_attack && stage.level.is_solid(crawl.course.support.from(position.cell())) {
                self.body.velocity = Velocity::NONE;
                crawl.attack = Some(Attack::TakingAim { left: TAKING_AIM });
            }
        }
        if let Some(Attack::TakingAim { left }) = &mut crawl.attack {
            *left -= cycles;
            if *left <= 0.0 {
                crawl.attack = Some(Attack::Recovering { left: RECOVERY });
                crawl.cycles_before_attacking = CYCLES_BETWEEN_ATTACKS;
                let away_from_the_platform = crawl.course.support.opposite();
                let drops = stage.dice.roll(3) as usize + 2;
                scatter_towards(away_from_the_platform.side(), Splinters::Blob, position, drops, stage);
                shot::spit_fire(position, away_from_the_platform.at(1.0), stage);
            }
        }
    }

    fn shake_while_attacking(&self, stage: &mut Stage) {
        if self.crawl.is_some_and(|crawl| crawl.attack.is_some()) {
            stage.dice.skip(ROLLS_FOR_THE_SHAKING_PICTURE);
        }
    }

    fn may_be_touched_by_ice(&self, stage: &Stage) -> bool {
        let is_close = |ice: &Enemy| {
            ice.body.position.distance_to(self.body.position) <= DISTANCE_WHERE_ICE_MAY_TOUCH_IT
        };
        stage.enemies.iter().any(|enemy| !enemy.is_gone && enemy.strikes() && is_close(enemy))
    }
}
