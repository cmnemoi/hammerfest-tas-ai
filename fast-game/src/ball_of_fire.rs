//! Comes from under the screen once the game has lost its patience, goes through everything after Igor, kills him
//! and sets off the bombs.

use crate::geometry::{Position, Size};
use crate::stage::Stage;

const SPEED: f64 = 2.5;
const EXTRA_SPEED_PER_ANGER: f64 = 0.05;
/// In degrees per cycle.
const TURN: f64 = 1.5;
const TURN_FACTOR_PER_ANGER: f64 = 1.15;
const CYCLES_BETWEEN_ANGERS: f64 = 128.0;
/// Nobody feels it before.
const CYCLES_TO_LIGHT_UP: f64 = 85.0;
const WHOLE_TURN: f64 = 360.0;
/// Its picture turns with it: this is the largest one seen in the real game.
const LARGEST_SIZE: Size = Size { width: 56.0, height: 56.0 };

#[derive(Clone, Copy, Debug)]
pub struct BallOfFire {
    position: Position,
    /// In degrees, from the right and clockwise.
    angle: f64,
    turn: f64,
    anger: u32,
    cycles_since_the_last_anger: f64,
    cycles_before_it_burns: f64,
}

impl BallOfFire {
    pub const RISING: BallOfFire = BallOfFire {
        position: Position { x: 210.0, y: 529.0 },
        angle: 270.0,
        turn: TURN * TURN_FACTOR_PER_ANGER,
        anger: 0,
        cycles_since_the_last_anger: 0.0,
        cycles_before_it_burns: CYCLES_TO_LIGHT_UP,
    };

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

    fn turn_towards(&mut self, igor: Position, most: f64) {
        let wanted = (igor.y - self.position.y).atan2(igor.x - self.position.x).to_degrees();
        let half_a_turn = WHOLE_TURN / 2.0;
        let difference = (wanted - self.angle + half_a_turn).rem_euclid(WHOLE_TURN) - half_a_turn;
        self.angle = (self.angle + difference.clamp(-most, most)).rem_euclid(WHOLE_TURN);
    }

    fn may_touch_something(&self, stage: &Stage) -> bool {
        let burns = self.cycles_before_it_burns <= 0.0;
        let is_near_igor = stage.igor.may_be_touched_by(self.position, LARGEST_SIZE);
        let is_near_a_bomb =
            stage.bombs.iter().any(|bomb| bomb.may_be_touched_by(self.position, LARGEST_SIZE));
        burns && (is_near_igor || is_near_a_bomb)
    }
}

/// Exactly when it touches something is not known: it depends on its picture.
pub fn update(stage: &mut Stage) {
    let Some(mut ball) = stage.ball_of_fire else { return };
    let difficulty = stage.options.difficulty(stage.lives);
    ball.hunt(stage.igor.body.position, stage.clock.cycles_per_frame(), difficulty);
    stage.breaks_an_unknown_rule |= ball.may_touch_something(stage);
    stage.ball_of_fire = Some(ball);
}

#[cfg(test)]
mod tests {
    use super::*;

    const IGOR: Position = Position { x: 150.480_998_656_351, y: 120.0 };
    const CYCLES: f64 = 0.800_000_000_841_6;
    const DIFFICULTY: f64 = 1.45;

    fn ball_after(frames: usize) -> BallOfFire {
        let mut ball = BallOfFire::RISING;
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
