pub const CELL_SIZE: f64 = 20.0;
pub const COLUMNS: usize = 20;
pub const ROWS: usize = 25;
const HALF_CELL: f64 = CELL_SIZE / 2.0;

/// A point of the screen. For a character it is the middle of its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

impl Position {
    pub fn cell(self) -> Cell {
        Cell { column: round_down(self.x / CELL_SIZE), row: round_down((self.y - HALF_CELL) / CELL_SIZE) }
    }

    pub fn cell_under_feet(self) -> Cell {
        self.lowered(HALF_CELL).cell()
    }

    pub fn shifted(self, distance: f64) -> Position {
        Position { x: self.x + distance, ..self }
    }

    pub fn lowered(self, height: f64) -> Position {
        Position { y: self.y + height, ..self }
    }

    /// Whether two boxes standing on these points touch each other.
    pub fn overlaps(self, own: Size, other: Position, others: Size) -> bool {
        (other.x - self.x).abs() < f64::midpoint(own.width, others.width)
            && self.y > other.y - others.height
            && other.y > self.y - own.height
    }

    pub fn distance_to(self, other: Position) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }

    /// Most things are far from each other, which is seen without the distance itself.
    pub fn is_within(self, reach: f64, other: Position) -> bool {
        let is_close_along_each_axis = (other.x - self.x).abs() <= reach && (other.y - self.y).abs() <= reach;
        is_close_along_each_axis && self.distance_to(other) <= reach
    }
}

/// Faster than `f64::floor`, which is a call to the C library on processors as old as the default target.
fn round_down(number: f64) -> i32 {
    let towards_zero = number as i32;
    towards_zero - i32::from(f64::from(towards_zero) > number)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub column: i32,
    pub row: i32,
}

impl Cell {
    pub fn standing_position(self) -> Position {
        Position { x: f64::from(self.column) * CELL_SIZE + HALF_CELL, y: f64::from(self.row + 1) * CELL_SIZE }
    }

    pub fn is_on_the_screen(self) -> bool {
        usize::try_from(self.column).is_ok_and(|column| column < COLUMNS)
            && usize::try_from(self.row).is_ok_and(|row| row < ROWS)
    }

    pub fn distance_to(self, other: Cell) -> f64 {
        f64::from(other.column - self.column).hypot(f64::from(other.row - self.row))
    }

    pub fn left(self) -> Cell {
        self.shifted(-1, 0)
    }

    pub fn right(self) -> Cell {
        self.shifted(1, 0)
    }

    pub fn above(self) -> Cell {
        self.shifted(0, -1)
    }

    pub fn below(self) -> Cell {
        self.shifted(0, 1)
    }

    pub fn shifted(self, columns: i32, rows: i32) -> Cell {
        Cell { column: self.column + columns, row: self.row + rows }
    }
}

/// Speed in pixels per cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Velocity {
    pub x: f64,
    pub y: f64,
}

impl Velocity {
    pub const NONE: Velocity = Velocity { x: 0.0, y: 0.0 };
}
