mod file;
mod teleporter;
mod terrain;

use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::geometry::{COLUMNS, Cell, Position, ROWS};
use std::{fmt, path::Path};
pub use teleporter::Teleporter;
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
    /// A coloured light: characters go through it, and it acts on them.
    Ray(Ray),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ray {
    Teleporter,
    /// Gives Igor another kind of bombs, until the end of the level.
    Bombs(BombKind),
    /// Its rules have not been written yet.
    Unknown,
}

impl Tile {
    pub fn is_solid(self) -> bool {
        !matches!(self, Tile::Open | Tile::Ray(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Cherry,
    Orange,
    Apple,
    Banana,
    Lemon,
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
    teleporters: Vec<Teleporter>,
    script: Script,
    once_cleared: Option<Box<Level>>,
}

/// What happens in a level besides the usual rules.
#[derive(Clone, Debug, Default)]
struct Script {
    /// The platforms that disappear after the last enemy.
    cells_opened_at_the_end: Vec<Cell>,
    /// Places where something happens whose rules have not been written yet.
    secrets_near: Vec<(Cell, f64)>,
    secrets_to_blow_up: Vec<Cell>,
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
        let mut level = Level {
            terrain: Terrain::of(&tiles),
            teleporters: teleporter::find_all(&tiles),
            tiles,
            enemies: file::read_enemies(text)?,
            script: file::read_script(text)?,
            once_cleared: None,
        };
        if !level.script.cells_opened_at_the_end.is_empty() {
            level.once_cleared = Some(Box::new(level.with_its_end_open()));
        }
        Ok(level)
    }

    /// The same level after its last enemy: some platforms may be missing.
    pub fn once_cleared(&self) -> &Level {
        self.once_cleared.as_deref().unwrap_or(self)
    }

    fn with_its_end_open(&self) -> Level {
        let mut open = self.clone();
        for &cell in &self.script.cells_opened_at_the_end {
            open.tiles.0[cell.column as usize][cell.row as usize] = Tile::Open;
            open.terrain.remove_platform(cell);
        }
        open
    }

    pub fn teleporter_at(&self, cell: Cell) -> Option<Teleporter> {
        self.teleporters.iter().copied().find(|teleporter| teleporter.contains(cell))
    }

    /// The cells of the other teleporters that may lead to this cell of a teleporter.
    pub fn ways_into(&self, exit: Teleporter, cell: Cell) -> impl Iterator<Item = Cell> {
        let others = self.teleporters.iter().filter(move |&&other| other != exit);
        others
            .map(move |&other| exit.leads(cell, other))
            .filter(|&entrance| self.teleporter_at(entrance).is_some())
    }

    /// The game chooses where each lit teleporter leads, only to light the other one up too.
    pub fn light_teleporters_up(&self, igor: Position, dice: &mut Dice) {
        for &teleporter in self.teleporters.iter().filter(|teleporter| teleporter.is_lit_by(igor)) {
            self.exit_of(teleporter, dice);
        }
    }

    pub fn exit_of(&self, entrance: Teleporter, dice: &mut Dice) -> Option<Teleporter> {
        teleporter::choose_exit(entrance, &self.teleporters, dice)
    }

    pub fn has_a_secret_near(&self, cell: Cell) -> bool {
        self.script.secrets_near.iter().any(|&(secret, distance)| secret.distance_to(cell) <= distance)
    }

    pub fn has_a_secret_to_blow_up(&self, center: Position, radius: f64) -> bool {
        let is_blown_up = |secret: &Cell| secret.standing_position().distance_to(center) <= radius;
        self.script.secrets_to_blow_up.iter().any(is_blown_up)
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
