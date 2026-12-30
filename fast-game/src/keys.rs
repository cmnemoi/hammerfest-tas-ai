use std::{fmt, str::FromStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

impl Direction {
    pub fn sign(self) -> f64 {
        match self {
            Direction::Left => -1.0,
            Direction::Right => 1.0,
        }
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// The keys held during one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub direction: Option<Direction>,
    pub jump: bool,
    pub bomb: bool,
    pub down: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownKey(pub char);

impl fmt::Display for UnknownKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "unknown key {}: use L, R, U, D, S, or - for no key", self.0)
    }
}

impl std::error::Error for UnknownKey {}

impl fmt::Display for Keys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::new();
        match self.direction {
            Some(Direction::Left) => text.push('L'),
            Some(Direction::Right) => text.push('R'),
            None => {}
        }
        for (is_held, symbol) in [(self.jump, 'U'), (self.down, 'D'), (self.bomb, 'S')] {
            if is_held {
                text.push(symbol);
            }
        }
        formatter.write_str(if text.is_empty() { "-" } else { &text })
    }
}

impl FromStr for Keys {
    type Err = UnknownKey;

    fn from_str(text: &str) -> Result<Keys, UnknownKey> {
        let mut keys = Keys::default();
        for symbol in text.chars() {
            match symbol {
                'L' => keys.direction = Some(Direction::Left),
                'R' => keys.direction = Some(Direction::Right),
                'U' => keys.jump = true,
                'S' => keys.bomb = true,
                'D' => keys.down = true,
                '-' => {}
                unknown => return Err(UnknownKey(unknown)),
            }
        }
        Ok(keys)
    }
}
