//! The game loses patience with a slow Igor.

use crate::ball_of_fire::BallOfFire;
use crate::options::{HURRY_UPS, Options};
use crate::stage::Stage;

#[derive(Clone, Copy, Debug)]
pub struct HurryUps {
    so_far: usize,
    cycles_before_the_next_one: f64,
}

impl HurryUps {
    pub fn starting(options: Options, lives: u32) -> HurryUps {
        HurryUps { so_far: 0, cycles_before_the_next_one: options.cycles_before_the_hurry_up(lives, 0) }
    }

    pub fn come_closer(&mut self, cycles: f64) {
        self.cycles_before_the_next_one -= cycles;
    }
}

/// The script of a level may not wait.
fn has_to_come_at_once(stage: &Stage) -> bool {
    let cycles_before = stage.level.cycles_before_the_ball_of_fire();
    cycles_before.is_some_and(|cycles| stage.scripted_objects.age_of_the_level() >= cycles)
}

pub fn update(stage: &mut Stage) {
    while stage.ball_of_fire.is_none() && has_to_come_at_once(stage) {
        lose_patience(stage);
    }
    let hurry_ups = &mut stage.hurry_ups;
    hurry_ups.cycles_before_the_next_one -= stage.clock.cycles_per_frame();
    if hurry_ups.cycles_before_the_next_one > 0.0 {
        return;
    }
    lose_patience(stage);
}

fn lose_patience(stage: &mut Stage) {
    stage.hurry_ups.so_far += 1;
    let so_far = stage.hurry_ups.so_far;
    stage.hurry_ups.cycles_before_the_next_one = if so_far < HURRY_UPS {
        stage.options.cycles_before_the_hurry_up(stage.lives, so_far)
    } else {
        let birth = stage.next_birth();
        stage.ball_of_fire = Some(BallOfFire::rising(birth));
        f64::INFINITY
    };
    for enemy in stage.enemies.iter_mut().filter(|enemy| !enemy.is_gone) {
        enemy.hurry_up();
    }
}
