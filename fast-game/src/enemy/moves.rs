//! How a healthy enemy chooses its way: at the edges, at the walls and in each new cell.

use super::look::Gesture;
use super::{Enemy, Plan};
use crate::geometry::{CELL_SIZE, Position, Velocity};
use crate::keys::Direction;
use crate::level::Spot;
use crate::stage::Stage;

const HALF_CELL: f64 = CELL_SIZE / 2.0;
const JUMP_OVER_A_GAP: Velocity = Velocity { x: 5.5, y: -8.5 };
const JUMP_UP: f64 = 19.0;
const JUMP_DOWN: f64 = 6.5;
/// How fast to jump on a step of one, two or three cells.
const JUMPS_ON_A_STEP: [f64; 3] = [11.0, 14.0, 19.0];
const THINKING: f64 = 32.0;
const DRIFT_FROM_THE_FOOT_OF_A_WALL: f64 = 2.2;
const DRIFT_FROM_THE_AIR: f64 = 1.3;
const EAGERNESS_NEAR_IGOR: i32 = 5;
const ROWS_WORTH_CLIMBING: i32 = 3;
const DEEPEST_OVERSHOOT: i32 = 3;

impl Enemy {
    /// Called when the enemy has just stepped over the edge of its platform.
    pub(super) fn reach_an_edge(&mut self, stage: &mut Stage) {
        let mut lets_itself_fall = false;
        if self.is_ready() && self.habits.jumps_over_gaps {
            lets_itself_fall = self.wants_to_leave_the_platform(stage) || self.sees_a_step_below(stage);
            if !lets_itself_fall {
                self.jump_over_the_gap(stage);
                self.climb_if_possible(stage);
            }
        }
        if !self.is_ready() {
            return;
        }
        if self.leaves_a_lonely_tile(stage) {
            self.halt();
            return;
        }
        if self.habits.chance_to_drop_from_an_edge.is_some() {
            // The game asks the question a second time, even when the answer is known.
            lets_itself_fall |= self.wants_to_leave_the_platform(stage);
            if lets_itself_fall {
                self.halt();
                return;
            }
        }
        self.body.position = self.body.previous_position;
        self.turn_back();
    }

    pub(super) fn climb_if_possible(&mut self, stage: &mut Stage) {
        if self.habits.highest_climb == 0 || !self.wants_to_climb(stage) {
            return;
        }
        let spot = self.spot(stage);
        let (direction, climb) = if self.body.velocity.x < 0.0 {
            (Direction::Left, spot.climb_on_the_left)
        } else if self.body.velocity.x > 0.0 {
            (Direction::Right, spot.climb_on_the_right)
        } else {
            return;
        };
        let Some(height) = climb.filter(|&height| height <= self.habits.highest_climb) else { return };
        let drift = if spot.is_on_a_platform { DRIFT_FROM_THE_FOOT_OF_A_WALL } else { DRIFT_FROM_THE_AIR };
        let jump = Velocity { x: direction.sign() * drift, y: -JUMPS_ON_A_STEP[height as usize - 1] };
        self.prepare_a_jump(jump, if height > 1 { THINKING } else { 0.0 });
        if !spot.is_on_a_platform {
            self.body.position.x = self.body.previous_position.x;
        }
        self.body.ends_its_travel = true;
    }

    pub(super) fn jump_up_if_wanted(&mut self, stage: &mut Stage) {
        let Some(chance) = self.habits.chance_to_jump_up else { return };
        let is_tempted = if self.is_near_igor {
            stage.igor.body.position.cell().row < self.body.position.cell().row
                && stage.dice.roll(1000) < chance * EAGERNESS_NEAR_IGOR
        } else {
            stage.dice.roll(1000) < chance
        };
        if is_tempted && self.is_ready() && self.spot(stage).allows_jump_up {
            self.prepare_a_jump(Velocity { x: 0.0, y: -JUMP_UP }, THINKING);
            self.body.ends_its_travel = true;
        }
    }

    pub(super) fn jump_down_if_wanted(&mut self, stage: &mut Stage) {
        let Some(chance) = self.habits.chance_to_jump_down else { return };
        let is_tempted = if self.is_near_igor {
            stage.igor.body.position.cell().row > self.body.position.cell().row
                && stage.dice.roll(1000) < chance * EAGERNESS_NEAR_IGOR
        } else {
            stage.dice.roll(1000) < chance
        };
        if is_tempted && self.is_ready() && self.spot(stage).allows_jump_down {
            self.prepare_a_jump(Velocity { x: 0.0, y: -JUMP_DOWN }, THINKING);
            self.body.ignores_next_platform = true;
            self.body.ends_its_travel = true;
        }
    }

    fn jump_over_the_gap(&mut self, stage: &Stage) {
        let spot = self.spot(stage);
        let middle = self.body.position.cell().standing_position();
        let speed = self.body.velocity.x;
        let (direction, takeoff) = if speed < 0.0 && spot.allows_jump_left {
            (Direction::Left, middle.x + HALF_CELL - 1.0)
        } else if speed > 0.0 && spot.allows_jump_right {
            (Direction::Right, middle.x - HALF_CELL - 1.0)
        } else {
            return;
        };
        let velocity = Velocity { x: direction.sign() * JUMP_OVER_A_GAP.x, y: JUMP_OVER_A_GAP.y };
        self.prepare_a_jump(velocity, 0.0);
        self.body.position = Position { x: takeoff, y: middle.y };
    }

    fn prepare_a_jump(&mut self, velocity: Velocity, delay: f64) {
        self.halt();
        self.plan = Some(Plan::Move { velocity, delay });
        if delay > 0.0 {
            self.look.change_to(Gesture::Thinking);
        }
    }

    fn wants_to_leave_the_platform(&self, stage: &mut Stage) -> bool {
        let Some(chance) = self.habits.chance_to_drop_from_an_edge else { return false };
        let fall_height = self.spot(stage).fall_height;
        let is_tempted = if self.is_near_igor {
            let rows_to_igor = stage.igor.body.position.cell().row - self.body.position.cell().row;
            rows_to_igor > 0
                && fall_height.is_some_and(|height| height > 0 && height <= rows_to_igor + DEEPEST_OVERSHOOT)
        } else {
            stage.dice.roll(1000) < chance
        };
        is_tempted && fall_height.is_some()
    }

    fn wants_to_climb(&self, stage: &mut Stage) -> bool {
        if !self.is_ready() {
            return false;
        }
        let spot = self.spot(stage);
        let is_on_stairs = spot.is_on_a_lonely_tile
            && (spot.climb_on_the_left.is_some() || spot.climb_on_the_right.is_some());
        if is_on_stairs {
            return true;
        }
        if !self.is_near_igor {
            return stage.dice.roll(1000) < self.habits.chance_to_climb;
        }
        self.gets_closer_to_igor_by_climbing(stage)
            && stage.dice.roll(1000) < self.habits.chance_to_climb * EAGERNESS_NEAR_IGOR
    }

    fn gets_closer_to_igor_by_climbing(&self, stage: &Stage) -> bool {
        let (igor, own) = (stage.igor.body.position.cell(), self.body.position.cell());
        let is_on_another_floor = (igor.row - own.row).abs() >= ROWS_WORTH_CLIMBING;
        let walks_towards_igor = igor.column < own.column && self.body.velocity.x < 0.0
            || igor.column > own.column && self.body.velocity.x > 0.0;
        is_on_another_floor || walks_towards_igor
    }

    fn sees_a_step_below(&self, stage: &Stage) -> bool {
        let below = stage.level.spot(self.body.position.cell().below());
        self.habits.highest_climb > 0
            && self.habits.chance_to_drop_from_an_edge.is_some()
            && (below.climb_on_the_left.is_some() || below.climb_on_the_right.is_some())
    }

    fn leaves_a_lonely_tile(&self, stage: &Stage) -> bool {
        stage.level.spot(self.body.previous_position.cell()).is_on_a_lonely_tile
            && self.spot(stage).fall_height.is_some()
    }

    fn spot(&self, stage: &Stage) -> Spot {
        stage.level.spot(self.body.position.cell())
    }
}
