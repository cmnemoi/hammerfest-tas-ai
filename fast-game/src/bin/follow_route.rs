//! Tells what happens along a route.
//!
//! Usage: `follow_route LEVEL_FILE`, with the entrance then the keys in the standard input.
//!
//! It writes one line per frame, `igor 75.5 139.0 classic bombs 1 frozen 0 enemies 4`, where the
//! enemies are all those still on the screen, then the outcome: playing, left, died or unknown.

use std::error::Error;
use std::io::read_to_string;
use std::path::Path;

use fast_game::{BombKind, Condition, Game, Level, Outcome, read_holds};

fn main() -> Result<(), Box<dyn Error>> {
    let level_file = std::env::args().nth(1).ok_or("usage: follow_route LEVEL_FILE")?;
    let level = Level::load(Path::new(&level_file))?;
    let input = read_to_string(std::io::stdin())?;
    let (entrance, holds) = input.split_once('\n').ok_or("give the entrance, then the keys")?;
    let mut game = Game::start(&level, entrance.parse()?);
    for keys in read_holds(holds)? {
        game.play(keys);
        println!("{}", describe(&game));
        if game.outcome() != Outcome::Playing {
            break;
        }
    }
    println!("{}", name_of_outcome(game.outcome()));
    Ok(())
}

fn describe(game: &Game) -> String {
    let igor = game.igor_position();
    let on_the_screen = || game.enemies().iter().filter(|enemy| enemy.position().is_some());
    let frozen = on_the_screen().filter(|enemy| matches!(enemy.condition(), Condition::Frozen { .. }));
    format!(
        "igor {} {} {} bombs {} frozen {} enemies {}",
        igor.x,
        igor.y,
        name_of_bombs(game.igor_bombs()),
        game.bombs().len(),
        frozen.count(),
        on_the_screen().count(),
    )
}

fn name_of_bombs(bombs: BombKind) -> &'static str {
    match bombs {
        BombKind::Classic => "classic",
        BombKind::Black => "black",
        BombKind::Red => "red",
        BombKind::Blue => "blue",
        BombKind::Green => "green",
    }
}

fn name_of_outcome(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Playing => "playing",
        Outcome::Left => "left",
        Outcome::Died => "died",
        Outcome::LeftEmptyHanded => "left without the letter",
        Outcome::Unknown => "unknown",
    }
}
