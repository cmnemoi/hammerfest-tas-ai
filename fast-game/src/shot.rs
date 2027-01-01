use crate::body::stop_if_slow;
use crate::enemy::Enemy;
use crate::enemy::ball_game::{self, Target};
use crate::geometry::{CELL_SIZE, COLUMNS, Cell, Position, ROWS, Size, Velocity};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::stage::{Birth, Stage};

const SPEED_OF_A_PIP: f64 = 5.0;
const SPEED_OF_A_ZEST: f64 = 6.0;
const SPEED_OF_A_BALL: f64 = 8.5;
pub const LONGEST_FLIGHT_OF_A_BALL: f64 = 73.6;
const REACH_OF_A_ZEST: f64 = 13.0;
const SPEED_OF_A_FLAME: f64 = 3.0;
const SPEED_OF_A_FIREBALL: f64 = 6.0;
const REACH_OF_THE_FIRE: f64 = 24.0;
const HEIGHT_OF_THE_FIRE: f64 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    /// Spat by an apple, straight ahead.
    Pip,
    /// Thrown by a lemon, straight up or down.
    Zest,
    /// Thrown by a strawberry to another one, or to Igor when it is alone.
    Ball(Target),
    /// Sent by Tuberculoz, from the ground or towards Igor, or spat by a crawler.
    Fire,
}

/// What an enemy shoots. It flies straight through everything and kills Igor.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub birth: Birth,
    kind: ShotKind,
    position: Position,
    velocity: Velocity,
    age: f64,
    is_gone: bool,
}

impl ShotKind {
    /// One size per cycle since the shot, the last one until the end: measured in the real game.
    fn sizes(self) -> &'static [(f64, f64)] {
        match self {
            ShotKind::Pip => &[(14.3, 8.65)],
            ShotKind::Ball(_) => &[(13.3, 13.3)],
            ShotKind::Fire => &[(30.0, 30.0)],
            ShotKind::Zest => &[
                (17.6, 11.2),
                (15.75, 14.6),
                (13.45, 24.35),
                (5.7, 29.5),
                (5.7, 30.9),
                (5.7, 32.3),
                (5.7, 30.9),
                (5.7, 29.5),
            ],
        }
    }
}

pub fn spit_a_pip(shooter: Position, facing: Direction, stage: &mut Stage) {
    fire(ShotKind::Pip, shooter, Velocity { x: facing.sign() * SPEED_OF_A_PIP, y: 0.0 }, stage);
}

pub fn throw_a_zest(shooter: Position, stage: &mut Stage) {
    let is_igor_above = stage.choose_igor().y < shooter.y;
    let speed = if is_igor_above { -SPEED_OF_A_ZEST } else { SPEED_OF_A_ZEST };
    fire(ShotKind::Zest, shooter, Velocity { x: 0.0, y: speed }, stage);
}

pub fn throw_the_ball(thrower: Position, target: Target, stage: &mut Stage) {
    let start = where_it_starts(thrower);
    let end = match target {
        Target::Player(number) => stage.enemies[number].body.position,
        Target::Igor => stage.igor.body.position,
    };
    let angle = (end.y - start.y).atan2(end.x - start.x);
    let velocity = Velocity { x: angle.cos() * SPEED_OF_A_BALL, y: angle.sin() * SPEED_OF_A_BALL };
    fire(ShotKind::Ball(target), thrower, velocity, stage);
}

/// Rises from the bottom of the screen.
pub fn raise_a_flame(column_x: f64, stage: &mut Stage) {
    let start = Position { x: column_x, y: ROWS as f64 * CELL_SIZE - HEIGHT_OF_THE_FIRE };
    fire(ShotKind::Fire, start, Velocity { x: 0.0, y: -SPEED_OF_A_FLAME }, stage);
}

pub fn spit_a_fireball(shooter: Position, stage: &mut Stage) {
    let igor = stage.choose_igor();
    let mouth = shooter.lowered(-HEIGHT_OF_THE_FIRE);
    let start = where_it_starts(mouth);
    let angle = (igor.y - start.y).atan2(igor.x - start.x);
    let velocity = Velocity { x: angle.cos() * SPEED_OF_A_FIREBALL, y: angle.sin() * SPEED_OF_A_FIREBALL };
    fire(ShotKind::Fire, mouth, velocity, stage);
}

pub fn spit_fire(shooter: Position, way: Velocity, stage: &mut Stage) {
    let velocity = Velocity { x: way.x * SPEED_OF_A_FIREBALL, y: way.y * SPEED_OF_A_FIREBALL };
    fire(ShotKind::Fire, shooter, velocity, stage);
}

fn fire(kind: ShotKind, shooter: Position, velocity: Velocity, stage: &mut Stage) {
    let birth = stage.next_birth();
    stage.shots.push(Shot {
        birth,
        kind,
        position: where_it_starts(shooter),
        velocity,
        age: 0.0,
        is_gone: false,
    });
}

fn where_it_starts(shooter: Position) -> Position {
    shooter.lowered(-1.0)
}

pub fn is_a_ball_in_the_air(stage: &Stage) -> bool {
    stage.shots.iter().any(|shot| matches!(shot.kind, ShotKind::Ball(_)))
}

impl Shot {
    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        self.age += cycles;
        if self.is_a_lost_ball() {
            ball_game::give_the_ball_to_anyone(stage);
            self.is_gone = true;
            return;
        }
        let left = self.position.cell();
        self.position.x += self.velocity.x * cycles;
        self.position.y += self.velocity.y * cycles;
        let entered = self.position.cell();
        if entered != left && stage.igor.occupies(entered) && self.touches(&stage.igor) {
            stage.igor.die();
        }
        if entered != left {
            self.meet_its_catcher(stage);
        }
        match self.kind {
            ShotKind::Pip | ShotKind::Zest | ShotKind::Fire => self.is_gone = !entered.is_on_the_screen(),
            ShotKind::Ball(_) => self.bounce_on_the_borders(),
        }
        self.velocity.x = stop_if_slow(self.velocity.x);
        self.velocity.y = stop_if_slow(self.velocity.y);
    }

    fn is_a_lost_ball(&self) -> bool {
        matches!(self.kind, ShotKind::Ball(_)) && self.age >= LONGEST_FLIGHT_OF_A_BALL
    }

    fn meet_its_catcher(&mut self, stage: &mut Stage) {
        if let ShotKind::Ball(Target::Player(number)) = self.kind {
            let mut catcher = stage.enemies[number];
            if catcher.occupies(self.position.cell()) {
                self.be_caught_by(&mut catcher);
                stage.enemies[number] = catcher;
            }
        }
    }

    fn be_caught_by(&mut self, enemy: &mut Enemy) {
        self.is_gone |=
            !enemy.is_dying() && enemy.overlaps(self.position, self.size()) && enemy.catch_the_ball();
    }

    fn bounce_on_the_borders(&mut self) {
        let Position { x, y } = self.position;
        if x < 0.0 {
            self.velocity.x = self.velocity.x.abs();
        } else if x >= COLUMNS as f64 * CELL_SIZE {
            self.velocity.x = -self.velocity.x.abs();
        }
        if y < 0.0 {
            self.velocity.y = self.velocity.y.abs();
        } else if y >= ROWS as f64 * CELL_SIZE {
            self.velocity.y = -self.velocity.y.abs();
        }
    }

    fn touches(&self, igor: &Igor) -> bool {
        if self.kind == ShotKind::Fire {
            return igor.body.position.distance_to(self.position) <= REACH_OF_THE_FIRE;
        }
        let is_within_reach = match self.kind {
            ShotKind::Pip | ShotKind::Ball(_) | ShotKind::Fire => true,
            ShotKind::Zest => (igor.body.position.x - self.position.x).abs() <= REACH_OF_A_ZEST,
        };
        is_within_reach && igor.overlaps(self.position, self.size())
    }

    fn size(&self) -> Size {
        let sizes = self.kind.sizes();
        let (width, height) = sizes[(self.age as usize).min(sizes.len() - 1)];
        Size { width, height }
    }

    fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        let is_under_a_fire = self.kind == ShotKind::Fire && cell == center.below();
        cell.is_on_the_screen()
            && (is_under_a_fire || [center, center.left(), center.right(), center.above()].contains(&cell))
    }
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    if stage.shots.iter().any(|shot| shot.occupies(cell) && shot.touches(igor)) {
        igor.die();
    }
}

pub fn meet_enemy(enemy: &mut Enemy, stage: &mut Stage) {
    let cell = enemy.body.position.cell();
    let target = ShotKind::Ball(Target::Player(enemy.number()));
    let balls = stage.shots.iter_mut().filter(|shot| shot.kind == target && !shot.is_gone);
    for ball in balls.filter(|ball| ball.occupies(cell)) {
        ball.be_caught_by(enemy);
    }
}

pub fn update(index: usize, stage: &mut Stage) {
    let mut shot = stage.shots[index];
    if !shot.is_gone {
        shot.update(stage);
        stage.shots[index] = shot;
    }
}

pub fn clean_up(shots: &mut Vec<Shot>) {
    shots.retain(|shot| !shot.is_gone);
}
