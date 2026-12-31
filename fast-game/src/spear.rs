use crate::geometry::{Cell, Position, Size};
use crate::level::{Level, Tile};

const REACH: f64 = 14.0;
const STANDING: Size = Size { width: 16.65, height: 20.05 };
const LYING: Size = Size { width: 20.1, height: 16.6 };

/// Kills whoever touches it, enemies included. The level can end without it.
#[derive(Clone, Copy, Debug)]
pub struct Spear {
    position: Position,
    size: Size,
}

impl Spear {
    pub fn planted_in(cell: Cell, level: &Level) -> Spear {
        let is_held_by = |neighbour: Cell| matches!(level.tile_at(neighbour), Tile::Ground | Tile::Wall);
        let is_standing = is_held_by(cell.below()) || is_held_by(cell.above());
        let size = if is_standing { STANDING } else { LYING };
        Spear { position: cell.standing_position().lowered(-1.0), size }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn overlaps(&self, position: Position, size: Size) -> bool {
        self.position.overlaps(self.size, position, size)
    }

    pub fn is_deadly_at(&self, position: Position) -> bool {
        self.position.distance_to(position) <= REACH
    }

    /// Spears occupy one more cell than Igor, under them.
    pub fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen()
            && [center, center.left(), center.right(), center.above(), center.below()].contains(&cell)
    }
}
