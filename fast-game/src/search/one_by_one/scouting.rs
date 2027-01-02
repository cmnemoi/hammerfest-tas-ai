//! What Igor learns of a hard level by playing it without its fruits, before he hunts them.

use super::Tricks;
use super::errand::Errand;
use super::footsteps::{Arrival, Footsteps, place_of};
use super::leap::Leap;
use crate::bomb::{BLAST_RADIUS, BombKind};
use crate::entrance::Entrance;
use crate::game::Game;
use crate::geometry::{COLUMNS, Cell, ROWS};
use crate::keys::Keys;
use crate::level::Level;
use crate::search::paths::{
    FRAMES_TO_FALL_ONE_CELL, Insight, Moves, NO_WAY, Paths, every_cell, frames_to, index_of,
};

const FRAMES_TO_THROW_ICE_ONE_CELL_HIGHER: u32 = 30;
const NEVER_BEEN_THERE: f64 = 60.0;
const WITHOUT_BOMBS: f64 = 600.0;
const LONGEST_ERRAND: usize = 900;
const WAYS_KEPT_FROM_AN_ERRAND: usize = 3;
const TAKEOFFS_KEPT_FROM_AN_ERRAND: usize = 6;

/// What Igor goes away for, whoever he kills on his way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    OtherBombs(BombKind),
    FarLedge(usize),
}

pub struct Scouting {
    pub paths: Paths,
    /// For each kind of bombs, how long Igor takes to get them from each place of his footsteps.
    ways_to_other_bombs: Vec<(BombKind, Vec<Option<u32>>)>,
    leaps: Vec<FarLedge>,
}

struct FarLedge {
    leap: Leap,
    /// How long Igor takes to come to its takeoff from each place of his footsteps.
    ways_to_the_takeoff: Vec<Option<u32>>,
}

impl Scouting {
    /// The walks are those that Igor really makes, learnt from the entrance.
    pub fn of(level: &Level, entrance: Entrance, tricks: Tricks) -> Scouting {
        let (before, leaps) = if tricks.leaps_to_far_ledges {
            Footsteps::learn_with_leaps(level, entrance)
        } else {
            (Footsteps::learn(level, entrance), Vec::new())
        };
        let once_cleared = Footsteps::learn(level.once_cleared(), entrance);
        let walk_with = |footsteps: &Footsteps, goals: &[Cell], arrival: Arrival| {
            footsteps
                .frames_to(goals, arrival)
                .into_iter()
                .map(|frames| frames.map_or(NO_WAY, |frames| frames.min(NO_WAY)))
                .collect()
        };
        let paths = Paths::with_walks(
            level,
            entrance.way_out,
            &|goals, _| walk_with(&before, goals, Arrival::WithBombs),
            &|goals, _| walk_with(&once_cleared, goals, Arrival::EvenDisarmed),
        )
        .with_descents_for_what_cannot_fall(&descents_of_what_is_blown_upwards(level));
        let ways_to_other_bombs = paths
            .rays()
            .iter()
            .map(|(bombs, rays)| (*bombs, before.frames_from_each_place(rays, Arrival::WithBombs)))
            .collect();
        let leaps = leaps.into_iter().map(|leap| FarLedge {
            ways_to_the_takeoff: before.frames_from_each_place(&[leap.takeoff], Arrival::WithBombs),
            leap,
        });
        let leaps = leaps.collect();
        let blasts = BlastsThroughWalls::learnt(&paths, level);
        Scouting { paths: paths.with_insight(blasts), ways_to_other_bombs, leaps }
    }

    pub fn errands(&self) -> impl Iterator<Item = Purpose> {
        let bombs = self.paths.bombs_to_go_and_get().map(Purpose::OtherBombs);
        bombs.chain((0..self.leaps.len()).map(Purpose::FarLedge))
    }

    /// Each with all its keys from the start of the level.
    pub fn run<'level>(
        &self,
        purpose: Purpose,
        game: Game<'level>,
        keys: &[Keys],
    ) -> Vec<(Game<'level>, Vec<Keys>)> {
        let (longest, ways_wanted) = (LONGEST_ERRAND, WAYS_KEPT_FROM_AN_ERRAND);
        match purpose {
            Purpose::OtherBombs(bombs) => {
                let is_done = |game: &Game| game.igor_bombs() == bombs && !game.igor_is_disarmed();
                let frames_left = |game: &Game| self.frames_to_get(bombs, game);
                Errand { is_done: &is_done, frames_left: &frames_left, longest, ways_wanted }.run(game, keys)
            }
            Purpose::FarLedge(place) => {
                let FarLedge { leap, ways_to_the_takeoff } = &self.leaps[place];
                let is_done = |game: &Game| leap.can_start(game);
                let frames_left = |game: &Game| {
                    ways_to_the_takeoff[place_of(game)].map_or(2.0 * NEVER_BEEN_THERE, f64::from)
                };
                let ways_wanted = TAKEOFFS_KEPT_FROM_AN_ERRAND;
                let takeoffs = Errand { is_done: &is_done, frames_left: &frames_left, longest, ways_wanted }
                    .run(game, keys);
                takeoffs
                    .into_iter()
                    .filter_map(|(game, keys)| leap_among_the_enemies(leap, &game, keys))
                    .collect()
            }
        }
    }

    /// Igor must sometimes keep his bombs for a place where they lift him.
    pub fn frames_to_get(&self, bombs: BombKind, game: &Game) -> f64 {
        let cell = game.igor_position().cell();
        let from_here = self
            .ways_to_other_bombs
            .iter()
            .find(|(kind, _)| *kind == bombs)
            .and_then(|(_, ways)| ways[place_of(game)]);
        from_here.map_or_else(
            || {
                NEVER_BEEN_THERE
                    + self
                        .paths
                        .detours(cell)
                        .find(|detour| detour.bombs == bombs)
                        .map_or(0.0, |detour| detour.frames)
            },
            f64::from,
        )
    }
}

/// Nothing if one of them is on the way.
fn leap_among_the_enemies<'level>(
    leap: &Leap,
    game: &Game<'level>,
    mut keys: Vec<Keys>,
) -> Option<(Game<'level>, Vec<Keys>)> {
    let (landed, next_keys) = leap.leap_from(game)?;
    keys.extend(next_keys);
    Some((landed, keys))
}

/// A blast throws a block of ice through the platform above it: this is the way out of a closed room.
fn descents_of_what_is_blown_upwards(level: &Level) -> Vec<u32> {
    let bottom: Vec<Cell> = every_cell().filter(|cell| cell.row as usize == ROWS - 1).collect();
    let blown = Moves {
        climb: Some(FRAMES_TO_THROW_ICE_ONE_CELL_HIGHER),
        jumps_only_from_the_ground: true,
        ..Moves::FALLING
    };
    frames_to(&bottom, level, blown)
}

/// An enemy behind walls cannot be reached, but a blast goes through them.
struct BlastsThroughWalls {
    /// For each cell, how long Igor takes to come close enough to blow it up from each other cell.
    approaches: Vec<Vec<u32>>,
}

impl BlastsThroughWalls {
    fn learnt(paths: &Paths, level: &Level) -> BlastsThroughWalls {
        BlastsThroughWalls {
            approaches: every_cell().map(|target| frames_to_approach(target, paths, level)).collect(),
        }
    }
}

impl Insight for BlastsThroughWalls {
    fn frames_to_threaten(&self, walk: f64, from: Cell, enemy: Cell) -> f64 {
        if walk < f64::from(NO_WAY) {
            walk
        } else {
            f64::from(self.approaches[index_of(enemy)][index_of(from)])
        }
    }

    fn frames_to_get_ready(&self, game: &Game) -> f64 {
        if game.igor_is_disarmed() { WITHOUT_BOMBS } else { 0.0 }
    }
}

/// Igor goes near the target, or to a place from which his bomb falls down to it.
fn frames_to_approach(target: Cell, paths: &Paths, level: &Level) -> Vec<u32> {
    let places = places_to_bomb(target, level);
    let walks: Vec<(&[u32], u32)> =
        places.iter().map(|&(place, fall)| (paths.walks_to(place), fall)).collect();
    (0..ROWS * COLUMNS)
        .map(|from| walks.iter().map(|(walk, fall)| walk[from] + fall).fold(NO_WAY, u32::min))
        .collect()
}

/// Each with the time that the bomb takes to fall. A bomb on the ground spares those who are under its platform.
fn places_to_bomb(target: Cell, level: &Level) -> Vec<(usize, u32)> {
    let mut falls = vec![NO_WAY; ROWS * COLUMNS];
    let is_close = |cell: &Cell| cell.standing_position().is_within(BLAST_RADIUS, target.standing_position());
    for cell in every_cell().filter(|cell| !level.is_solid(*cell) && is_close(cell)) {
        let is_under = target.row > cell.row + 1;
        if !is_under {
            falls[index_of(cell)] = 0;
        }
        if level.is_solid(cell.below()) {
            continue;
        }
        let shaft =
            (1..=cell.row).map(|height| cell.shifted(0, -height)).take_while(|&above| !level.is_solid(above));
        for (height, above) in (1..).zip(shaft) {
            let edges = [above, above.left(), above.right()]
                .into_iter()
                .filter(|&edge| edge.is_on_the_screen() && !level.is_solid(edge));
            for edge in edges {
                let fall = &mut falls[index_of(edge)];
                *fall = (*fall).min(height * FRAMES_TO_FALL_ONE_CELL);
            }
        }
    }
    falls.into_iter().enumerate().filter(|&(_, fall)| fall < NO_WAY).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::game::Outcome;
    use crate::portal::WayOut;

    /// A shaft on the left, and a closed box on its right, far below the ground where Igor stands.
    fn level_with_a_box_beside_a_shaft() -> Level {
        let symbol = |column: i32, row: i32| match (column, row) {
            (0..=2, _) | (_, 0..=4) | (4..=5, 18..=19) => '0',
            _ => '1',
        };
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row)))
            .collect();
        Level::parse(&format!("<plateformes>{tiles}</plateformes>")).unwrap()
    }

    /// Without its fruits, this level is the one of the test of the footsteps.
    #[test]
    fn igor_leaps_to_a_far_ledge_among_the_enemies() {
        let level = Level::load(Path::new("../games/grotte-des-heros/src/levels/adv_puits/12.lvl")).unwrap();
        let entrance = "level 12 options - igor 322.8 -201.0 speed 0.0 0.0 facing 1.0 falling_from 100.0 shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 0 rolls 0 shake 0.0 0.0 0.0 bombs_at_once 3";
        let entrance = entrance.parse().unwrap();
        let scouting = Scouting::of(&level, entrance, Tricks { leaps_to_far_ledges: true, ..Tricks::NONE });

        let ways = scouting.run(Purpose::FarLedge(0), Game::start(&level, entrance), &[]);

        assert!(!ways.is_empty());
        for (_, keys) in ways {
            let mut game = Game::start(&level, entrance);
            for keys in keys {
                game.play(keys);
            }
            assert_eq!(game.outcome(), Outcome::Playing);
            assert_eq!(game.igor_position().cell(), Cell { column: 6, row: 16 });
        }
    }

    #[test]
    fn a_bomb_dropped_from_the_edge_of_a_shaft_threatens_whoever_is_in_a_box_beside_it() {
        let level = level_with_a_box_beside_a_shaft();
        let paths = Paths::of(&level, WayOut::Bottom, true);
        let blasts = BlastsThroughWalls::learnt(&paths, &level);
        let paths = paths.with_insight(blasts);
        let in_the_box = Cell { column: 4, row: 19 };
        let at = |column: i32| Cell { column, row: 4 };

        assert!(paths.frames_to_walk(at(3), in_the_box) >= f64::from(NO_WAY));
        assert!(paths.frames_to_threaten(at(3), in_the_box) <= f64::from(FRAMES_TO_FALL_ONE_CELL * 15));
        assert!(paths.frames_to_threaten(at(3), in_the_box) < paths.frames_to_threaten(at(12), in_the_box));
    }
}
