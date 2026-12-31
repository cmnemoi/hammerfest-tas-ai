use crate::enemy::Enemy;
use crate::geometry::{CELL_SIZE, COLUMNS, Cell, Position, ROWS, Size, Velocity};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::stage::Stage;

const WIDTH_OF_THE_SCREEN: f64 = COLUMNS as f64 * CELL_SIZE;
const HEIGHT_OF_THE_SCREEN: f64 = ROWS as f64 * CELL_SIZE;
const SPEED_OF_A_PIP: f64 = 5.0;
const SPEED_OF_A_ZEST: f64 = 6.0;
const REACH_OF_A_ZEST: f64 = 13.0;
const SPEED_OF_A_BALL: f64 = 8.5;
const LIFE_OF_A_BALL: f64 = 73.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    /// Spat by an apple, straight ahead.
    Pip,
    /// Thrown by a lemon, straight up or down.
    Zest,
    /// Thrown by a strawberry at Igor. It bounces on the borders of the screen, then comes back to her.
    Ball,
}

/// What an enemy shoots. It flies straight through everything and kills Igor.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    kind: ShotKind,
    position: Position,
    velocity: Velocity,
    age: f64,
    /// Nothing for what lasts until it leaves the screen.
    life_left: Option<f64>,
    is_gone: bool,
}

impl ShotKind {
    /// One size per cycle since the shot, the last one until the end: measured in the real game.
    fn sizes(self) -> &'static [(f64, f64)] {
        match self {
            ShotKind::Pip => &[(14.3, 8.65)],
            ShotKind::Ball => &[(13.3, 13.3)],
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

pub fn fire(kind: ShotKind, shooter: Position, facing: Direction, stage: &mut Stage) {
    let position = shooter.lowered(-1.0);
    let velocity = match kind {
        ShotKind::Pip => Velocity { x: facing.sign() * SPEED_OF_A_PIP, y: 0.0 },
        ShotKind::Ball => {
            let igor = stage.igor.body.position;
            let angle = (igor.y - position.y).atan2(igor.x - position.x);
            Velocity { x: angle.cos() * SPEED_OF_A_BALL, y: angle.sin() * SPEED_OF_A_BALL }
        }
        ShotKind::Zest => {
            let is_igor_above = stage.choose_igor().y < shooter.y;
            Velocity { x: 0.0, y: if is_igor_above { -SPEED_OF_A_ZEST } else { SPEED_OF_A_ZEST } }
        }
    };
    let life_left = (kind == ShotKind::Ball).then_some(LIFE_OF_A_BALL);
    stage.shots.push(Shot { kind, position, velocity, age: 0.0, life_left, is_gone: false });
}

impl Shot {
    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        self.age += cycles;
        if let Some(life_left) = &mut self.life_left {
            *life_left -= cycles;
            if *life_left <= 0.0 {
                self.is_gone = true;
                go_back_to_the_strawberry(stage);
                return;
            }
        }
        let left = self.position.cell();
        self.position.x += self.velocity.x * cycles;
        self.position.y += self.velocity.y * cycles;
        let entered = self.position.cell();
        if entered != left && stage.igor.occupies(entered) && self.touches(&stage.igor) {
            stage.igor.die();
        }
        match self.kind {
            ShotKind::Ball => self.bounce_on_the_borders(),
            ShotKind::Pip | ShotKind::Zest => self.is_gone = !entered.is_on_the_screen(),
        }
    }

    fn bounce_on_the_borders(&mut self) {
        let Velocity { x, y } = self.velocity;
        self.velocity.x = bounce(self.position.x, x, WIDTH_OF_THE_SCREEN);
        self.velocity.y = bounce(self.position.y, y, HEIGHT_OF_THE_SCREEN);
    }

    fn touches(&self, igor: &Igor) -> bool {
        let is_within_reach = match self.kind {
            ShotKind::Pip | ShotKind::Ball => true,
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
        cell.is_on_the_screen() && [center, center.left(), center.right(), center.above()].contains(&cell)
    }
}

fn bounce(place: f64, speed: f64, border: f64) -> f64 {
    if place < 0.0 {
        speed.abs()
    } else if place >= border {
        -speed.abs()
    } else {
        speed
    }
}

fn go_back_to_the_strawberry(stage: &mut Stage) {
    if let Some(index) = stage.enemies.iter().position(Enemy::is_the_strawberry) {
        let _only_strawberry = stage.dice.roll(1);
        stage.enemies[index].catch_the_ball();
    }
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    if stage.shots.iter().any(|shot| shot.occupies(cell) && shot.touches(igor)) {
        igor.die();
    }
}

pub fn update_all(stage: &mut Stage) {
    for index in 0..stage.shots.len() {
        let mut shot = stage.shots[index];
        shot.update(stage);
        stage.shots[index] = shot;
    }
}

pub fn clean_up(shots: &mut Vec<Shot>) {
    shots.retain(|shot| !shot.is_gone);
}
