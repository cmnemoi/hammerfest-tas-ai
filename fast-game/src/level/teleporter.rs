use super::{Ray, Tile, Tiles};
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, COLUMNS, Cell, Position, ROWS};

const REACH: f64 = 4.0 * CELL_SIZE;
const HEIGHT_ABOVE_THE_GROUND: f64 = 1.0;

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

    pub fn first_cell(self) -> Cell {
        self.first
    }

    pub fn cells(self) -> impl Iterator<Item = Cell> {
        let columns = self.first.column..=self.last.column;
        columns.flat_map(move |column| (self.first.row..=self.last.row).map(move |row| Cell { column, row }))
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

    pub fn let_out_in_the_middle(self) -> Exit {
        Exit { teleporter: self, place: self.middle() }
    }

    /// As far from its middle as one came in, when the script joins it to the entrance.
    pub fn let_out_whoever_enters(self, entrance: Teleporter, cell: Cell) -> Exit {
        let came_in = cell.standing_position();
        let (from, to) = (entrance.center(), self.center());
        let place = if self.is_vertical() {
            Position { x: to.x, y: to.y + came_in.y - from.y }
        } else {
            Position { x: to.x + came_in.x - from.x, y: to.y }
        };
        Exit { teleporter: self, place: place.lowered(-HEIGHT_ABOVE_THE_GROUND) }
    }

    /// Half a cell too far to the right when it lies flat: this is how the game computes it.
    fn center(self) -> Position {
        let middle = self.middle().lowered(HEIGHT_ABOVE_THE_GROUND);
        if self.is_vertical() { middle } else { middle.shifted(CELL_SIZE / 2.0) }
    }

    fn middle(self) -> Position {
        let first = self.first.standing_position().lowered(-HEIGHT_ABOVE_THE_GROUND);
        let cells = f64::from(self.last.column - self.first.column + self.last.row - self.first.row + 1);
        let half_of_its_length = cells * CELL_SIZE / 2.0;
        if self.is_vertical() {
            first.lowered(half_of_its_length)
        } else {
            first.shifted(half_of_its_length - CELL_SIZE / 2.0)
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

/// In the order in which the game draws them, on which the dice depend. Those of the top row only let out:
/// nobody can enter them.
pub fn find_all(tiles: &Tiles) -> Vec<Teleporter> {
    let is_ray = |cell: Cell| tiles.drawn_at(cell) == Some(Tile::Ray(Ray::Teleporter));
    let mut teleporters: Vec<Teleporter> = Vec::new();
    for row in 0..ROWS as i32 {
        for column in 0..COLUMNS as i32 {
            let first = Cell { column, row };
            if !is_ray(first) || teleporters.iter().any(|teleporter| teleporter.contains(first)) {
                continue;
            }
            let step = if is_ray(first.right()) { (1, 0) } else { (0, 1) };
            let mut last = first;
            while is_ray(last.shifted(step.0, step.1)) {
                last = last.shifted(step.0, step.1);
            }
            teleporters.push(Teleporter { first, last });
        }
    }
    teleporters
}

/// The teleporter through which one comes out, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    pub teleporter: Teleporter,
    pub place: Position,
}

/// Nobody rolls the dice when a teleporter faces the entrance.
pub fn choose_exit(
    entrance: Teleporter,
    cell: Cell,
    teleporters: &[Teleporter],
    dice: &mut Dice,
) -> Option<Exit> {
    let exits = possible_exits(entrance, cell, teleporters);
    let is_known_beforehand = exits
        .first()
        .is_some_and(|exit| entrance.has_the_shape_of(exit.teleporter) && entrance.faces(exit.teleporter));
    let chosen = if is_known_beforehand { 0 } else { dice.roll(exits.len() as i32) };
    exits.get(chosen as usize).copied()
}

/// The one that faces the entrance, or else those of the same shape, or else all of them. When there is only
/// one that suits, one comes out as far from its end as one came in. Otherwise one comes out in the middle.
pub fn possible_exits(entrance: Teleporter, cell: Cell, teleporters: &[Teleporter]) -> Vec<Exit> {
    let others = || teleporters.iter().copied().filter(|&other| other != entrance);
    let as_far_from_the_end = |teleporter: Teleporter| Exit {
        teleporter,
        place: entrance.leads(cell, teleporter).standing_position().lowered(-HEIGHT_ABOVE_THE_GROUND),
    };
    let alike: Vec<Teleporter> = others().filter(|&other| entrance.has_the_shape_of(other)).collect();
    if let Some(&facing) = alike.iter().find(|&&other| entrance.faces(other)) {
        return vec![as_far_from_the_end(facing)];
    }
    match alike[..] {
        [] => others().map(Teleporter::let_out_in_the_middle).collect(),
        [only] => vec![as_far_from_the_end(only)],
        _ => alike.into_iter().map(Teleporter::let_out_in_the_middle).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn horizontal(column: i32, row: i32, length: i32) -> Teleporter {
        let first = Cell { column, row };
        Teleporter { first, last: first.shifted(length - 1, 0) }
    }

    fn comes_out_of(entrance: Teleporter, cell: Cell, others: &[Teleporter]) -> Vec<Exit> {
        let teleporters: Vec<Teleporter> = [&[entrance], others].concat();
        let mut dice = Dice::with_state(1);
        (0..20).filter_map(|_| choose_exit(entrance, cell, &teleporters, &mut dice)).collect()
    }

    #[test]
    fn one_comes_out_of_the_only_teleporter_of_the_same_shape_as_far_from_its_end() {
        let entrance = horizontal(2, 22, 3);
        let alike = horizontal(10, 5, 3);
        let exits = comes_out_of(entrance, Cell { column: 3, row: 22 }, &[alike, horizontal(15, 5, 2)]);

        let place = Position { x: 230.0, y: 119.0 };
        assert!(exits.iter().all(|&exit| exit == Exit { teleporter: alike, place }));
    }

    #[test]
    fn without_any_teleporter_of_the_same_shape_one_comes_out_in_the_middle_of_any_other_one() {
        let entrance = horizontal(10, 22, 2);
        let left = horizontal(3, 2, 6);
        let right = horizontal(12, 2, 5);
        let exits = comes_out_of(entrance, Cell { column: 11, row: 22 }, &[left, right]);

        assert!(exits.contains(&Exit { teleporter: left, place: Position { x: 120.0, y: 59.0 } }));
        assert!(exits.contains(&Exit { teleporter: right, place: Position { x: 290.0, y: 59.0 } }));
    }

    #[test]
    fn one_comes_out_in_the_middle_when_several_teleporters_have_the_same_shape() {
        let entrance = horizontal(2, 22, 2);
        let exits =
            comes_out_of(entrance, Cell { column: 3, row: 22 }, &[horizontal(5, 2, 2), horizontal(5, 10, 2)]);

        assert!(exits.iter().all(|exit| exit.place.x.to_bits() == 120.0_f64.to_bits()));
    }

    #[test]
    fn a_teleporter_alone_leads_nowhere() {
        let entrance = horizontal(2, 22, 2);

        assert_eq!(comes_out_of(entrance, Cell { column: 3, row: 22 }, &[]), []);
    }
}
