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
    pub fn of(level: &Level) -> Paths {
        let bottom: Vec<Cell> = every_cell().filter(|cell| cell.row as usize == ROWS - 1).collect();
        Paths {
            descents: frames_to(&bottom, level, Moves { climb: None, drop: None }),
            descents_with_blue_bombs: frames_to(
                &bottom,
                level,
                Moves { climb: None, drop: Some(FRAMES_TO_DROP_THROUGH_A_PLATFORM) },
            ),
            walks: every_cell()
                .map(|goal| {
                    frames_to(&[goal], level, Moves { climb: Some(FRAMES_TO_CLIMB_ONE_CELL), drop: None })
                })
                .collect(),
            slides: every_cell()
                .map(|goal| frames_to(&[goal], level, Moves { climb: None, drop: None }))
                .collect(),
        }
    }

    pub fn frames_to_fall_out(&self, from: Cell) -> f64 {
        if from.row >= ROWS as i32 {
            return 0.0;
        }
        f64::from(self.descents[index_of(from)])
    }

    pub fn frames_to_be_blown_out(&self, from: Cell, bombs: BombKind) -> f64 {
        if bombs == BombKind::Blue && from.row < ROWS as i32 {
            return f64::from(self.descents_with_blue_bombs[index_of(from)]);
        }
        self.frames_to_fall_out(from)
    }

    pub fn frames_to_walk(&self, from: Cell, to: Cell) -> f64 {
        f64::from(self.walks[index_of(to)][index_of(from)])
    }

    pub fn frames_to_slide(&self, from: Cell, to: Cell) -> f64 {
        f64::from(self.slides[index_of(to)][index_of(from)])
    }
}

fn every_cell() -> impl Iterator<Item = Cell> {
    (0..ROWS * COLUMNS).map(|index| Cell { column: (index % COLUMNS) as i32, row: (index / COLUMNS) as i32 })
}

/// Who is out of the screen counts as being at its nearest edge.
fn index_of(cell: Cell) -> usize {
    let column = cell.column.clamp(0, COLUMNS as i32 - 1) as usize;
    let row = cell.row.clamp(0, ROWS as i32 - 1) as usize;
    row * COLUMNS + column
}

/// How long the moves that not everyone can make take.
#[derive(Clone, Copy)]
struct Moves {
    climb: Option<u32>,
    drop: Option<u32>,
}

/// Spreads from the goals to everywhere, going back along the moves.
fn frames_to(goals: &[Cell], level: &Level, moves: Moves) -> Vec<u32> {
    let mut frames = vec![NO_WAY; ROWS * COLUMNS];
    let mut to_visit = BinaryHeap::new();
    for &goal in goals {
        frames[index_of(goal)] = 0;
        to_visit.push(Reverse((0, index_of(goal))));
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
            origins.push((cell.below(), moves.climb));
        }
        if let Some(teleporter) = level.teleporter_at(cell) {
            origins.extend(level.ways_into(teleporter, cell).map(|entrance| (entrance, Some(0))));
        }
        for (origin, move_frames) in origins {
            let Some(move_frames) = move_frames.filter(|_| origin.is_on_the_screen()) else { continue };
            let total = so_far + move_frames;
            if total < frames[index_of(origin)] {
                frames[index_of(origin)] = total;
                to_visit.push(Reverse((total, index_of(origin))));
            }
        }
    }
    frames
}
