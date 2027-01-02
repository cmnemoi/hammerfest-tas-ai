//! Comes from under the screen once the game has lost its patience, goes through everything after Igor, kills him
//! and sets off the bombs.

use crate::bomb::{self, Bomb, Contact};
use crate::geometry::{CELL_SIZE, Cell, Position, Size};
use crate::igor::Igor;
use crate::level::Level;
use crate::stage::{Birth, Stage};

const SPEED: f64 = 2.5;
const EXTRA_SPEED_PER_ANGER: f64 = 0.05;
/// In degrees per cycle.
const TURN: f64 = 1.5;
const TURN_FACTOR_PER_ANGER: f64 = 1.15;
const CYCLES_BETWEEN_ANGERS: f64 = 128.0;
/// Nobody feels it before.
const CYCLES_TO_LIGHT_UP: f64 = 85.0;
const WHOLE_TURN: f64 = 360.0;
/// Its picture is a rectangle that turns with it. This is its length and its width in each picture of its
/// animation, measured in the real game. Each one lasts two frames.
const PICTURES: [(f64, f64); 9] = [
    (48.89, 25.69),
    (40.29, 26.32),
    (42.21, 26.11),
    (45.68, 25.3),
    (44.45, 26.29),
    (44.41, 26.15),
    (44.87, 26.04),
    (46.09, 26.08),
    (44.13, 25.52),
];
const FRAMES_PER_PICTURE: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct BallOfFire {
    position: Position,
    /// In degrees, from the right and clockwise.
    angle: f64,
    turn: f64,
    anger: u32,
    cycles_since_the_last_anger: f64,
    cycles_before_it_burns: f64,
    age_in_frames: usize,
    platforms: Platforms,
    pub birth: Birth,
}

/// It goes through them until a blue bomb hits it.
#[derive(Clone, Copy, Debug)]
enum Platforms {
    Crossed,
    CrossedDownTo(f64),
    Felt,
}

impl BallOfFire {
    pub fn rising(birth: Birth) -> BallOfFire {
        BallOfFire {
            position: Position { x: 210.0, y: 529.0 },
            angle: 270.0,
            turn: TURN * TURN_FACTOR_PER_ANGER,
            anger: 0,
            cycles_since_the_last_anger: 0.0,
            cycles_before_it_burns: CYCLES_TO_LIGHT_UP,
            age_in_frames: 0,
            platforms: Platforms::Crossed,
            birth,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    fn hunt(&mut self, igor: Position, cycles: f64, difficulty: f64) {
        self.cycles_before_it_burns -= cycles;
        self.cycles_since_the_last_anger += cycles * difficulty;
        if self.cycles_since_the_last_anger >= CYCLES_BETWEEN_ANGERS {
            self.cycles_since_the_last_anger = 0.0;
            self.anger += 1;
            self.turn *= TURN_FACTOR_PER_ANGER;
        }
        let speed_factor = 1.0 + EXTRA_SPEED_PER_ANGER * f64::from(self.anger);
        self.turn_towards(igor, self.turn * speed_factor * cycles);
        let stride = SPEED * speed_factor * cycles;
        self.position.x += self.angle.to_radians().cos() * stride;
        self.position.y += self.angle.to_radians().sin() * stride;
    }

    pub fn feel_the_platforms_below(&mut self) {
        self.platforms = Platforms::CrossedDownTo(self.position.y + CELL_SIZE * 1.5);
    }

    /// Each platform it feels only stops it for one frame.
    fn stumble(&mut self, origin: Position, level: &Level) {
        let under_the_origin = origin.cell_under_feet();
        let goes_down = self.position.y >= origin.y;
        let (left, entered) = (origin.cell(), self.position.cell());
        let goes_through_a_corner = left.column != entered.column
            && left.row != entered.row
            && !level.is_solid(left)
            && level.is_ground(entered);
        if !matches!(self.platforms, Platforms::Felt) || !goes_down {
            return;
        }
        if !level.is_ground(under_the_origin)
            && level.spot(self.position.cell_under_feet()).is_top_of_a_platform
        {
            self.position.y = level.first_free_cell_from(entered).standing_position().y;
        } else if goes_through_a_corner {
            self.position = left.standing_position();
        }
    }

    fn remember_the_platforms(&mut self) {
        if matches!(self.platforms, Platforms::CrossedDownTo(height) if self.position.y >= height) {
            self.platforms = Platforms::Felt;
        }
    }

    fn turn_towards(&mut self, igor: Position, most: f64) {
        let wanted = (igor.y - self.position.y).atan2(igor.x - self.position.x).to_degrees();
        let half_a_turn = WHOLE_TURN / 2.0;
        let difference = (wanted - self.angle + half_a_turn).rem_euclid(WHOLE_TURN) - half_a_turn;
        self.angle = (self.angle + difference.clamp(-most, most)).rem_euclid(WHOLE_TURN);
    }

    fn size(&self) -> Size {
        let (length, width) = PICTURES[self.age_in_frames / FRAMES_PER_PICTURE % PICTURES.len()];
        let (sine, cosine) = self.angle.to_radians().sin_cos();
        let (sine, cosine) = (sine.abs(), cosine.abs());
        Size { width: length * cosine + width * sine, height: length * sine + width * cosine }
    }

    fn burns(&self) -> bool {
        self.cycles_before_it_burns <= 0.0
    }

    fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen()
            && [center, center.left(), center.right(), center.above(), center.below()].contains(&cell)
    }
}

pub fn update(stage: &mut Stage) {
    let Some(mut ball) = stage.ball_of_fire else { return };
    let size = ball.size();
    let origin = ball.position;
    let left = origin.cell();
    let difficulty = stage.options.difficulty(stage.lives);
    ball.hunt(stage.igor.body.position, stage.clock.cycles_per_frame(), difficulty);
    ball.stumble(origin, stage.level);
    let entered = ball.position.cell();
    if ball.burns() && entered != left && entered.is_on_the_screen() {
        if stage.igor.occupies(entered) && stage.igor.overlaps(ball.position, size) {
            stage.igor.die_in_spite_of_his_shield();
        }
        bomb::set_off(stage, |bomb| bomb.contact_with_the_ball_of_fire(entered, ball.position, size));
    }
    if entered != left {
        bomb::graze(stage, |bomb| bomb.contact_with_the_ball_of_fire(entered, ball.position, size));
    }
    ball.remember_the_platforms();
    ball.age_in_frames += 1;
    stage.ball_of_fire = Some(ball);
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    let touches =
        |ball: BallOfFire| ball.burns() && ball.occupies(cell) && igor.overlaps(ball.position, ball.size());
    if stage.ball_of_fire.is_some_and(touches) {
        igor.die_in_spite_of_his_shield();
    }
}

/// Of a bomb that has just entered a cell.
pub fn contact_with(bomb: &Bomb, stage: &Stage) -> Contact {
    let cell = bomb.position().cell();
    match stage.ball_of_fire {
        Some(ball) if ball.burns() && ball.occupies(cell) => {
            bomb.contact_with_the_ball_of_fire(cell, ball.position, ball.size())
        }
        _ => Contact::Impossible,
    }
}

/// Even before it burns.
pub fn touches(bomb: &Bomb, stage: &Stage) -> bool {
    let cell = bomb.position().cell();
    let is_touching = |ball: BallOfFire| {
        ball.occupies(cell)
            && bomb.contact_with_the_ball_of_fire(cell, ball.position, ball.size()) == Contact::Certain
    };
    stage.ball_of_fire.is_some_and(is_touching)
}

#[cfg(test)]
mod tests {
    use super::*;

    const IGOR: Position = Position { x: 150.480_998_656_351, y: 120.0 };
    const CYCLES: f64 = 0.800_000_000_841_6;
    const DIFFICULTY: f64 = 1.45;

    fn ball_after(frames: usize) -> BallOfFire {
        let mut ball = BallOfFire::rising(Birth::AT_THE_START);
        for _ in 0..frames {
            ball.hunt(IGOR, CYCLES, DIFFICULTY);
        }
        ball
    }

    #[test]
    fn it_flies_like_the_one_of_the_real_game() {
        let seen_in_the_real_game = [
            (1, Position { x: 209.951_833_569_863, y: 527.000_580_083_373 }),
            (3, Position { x: 209.711_141_106_204, y: 523.008_118_834_21 }),
            (50, Position { x: 196.161_372_657_211, y: 429.992_893_461_603 }),
            (102, Position { x: 180.999_724_632_053, y: 327.103_999_844_475 }),
        ];

        for (frames, position) in seen_in_the_real_game {
            assert!(ball_after(frames).position.distance_to(position) < 1e-6, "after {frames} frames");
        }
    }

    #[test]
    fn it_gets_faster_with_time() {
        let stride = |frames| ball_after(frames).position.distance_to(ball_after(frames + 1).position);

        assert!((stride(1) - 2.0).abs() < 1e-6);
        assert!((stride(150) - 2.1).abs() < 1e-6);
    }
}
