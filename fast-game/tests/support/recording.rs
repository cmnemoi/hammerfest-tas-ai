//! Recordings of the real game: how the level begins, then one line per frame with the keys, the
//! state of the dice, and who is where.

use fast_game::{Entrance, Keys, Letters, Outcome, Position};
use std::str::{FromStr, SplitWhitespace};

pub struct Recording {
    pub level: String,
    pub entrance: Entrance,
    pub keys: Vec<Keys>,
    pub frames: Vec<Frame>,
    pub outcome: Outcome,
}

/// What can be seen in the game at one frame.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub dice: u32,
    pub igor: Option<Position>,
    pub enemies: Vec<Sighting>,
    /// At most one.
    pub boss: Vec<Sighting>,
    pub bombs: Vec<Sighting>,
    pub letters: Letters,
}

/// Someone, with a place unless it has left the screen, and a state like `frozen`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sighting {
    pub position: Option<Position>,
    pub state: String,
}

impl Recording {
    pub fn load(name: &str) -> Recording {
        let path = format!("tests/recordings/{name}.txt");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let mut lines = text.lines();
        let first_line = lines.next().expect("an empty recording");
        let level: String = read(&mut first_line.trim_start_matches("level").split_whitespace());
        let entrance = first_line.parse().unwrap_or_else(|error| panic!("{path}: {error}"));
        let mut recording =
            Recording { level, entrance, keys: Vec::new(), frames: Vec::new(), outcome: Outcome::Playing };
        for line in lines {
            recording.read_frame(line.split_whitespace());
        }
        recording
    }

    fn read_frame(&mut self, mut words: SplitWhitespace) {
        self.keys.push(read(&mut words));
        let mut frame = Frame::default();
        while let Some(subject) = words.next() {
            match subject {
                "died" => self.outcome = Outcome::Died,
                "left" => self.outcome = Outcome::Left,
                "dice" => frame.dice = read(&mut words),
                "igor" => frame.igor = Some(read_position(&mut words)),
                "enemy" => frame.enemies.push(read_sighting(&mut words)),
                "boss" => frame.boss.push(read_sighting(&mut words)),
                "bomb" => frame.bombs.push(read_sighting(&mut words)),
                "collected" => frame.letters = read(&mut words),
                unknown => panic!("unknown word in the recording: {unknown}"),
            }
        }
        if self.outcome == Outcome::Playing {
            self.frames.push(frame);
        }
    }
}

fn read_sighting(words: &mut SplitWhitespace) -> Sighting {
    let mut rest = words.clone();
    if rest.next() == Some("gone") {
        *words = rest;
        return Sighting { position: None, state: "gone".to_owned() };
    }
    Sighting { position: Some(read_position(words)), state: read(words) }
}

fn read_position(words: &mut SplitWhitespace) -> Position {
    Position { x: read(words), y: read(words) }
}

fn read<T: FromStr<Err: std::fmt::Debug>>(words: &mut SplitWhitespace) -> T {
    words.next().expect("a truncated recording").parse().expect("an unreadable word")
}
