//! The balls of fire that turn around the angry bat. They kill Igor and put his bombs out.

use crate::bomb::Bomb;
use crate::geometry::{Cell, Position, Size};
use crate::igor::Igor;
use crate::particle::{Splinters, scatter};
use crate::stage::{Birth, Stage};

const TURN: f64 = 0.025;
const SPEED: f64 = 2.0;
const DISTANCE_AT_THE_START: f64 = 4.0;
const LONGEST_DISTANCE: f64 = 100.0;
const SPLINTERS_OF_A_BOMB: usize = 6;
/// The angle of each ball in quarters of a turn, and how far it goes compared with the furthest ones.
const BALLS: [(f64, f64); 6] = [(0.0, 1.0), (2.0, 1.0), (0.0, 0.5), (2.0, 0.5), (1.0, 1.0), (3.0, 1.0)];
/// One size per frame, again and again: measured in the real game.
const SIZES: [(f64, f64); 10] = [
    (29.15, 30.6),
    (32.55, 31.1),
    (30.85, 27.8),
    (30.6, 31.05),
    (29.55, 29.5),
    (29.05, 31.85),
    (32.55, 31.45),
    (30.8, 27.75),
    (31.1, 31.3),
    (30.2, 30.0),
];

#[derive(Clone, Copy, Debug)]
struct Fireball {
    angle: f64,
    distance: f64,
    share_of_the_distance: f64,
    position: Position,
    is_gone: bool,
}

#[derive(Clone, Debug)]
pub struct Ring {
    center: Position,
    birth: Birth,
    age_in_frames: usize,
    balls: [Fireball; BALLS.len()],
}

impl Fireball {
    fn around(center: Position, quarters: f64, share_of_the_distance: f64) -> Fireball {
        let angle = quarters * std::f64::consts::FRAC_PI_2;
        let mut ball = Fireball {
            angle,
            distance: DISTANCE_AT_THE_START,
            share_of_the_distance,
            position: center,
            is_gone: false,
        };
        ball.turn_around(center);
        ball
    }

    fn turn_around(&mut self, center: Position) {
        self.position = Position {
            x: center.x + self.angle.cos() * self.distance,
            y: center.y + self.angle.sin() * self.distance - 1.0,
        };
    }

    fn fly(&mut self, center: Position, cycles: f64) {
        self.angle += cycles * TURN;
        self.distance = (self.distance + cycles * SPEED * self.share_of_the_distance)
            .min(LONGEST_DISTANCE * self.share_of_the_distance);
        self.turn_around(center);
    }

    fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        !self.is_gone
            && cell.is_on_the_screen()
            && [center, center.left(), center.right(), center.above(), center.below()].contains(&cell)
    }
}

impl Ring {
    pub fn around(center: Position, birth: Birth) -> Ring {
        let balls = BALLS.map(|(quarters, share)| Fireball::around(center, quarters, share));
        Ring { center, birth, age_in_frames: 0, balls }
    }

    fn size(&self) -> Size {
        let (width, height) = SIZES[self.age_in_frames % SIZES.len()];
        Size { width, height }
    }

    fn burn(&mut self, stage: &mut Stage) {
        let size = self.size();
        for ball in self.balls.iter_mut().filter(|ball| !ball.is_gone) {
            let left = ball.position.cell();
            ball.fly(self.center, stage.clock.cycles_per_frame());
            let entered = ball.position.cell();
            if entered == left || !entered.is_on_the_screen() {
                continue;
            }
            if stage.igor.occupies(entered) && stage.igor.overlaps(ball.position, size) {
                stage.igor.die();
            }
            let met =
                stage.bombs.iter_mut().find(|bomb| bomb.is_touched_by_fire(entered, ball.position, size));
            if let Some(bomb) = met {
                bomb.go_out();
                ball.is_gone = true;
                scatter(Splinters::Bomb, ball.position, SPLINTERS_OF_A_BOMB, stage);
            }
        }
        self.age_in_frames += 1;
    }
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let Some(ring) = ring_of(stage) else { return };
    let cell = igor.body.position.cell();
    let is_touched = |ball: &Fireball| ball.occupies(cell) && igor.overlaps(ball.position, ring.size());
    if ring.balls.iter().any(is_touched) {
        igor.die();
    }
}

/// Tells whether a bomb that has just entered a cell goes out.
pub fn puts_out(bomb: &Bomb, stage: &mut Stage) -> bool {
    let cell = bomb.position().cell();
    let Some(ring) = stage.bat.as_mut().and_then(|bat| bat.ring.as_mut()) else { return false };
    let size = ring.size();
    let met =
        |ball: &&mut Fireball| ball.occupies(cell) && bomb.is_touched_by_fire(cell, ball.position, size);
    let Some(ball) = ring.balls.iter_mut().find(met) else { return false };
    ball.is_gone = true;
    let place = ball.position;
    scatter(Splinters::Bomb, place, SPLINTERS_OF_A_BOMB, stage);
    true
}

fn ring_of<'stage>(stage: &'stage Stage) -> Option<&'stage Ring> {
    stage.bat.as_ref()?.ring.as_ref()
}

/// When the fire burns, compared with the bombs.
pub fn birth(stage: &Stage) -> Option<Birth> {
    Some(ring_of(stage)?.birth)
}

pub fn update(stage: &mut Stage) {
    let Some(mut bat) = stage.bat.take() else { return };
    if let Some(ring) = &mut bat.ring {
        ring.burn(stage);
    }
    stage.bat = Some(bat);
}
