//! Recordings of the real game: how the level begins, then one line per frame with the keys, the
//! state of the dice, and who is where.

use fast_game::{Direction, Entrance, Keys, Outcome, Position, Shaking, Velocity};
use std::str::{FromStr, SplitWhitespace};

pub struct Recording {
    pub level: u32,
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
    pub bombs: Vec<Sighting>,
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
        let (level, entrance) = read_entrance(lines.next().expect("an empty recording"));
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
                "bomb" => frame.bombs.push(read_sighting(&mut words)),
                unknown => panic!("unknown word in the recording: {unknown}"),
            }
        }
        if self.outcome == Outcome::Playing {
            self.frames.push(frame);
        }
    }
}

fn read_entrance(line: &str) -> (u32, Entrance) {
    let numbers_after = |label: &str, count: usize| -> Vec<f64> {
        let mut words = line.split_whitespace();
        assert!(words.any(|word| word == label), "no {label} in {line}");
        (0..count).map(|_| read(&mut words)).collect()
    };
    let number_after = |label: &str| numbers_after(label, 1)[0];
    let [x, y] = numbers_after("igor", 2)[..] else { unreachable!() };
    let [speed_x, speed_y] = numbers_after("speed", 2)[..] else { unreachable!() };
    let [left, power, total] = numbers_after("shake", 3)[..] else { unreachable!() };
    let entrance = Entrance {
        position: Position { x, y },
        velocity: Velocity { x: speed_x, y: speed_y },
        falling_from: (!line.contains("falling_from -")).then(|| number_after("falling_from")),
        shield_left: number_after("shield"),
        cycles_per_frame: number_after("cycles"),
        cycles_per_frame_before_transition: number_after("friction"),
        facing: if number_after("facing") < 0.0 { Direction::Left } else { Direction::Right },
        dice: number_after("dice") as u32,
        rolls_for_the_items: number_after("rolls") as usize,
        shaking: Shaking { left, power, total },
    };
    (number_after("level") as u32, entrance)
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
