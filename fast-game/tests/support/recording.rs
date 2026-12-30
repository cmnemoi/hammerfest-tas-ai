//! Recordings hold one line per frame of the real game: the keys, then who is where.

use fast_game::{Game, Keys, Position};
use std::str::SplitWhitespace;

pub struct Recording {
    pub keys: Vec<Keys>,
    pub moments: Vec<Moment>,
}

/// What can be seen on the screen during one frame.
#[derive(Debug)]
pub struct Moment {
    pub igor: Position,
}

impl Recording {
    pub fn load(name: &str) -> Recording {
        let path = format!("tests/recordings/{name}.txt");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let (keys, moments) = text.lines().map(read_line).unzip();
        Recording { keys, moments }
    }
}

fn read_line(line: &str) -> (Keys, Moment) {
    let mut words = line.split_whitespace();
    let keys = words.next().unwrap().parse().unwrap();
    assert_eq!(words.next(), Some("igor"));
    (keys, Moment { igor: read_position(&mut words) })
}

fn read_position(words: &mut SplitWhitespace) -> Position {
    let mut coordinate = || words.next().unwrap().parse().unwrap();
    Position { x: coordinate(), y: coordinate() }
}

impl Moment {
    pub fn of(game: &Game) -> Moment {
        Moment { igor: game.igor_position() }
    }
}
