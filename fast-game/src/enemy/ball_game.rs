//! Strawberries throw a ball to each other: there is only one for all of them.

use super::{Condition, Enemy, Gesture, Plan};
use crate::shot::{self, LONGEST_FLIGHT_OF_A_BALL};
use crate::stage::Stage;

const CYCLES_WITH_THE_BALL: f64 = 48.0;
const SHORTEST_THROW: f64 = 5.0;
const CYCLES_OF_THOUGHT_AFTER_THE_FLIGHT: f64 = 5.0;

#[derive(Clone, Copy, Debug)]
pub struct Player {
    has_the_ball: bool,
    cycles_before_throwing: f64,
    target: Option<Target>,
}

/// Who the ball is thrown to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Player(usize),
    /// Only when there is nobody else to play with.
    Igor,
}

impl Player {
    pub const WITHOUT_THE_BALL: Player =
        Player { has_the_ball: false, cycles_before_throwing: CYCLES_WITH_THE_BALL, target: None };

    fn take_the_ball(&mut self) {
        *self = Player { has_the_ball: true, ..Player::WITHOUT_THE_BALL };
    }

    fn can_throw(self) -> bool {
        self.has_the_ball && self.cycles_before_throwing <= 0.0
    }
}

pub fn begin(enemies: &mut [Enemy]) {
    if let Some(first) = enemies.iter_mut().find_map(|enemy| enemy.ball_player.as_mut()) {
        first.take_the_ball();
    }
}

/// Those who have just left still play until the end of the frame: the ball may go back to them.
fn players(stage: &Stage) -> Vec<usize> {
    (0..stage.enemies.len()).filter(|&number| stage.enemies[number].ball_player.is_some()).collect()
}

/// Called once everybody has moved.
pub fn forget_those_who_left(enemies: &mut [Enemy]) {
    for enemy in enemies.iter_mut().filter(|enemy| enemy.is_gone) {
        enemy.ball_player = None;
    }
}

/// The ball has not found its catcher.
pub fn give_the_ball_to_anyone(stage: &mut Stage) {
    let players = players(stage);
    let chosen = stage.dice.roll(players.len() as i32) as usize;
    if let Some(&number) = players.get(chosen) {
        give_the_ball_to(number, stage);
    }
}

/// The game removes them one after the other, and those already removed can still be given the ball.
pub fn pass_the_ball_around_while_igor_leaves(stage: &mut Stage) {
    for number in players(stage) {
        let leaving = stage.enemies[number];
        leaving.leave_the_ball_to_another(stage);
    }
}

fn give_the_ball_to(number: usize, stage: &mut Stage) {
    if let Some(player) = &mut stage.enemies[number].ball_player {
        player.take_the_ball();
    }
}

impl Enemy {
    pub fn has_the_ball(&self) -> bool {
        self.ball_player.is_some_and(|player| player.has_the_ball)
    }

    pub fn finds_a_target(&mut self, stage: &mut Stage) -> bool {
        let target = self.choose_a_target(stage);
        if let Some(player) = &mut self.ball_player {
            player.target = target;
        }
        target.is_some()
    }

    fn choose_a_target(&self, stage: &mut Stage) -> Option<Target> {
        if !self.ball_player.is_some_and(Player::can_throw) {
            return None;
        }
        let mut candidates = players(stage);
        let is_alone = candidates.len() == 1;
        while !candidates.is_empty() {
            let chosen = candidates.remove(stage.dice.roll(candidates.len() as i32) as usize);
            if chosen != self.number && stage.enemies[chosen].is_ready() {
                return Some(Target::Player(chosen));
            }
        }
        is_alone.then(|| {
            stage.choose_igor();
            Target::Igor
        })
    }

    pub fn throw_the_ball(&mut self, stage: &mut Stage) {
        let Some(player) = &mut self.ball_player else { return };
        let Some(target) = player.target.take() else { return };
        player.has_the_ball = false;
        if let Target::Player(number) = target {
            stage.enemies[number].wait_for_the_ball();
            stage.breaks_an_unknown_rule |= stage.level.fixes().strawberries_that_miss
                && self.is_close_enough_to_miss(&stage.enemies[number]);
        }
        shot::throw_the_ball(self.body.position, target, stage);
    }

    /// The ball goes past somebody that close.
    fn is_close_enough_to_miss(&self, other: &Enemy) -> bool {
        let (own, other) = (self.body.position, other.body.position);
        (own.y - other.y).abs() < f64::EPSILON && (own.x - other.x).abs() < SHORTEST_THROW
    }

    fn wait_for_the_ball(&mut self) {
        self.plan =
            Some(Plan::WalkAgain { delay: LONGEST_FLIGHT_OF_A_BALL + CYCLES_OF_THOUGHT_AFTER_THE_FLIGHT });
        self.halt();
        self.look.change_to(Gesture::Thinking);
    }

    /// Whether the ball stops there.
    pub fn catch_the_ball(&mut self) -> bool {
        let Some(player) = &mut self.ball_player else { return false };
        if self.condition != Condition::Healthy {
            return false;
        }
        player.take_the_ball();
        self.plan = None;
        self.walk();
        true
    }

    pub fn get_ready_to_throw(&mut self, cycles: f64, stage: &Stage) {
        let Some(player) = &mut self.ball_player else { return };
        player.cycles_before_throwing = (player.cycles_before_throwing - cycles).max(0.0);
        let mut others = stage.enemies.iter().filter(|enemy| enemy.number != self.number);
        let somebody_has_the_ball =
            shot::is_a_ball_in_the_air(stage) || player.has_the_ball || others.any(Enemy::has_the_ball);
        if !somebody_has_the_ball {
            player.take_the_ball();
        }
    }

    pub fn leave_the_ball_to_another(&self, stage: &mut Stage) {
        if !self.has_the_ball() {
            return;
        }
        let players = players(stage);
        if players.len() <= 1 {
            return;
        }
        loop {
            let chosen = players[stage.dice.roll(players.len() as i32) as usize];
            if chosen != self.number {
                return give_the_ball_to(chosen, stage);
            }
        }
    }
}
