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
                stage.igor.occupies(self.position.cell()) && self.touches(&stage.igor);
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
        if distance < CLOSE {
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

    fn arrive(&mut self, stage: &mut Stage) {
        self.is_gone = true;
        stage.enemies[self.owner].receive_a_piece(self.rank);
    }

    fn touches(&self, igor: &Igor) -> bool {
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

/// It kills him, but exactly when is not known: it depends on his picture.
pub fn meet_igor(igor: &Igor, stage: &mut Stage) {
    let cell = igor.body.position.cell();
    stage.breaks_an_unknown_rule |=
        stage.pieces.iter().any(|piece| piece.occupies(cell) && piece.touches(igor));
}

pub fn update_all(stage: &mut Stage) {
    for index in 0..stage.pieces.len() {
        let mut piece = stage.pieces[index];
        piece.update(stage);
        stage.pieces[index] = piece;
    }
    stage.pieces.retain(|piece| !piece.is_gone);
}
