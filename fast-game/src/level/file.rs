//! Reads the `.lvl` files of the game.

use super::{EnemyKind, EnemySpawn, LevelError, Tile};
use crate::geometry::{COLUMNS, Cell, ROWS};

pub fn read_tiles(text: &str) -> Result<[[Tile; ROWS]; COLUMNS], LevelError> {
    const SECTION: &str = "plateformes";
    let symbols: Vec<char> = between(text, "<plateformes>", "</plateformes>")
        .ok_or(LevelError::MissingSection(SECTION))?
        .chars()
        .filter(|symbol| !symbol.is_whitespace())
        .collect();
    if symbols.len() != COLUMNS * ROWS {
        return Err(LevelError::WrongTileCount(symbols.len()));
    }
    let mut tiles = [[Tile::Open; ROWS]; COLUMNS];
    for (index, symbol) in symbols.into_iter().enumerate() {
        tiles[index / ROWS][index % ROWS] = read_tile(symbol)?;
    }
    Ok(tiles)
}

fn read_tile(symbol: char) -> Result<Tile, LevelError> {
    match symbol {
        '0' => Ok(Tile::Open),
        '1' => Ok(Tile::Ground),
        ray => Err(LevelError::NotSupported(format!("ray {ray}"))),
    }
}

pub fn read_enemies(text: &str) -> Result<Vec<EnemySpawn>, LevelError> {
    text.match_indices("<bad ").map(|(start, _)| read_enemy(&text[start..])).collect()
}

fn read_enemy(text: &str) -> Result<EnemySpawn, LevelError> {
    let kind = match attribute(text, "id")? {
        "bad_cerise" => EnemyKind::Cherry,
        "bad_orange" => EnemyKind::Orange,
        "bad_pomme" => EnemyKind::Apple,
        other => return Err(LevelError::NotSupported(format!("enemy {other}"))),
    };
    let cell = Cell { column: read_coordinate(text, "x")?, row: read_coordinate(text, "y")? };
    Ok(EnemySpawn { kind, cell })
}

fn read_coordinate(text: &str, name: &'static str) -> Result<i32, LevelError> {
    let coordinate: f64 = attribute(text, name)?.parse().map_err(|_| LevelError::MissingSection(name))?;
    Ok(coordinate as i32)
}

fn attribute<'text>(text: &'text str, name: &'static str) -> Result<&'text str, LevelError> {
    between(text, &format!(" {name}=\""), "\"").ok_or(LevelError::MissingSection(name))
}

fn between<'text>(text: &'text str, start: &str, end: &str) -> Option<&'text str> {
    let after_start = &text[text.find(start)? + start.len()..];
    Some(&after_start[..after_start.find(end)?])
}
