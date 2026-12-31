//! What a walker can do in each cell. The game works it out once, when the level is loaded.

use super::{HIGHEST_CLIMB, Tile, Tiles};
use crate::geometry::{COLUMNS, Cell, ROWS};

const JUMP_LENGTH: i32 = 2;
const JUMP_HEIGHT: i32 = 2;
const FARTHEST_CEILING: i32 = 5;

#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    /// The cell is a platform, and someone can stand on it.
    pub is_top_of_a_platform: bool,
    pub is_on_a_platform: bool,
    pub is_on_an_edge: bool,
    pub is_on_a_lonely_tile: bool,
    /// The cell is empty, right next to the edge of a platform.
    pub is_next_to_an_edge: bool,
    /// How many empty cells there are under this one, if there is a platform below.
    pub fall_height: Option<i32>,
    pub allows_jump_up: bool,
    pub allows_jump_down: bool,
    pub allows_jump_left: bool,
    pub allows_jump_right: bool,
    pub climb_on_the_left: Option<i32>,
    pub climb_on_the_right: Option<i32>,
}

#[derive(Clone, Debug)]
pub struct Terrain {
    /// Row by row, from the top.
    spots: Vec<Spot>,
}

impl Terrain {
    pub fn of(tiles: &Tiles) -> Terrain {
        let mut terrain = Terrain { spots: Vec::with_capacity(ROWS * COLUMNS) };
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                // Steps depend on the cells above, which are already known.
                let spot = terrain.survey(tiles, Cell { column: column as i32, row: row as i32 });
                terrain.spots.push(spot);
            }
        }
        terrain
    }

    pub fn at(&self, cell: Cell) -> Spot {
        if !cell.is_on_the_screen() {
            return Spot::default();
        }
        self.spots.get(index_of(cell)).copied().unwrap_or_default()
    }

    /// The game does not work out again what walkers can do around a platform that comes or goes.
    pub fn change_platform(&mut self, cell: Cell, is_there: bool) {
        self.spots[index_of(cell)].is_top_of_a_platform = is_there;
    }

    fn survey(&self, tiles: &Tiles, cell: Cell) -> Spot {
        let is_ground = |cell: Cell| tiles.at(cell) == Tile::Ground;
        let is_open = |cell: Cell| !tiles.at(cell).is_solid();
        let (below, left, right) = (cell.below(), cell.left(), cell.right());
        let is_on_a_platform = is_ground(below);
        let has_an_edge_on_the_left = is_ground(left.below());
        let has_an_edge_on_the_right = is_ground(right.below());
        let is_next_to_an_edge = is_open(below) && (has_an_edge_on_the_left || has_an_edge_on_the_right);
        let is_on_an_edge = is_on_a_platform && (is_open(left.below()) || is_open(right.below()));
        let mut spot = Spot {
            is_top_of_a_platform: is_ground(cell) && is_open(cell.above()),
            is_on_a_platform,
            is_on_an_edge,
            is_on_a_lonely_tile: is_on_an_edge && !has_an_edge_on_the_left && !has_an_edge_on_the_right,
            is_next_to_an_edge,
            fall_height: fall_height(tiles, cell),
            allows_jump_up: is_on_a_platform
                && is_ground(cell.shifted(0, -JUMP_HEIGHT))
                && is_open(cell.shifted(0, -JUMP_HEIGHT - 1)),
            allows_jump_down: tiles.at(cell) == Tile::Open
                && is_on_a_platform
                && fall_height(tiles, below.below()).is_some(),
            allows_jump_left: is_next_to_an_edge
                && has_an_edge_on_the_right
                && is_ground(below.shifted(-JUMP_LENGTH, 0))
                && is_open(left),
            allows_jump_right: is_next_to_an_edge
                && has_an_edge_on_the_left
                && is_ground(below.shifted(JUMP_LENGTH, 0))
                && is_open(right),
            ..Spot::default()
        };
        if is_on_a_platform {
            spot.climb_on_the_left = climb_of_a_wall(tiles, cell, left);
            spot.climb_on_the_right = climb_of_a_wall(tiles, cell, right);
        } else if is_next_to_an_edge {
            let step = step_height(tiles, cell).filter(|&height| height < room_above(tiles, cell, 2));
            let step_leads_to = |platform: Cell, height: i32| {
                self.at(cell.shifted(0, -height)).is_on_an_edge
                    && self.at(platform.shifted(0, -height)).is_next_to_an_edge
            };
            spot.climb_on_the_left =
                step.filter(|&height| has_an_edge_on_the_right && step_leads_to(right, height));
            spot.climb_on_the_right =
                step.filter(|&height| has_an_edge_on_the_left && step_leads_to(left, height));
        }
        spot
    }
}

fn index_of(cell: Cell) -> usize {
    cell.row as usize * COLUMNS + cell.column as usize
}

fn fall_height(tiles: &Tiles, cell: Cell) -> Option<i32> {
    if tiles.at(cell).is_solid() {
        return None;
    }
    (0..ROWS as i32).find(|&height| tiles.at(cell.shifted(0, height + 1)) == Tile::Ground)
}

fn climb_of_a_wall(tiles: &Tiles, cell: Cell, wall: Cell) -> Option<i32> {
    let height = tiles.wall_height(wall)?;
    let can_be_climbed = height > 0 && height < room_above(tiles, cell, 0) && cell.row >= height;
    can_be_climbed.then_some(height)
}

fn step_height(tiles: &Tiles, cell: Cell) -> Option<i32> {
    let empty_cells = (0..HIGHEST_CLIMB).find(|&height| tiles.at(cell.shifted(0, -height)).is_solid())?;
    Some(empty_cells + 1).filter(|&height| height < HIGHEST_CLIMB)
}

fn room_above(tiles: &Tiles, cell: Cell, bonus_under_a_ceiling: i32) -> i32 {
    let ceiling = (1..=FARTHEST_CEILING).find(|&height| tiles.at(cell.shifted(0, -height)).is_solid());
    match ceiling {
        Some(height) => height + bonus_under_a_ceiling,
        None => FARTHEST_CEILING + 1,
    }
}
