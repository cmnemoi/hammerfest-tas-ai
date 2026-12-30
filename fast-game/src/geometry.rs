pub const CELL_SIZE: f64 = 20.0;
const HALF_CELL: f64 = CELL_SIZE / 2.0;

/// A point of the screen. For a character it is the middle of its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

impl Position {
    pub fn cell(self) -> Cell {
        Cell {
            column: (self.x / CELL_SIZE).floor() as i32,
            row: ((self.y - HALF_CELL) / CELL_SIZE).floor() as i32,
        }
    }

    pub fn cell_under_feet(self) -> Cell {
        self.lowered(HALF_CELL).cell()
    }

    pub fn lowered(self, height: f64) -> Position {
        Position { y: self.y + height, ..self }
    }

    pub fn distance_to(self, other: Position) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub column: i32,
    pub row: i32,
}

impl Cell {
    pub fn standing_position(self) -> Position {
        Position { x: f64::from(self.column) * CELL_SIZE + HALF_CELL, y: f64::from(self.row + 1) * CELL_SIZE }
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
