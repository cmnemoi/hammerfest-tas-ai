//! Pineapples leap, and their landing knocks Igor and repels whatever is near.

use super::{Enemy, Gesture, Plan};
use crate::geometry::Velocity;
use crate::stage::Stage;

const CHANCE_TO_LEAP: i32 = 6;
const CHANCE_TO_LEAP_NEAR_IGOR: i32 = 12;
const PREPARATION: f64 = 28.8;
const LEAP: f64 = 10.0;
const RADIUS: f64 = 100.0;
const RADIUS_WITH_UNSTABLE_EXPLOSIVES: f64 = 200.0;
const POWER: f64 = 30.0;
const POWER_ON_IGOR: f64 = 60.0;
const EXTRA_LIFT: f64 = 8.0;
const KNOCK_ON_THE_GROUND: f64 = 80.0;
const KNOCK_NEARBY: f64 = 48.0;
const SHAKING_OF_THE_STOMP: (f64, f64) = (16.0, 5.0);
const SHAKING_OF_A_LANDING: (f64, f64) = (6.4, 2.0);
const SHAKING_OF_A_BUMP: (f64, f64) = (5.0, 3.0);
/// Whoever is stunned or killed weighs more.
const HEAVINESS: f64 = 1.5;

impl Enemy {
    pub(super) fn leap_if_wanted(&mut self, stage: &mut Stage) {
        if !self.habits.stomps || !self.is_ready() {
            return;
        }
        let chance = if self.is_near_igor { CHANCE_TO_LEAP_NEAR_IGOR } else { CHANCE_TO_LEAP };
        if stage.dice.roll(1000) <= chance && !stage.igor.is_knocked() {
            self.halt();
            self.look.change_to(Gesture::Thinking);
            self.plan = Some(Plan::Move { velocity: Velocity { x: 0.0, y: -LEAP }, delay: PREPARATION });
            self.is_about_to_stomp = true;
        }
    }

    pub(super) fn weigh_more(&mut self) {
        if self.habits.stomps {
            self.body.fall_factor *= HEAVINESS;
            self.is_about_to_stomp = false;
        }
    }

    pub(super) fn shake_the_ground(&mut self, stage: &mut Stage) {
        if !self.habits.stomps {
            return;
        }
        if self.is_about_to_stomp && self.is_healthy() {
            self.stomp(stage);
            self.look.change_to(Gesture::Shooting);
            self.halt();
        } else {
            let (cycles, power) = SHAKING_OF_A_LANDING;
            stage.shaking.start(cycles, power);
        }
    }

    pub(super) fn shake_the_wall(&self, stage: &mut Stage) {
        if self.habits.stomps && !self.is_healthy() {
            let (cycles, power) = SHAKING_OF_A_BUMP;
            stage.shaking.start(cycles, power);
        }
    }

    fn stomp(&mut self, stage: &mut Stage) {
        let (cycles, power) = SHAKING_OF_THE_STOMP;
        stage.shaking.start(cycles, power);
        let origin = self.body.position;
        let radius = if stage.options.unstable_explosives { RADIUS_WITH_UNSTABLE_EXPLOSIVES } else { RADIUS };
        stage.igor.feel_the_ground_shake(KNOCK_ON_THE_GROUND);
        for bomb in stage.bombs.iter_mut().filter(|bomb| bomb.position().is_within(radius, origin)) {
            bomb.body.undergo_a_blast(origin, radius, POWER);
            bomb.body.velocity.y -= EXTRA_LIFT;
        }
        let igor = &mut stage.igor;
        if igor.body.position.is_within(radius, origin) {
            igor.body.undergo_a_blast(origin, radius, POWER_ON_IGOR);
            igor.body.velocity.y -= EXTRA_LIFT;
            igor.knock(KNOCK_NEARBY);
        }
        self.is_about_to_stomp = false;
    }
}
