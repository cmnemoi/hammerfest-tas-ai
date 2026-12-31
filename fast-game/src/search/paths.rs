//! How long it takes, about, to go from one cell to another around the walls.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::bomb::BombKind;
use crate::geometry::{COLUMNS, Cell, ROWS};
use crate::level::{Level, Tile};

const FRAMES_TO_FALL_ONE_CELL: u32 = 3;
const FRAMES_TO_CROSS_ONE_CELL: u32 = 4;
const FRAMES_TO_CLIMB_ONE_CELL: u32 = 5;
const FRAMES_TO_DROP_THROUGH_A_PLATFORM: u32 = 40;
const HIGHEST_JUMP_IN_CELLS: i32 = 5;
const NO_WAY: u32 = 400;

pub struct Paths {
    /// For each cell, how long something that never climbs takes to fall out of the level.
    descents: Vec<u32>,
    /// The same with blue bombs, which drop enemies through platforms.
    descents_with_blue_bombs: Vec<u32>,
    /// For each cell, how long Igor takes to reach it from each other cell.
    walks: Vec<Vec<u32>>,
    /// The same for a block of ice, which never climbs.
    slides: Vec<Vec<u32>>,
}

impl Paths {
    pub fn of(level: &Level, jumps_only_from_the_ground: bool) -> Paths {
        let bottom: Vec<Cell> = every_cell().filter(|cell| cell.row as usize == ROWS - 1).collect();
        let walking =
            Moves { climb: Some(FRAMES_TO_CLIMB_ONE_CELL), jumps_only_from_the_ground, ..Moves::FALLING };
        Paths {
            descents: frames_to(&bottom, level, Moves::FALLING),
            descents_with_blue_bombs: frames_to(
                &bottom,
                level,
                Moves { drop: Some(FRAMES_TO_DROP_THROUGH_A_PLATFORM), ..Moves::FALLING },
            ),
            walks: every_cell().map(|goal| frames_to(&[goal], level, walking)).collect(),
            slides: every_cell().map(|goal| frames_to(&[goal], level, Moves::FALLING)).collect(),
        }
    }

    /// Who is out of the screen counts as being at its nearest edge.
    pub fn index_of(cell: Cell) -> usize {
        let column = cell.column.clamp(0, COLUMNS as i32 - 1) as usize;
        let row = cell.row.clamp(0, ROWS as i32 - 1) as usize;
        row * COLUMNS + column
    }

    pub fn frames_to_fall_out(&self, from: Cell) -> f64 {
        if from.row >= ROWS as i32 {
            return 0.0;
        }
        f64::from(self.descents[Paths::index_of(from)])
    }

    pub fn frames_to_be_blown_out(&self, from: Cell, bombs: BombKind) -> f64 {
        if bombs == BombKind::Blue && from.row < ROWS as i32 {
            return f64::from(self.descents_with_blue_bombs[Paths::index_of(from)]);
        }
        self.frames_to_fall_out(from)
    }

    pub fn frames_to_walk(&self, from: Cell, to: Cell) -> f64 {
        f64::from(self.walks[Paths::index_of(to)][Paths::index_of(from)])
    }

    pub fn frames_to_slide(&self, from: Cell, to: Cell) -> f64 {
        f64::from(self.slides[Paths::index_of(to)][Paths::index_of(from)])
    }
}

fn every_cell() -> impl Iterator<Item = Cell> {
    (0..ROWS * COLUMNS).map(|index| Cell { column: (index % COLUMNS) as i32, row: (index / COLUMNS) as i32 })
}

/// How long the moves that not everyone can make take.
#[derive(Clone, Copy)]
struct Moves {
    climb: Option<u32>,
    drop: Option<u32>,
    jumps_only_from_the_ground: bool,
}

impl Moves {
    const FALLING: Moves = Moves { climb: None, drop: None, jumps_only_from_the_ground: false };
}

/// Whether a jump from the ground reaches this cell.
fn is_above_the_ground(cell: Cell, level: &Level) -> bool {
    let mut cells_below = (1..=HIGHEST_JUMP_IN_CELLS).map(|height| cell.shifted(0, height));
    cells_below.any(|below| below.is_on_the_screen() && level.is_solid(below))
}

/// Spreads from the goals to everywhere, going back along the moves.
fn frames_to(goals: &[Cell], level: &Level, moves: Moves) -> Vec<u32> {
    let mut frames = vec![NO_WAY; ROWS * COLUMNS];
    let mut to_visit = BinaryHeap::new();
    for &goal in goals {
        frames[Paths::index_of(goal)] = 0;
        to_visit.push(Reverse((0, Paths::index_of(goal))));
    }
    let is_free = |cell: Cell| !level.tile_at(cell).is_solid();
    while let Some(Reverse((so_far, index))) = to_visit.pop() {
        if so_far > frames[index] {
            continue;
        }
        let cell = Cell { column: (index % COLUMNS) as i32, row: (index / COLUMNS) as i32 };
        let mut origins = vec![
            (cell.left(), is_free(cell).then_some(FRAMES_TO_CROSS_ONE_CELL)),
            (cell.right(), is_free(cell).then_some(FRAMES_TO_CROSS_ONE_CELL)),
            (cell.above(), if is_free(cell) { Some(FRAMES_TO_FALL_ONE_CELL) } else { moves.drop }),
        ];
        if level.tile_at(cell) != Tile::Wall {
            let can_climb = !moves.jumps_only_from_the_ground || is_above_the_ground(cell.below(), level);
            origins.push((cell.below(), moves.climb.filter(|_| can_climb)));
        }
        if let Some(teleporter) = level.teleporter_at(cell) {
            origins.extend(level.ways_into(teleporter, cell).map(|entrance| (entrance, Some(0))));
        }
        for (origin, move_frames) in origins {
            let Some(move_frames) = move_frames.filter(|_| origin.is_on_the_screen()) else { continue };
            let total = so_far + move_frames;
            if total < frames[Paths::index_of(origin)] {
                frames[Paths::index_of(origin)] = total;
                to_visit.push(Reverse((total, Paths::index_of(origin))));
            }
        }
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: i32 = 20;
    const LEDGE: i32 = 17;
    const EDGE_OF_THE_FLOOR: i32 = 10;

    /// A floor on the left with a ledge above it, and nothing on the right.
    fn paths() -> Paths {
        let symbol = |column: i32, row: i32| match (column, row) {
            (0..=EDGE_OF_THE_FLOOR, FLOOR) | (3..=5, LEDGE) => '1',
            _ => '0',
        };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row)))
            .collect();
        Paths::of(&Level::parse(&format!("<plateformes>{tiles}</plateformes>")).unwrap(), true)
    }

    #[test]
    fn igor_jumps_from_the_floor_to_a_ledge() {
        let floor = Cell { column: 8, row: FLOOR - 1 };
        let ledge = Cell { column: 4, row: LEDGE - 1 };

        assert!(paths().frames_to_walk(floor, ledge) < f64::from(NO_WAY));
    }

    #[test]
    fn igor_never_comes_back_from_the_void() {
        let void = Cell { column: 15, row: FLOOR + 2 };
        let floor = Cell { column: 8, row: FLOOR - 1 };

        assert!(paths().frames_to_walk(void, floor) >= f64::from(NO_WAY));
    }
}
