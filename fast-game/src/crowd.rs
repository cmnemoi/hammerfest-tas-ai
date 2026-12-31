//! Enemies, spears and saws, who appear and act in the order of the file of the level.

use crate::dice::Dice;
use crate::enemy::Enemy;
use crate::level::{EnemyKind, Level};
use crate::saw::{self, Saw};
use crate::stage::Stage;

#[derive(Debug, Default)]
pub struct Crowd {
    pub enemies: Vec<Enemy>,
    pub saws: Vec<Saw>,
}

pub fn appear(level: &Level, anger: u32, dice: &mut Dice) -> Crowd {
    let mut crowd = Crowd::default();
    for &spawn in level.enemies() {
        match spawn.kind {
            EnemyKind::Spear => {}
            EnemyKind::Saw => crowd.saws.extend(Saw::appear(spawn.cell, level, dice)),
            _ => crowd.enemies.push(Enemy::appear(crowd.enemies.len(), spawn, anger, dice)),
        }
    }
    crowd
}

pub fn update_all(stage: &mut Stage) {
    for enemy in &mut stage.enemies {
        enemy.start_a_frame();
    }
    let have_spears_looked_for_igor = std::mem::replace(&mut stage.have_spears_looked_for_igor, true);
    let (mut enemies, mut saws) = (0.., 0..stage.saws.len());
    for spawn in stage.level.enemies() {
        match spawn.kind {
            EnemyKind::Spear if have_spears_looked_for_igor => {}
            EnemyKind::Spear => {
                stage.choose_igor();
            }
            EnemyKind::Saw => saws.by_ref().take(1).for_each(|index| saw::update(index, stage)),
            _ => enemies.by_ref().take(1).for_each(|index| update_enemy(index, stage)),
        }
    }
}

fn update_enemy(index: usize, stage: &mut Stage) {
    let mut enemy = stage.enemies[index];
    if !enemy.is_gone {
        enemy.update(stage);
        stage.enemies[index] = enemy;
    }
}
