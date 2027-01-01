//! How long it takes, about, to go from one cell to another around the walls.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::bomb::{BLAST_RADIUS, BombKind};
use crate::game::Game;
use crate::geometry::{COLUMNS, Cell, ROWS};
use crate::level::{Level, Ray, Tile};
use crate::portal::WayOut;

pub const FRAMES_TO_FALL_ONE_CELL: u32 = 3;
const FRAMES_TO_CROSS_ONE_CELL: u32 = 4;
const FRAMES_TO_CLIMB_ONE_CELL: u32 = 5;
const FRAMES_TO_DROP_THROUGH_A_PLATFORM: u32 = 40;
const HIGHEST_JUMP_IN_CELLS: i32 = 5;
pub const NO_WAY: u32 = 400;

/// What a kind of search knows of its level, besides its walls. The others go without it.
pub trait Insight: Send + Sync {
    /// The walk is the one around the walls.
    fn frames_to_threaten(&self, walk: f64, from: Cell, enemy: Cell) -> f64;

    /// How long Igor needs before he can touch any enemy.
    fn frames_to_get_ready(&self, game: &Game) -> f64;
}

pub struct Paths {
    /// For each cell, how long something that never climbs takes to fall out of the level.
    descents: Vec<u32>,
    /// The same with blue bombs, which drop enemies through platforms.
    descents_with_blue_bombs: Vec<u32>,
    /// For each cell, how long Igor takes to reach it from each other cell.
    walks: Vec<Vec<u32>>,
    /// The same as the walks for a block of ice, which never climbs.
    slides: Vec<Vec<u32>>,
    /// For each cell, how long Igor takes to leave the level.
    exits: Vec<u32>,
    /// For each cell, how long it takes to get where a bomb frees the fruits of the last level.
    ways_to_the_prison: Option<Vec<u32>>,
    /// For each cell, how long Igor takes to open the portal that he wants to take.
    ways_to_open_the_portal: Option<Vec<u32>>,
    ambush: Option<Box<Ambush>>,
    /// The cells of the rays that give each kind of bombs.
    rays: Vec<(BombKind, Vec<Cell>)>,
    insight: Option<Box<dyn Insight>>,
}

/// Enemies that wait for Igor to come.
struct Ambush {
    /// For each cell, how long Igor takes to set it off.
    ways: Vec<u32>,
    paths_after: Paths,
}

/// A way through a ray that gives other bombs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detour {
    pub bombs: BombKind,
    pub ray: Cell,
    pub frames: f64,
}

impl Paths {
    pub fn of(level: &Level, way_out: WayOut, jumps_only_from_the_ground: bool) -> Paths {
        let walking =
            Moves { climb: Some(FRAMES_TO_CLIMB_ONE_CELL), jumps_only_from_the_ground, ..Moves::FALLING };
        let walk_to = |goals: &[Cell], level: &Level| frames_to(goals, level, walking);
        Paths::with_walks(level, way_out, &walk_to, &walk_to)
    }

    /// The walks can be measured in another way than from the walls.
    pub fn with_walks(
        level: &Level,
        way_out: WayOut,
        walk_to: &dyn Fn(&[Cell], &Level) -> Vec<u32>,
        leave_by: &dyn Fn(&[Cell], &Level) -> Vec<u32>,
    ) -> Paths {
        let bottom: Vec<Cell> = every_cell().filter(|cell| cell.row as usize == ROWS - 1).collect();
        let is_a_door =
            |cell: &Cell| level.is_near_the_door_of_the_boss(*cell) || level.is_near_the_elevator(*cell);
        let door: Vec<Cell> = every_cell().filter(is_a_door).collect();
        let free_cells = || every_cell().filter(|&cell| !level.is_solid(cell));
        let near_the_prison: Vec<Cell> = free_cells()
            .filter(|cell| level.has_a_prison_to_blow_up(cell.standing_position(), BLAST_RADIUS))
            .collect();
        let portal = level.floating_portal().filter(|_| way_out == WayOut::Portal);
        let near_the_portal: Vec<Cell> =
            free_cells().filter(|&cell| portal.is_some_and(|portal| portal.is_near(cell))).collect();
        let that_open_the_portal: Vec<Cell> = free_cells()
            .filter(|&cell| {
                portal.is_some_and(|portal| {
                    portal.is_opened_by(cell, false)
                        || portal.is_opened_by_a_blast(cell.standing_position(), BLAST_RADIUS)
                })
            })
            .collect();
        let near_the_treasure: Vec<Cell> =
            level.places_for_the_treasure().iter().map(|place| place.cell()).collect();
        let goals_of_the_exit = match way_out {
            WayOut::Portal => &near_the_portal,
            WayOut::LeftOfTheBottom => &bottom[..1],
            WayOut::Umbrella => &near_the_treasure,
            WayOut::Bottom if door.is_empty() => &bottom,
            WayOut::Bottom => &door,
        };
        let walks: Vec<Vec<u32>> = every_cell().map(|goal| walk_to(&[goal], level)).collect();
        Paths {
            descents: frames_to(&bottom, level, Moves::FALLING),
            descents_with_blue_bombs: frames_to(
                &bottom,
                level,
                Moves { drop: Some(FRAMES_TO_DROP_THROUGH_A_PLATFORM), ..Moves::FALLING },
            ),
            walks,
            exits: leave_by(goals_of_the_exit, level),
            ways_to_the_prison: (!near_the_prison.is_empty()).then(|| walk_to(&near_the_prison, level)),
            ways_to_open_the_portal: (!that_open_the_portal.is_empty())
                .then(|| walk_to(&that_open_the_portal, level)),
            ambush: level.ambush_to_set_off().map(|(passage, after)| {
                let goals: Vec<Cell> =
                    every_cell().filter(|&cell| !level.is_solid(cell) && passage.is_near(cell)).collect();
                Box::new(Ambush {
                    ways: walk_to(&goals, level.with_its_hidden_platforms()),
                    paths_after: Paths::with_walks(
                        after.with_its_hidden_platforms(),
                        way_out,
                        walk_to,
                        leave_by,
                    ),
                })
            }),
            rays: BombKind::ALL
                .into_iter()
                .map(|bombs| (bombs, rays_that_give(bombs, level)))
                .filter(|(_, rays)| !rays.is_empty())
                .collect(),
            insight: None,
            slides: every_cell().map(|goal| frames_to(&[goal], level, Moves::FALLING)).collect(),
        }
    }

    pub fn frames_to_fall_out(&self, from: Cell) -> f64 {
        if from.row >= ROWS as i32 {
            return 0.0;
        }
        f64::from(self.descents[index_of(from)])
    }

    pub fn frames_to_leave(&self, from: Cell) -> f64 {
        if from.row >= ROWS as i32 {
            return 0.0;
        }
        f64::from(self.exits[index_of(from)])
    }

    /// Nothing when the level has no prison.
    pub fn frames_to_the_prison(&self, from: Cell) -> Option<f64> {
        self.ways_to_the_prison.as_ref().map(|frames| f64::from(frames[index_of(from)]))
    }

    /// Nothing when it opens by itself.
    pub fn frames_to_open_the_portal(&self, from: Cell) -> Option<f64> {
        self.ways_to_open_the_portal.as_ref().map(|frames| f64::from(frames[index_of(from)]))
    }

    /// Nothing when no ambush is left.
    pub fn frames_to_the_ambush(&self, from: Cell, level: &Level) -> Option<f64> {
        let ambush = self.ambush.as_ref().filter(|_| level.ambush_to_set_off().is_some())?;
        Some(f64::from(ambush.ways[index_of(from)]))
    }

    /// The ambush changes the ways through the level.
    pub fn as_it_is_now(&self, level: &Level) -> &Paths {
        let after_the_ambush = self.ambush.as_ref().filter(|_| level.ambush_to_set_off().is_none());
        after_the_ambush.map_or(self, |ambush| &ambush.paths_after)
    }

    /// The other bombs that Igor could go and get, each from the nearest ray.
    pub fn detours(&self, from: Cell) -> impl Iterator<Item = Detour> {
        self.rays.iter().filter_map(move |(bombs, rays)| {
            let nearest = rays.iter().map(|&ray| (self.frames_to_walk(from, ray), ray));
            let (frames, ray) = nearest.min_by(|(one, _), (other, _)| one.total_cmp(other))?;
            Some(Detour { bombs: *bombs, ray, frames })
        })
    }

    /// Blue bombs make the fruits fall through them one by one.
    pub fn floors_to_fall_through(&self, from: Cell) -> usize {
        let has_blue_bombs = self.bombs_to_go_and_get().any(|bombs| bombs == BombKind::Blue);
        if !has_blue_bombs || from.row >= ROWS as i32 {
            return 0;
        }
        (self.descents_with_blue_bombs[index_of(from)] / FRAMES_TO_DROP_THROUGH_A_PLATFORM) as usize
    }

    pub fn bombs_to_go_and_get(&self) -> impl Iterator<Item = BombKind> {
        self.rays.iter().map(|&(bombs, _)| bombs)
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

    pub fn with_insight(self, insight: impl Insight + 'static) -> Paths {
        Paths { insight: Some(Box::new(insight)), ..self }
    }

    /// What can fall out of the level is not changed.
    pub fn with_descents_for_what_cannot_fall(mut self, descents: &[u32]) -> Paths {
        for (descent, other) in
            self.descents.iter_mut().zip(descents).filter(|(descent, _)| **descent >= NO_WAY)
        {
            *descent = (*other).min(NO_WAY);
        }
        self
    }

    pub fn frames_to_threaten(&self, from: Cell, enemy: Cell) -> f64 {
        let walk = self.frames_to_walk(from, enemy);
        self.insight.as_ref().map_or(walk, |insight| insight.frames_to_threaten(walk, from, enemy))
    }

    pub fn frames_to_get_ready(&self, game: &Game) -> f64 {
        self.insight.as_ref().map_or(0.0, |insight| insight.frames_to_get_ready(game))
    }

    /// The cells of the rays that give each kind of bombs.
    pub fn rays(&self) -> &[(BombKind, Vec<Cell>)] {
        &self.rays
    }

    /// How long Igor takes to reach this cell from each other cell.
    pub fn walks_to(&self, cell: usize) -> &[u32] {
        &self.walks[cell]
    }

    pub fn frames_to_slide(&self, from: Cell, to: Cell) -> f64 {
        f64::from(self.slides[index_of(to)][index_of(from)])
    }
}

pub fn every_cell() -> impl Iterator<Item = Cell> {
    (0..ROWS * COLUMNS).map(|index| Cell { column: (index % COLUMNS) as i32, row: (index / COLUMNS) as i32 })
}

fn rays_that_give(bombs: BombKind, level: &Level) -> Vec<Cell> {
    every_cell().filter(|&cell| level.tile_at(cell) == Tile::Ray(Ray::Bombs(bombs))).collect()
}

/// Who is out of the screen counts as being at its nearest edge.
pub fn index_of(cell: Cell) -> usize {
    let column = cell.column.clamp(0, COLUMNS as i32 - 1) as usize;
    let row = cell.row.clamp(0, ROWS as i32 - 1) as usize;
    row * COLUMNS + column
}

/// How long the moves that not everyone can make take.
#[derive(Clone, Copy)]
pub struct Moves {
    pub climb: Option<u32>,
    pub drop: Option<u32>,
    pub jumps_only_from_the_ground: bool,
}

impl Moves {
    pub const FALLING: Moves = Moves { climb: None, drop: None, jumps_only_from_the_ground: false };
}

/// Whether a jump from the ground reaches this cell.
fn is_above_the_ground(cell: Cell, level: &Level) -> bool {
    let mut cells_below = (1..=HIGHEST_JUMP_IN_CELLS).map(|height| cell.shifted(0, height));
    cells_below.any(|below| below.is_on_the_screen() && level.is_solid(below))
}

/// Spreads from the goals to everywhere, going back along the moves.
pub fn frames_to(goals: &[Cell], level: &Level, moves: Moves) -> Vec<u32> {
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
            let can_climb = !moves.jumps_only_from_the_ground || is_above_the_ground(cell.below(), level);
            origins.push((cell.below(), moves.climb.filter(|_| can_climb)));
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
        Paths::of(
            &Level::parse(&format!("<plateformes>{tiles}</plateformes>")).unwrap(),
            WayOut::Bottom,
            true,
        )
    }

    #[test]
    fn igor_jumps_from_the_floor_to_a_ledge() {
        let floor = Cell { column: 8, row: FLOOR - 1 };
        let ledge = Cell { column: 4, row: LEDGE - 1 };

        assert!(paths().frames_to_walk(floor, ledge) < f64::from(NO_WAY));
    }

    /// A pit without a bottom on its right only, and a black ray on its edge.
    fn paths_around_a_pit() -> Paths {
        let symbol = |column: i32, row: i32| match (column, row) {
            (0..=EDGE_OF_THE_FLOOR, FLOOR) | (EDGE_OF_THE_FLOOR, LEDGE..=FLOOR) => '1',
            (9, 16) => 'A',
            _ => '0',
        };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row)))
            .collect();
        let level = format!("<rayons><r name=\"noir\"/></rayons><plateformes>{tiles}</plateformes>");
        Paths::of(&Level::parse(&level).unwrap(), WayOut::Bottom, true)
    }

    #[test]
    fn igor_climbs_out_of_a_pit_but_enemies_do_not() {
        let bottom = Cell { column: 5, row: FLOOR - 1 };

        assert!(paths_around_a_pit().frames_to_leave(bottom) < f64::from(NO_WAY));
        assert!(paths_around_a_pit().frames_to_fall_out(bottom) >= f64::from(NO_WAY));
    }

    #[test]
    fn a_ray_gives_other_bombs_to_whoever_makes_a_detour() {
        let near = Cell { column: 8, row: FLOOR - 1 };
        let far = Cell { column: 2, row: FLOOR - 1 };
        let paths = paths_around_a_pit();
        let detour = |from: Cell| paths.detours(from).collect::<Vec<_>>();

        assert_eq!(detour(near).len(), 1);
        assert_eq!(detour(near)[0].bombs, BombKind::Black);
        assert_eq!(detour(near)[0].ray, Cell { column: 9, row: 16 });
        assert!(detour(near)[0].frames < detour(far)[0].frames);
    }

    #[test]
    fn igor_never_comes_back_from_the_void() {
        let void = Cell { column: 15, row: FLOOR + 2 };
        let floor = Cell { column: 8, row: FLOOR - 1 };

        assert!(paths().frames_to_walk(void, floor) >= f64::from(NO_WAY));
    }
}
