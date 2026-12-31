//! The game loses patience with a slow Igor.

use crate::options::Options;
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

pub fn update(stage: &mut Stage) {
    let hurry_ups = &mut stage.hurry_ups;
    hurry_ups.cycles_before_the_next_one -= stage.clock.cycles_per_frame();
    if hurry_ups.cycles_before_the_next_one > 0.0 {
        return;
    }
    if hurry_ups.so_far > 0 {
        // Nobody has seen the ball of fire yet.
        stage.breaks_an_unknown_rule = true;
        return;
    }
    hurry_ups.so_far += 1;
    hurry_ups.cycles_before_the_next_one =
        stage.options.cycles_before_the_hurry_up(stage.lives, hurry_ups.so_far);
    for enemy in stage.enemies.iter_mut().filter(|enemy| !enemy.is_gone) {
        enemy.hurry_up();
    }
}
