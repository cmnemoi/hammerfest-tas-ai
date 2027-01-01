//! Goes round the platforms like a saw, stops to spit fire away from them, and freezes or dies like the others.

use super::{Condition, DEADLY_REACH, Enemy, Gesture};
use crate::body::advance;
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Cell, Position, Size, Velocity};
use crate::keys::Direction;
use crate::level::{EnemySpawn, Level};
use crate::particle::{Splinters, scatter, scatter_towards};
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
const ROLLS_FOR_THE_SHAKING_PLACE: usize = 4;
/// Without any platform to go round, it does not live longer.
const LONGEST_LOSS: f64 = 96.0;
const FALL_THAT_FLATTENS: f64 = 60.0;
const FAR_BELOW_THE_SCREEN: f64 = 1000.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Crawl {
    course: Course,
    /// Until something freezes or knocks it.
    holds_the_platform: bool,
    /// How long it can still live without any platform to go round, once it has lost them all.
    loss_left: Option<f64>,
    /// The game applies the velocity of each turn a second time at the next frame, whatever happens meanwhile.
    velocity_to_come: Option<Velocity>,
    last_support: Option<Support>,
    reach: f64,
    cycles_before_attacking: f64,
    attack: Option<Attack>,
    stretch: Stretch,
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

/// Its picture gets longer in the direction it crawls, and swells slowly. In percents.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    across: f64,
    down: f64,
    breath: f64,
}

impl Stretch {
    const AT_BIRTH: Stretch = Stretch { across: 100.0, down: 100.0, breath: 0.08 };
    const USUAL: f64 = 90.0;
    const CRAWLING: f64 = 162.0;
    const DEPTH_OF_A_BREATH: f64 = 10.0;
    const BREATHS_PER_CYCLE: f64 = 0.1;
    const RELAXATION: f64 = 0.2;
    const MOST_SHAKING: i32 = 20;
    const FLATTENED: (f64, f64) = (180.0, 18.0);

    fn anew(self) -> Stretch {
        Stretch { breath: self.breath, ..Stretch::AT_BIRTH }
    }

    fn become_long(&mut self, support: Way) {
        self.across = 150.0 + 150.0 * f64::from(support.columns.abs());
        self.down = 150.0 + 150.0 * f64::from(support.rows.abs());
    }

    fn relax(&mut self, mut across: f64, mut down: f64, cycles: f64) {
        across += Stretch::DEPTH_OF_A_BREATH * self.breath.sin();
        down += Stretch::DEPTH_OF_A_BREATH * self.breath.cos();
        self.breath += Stretch::BREATHS_PER_CYCLE * cycles;
        self.across += Stretch::RELAXATION * (across - self.across);
        self.down += Stretch::RELAXATION * (down - self.down);
    }

    fn of(self, size: Size) -> Size {
        Size { width: size.width * self.across / 100.0, height: size.height * self.down / 100.0 }
    }
}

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
        holds_the_platform: true,
        loss_left: None,
        velocity_to_come: Some(course.way.at(crawler.speed())),
        last_support: Some(Support { position, course }),
        reach: DEADLY_REACH,
        cycles_before_attacking: TRUCE,
        attack: None,
        stretch: Stretch::AT_BIRTH,
    });
    crawler.anger = anger;
    crawler.crawl_at_its_speed();
    Some(crawler)
}

impl Enemy {
    pub(super) fn is_crawling(&self) -> bool {
        self.crawl.is_some_and(|crawl| crawl.holds_the_platform)
    }

    pub(super) fn reach(&self) -> f64 {
        self.crawl.map_or(DEADLY_REACH, |crawl| crawl.reach)
    }

    pub(super) fn size_of_a_crawler(&self) -> Option<Size> {
        self.crawl.filter(|_| self.is_healthy()).map(|crawl| crawl.stretch.of(self.look.size()))
    }

    pub(super) fn crawl_at_its_speed(&mut self) {
        if let Some(Crawl { course, attack: None, holds_the_platform: true, .. }) = self.crawl {
            self.body.velocity = course.way.at(self.speed());
        }
    }

    /// Ice wakes up a knocked crawler before it freezes it.
    pub(super) fn be_caught_by_ice(&mut self, stage: &mut Stage) {
        if matches!(self.condition, Condition::Knocked { .. }) {
            self.condition = Condition::Healthy;
            self.grip_a_platform(stage);
        }
        self.body.is_caught_in_flight |= self.is_crawling() && !self.is_attacking();
        self.let_the_platform_go();
    }

    /// Something freezes it, knocks it or takes its platform away.
    pub(super) fn let_the_platform_go(&mut self) {
        if let Some(crawl) = &mut self.crawl {
            crawl.holds_the_platform = false;
            crawl.attack = None;
            self.body.ignores_friction = false;
        }
    }

    /// Goes round whatever is beside it, or falls until it lands somewhere.
    pub(super) fn grip_a_platform(&mut self, stage: &mut Stage) {
        let Some(mut crawl) = self.crawl.filter(|crawl| crawl.loss_left.is_none()) else { return };
        let cell = self.body.position.cell();
        if let Some(course) = Course::start(cell, stage.level, &mut stage.dice) {
            self.body.position = cell.standing_position();
            self.body.ignores_friction = true;
            crawl.course = course;
            crawl.holds_the_platform = true;
            crawl.velocity_to_come = Some(course.way.at(self.speed()));
        } else {
            self.body.velocity = Velocity::NONE;
            crawl.holds_the_platform = false;
            crawl.loss_left = Some(LONGEST_LOSS);
        }
        crawl.stretch = crawl.stretch.anew();
        self.crawl = Some(crawl);
        self.crawl_at_its_speed();
        self.look.change_to(Gesture::Walking);
    }

    pub(super) fn update_the_crawler(&mut self, cycles: f64, stage: &mut Stage) {
        self.lower_its_reach_when_igor_is_below(stage);
        self.look_for_igor(stage);
        self.recover(cycles, stage);
        self.despair(cycles);
        self.look.animate(cycles);
        self.start_crawling_again(cycles);
        if self.is_crawling() {
            self.slide_along_the_platform(cycles, stage);
        } else {
            advance(self, stage);
            self.fall_out_of_the_level(stage);
        }
        if self.is_gone {
            return;
        }
        self.remember_its_support(stage.level);
        self.attack_if_wanted(cycles, stage);
        if !self.is_crawling() && !self.is_attacking() {
            self.body.stay_inside_the_borders();
        }
        self.land_again_once_low_enough();
        self.leave_a_trail(stage);
        self.look_like_a_crawler_off_the_ground();
        self.stretch(cycles, stage);
    }

    /// What a crawler does when it lands, besides what everybody does.
    pub(super) fn land_like_a_crawler(&mut self, fallen_height: f64, stage: &mut Stage) {
        let has_lost_its_platforms =
            self.crawl.as_mut().is_some_and(|crawl| crawl.loss_left.take().is_some());
        if has_lost_its_platforms && self.is_healthy() {
            self.grip_a_platform(stage);
        }
        if fallen_height.abs() >= FALL_THAT_FLATTENS {
            if let Some(crawl) = &mut self.crawl {
                (crawl.stretch.across, crawl.stretch.down) = Stretch::FLATTENED;
            }
            if !self.is_frozen() {
                let drops = stage.dice.roll(3) as usize + 2;
                scatter(Splinters::Blob, self.body.position, drops, stage);
            }
        }
    }

    pub(super) fn follow_the_platform(&mut self, stage: &Stage) {
        let entered = self.body.position.cell();
        let Some(crawl) = self.crawl.as_mut().filter(|crawl| crawl.holds_the_platform) else { return };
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

    fn is_attacking(&self) -> bool {
        self.crawl.is_some_and(|crawl| crawl.attack.is_some())
    }

    fn lower_its_reach_when_igor_is_below(&mut self, stage: &mut Stage) {
        let is_igor_below = stage.choose_igor().y > self.body.position.y;
        if let Some(crawl) = &mut self.crawl {
            crawl.reach = if is_igor_below { REACH_BELOW } else { DEADLY_REACH };
        }
    }

    fn despair(&mut self, cycles: f64) {
        let Some(loss_left) = self.crawl.as_mut().and_then(|crawl| crawl.loss_left.as_mut()) else { return };
        *loss_left -= cycles;
        if *loss_left <= 0.0 {
            self.body.position.y = FAR_BELOW_THE_SCREEN;
        }
    }

    fn start_crawling_again(&mut self, cycles: f64) {
        let Some(crawl) = &mut self.crawl else { return };
        if crawl.attack.is_some() {
            self.body.velocity = Velocity::NONE;
        }
        if let Some(velocity) = crawl.velocity_to_come.take() {
            self.body.velocity = velocity;
            if velocity.y != 0.0 {
                self.body.is_stable = false;
            }
        }
        let Some(Attack::Recovering { left }) = &mut crawl.attack else { return };
        *left -= cycles;
        if *left <= 0.0 {
            crawl.attack = None;
            if let Some(Support { position, course }) = crawl.last_support {
                crawl.course = course;
                self.body.position = position;
            }
            self.crawl_at_its_speed();
        }
    }

    fn slide_along_the_platform(&mut self, cycles: f64, stage: &mut Stage) {
        self.body.ignores_next_gravity = false;
        self.body.is_stable &=
            self.body.velocity.y == 0.0 && stage.level.is_ground(self.body.position.cell_under_feet());
        let left = self.body.position.cell();
        self.body.position.x += self.body.velocity.x * cycles;
        self.body.position.y += self.body.velocity.y * cycles;
        if self.body.position.cell() != left {
            self.meet_everyone(stage);
            self.follow_the_platform(stage);
        }
    }

    fn remember_its_support(&mut self, level: &Level) {
        let position = self.body.position;
        if let Some(crawl) = &mut self.crawl
            && level.is_solid(crawl.course.support.from(position.cell()))
        {
            crawl.last_support = Some(Support { position, course: crawl.course });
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
            let wants_to_attack = is_healthy
                && crawl.loss_left.is_none()
                && crawl.cycles_before_attacking <= 0.0
                && stage.dice.roll(1000) < chance;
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
                crawl.stretch.become_long(crawl.course.support);
                let away_from_the_platform = crawl.course.support.opposite();
                let drops = stage.dice.roll(3) as usize + 2;
                scatter_towards(away_from_the_platform.side(), Splinters::Blob, position, drops, stage);
                shot::spit_fire(position, away_from_the_platform.at(1.0), stage);
            }
        }
    }

    fn look_like_a_crawler_off_the_ground(&mut self) {
        let is_on_the_ground = self.look.gesture() == Gesture::Walking;
        self.look_like_falling();
        if is_on_the_ground
            && self.look.gesture() != Gesture::Walking
            && let Some(crawl) = &mut self.crawl
        {
            crawl.stretch = crawl.stretch.anew();
        }
    }

    fn stretch(&mut self, cycles: f64, stage: &mut Stage) {
        let is_healthy = self.is_healthy();
        let Velocity { x, y } = self.body.velocity;
        let Some(crawl) = &mut self.crawl else { return };
        let (mut across, mut down) = (Stretch::USUAL, Stretch::USUAL);
        if crawl.attack.is_some() {
            stage.dice.skip(ROLLS_FOR_THE_SHAKING_PLACE);
            across += f64::from(stage.dice.roll(Stretch::MOST_SHAKING)) * stage.dice.roll_a_side();
            down += f64::from(stage.dice.roll(Stretch::MOST_SHAKING)) * stage.dice.roll_a_side();
        } else if crawl.holds_the_platform {
            across = if x == 0.0 { across } else { Stretch::CRAWLING };
            down = if y == 0.0 { down } else { Stretch::CRAWLING };
        }
        if is_healthy {
            crawl.stretch.relax(across, down, cycles);
        }
    }
}
