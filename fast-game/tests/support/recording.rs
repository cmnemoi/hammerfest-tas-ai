//! Recordings hold one line per frame of the real game: the keys, then who is where.

use fast_game::{Keys, Outcome, Position};
use std::str::SplitWhitespace;

pub struct Recording {
    pub keys: Vec<Keys>,
    pub igor_positions: Vec<Position>,
    pub outcome: Outcome,
}

impl Recording {
    pub fn load(name: &str) -> Recording {
        let path = format!("tests/recordings/{name}.txt");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let mut recording =
            Recording { keys: Vec::new(), igor_positions: Vec::new(), outcome: Outcome::Playing };
        for line in text.lines() {
            recording.read_frame(line.split_whitespace());
        }
        recording
    }

    fn read_frame(&mut self, mut words: SplitWhitespace) {
        self.keys.push(words.next().unwrap().parse().unwrap());
        match words.next().unwrap() {
            "igor" => self.igor_positions.push(read_position(&mut words)),
            "died" => self.outcome = Outcome::Died,
            "left" => self.outcome = Outcome::Left,
            unknown => panic!("unknown word in the recording: {unknown}"),
        }
    }
}

fn read_position(words: &mut SplitWhitespace) -> Position {
    let mut coordinate = || words.next().unwrap().parse().unwrap();
    Position { x: coordinate(), y: coordinate() }
}
