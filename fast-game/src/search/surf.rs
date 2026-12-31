//! Surfing: killing enemies with a frozen one. A block of ice slides far, bounces on the walls,
//! falls from the platforms, and kills all it meets as long as it is fast.
//!
//! This follows a block roughly, to tell a promising game from another. The game itself is exact.

use crate::enemy::DEADLY_SPEED;
use crate::geometry::{CELL_SIZE, COLUMNS, Cell, Position, ROWS, Velocity};
use crate::level::Level;

const LONGEST_SURF_IN_FRAMES: usize = 80;
const CYCLES_PER_FRAME: f64 = 0.8;
const PART_OF_THE_SPEED_LEFT_ON_THE_GROUND: f64 = 0.976;
const PART_OF_THE_SPEED_LEFT_IN_THE_AIR: f64 = 0.944;
const PART_OF_THE_FALL_LEFT: f64 = 0.886;
const FALL_GAINED_PER_FRAME: f64 = 1.65;

/// Where a moving block of ice is going to kill whoever stands there, and after how many frames.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Surf {
    deadly_cells: Vec<(Cell, usize)>,
}

impl Surf {
    pub fn of(mut position: Position, mut velocity: Velocity, level: &Level) -> Surf {
        let mut surf = Surf::default();
        for frame in 1..=LONGEST_SURF_IN_FRAMES {
            let is_on_the_ground = velocity.y >= 0.0 && level.is_solid(position.cell_under_feet());
            if is_on_the_ground {
                velocity = Velocity { x: velocity.x * PART_OF_THE_SPEED_LEFT_ON_THE_GROUND, y: 0.0 };
            } else {
                velocity.x *= PART_OF_THE_SPEED_LEFT_IN_THE_AIR;
                velocity.y = velocity.y * PART_OF_THE_FALL_LEFT + FALL_GAINED_PER_FRAME;
            }
            if velocity.x.hypot(velocity.y) < DEADLY_SPEED {
                break;
            }
            let ahead = Position { x: position.x + velocity.x * CYCLES_PER_FRAME, y: position.y };
            if is_blocked(ahead, level) {
                velocity.x = -velocity.x;
            } else {
                position.x = ahead.x;
            }
            position.y = fall(position, velocity.y * CYCLES_PER_FRAME, level);
            let cell = position.cell();
            if cell.row >= ROWS as i32 {
                break;
            }
            if surf.deadly_cells.last().is_none_or(|&(last, _)| last != cell) {
                surf.deadly_cells.push((cell, frame));
            }
        }
        surf
    }

    pub fn frames_to_kill(&self, enemy: Cell) -> Option<usize> {
        self.deadly_cells.iter().find(|(cell, _)| *cell == enemy).map(|&(_, frames)| frames)
    }
}

fn is_blocked(place: Position, level: &Level) -> bool {
    let is_outside = !(0.0..COLUMNS as f64 * CELL_SIZE).contains(&place.x);
    is_outside || level.is_solid(place.cell())
}

/// The new height, on top of the first platform met.
fn fall(from: Position, height: f64, level: &Level) -> f64 {
    let below = from.cell_under_feet();
    let reaches_the_next_cell = from.lowered(height).cell_under_feet() != below;
    if height > 0.0 && level.is_solid(below) {
        from.y
    } else if height > 0.0 && reaches_the_next_cell && level.is_solid(from.lowered(height).cell_under_feet())
    {
        from.lowered(height).cell().standing_position().y
    } else {
        from.y + height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: i32 = 10;
    const LOWER_FLOOR: i32 = 20;

    /// The upper floor stops at column 10, above the lower one.
    fn level_with_two_floors() -> Level {
        let symbol = |column: i32, row: i32| match (column, row) {
            (0..=10, FLOOR) | (_, LOWER_FLOOR) => '1',
            _ => '0',
        };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row)))
            .collect();
        Level::parse(&format!("<plateformes>{tiles}</plateformes>")).unwrap()
    }

    fn surf_from(column: i32, speed: f64) -> Surf {
        let start = Cell { column, row: FLOOR - 1 }.standing_position();
        Surf::of(start, Velocity { x: speed, y: 0.0 }, &level_with_two_floors())
    }

    fn on_the_floor(column: i32) -> Cell {
        Cell { column, row: FLOOR - 1 }
    }

    #[test]
    fn a_fast_block_kills_those_that_are_aligned_with_it_one_after_the_other() {
        let surf = surf_from(2, 12.0);

        assert!(
            surf.frames_to_kill(on_the_floor(4)).unwrap() < surf.frames_to_kill(on_the_floor(7)).unwrap()
        );
    }

    #[test]
    fn a_slow_block_kills_nobody() {
        assert_eq!(surf_from(2, 3.0).frames_to_kill(on_the_floor(3)), None);
    }

    #[test]
    fn a_faster_block_kills_further() {
        assert_eq!(surf_from(2, 5.0).frames_to_kill(on_the_floor(8)), None);
        assert!(surf_from(2, 15.0).frames_to_kill(on_the_floor(8)).is_some());
    }

    #[test]
    fn a_block_kills_behind_itself_only_after_a_bounce() {
        let slowly_leaving = surf_from(6, -5.0);
        let bouncing_on_the_wall = surf_from(3, -18.0);

        assert_eq!(slowly_leaving.frames_to_kill(on_the_floor(8)), None);
        assert!(bouncing_on_the_wall.frames_to_kill(on_the_floor(5)).is_some());
    }

    #[test]
    fn a_block_that_falls_from_a_platform_kills_below() {
        let surf = surf_from(8, 15.0);

        assert!(
            (11..COLUMNS as i32)
                .any(|column| { surf.frames_to_kill(Cell { column, row: LOWER_FLOOR - 1 }).is_some() })
        );
    }
}
