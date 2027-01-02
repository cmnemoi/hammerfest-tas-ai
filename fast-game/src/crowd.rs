//! Enemies, spears and saws, who appear and act in the order of the file of the level.

use crate::dice::Dice;
use crate::enemy::{Enemy, ball_game, crawler};
use crate::level::{EnemyKind, EnemySpawn, Level};
use crate::saw::{self, Saw};
use crate::stage::Stage;

#[derive(Debug, Default)]
pub struct Crowd {
    pub enemies: Vec<Enemy>,
    pub saws: Vec<Saw>,
    pub spears_that_have_not_looked_for_igor: Vec<LoneLook>,
}

/// A spear looks for Igor once, at its first frame.
#[derive(Clone, Copy, Debug)]
pub struct LoneLook {
    enemies_before_it: usize,
}

pub fn appear(level: &Level, anger: u32, dice: &mut Dice) -> Crowd {
    let mut crowd = Crowd::default();
    for &spawn in level.enemies() {
        let enemies_before_it = crowd.enemies.len();
        match spawn.kind {
            EnemyKind::Spear => {
                crowd.spears_that_have_not_looked_for_igor.push(LoneLook { enemies_before_it });
            }
            EnemyKind::Saw => {
                let number = crowd.saws.len();
                crowd.saws.extend(Saw::appear(spawn.cell, number, enemies_before_it, level, dice));
            }
            EnemyKind::Crawler => {
                crowd.enemies.extend(crawler::appear(enemies_before_it, spawn, anger, level, dice));
            }
            _ => crowd.enemies.push(Enemy::appear(enemies_before_it, spawn, anger, dice)),
        }
    }
    ball_game::begin(&mut crowd.enemies);
    crowd
}

/// More enemies come while Igor is playing.
pub fn ambush(spawns: &[EnemySpawn], stage: &mut Stage) {
    let anger = stage.options.anger_of_the_enemies_at_first();
    for &spawn in spawns {
        let birth = stage.next_birth();
        stage.enemies.push(Enemy::ambushing(stage.enemies.len(), spawn, anger, birth, &mut stage.dice));
    }
}

pub fn start_a_frame(stage: &mut Stage) {
    stage.enemies.iter_mut().for_each(Enemy::start_a_frame);
}

pub fn end_a_frame(stage: &mut Stage) {
    stage.enemies.iter_mut().for_each(Enemy::end_a_frame);
}

/// Makes the spears and the saws act that come just after that many enemies.
pub fn update_those_after(enemies: usize, stage: &mut Stage) {
    let is_next = |look: &LoneLook| look.enemies_before_it == enemies;
    let spears = stage.spears_that_have_not_looked_for_igor.iter().filter(|look| is_next(look)).count();
    for _ in 0..spears {
        stage.choose_igor();
    }
    stage.spears_that_have_not_looked_for_igor.retain(|look| !is_next(look));
    saw::update_those_after(enemies, stage);
}
