//! What is left of a raspberry on its way to another place. It flies through everything after its destination.

use crate::dice::Dice;
use crate::geometry::{Cell, Position, Size};
use crate::igor::Igor;
use crate::stage::Stage;
use std::f64::consts::{PI, TAU};

pub const PIECES: usize = 6;
const SIZE: Size = Size { width: 8.0, height: 8.15 };
const LIFE: f64 = 128.0;
const CLOSE: f64 = 40.0;
const ALMOST_THERE: f64 = 20.0;
const TURN_FACTOR_WHEN_CLOSE: f64 = 1.1;
const SHARPEST_TURN: f64 = 1.0;
const BRAKING: f64 = 0.9;
const SPEED_OF_AN_ARRIVAL: f64 = 5.8;
const SLOWEST_SPEED: f64 = 2.0;
const EXTRA_SPEED_PER_ANGER: f64 = 0.5;

#[derive(Clone, Copy, Debug)]
pub struct Piece {
    owner: usize,
    /// From the first one, which is 0.
    rank: usize,
    position: Position,
    destination: Position,
    /// In radians, from the right and clockwise.
    angle: f64,
    turn: f64,
    speed: f64,
    life_left: f64,
    is_gone: bool,
}

pub fn scatter_from(owner: usize, origin: Position, destination: Cell, anger: u32, stage: &mut Stage) {
    for rank in 0..PIECES {
        let piece =
            Piece::leaving(owner, rank, origin, destination.standing_position(), anger, &mut stage.dice);
        stage.pieces.push(piece);
    }
}

impl Piece {
    fn leaving(
        owner: usize,
        rank: usize,
        origin: Position,
        destination: Position,
        anger: u32,
        dice: &mut Dice,
    ) -> Piece {
        let rise = f64::from(dice.roll(20));
        let drift = f64::from(dice.roll(20)) * dice.roll_a_side();
        let position = Position { x: origin.x + drift, y: origin.y - rise - 1.0 };
        let speed = 5.0 + f64::from(dice.roll(3));
        let turn = 0.03 + f64::from(dice.roll(10)) / 100.0 + speed * 0.02;
        let _angle_replaced_at_once = dice.roll(314);
        let deviation = f64::from(dice.roll(168)) / 100.0 * dice.roll_a_side();
        Piece {
            owner,
            rank,
            position,
            destination,
            angle: -angle_between(position, destination) + deviation,
            turn,
            speed: speed * (1.0 + EXTRA_SPEED_PER_ANGER * f64::from(anger)),
            life_left: LIFE,
            is_gone: false,
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        let owner = stage.enemies[self.owner];
        if owner.destination().is_none() {
            // Ice or a knock has put the raspberry together: a piece almost there may still move it.
            stage.breaks_an_unknown_rule |= self.is_close_to_its_destination();
            self.is_gone = true;
            return;
        }
        let cycles = stage.clock.cycles_per_frame();
        self.turn_towards_its_destination(cycles);
        self.life_left -= cycles;
        if self.life_left <= 0.0 {
            self.arrive(stage);
        }
        let left = self.position.cell();
        // The game counts the time twice.
        let stride = self.speed * cycles * cycles;
        self.position.x += self.angle.cos() * stride;
        self.position.y += self.angle.sin() * stride;
        if self.position.cell() != left && !self.is_gone {
            stage.breaks_an_unknown_rule |=
                stage.igor.occupies(self.position.cell()) && self.may_touch(&stage.igor);
            self.brake_near_its_destination(owner.is_angry(), stage);
        }
    }

    fn turn_towards_its_destination(&mut self, cycles: f64) {
        let wanted = angle_between(self.position, self.destination);
        if around_zero(wanted - self.angle) > 0.0 {
            self.angle += self.turn * cycles;
        }
        if around_zero(wanted - self.angle) < 0.0 {
            self.angle -= self.turn * cycles;
        }
    }

    fn brake_near_its_destination(&mut self, is_in_a_hurry: bool, stage: &mut Stage) {
        let distance = self.position.distance_to(self.destination);
        if self.is_close_to_its_destination() {
            self.turn *= TURN_FACTOR_WHEN_CLOSE;
        }
        if distance < ALMOST_THERE {
            self.speed *= BRAKING;
            if self.speed <= SPEED_OF_AN_ARRIVAL || is_in_a_hurry {
                self.arrive(stage);
            }
        }
        self.turn = self.turn.min(SHARPEST_TURN);
        self.speed = self.speed.max(SLOWEST_SPEED);
    }

    fn is_close_to_its_destination(&self) -> bool {
        self.position.distance_to(self.destination) < CLOSE
    }

    fn arrive(&mut self, stage: &mut Stage) {
        self.is_gone = true;
        stage.enemies[self.owner].receive_a_piece(self.rank);
    }

    fn may_touch(&self, igor: &Igor) -> bool {
        !self.is_gone && igor.overlaps(self.position, SIZE)
    }

    fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen() && [center, center.left(), center.right(), center.above()].contains(&cell)
    }
}

fn angle_between(from: Position, to: Position) -> f64 {
    (to.y - from.y).atan2(to.x - from.x)
}

/// The game takes off or adds one turn, never more.
fn around_zero(angle: f64) -> f64 {
    if angle < -PI {
        angle + TAU
    } else if angle > PI {
        angle - TAU
    } else {
        angle
    }
}

/// It kills him, but nobody has compared exactly when with the real game.
pub fn meet_igor(igor: &Igor, stage: &mut Stage) {
    let cell = igor.body.position.cell();
    stage.breaks_an_unknown_rule |=
        stage.pieces.iter().any(|piece| piece.occupies(cell) && piece.may_touch(igor));
}

pub fn update_all(stage: &mut Stage) {
    for index in 0..stage.pieces.len() {
        let mut piece = stage.pieces[index];
        piece.update(stage);
        stage.pieces[index] = piece;
    }
    stage.pieces.retain(|piece| !piece.is_gone);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::igor::sizes::WITH_HEAD_7;

    const ENTRANCE: &str = "level 59 options boost,noeffect igor 130.0 260.0 speed 0.0 0.0 facing -1.0 falling_from 219.0 shield 0.0 cycles 0.8 friction 0.8 dice 1590831858 letters 0 rolls 0 shake 0.0 0.0 0.0 lives 12";
    const IGOR: Position = Position { x: 130.0, y: 260.0 };

    fn piece_at(position: Position) -> Piece {
        Piece {
            owner: 0,
            rank: 0,
            position,
            destination: IGOR,
            angle: 0.0,
            turn: 0.0,
            speed: 0.0,
            life_left: LIFE,
            is_gone: false,
        }
    }

    #[test]
    fn a_piece_that_grazes_igor_may_touch_him() {
        let igor = Igor::entering(&ENTRANCE.parse().unwrap(), &WITH_HEAD_7);

        assert!(piece_at(Position { x: IGOR.x + 18.0, y: IGOR.y }).may_touch(&igor));
        assert!(!piece_at(Position { x: IGOR.x + 19.0, y: IGOR.y }).may_touch(&igor));
    }
}
