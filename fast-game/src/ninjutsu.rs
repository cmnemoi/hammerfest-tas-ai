//! With the option « Ninjutsu », a skull marks one enemy, and hearts mark some of the others.
//!
//! Once the one with the skull is killed, all the others vanish. Igor dies if he kills one with a heart.

use crate::dice::Dice;
use crate::enemy::Enemy;
use crate::stage::Stage;

const FIRST_LEVEL_WITH_MORE_HEARTS: u32 = 20;
const LEVELS_PER_EXTRA_HEART: u32 = 10;
const FEWEST_HEARTS_IN_A_HARD_LEVEL: usize = 2;
const EXTRA_HEARTS_OF_NIGHTMARE: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Skull,
    Heart,
}

#[derive(Clone, Copy, Debug)]
pub struct Ninjutsu {
    level_of_the_main_dimension: u32,
    has_marked_the_enemies: bool,
}

impl Ninjutsu {
    pub fn in_level(level_of_the_main_dimension: u32) -> Ninjutsu {
        Ninjutsu { level_of_the_main_dimension, has_marked_the_enemies: false }
    }

    fn most_hearts(self, is_a_nightmare: bool) -> usize {
        let level = self.level_of_the_main_dimension;
        if !is_a_nightmare && level < FIRST_LEVEL_WITH_MORE_HEARTS {
            return 1;
        }
        let extra_hearts = level.saturating_sub(FIRST_LEVEL_WITH_MORE_HEARTS) / LEVELS_PER_EXTRA_HEART;
        FEWEST_HEARTS_IN_A_HARD_LEVEL.max(extra_hearts as usize)
            + if is_a_nightmare { EXTRA_HEARTS_OF_NIGHTMARE } else { 0 }
    }
}

/// As soon as there are enemies. Spears and saws get no mark, but the game does not wait for others after them.
pub fn mark_the_enemies(stage: &mut Stage) {
    let Some(ninjutsu) = stage.ninjutsu.filter(|ninjutsu| !ninjutsu.has_marked_the_enemies) else { return };
    let mut alive: Vec<&mut Enemy> = stage.enemies.iter_mut().filter(|enemy| !enemy.is_gone).collect();
    if alive.is_empty() && stage.level.spears().is_empty() && stage.saws.is_empty() {
        return;
    }
    stage.ninjutsu = Some(Ninjutsu { has_marked_the_enemies: true, ..ninjutsu });
    if alive.len() <= 1 {
        return;
    }
    let chosen = stage.dice.roll(alive.len() as i32) as usize;
    alive[chosen].mark = Some(Mark::Skull);
    let mut hearts_left = ninjutsu.most_hearts(stage.options.nightmare).min(alive.len() - 1);
    while hearts_left > 0 {
        let spared = choose_another_than(chosen, alive.len(), &mut stage.dice);
        if alive[spared].mark.is_none() {
            alive[spared].mark = Some(Mark::Heart);
            hearts_left -= 1;
        }
    }
}

fn choose_another_than(chosen: usize, enemies: usize, dice: &mut Dice) -> usize {
    loop {
        let place = dice.roll(enemies as i32) as usize;
        if place != chosen {
            return place;
        }
    }
}

/// Called after each move: what follows in the same frame depends on who is still there.
pub fn react_to_the_dead(stage: &mut Stage) {
    if stage.ninjutsu.is_none() {
        return;
    }
    while let Some(dead) =
        stage.enemies.iter().position(|enemy| enemy.mark.is_some() && (enemy.is_dying() || enemy.is_gone))
    {
        match stage.enemies[dead].mark.take() {
            Some(Mark::Skull) => vanish_all_but(dead, stage),
            Some(Mark::Heart) => stage.igor.die_in_spite_of_his_shield(),
            None => {}
        }
    }
}

fn vanish_all_but(dead: usize, stage: &mut Stage) {
    for (place, enemy) in stage.enemies.iter_mut().enumerate() {
        enemy.mark = None;
        enemy.is_gone |= place != dead;
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Game;
    use crate::keys::Keys;
    use crate::level::Level;
    use std::path::Path;

    const LEVEL_89: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level089.lvl";

    fn enemies_to_kill_with(options: &str) -> usize {
        let level = Level::load(Path::new(LEVEL_89)).unwrap();
        let entrance = format!(
            "level 89 options {options} igor 70.0 -201.0 speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 1 rolls 0 shake 0 0 0"
        );
        let mut game = Game::start(&level, entrance.parse().unwrap());
        game.play(Keys::default());
        game.enemies_to_kill().count()
    }

    #[test]
    fn a_ninja_only_has_to_kill_the_enemy_with_the_skull() {
        assert_eq!(enemies_to_kill_with("nightmare,boost,ninja"), 1);
        assert_eq!(enemies_to_kill_with("nightmare,boost"), 6);
    }
}
