//! A bomb that touches no enemy only slows Igor down and changes the luck.

use std::path::Path;

use fast_game::{Condition, Entrance, Game, Level};

const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
/// Four enemies walk on the floor at the bottom, and Igor lands on the platform above it.
const RECORDING_OF_LEVEL_10: &str = include_str!("recordings/killing_three_enemies_with_ice.txt");
const UNTIL_IT_HAS_EXPLODED: usize = 60;

#[test]
fn a_bomb_far_from_the_enemies_is_for_nothing_once_it_has_exploded() {
    let level = Level::load(Path::new(LEVEL_10)).unwrap();
    let mut game = Game::start(&level, entrance());

    game.play("-".parse().unwrap());
    game.play("S".parse().unwrap());
    assert_eq!(game.bombs_for_nothing(), 0);

    (0..UNTIL_IT_HAS_EXPLODED).for_each(|_| game.play("-".parse().unwrap()));
    assert_eq!(game.bombs_for_nothing(), 1);
}

#[test]
fn a_bomb_that_freezes_an_enemy_is_not_for_nothing() {
    let level = Level::load(Path::new(LEVEL_10)).unwrap();
    let mut game = Game::start(&level, entrance());

    let mut before_the_ice = 0;
    for frame in RECORDING_OF_LEVEL_10.lines().skip(1) {
        game.play(frame.split(' ').next().unwrap().parse().unwrap());
        if has_ice(&game) {
            break;
        }
        before_the_ice = game.bombs_for_nothing();
    }

    assert!(has_ice(&game));
    assert_eq!(game.bombs_for_nothing(), before_the_ice);
}

fn has_ice(game: &Game) -> bool {
    game.enemies().iter().any(|enemy| matches!(enemy.condition(), Condition::Frozen { .. }))
}

fn entrance() -> Entrance {
    RECORDING_OF_LEVEL_10.lines().next().unwrap().parse().unwrap()
}
