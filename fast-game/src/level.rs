mod file;
mod terrain;

use crate::geometry::{COLUMNS, Cell, ROWS};
use std::{fmt, path::Path};
pub use terrain::Spot;
use terrain::Terrain;

const HIGHEST_CLIMB: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Open,
    /// A platform: characters land on it.
    Ground,
    /// A platform right under another one: nothing lands on it.
    Wall,
    Outside,
}

impl Tile {
    pub fn is_solid(self) -> bool {
        self != Tile::Open
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Cherry,
    Orange,
    Apple,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub cell: Cell,
}

#[derive(Clone, Debug)]
pub struct Level {
    tiles: Tiles,
    terrain: Terrain,
    enemies: Vec<EnemySpawn>,
}

#[derive(Clone, Debug)]
pub struct Tiles([[Tile; ROWS]; COLUMNS]);

impl Level {
    pub fn load(path: &Path) -> Result<Level, LevelError> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| LevelError::Unreadable(format!("{}: {error}", path.display())))?;
        Level::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Level, LevelError> {
        let mut tiles = file::read_tiles(text)?;
        turn_covered_platforms_into_walls(&mut tiles);
        let tiles = Tiles(tiles);
        Ok(Level { terrain: Terrain::of(&tiles), tiles, enemies: file::read_enemies(text)? })
    }

    pub fn enemies(&self) -> &[EnemySpawn] {
        &self.enemies
    }

    pub fn tile_at(&self, cell: Cell) -> Tile {
        self.tiles.at(cell)
    }

    pub fn spot(&self, cell: Cell) -> Spot {
        self.terrain.at(cell)
    }

    pub fn is_ground(&self, cell: Cell) -> bool {
        self.tile_at(cell) == Tile::Ground
    }

    pub fn is_solid(&self, cell: Cell) -> bool {
        self.tile_at(cell).is_solid()
    }

    /// The number of solid cells above each other, unless the wall is too high to be climbed.
    pub fn wall_height(&self, foot: Cell) -> Option<i32> {
        self.tiles.wall_height(foot)
    }
}

impl Tiles {
    fn wall_height(&self, foot: Cell) -> Option<i32> {
        (0..HIGHEST_CLIMB).find(|&height| !self.at(foot.shifted(0, -height)).is_solid())
    }

    pub fn at(&self, cell: Cell) -> Tile {
        let Ok(column) = usize::try_from(cell.column) else { return outside_unless_above(cell) };
        if column >= COLUMNS {
            return outside_unless_above(cell);
        }
        if cell.row <= 0 {
            // The game never lets anyone stand on the top row.
            return if self.0[column][0].is_solid() { Tile::Wall } else { Tile::Open };
        }
        self.0[column].get(cell.row as usize).copied().unwrap_or(Tile::Outside)
    }
}

fn outside_unless_above(cell: Cell) -> Tile {
    if cell.row < 0 { Tile::Open } else { Tile::Outside }
}

fn turn_covered_platforms_into_walls(tiles: &mut [[Tile; ROWS]; COLUMNS]) {
    for column in tiles {
        for row in 1..ROWS {
            if column[row].is_solid() && column[row - 1].is_solid() {
                column[row] = Tile::Wall;
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevelError {
    Unreadable(String),
    MissingSection(&'static str),
    WrongTileCount(usize),
    /// A rule of this level has not been written yet: playing it would give wrong results.
    NotSupported(String),
}

impl fmt::Display for LevelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LevelError::Unreadable(reason) => write!(formatter, "cannot read the level: {reason}"),
            LevelError::MissingSection(name) => write!(formatter, "the level has no {name}"),
            LevelError::WrongTileCount(count) => {
                write!(formatter, "the level has {count} tiles instead of {}", COLUMNS * ROWS)
            }
            LevelError::NotSupported(feature) => write!(formatter, "not supported yet: {feature}"),
        }
    }
}

impl std::error::Error for LevelError {}
