use super::{Ray, Tile, Tiles};
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, COLUMNS, Cell, Position, ROWS};

const REACH: f64 = 4.0 * CELL_SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Teleporter {
    first: Cell,
    last: Cell,
}

impl Teleporter {
    pub fn contains(self, cell: Cell) -> bool {
        (self.first.column..=self.last.column).contains(&cell.column)
            && (self.first.row..=self.last.row).contains(&cell.row)
    }

    /// Where one comes out of the other teleporter after entering this one.
    pub fn leads(self, cell: Cell, other: Teleporter) -> Cell {
        cell.shifted(other.first.column - self.first.column, other.first.row - self.first.row)
    }

    /// A teleporter lights up when Igor is in front of it.
    pub fn is_lit_by(self, igor: Position) -> bool {
        let left = f64::from(self.first.column) * CELL_SIZE;
        let right = f64::from(self.last.column + 1) * CELL_SIZE;
        let top = f64::from(self.first.row) * CELL_SIZE;
        let bottom = f64::from(self.last.row + 1) * CELL_SIZE;
        if self.is_vertical() {
            let middle = f64::midpoint(left, right);
            let margin = CELL_SIZE / 2.0;
            (middle - igor.x).abs() <= REACH && (top - margin..=bottom + margin).contains(&igor.y)
        } else {
            (bottom - igor.y).abs() <= REACH && (left - CELL_SIZE..=right + CELL_SIZE).contains(&igor.x)
        }
    }

    fn is_vertical(self) -> bool {
        self.first.column == self.last.column
    }

    fn has_the_shape_of(self, other: Teleporter) -> bool {
        self.leads(self.last, other) == other.last
    }

    fn faces(self, other: Teleporter) -> bool {
        if self.is_vertical() {
            self.first.row == other.first.row
        } else {
            self.first.column == other.first.column
        }
    }
}

/// Those of the top row only let out: nobody can enter them.
pub fn find_all(tiles: &Tiles) -> Vec<Teleporter> {
    let is_ray = |cell: Cell| tiles.drawn_at(cell) == Some(Tile::Ray(Ray::Teleporter));
    let mut teleporters: Vec<Teleporter> = Vec::new();
    for column in 0..COLUMNS as i32 {
        for row in 0..ROWS as i32 {
            let first = Cell { column, row };
            if !is_ray(first) || teleporters.iter().any(|teleporter| teleporter.contains(first)) {
                continue;
            }
            let step = if is_ray(first.below()) { (0, 1) } else { (1, 0) };
            let mut last = first;
            while is_ray(last.shifted(step.0, step.1)) {
                last = last.shifted(step.0, step.1);
            }
            teleporters.push(Teleporter { first, last });
        }
    }
    teleporters
}

/// Chooses the one that faces the entrance, or else rolls the dice between those of the same shape.
pub fn choose_exit(entrance: Teleporter, teleporters: &[Teleporter], dice: &mut Dice) -> Option<Teleporter> {
    let others = teleporters.iter().copied().filter(|&other| other != entrance);
    let alike: Vec<Teleporter> = others.filter(|&other| entrance.has_the_shape_of(other)).collect();
    let facing = alike.iter().copied().find(|&other| entrance.faces(other));
    facing.or_else(|| alike.get(dice.roll(alike.len() as i32) as usize).copied())
}
