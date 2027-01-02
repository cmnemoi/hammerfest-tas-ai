//! Reads the `.lvl` files of the game.

use super::script::Script;
use super::{EnemyKind, EnemySpawn, LevelError, Ray, Tile};
use crate::bomb::BombKind;
use crate::contrees::Contree;
use crate::geometry::{COLUMNS, Cell, Position, ROWS};

/// The levels of the official game name their fruits `bad_cerise`, and the players name them `fruit_cerise`.
const BEFORE_THE_NAME_OF_A_FRUIT: [&str; 2] = ["bad_", "fruit_"];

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
    let rays = read_rays(text);
    let mut tiles = [[Tile::Open; ROWS]; COLUMNS];
    for (index, symbol) in symbols.into_iter().enumerate() {
        tiles[index / ROWS][index % ROWS] = read_tile(symbol, &rays)?;
    }
    Ok(tiles)
}

/// The rays are named in the order of their letters: the first one is A.
fn read_rays(text: &str) -> Vec<Option<Ray>> {
    text.match_indices("<r name")
        .map(|(start, _)| match attribute(&text[start..], "name").ok()? {
            "warp" | "teleport" => Some(Ray::Teleporter),
            "blanc" => Some(Ray::Bombs(BombKind::Classic)),
            "noir" => Some(Ray::Bombs(BombKind::Black)),
            "bleu" => Some(Ray::Bombs(BombKind::Blue)),
            "vert" => Some(Ray::Bombs(BombKind::Green)),
            "portal" => Some(Ray::Portal),
            "nobombs" => Some(Ray::Disarmament),
            "J-O" => Some(Ray::Bumper),
            "rouge" => Some(Ray::Bombs(BombKind::Red)),
            _ => None,
        })
        .collect()
}

fn read_tile(symbol: char, rays: &[Option<Ray>]) -> Result<Tile, LevelError> {
    match symbol {
        '0' => Ok(Tile::Open),
        '1' => Ok(Tile::Ground),
        letter => {
            let number = usize::try_from(letter.to_digit(36).unwrap_or(0)).unwrap_or(0).wrapping_sub(10);
            let ray = rays.get(number).copied().flatten();
            ray.map(Tile::Ray).ok_or_else(|| LevelError::NotSupported(format!("ray {letter}")))
        }
    }
}

pub fn read_script(text: &str, contree: &Contree) -> Result<Script, LevelError> {
    if let Some(script) = between(text, "<script type=\"new\">", "</script>") {
        return Script::read_from_the_recent_editor(script, contree);
    }
    let script = between(text, "<![CDATA[", "]]>").unwrap_or_default();
    Script::read(script)
}

fn read_cell(text: &str, column: &'static str, row: &'static str) -> Result<Cell, LevelError> {
    Ok(Cell { column: read_coordinate(text, column)?, row: read_coordinate(text, row)? })
}

pub fn read_places_for_the_treasure(text: &str) -> Result<Vec<Position>, LevelError> {
    let places = text.match_indices("<effet ").map(|(start, _)| read_cell(&text[start..], "x", "y"));
    places.map(|cell| Ok(cell?.standing_position())).collect()
}

pub fn read_enemies(text: &str) -> Result<Vec<EnemySpawn>, LevelError> {
    text.match_indices("<bad ").map(|(start, _)| read_enemy(&text[start..])).collect()
}

fn read_enemy(text: &str) -> Result<EnemySpawn, LevelError> {
    let name = attribute(text, "id")?;
    let fruit = BEFORE_THE_NAME_OF_A_FRUIT.iter().find_map(|prefix| name.strip_prefix(prefix));
    let kind = match fruit.unwrap_or(name) {
        "cerise" => EnemyKind::Cherry,
        "orange" => EnemyKind::Orange,
        "pomme" => EnemyKind::Apple,
        "banane" => EnemyKind::Banana,
        "citron" => EnemyKind::Lemon,
        "bombe" | "bombino" => EnemyKind::WalkingBomb,
        "poire" => EnemyKind::Pear,
        "abricot" => EnemyKind::Apricot,
        "abricot2" => EnemyKind::SmallApricot,
        "litchi" => EnemyKind::Lychee,
        "fraise" => EnemyKind::Strawberry,
        "kiwi" => EnemyKind::Kiwi,
        "baleine" | "bondissante" => EnemyKind::Whale,
        "ananas" => EnemyKind::Pineapple,
        "framboise" => EnemyKind::Raspberry,
        "crawler" | "blob" => EnemyKind::Crawler,
        "saw" | "scie" => EnemyKind::Saw,
        "spear" | "pic" => EnemyKind::Spear,
        _ => return Err(LevelError::NotSupported(format!("enemy {name}"))),
    };
    Ok(EnemySpawn { kind, cell: read_cell(text, "x", "y")? })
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
