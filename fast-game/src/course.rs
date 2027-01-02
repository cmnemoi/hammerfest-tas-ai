//! How crawlers and saws go round the platforms.

use crate::dice::Dice;
use crate::geometry::{Cell, Velocity};
use crate::keys::Direction;
use crate::level::Level;

#[derive(Clone, Copy, Debug)]
pub struct Course {
    pub way: Way,
    /// Where the platform is.
    pub support: Way,
}

/// One cell further, in one of the four directions.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub columns: i32,
    pub rows: i32,
}

const UP: Way = Way { columns: 0, rows: -1 };
const DOWN: Way = Way { columns: 0, rows: 1 };
const LEFT: Way = Way { columns: -1, rows: 0 };
const RIGHT: Way = Way { columns: 1, rows: 0 };

/// In the order in which the game considers them.
const POSSIBLE_STARTS: [Course; 8] = [
    Course { way: RIGHT, support: DOWN },
    Course { way: LEFT, support: DOWN },
    Course { way: RIGHT, support: UP },
    Course { way: LEFT, support: UP },
    Course { way: DOWN, support: RIGHT },
    Course { way: UP, support: RIGHT },
    Course { way: DOWN, support: LEFT },
    Course { way: UP, support: LEFT },
];

impl Way {
    pub fn from(self, cell: Cell) -> Cell {
        cell.shifted(self.columns, self.rows)
    }

    pub fn opposite(self) -> Way {
        Way { columns: -self.columns, rows: -self.rows }
    }

    pub fn at(self, speed: f64) -> Velocity {
        Velocity { x: f64::from(self.columns) * speed, y: f64::from(self.rows) * speed }
    }

    pub fn side(self) -> Option<Direction> {
        match self.columns {
            0 => None,
            columns if columns < 0 => Some(Direction::Left),
            _ => Some(Direction::Right),
        }
    }

    /// Of whoever has the feet there, in degrees.
    pub fn tilt(self) -> f64 {
        f64::from(self.rows).atan2(f64::from(self.columns)).to_degrees() - 90.0
    }
}

impl Course {
    /// Nothing when there is no platform to go round.
    pub fn start(cell: Cell, level: &Level, dice: &mut Dice) -> Option<Course> {
        let is_possible =
            |course: &Course| !level.is_solid(course.way.from(cell)) && course.is_supported_in(cell, level);
        let starts: Vec<Course> = POSSIBLE_STARTS.into_iter().filter(is_possible).collect();
        starts.get(dice.roll(starts.len() as i32) as usize).copied()
    }

    pub fn is_supported_in(self, cell: Cell, level: &Level) -> bool {
        level.is_solid(self.support.from(cell))
    }

    /// Nothing when it goes straight on. Nobody leaves by the top of the screen.
    pub fn turn_in(self, cell: Cell, level: &Level) -> Option<Course> {
        let looks_everywhere = level.fixes().crawlers_on_the_first_row;
        let is_closed =
            |way: Way| level.is_solid(way.from(cell)) || looks_everywhere && way.from(cell).row < 0;
        let mut turned = if cell.row > 0 || looks_everywhere {
            self.turn_at_a_corner(is_closed)
        } else {
            self.turn_without_looking_at_the_platform(is_closed)
        };
        for _ in 0..4 {
            let course = turned.unwrap_or(self);
            if !is_closed(course.way) || !is_closed(course.support) {
                break;
            }
            turned = Some(course.up_the_wall());
        }
        turned
    }

    fn turn_at_a_corner(self, is_closed: impl Fn(Way) -> bool) -> Option<Course> {
        if !is_closed(self.support) {
            Some(Course { way: self.support, support: self.way.opposite() })
        } else if is_closed(self.way) {
            Some(self.up_the_wall())
        } else {
            None
        }
    }

    /// Where the platform ends, they go straight on, in the air.
    fn turn_without_looking_at_the_platform(self, is_closed: impl Fn(Way) -> bool) -> Option<Course> {
        if self.way.rows < 0 {
            Some(self.up_the_wall())
        } else if self.way.columns != 0 && is_closed(self.way) {
            Some(Course { way: DOWN, support: self.way })
        } else {
            None
        }
    }

    fn up_the_wall(self) -> Course {
        Course { way: self.support.opposite(), support: self.way }
    }
}
