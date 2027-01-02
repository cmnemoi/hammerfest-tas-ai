mod file;
mod script;
mod teleporter;
mod terrain;

use crate::bomb::BombKind;
use crate::contrees::{Contree, Fixes, OFFICIAL_GAME};
use crate::dice::Dice;
use crate::geometry::{COLUMNS, Cell, Position, ROWS};
use crate::igor::sizes::Pictures;
use crate::portal::FloatingPortal;
use crate::spear::Spear;
pub use script::ScriptedObject;
use script::{Passage, Script, TileChange};
use std::{fmt, iter, path::Path};
pub use teleporter::{Exit, Teleporter};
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
    /// Leads to another world. Its rules have not been written yet.
    Portal,
    /// Takes his bombs from Igor, until he crosses a ray that gives some.
    Disarmament,
    /// Throws whoever goes through it.
    Bumper,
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
    WalkingBomb,
    Pear,
    Apricot,
    SmallApricot,
    Lychee,
    PeeledLychee,
    Strawberry,
    Kiwi,
    Whale,
    Pineapple,
    Crawler,
    Raspberry,
    Spear,
    Saw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub cell: Cell,
}

#[derive(Clone, Debug)]
pub struct Level {
    contree: &'static Contree,
    tiles: Tiles,
    terrain: Terrain,
    enemies: Vec<EnemySpawn>,
    spears: Vec<Spear>,
    places_for_the_treasure: Vec<Position>,
    portals: usize,
    teleporters: Vec<Teleporter>,
    script: Script,
    after_each_passage: Vec<(Passage, Level)>,
    once_cleared: Option<Box<Level>>,
}

#[derive(Clone, Debug)]
pub struct Tiles([[Tile; ROWS]; COLUMNS]);

impl Level {
    pub fn load(path: &Path) -> Result<Level, LevelError> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| LevelError::Unreadable(format!("{}: {error}", path.display())))?;
        Level::parse_in(Contree::of(path), &text)
    }

    /// A level of the official game.
    pub fn parse(text: &str) -> Result<Level, LevelError> {
        Level::parse_in(&OFFICIAL_GAME, text)
    }

    fn parse_in(contree: &'static Contree, text: &str) -> Result<Level, LevelError> {
        let mut tiles = file::read_tiles(text)?;
        turn_covered_platforms_into_walls(&mut tiles);
        let tiles = Tiles(tiles);
        let mut level = Level {
            contree,
            terrain: Terrain::of(&tiles),
            teleporters: teleporter::find_all(&tiles),
            portals: tiles.count_portals(),
            tiles,
            enemies: file::read_enemies(text)?,
            spears: Vec::new(),
            places_for_the_treasure: file::read_places_for_the_treasure(text)?,
            script: file::read_script(text, contree)?,
            after_each_passage: Vec::new(),
            once_cleared: None,
        };
        let changes_at_the_start = std::mem::take(&mut level.script.changes_at_the_start);
        level.change(&changes_at_the_start);
        level.spears = level.plant_the_spears();
        level.foresee_its_changes();
        Ok(level)
    }

    fn foresee_its_changes(&mut self) {
        let now = self.clone();
        let changes_at_the_end = &now.script.changes_at_the_end;
        if !changes_at_the_end.is_empty() {
            let script = Script { changes_at_the_end: Vec::new(), ..now.script.clone() };
            self.once_cleared = Some(Box::new(now.changed(changes_at_the_end, script)));
        }
        let after = |(index, passage): (usize, &Passage)| {
            let mut script = now.script.clone();
            script.passages.remove(index);
            (passage.clone(), now.changed(&passage.changes, script))
        };
        self.after_each_passage = now.script.passages.iter().enumerate().map(after).collect();
    }

    fn changed(&self, changes: &[TileChange], what_is_left_to_happen: Script) -> Level {
        let mut level = Level { script: what_is_left_to_happen, ..self.clone() };
        level.change(changes);
        level.foresee_its_changes();
        level
    }

    /// What Igor sets off first by being in a cell, and the same level after that.
    pub fn passage_near(&self, cell: Cell) -> Option<&(Passage, Level)> {
        self.after_each_passage.iter().find(|(passage, _)| passage.is_near(cell))
    }

    /// The same level after what Igor sets off by being in a cell.
    pub fn once_igor_is_in(&self, cell: Cell) -> &Level {
        self.passage_near(cell).map_or(self, |(_, level)| level.once_igor_is_in(cell))
    }

    /// Where Igor has to go when the level starts without its enemies, and the same level after that.
    pub fn ambush_to_set_off(&self) -> Option<&(Passage, Level)> {
        let mut ambushes = self.after_each_passage.iter().filter(|(passage, _)| !passage.ambush.is_empty());
        ambushes.next().filter(|_| self.enemies.is_empty())
    }

    /// The same level with the platforms that only appear when Igor comes near them.
    pub fn with_its_hidden_platforms(&self) -> &Level {
        let harmless = self.after_each_passage.iter().find(|(passage, _)| passage.ambush.is_empty());
        harmless.map_or(self, |(_, level)| level.with_its_hidden_platforms())
    }

    /// The same level after its last enemy: some platforms may be missing.
    pub fn once_cleared(&self) -> &Level {
        self.once_cleared.as_deref().unwrap_or(self)
    }

    /// Igor walks in it as if they were all still there.
    pub fn without_its_fruits(&self) -> Level {
        Level { enemies: Vec::new(), once_cleared: None, ..self.clone() }
    }

    fn plant_the_spears(&self) -> Vec<Spear> {
        let spears = self.enemies.iter().filter(|spawn| spawn.kind == EnemyKind::Spear);
        spears.map(|spawn| Spear::planted_in(spawn.cell, self)).collect()
    }

    fn change(&mut self, changes: &[TileChange]) {
        for &TileChange { cell, tile } in changes {
            if !tile.is_solid() && self.tile_at(cell).is_solid() {
                self.uncover_the_platform_under(cell);
            }
            self.put(tile, cell);
        }
    }

    fn uncover_the_platform_under(&mut self, cell: Cell) {
        if self.tile_at(cell.below()) == Tile::Wall {
            self.put(Tile::Ground, cell.below());
        }
    }

    fn put(&mut self, tile: Tile, cell: Cell) {
        self.tiles.0[cell.column as usize][cell.row as usize] = tile;
        self.terrain.change_platform(cell, tile == Tile::Ground);
    }

    pub fn teleporter_at(&self, cell: Cell) -> Option<Teleporter> {
        let is_a_way_in = self.tile_at(cell) == Tile::Ray(Ray::Teleporter);
        self.teleporters.iter().copied().find(|teleporter| is_a_way_in && teleporter.contains(cell))
    }

    /// The cells of the other teleporters that may lead to this cell of a teleporter.
    pub fn ways_into(&self, exit: Teleporter, cell: Cell) -> impl Iterator<Item = Cell> {
        let leads_here = move |entrance: Teleporter, way_in: Cell| {
            let exits = self.possible_exits(entrance, way_in);
            exits.iter().any(|possible| possible.teleporter == exit && possible.place.cell() == cell)
        };
        let others = self.teleporters.iter().copied().filter(move |&other| other != exit);
        others.flat_map(move |other| {
            other
                .cells()
                .filter(move |&way_in| self.teleporter_at(way_in).is_some() && leads_here(other, way_in))
        })
    }

    /// The game chooses where each lit teleporter leads, only to light the other one up too.
    pub fn light_teleporters_up(&self, igor: Position, dice: &mut Dice) {
        for &teleporter in self.teleporters.iter().filter(|teleporter| teleporter.is_lit_by(igor)) {
            self.exit_of(teleporter, teleporter.first_cell(), dice);
        }
    }

    pub fn portals(&self) -> usize {
        self.portals
    }

    pub fn floating_portal(&self) -> Option<FloatingPortal> {
        self.script.floating_portal
    }

    pub fn is_near_the_door_of_the_boss(&self, cell: Cell) -> bool {
        self.script.door_of_the_boss.is_some_and(|(door, reach)| door.distance_to(cell) <= reach)
    }

    pub fn is_near_the_elevator(&self, cell: Cell) -> bool {
        self.script.elevator.is_some_and(|(elevator, reach)| elevator.distance_to(cell) <= reach)
    }

    pub fn has_a_prison_to_blow_up(&self, center: Position, radius: f64) -> bool {
        self.script.prison.is_some_and(|prison| prison.standing_position().distance_to(center) <= radius)
    }

    /// The cycles before each one is hung.
    pub fn torches(&self) -> &[f64] {
        &self.script.torches
    }

    pub fn has_a_glint(&self) -> bool {
        self.script.has_a_glint
    }

    pub fn exit_of(&self, entrance: Teleporter, cell: Cell, dice: &mut Dice) -> Option<Exit> {
        let usual_exit = teleporter::choose_exit(entrance, cell, &self.teleporters, dice);
        self.linked_exit_of(entrance, cell).or(usual_exit)
    }

    pub fn possible_exits(&self, entrance: Teleporter, cell: Cell) -> Vec<Exit> {
        match self.linked_exit_of(entrance, cell) {
            Some(exit) => vec![exit],
            None => teleporter::possible_exits(entrance, cell, &self.teleporters),
        }
    }

    /// The script of a contrée may say where a teleporter leads, whatever its shape. The game still rolls the dice
    /// as if it did not.
    fn linked_exit_of(&self, entrance: Teleporter, way_in: Cell) -> Option<Exit> {
        let &(_, exit) = self.script.links.iter().find(|&&(cell, _)| entrance.contains(cell))?;
        self.teleporters
            .iter()
            .find(|teleporter| teleporter.contains(exit))
            .map(|exit| exit.let_out_whoever_enters(entrance, way_in))
    }

    pub fn cycles_before_the_ball_of_fire(&self) -> Option<f64> {
        self.script.cycles_before_the_ball_of_fire
    }

    pub fn has_a_secret_near(&self, cell: Cell) -> bool {
        self.script.secrets_near.iter().any(|&(secret, distance)| secret.distance_to(cell) <= distance)
    }

    pub fn has_a_secret_to_blow_up(&self, center: Position, radius: f64) -> bool {
        let is_blown_up = |secret: &Cell| secret.standing_position().distance_to(center) <= radius;
        self.script.secrets_to_blow_up.iter().any(is_blown_up)
    }

    pub fn spears(&self) -> &[Spear] {
        &self.spears
    }

    /// Where an object that appears in a cell ends up.
    pub fn landing_place(&self, cell: Cell) -> Position {
        let mut cells_below = iter::successors(Some(cell), |above| Some(above.below()))
            .take_while(|below| below.is_on_the_screen());
        cells_below.find(|above| self.is_solid(above.below())).unwrap_or(cell).standing_position()
    }

    /// The number of each pair, and where it appears.
    pub fn glasses(&self) -> &[(u32, Cell)] {
        &self.script.glasses
    }

    pub fn objects_of_the_script(&self) -> &[ScriptedObject] {
        &self.script.objects
    }

    /// The bugs of the official game that its contrée corrects.
    pub fn pictures_of_igor(&self) -> &'static Pictures {
        self.contree.igor
    }

    pub fn fixes(&self) -> Fixes {
        self.contree.fixes
    }

    pub fn objects_at_the_start(&self) -> &[ScriptedObject] {
        &self.script.objects_at_the_start
    }

    pub fn places_for_the_treasure(&self) -> &[Position] {
        &self.places_for_the_treasure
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

    /// Going up.
    pub fn first_free_cell_from(&self, mut cell: Cell) -> Cell {
        while self.is_ground(cell) {
            cell = cell.above();
        }
        cell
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
    /// A portal fills several cells next to each other.
    fn count_portals(&self) -> usize {
        let is_portal = |cell: Cell| self.at(cell) == Tile::Ray(Ray::Portal);
        let cells = (0..COLUMNS * ROWS)
            .map(|index| Cell { column: (index / ROWS) as i32, row: (index % ROWS) as i32 });
        cells.filter(|cell| is_portal(*cell) && !is_portal(cell.left()) && !is_portal(cell.above())).count()
    }

    fn wall_height(&self, foot: Cell) -> Option<i32> {
        (0..HIGHEST_CLIMB).find(|&height| !self.at(foot.shifted(0, -height)).is_solid())
    }

    pub fn drawn_at(&self, cell: Cell) -> Option<Tile> {
        self.0.get(usize::try_from(cell.column).ok()?)?.get(usize::try_from(cell.row).ok()?).copied()
    }

    pub fn at(&self, cell: Cell) -> Tile {
        let Ok(column) = usize::try_from(cell.column) else { return outside_unless_above(cell) };
        if column >= COLUMNS {
            return outside_unless_above(cell);
        }
        if cell.row <= 0 {
            // The game never lets anyone stand on the top row, and its rays do nothing.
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
