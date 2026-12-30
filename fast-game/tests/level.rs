use fast_game::{BombKind, Cell, EnemyKind, EnemySpawn, Level, LevelError, Ray, Tile};
use std::path::Path;

const LEVELS: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure";

fn official_level(number: u32) -> Result<Level, LevelError> {
    Level::load(&Path::new(LEVELS).join(format!("level{number:03}.lvl")))
}

fn level_drawn_with(symbols: &str) -> Result<Level, LevelError> {
    Level::parse(&format!("<plateformes>{symbols}</plateformes>"))
}

#[test]
fn level_10_has_three_cherries_and_an_orange_on_its_lower_platform() {
    let level = official_level(10).unwrap();

    let spawn = |kind, column| EnemySpawn { kind, cell: Cell { column, row: 19 } };
    assert_eq!(
        level.enemies(),
        [
            spawn(EnemyKind::Cherry, 11),
            spawn(EnemyKind::Cherry, 7),
            spawn(EnemyKind::Cherry, 14),
            spawn(EnemyKind::Orange, 9),
        ]
    );
}

#[test]
fn a_platform_under_another_one_is_a_wall() {
    let first_column = "0000000110000000000000000";
    let level = level_drawn_with(&(first_column.to_owned() + &"0".repeat(475))).unwrap();

    assert_eq!(level.tile_at(Cell { column: 0, row: 7 }), Tile::Ground);
    assert_eq!(level.tile_at(Cell { column: 0, row: 8 }), Tile::Wall);
}

#[test]
fn the_sides_and_the_bottom_are_outside_but_the_sky_is_open() {
    let level = level_drawn_with(&"0".repeat(500)).unwrap();

    assert_eq!(level.tile_at(Cell { column: -1, row: 5 }), Tile::Outside);
    assert_eq!(level.tile_at(Cell { column: 20, row: 5 }), Tile::Outside);
    assert_eq!(level.tile_at(Cell { column: 5, row: 25 }), Tile::Outside);
    assert_eq!(level.tile_at(Cell { column: 5, row: -8 }), Tile::Open);
}

#[test]
fn the_sky_stays_open_beyond_the_sides() {
    let level = level_drawn_with(&"0".repeat(500)).unwrap();

    assert_eq!(level.tile_at(Cell { column: -1, row: -1 }), Tile::Open);
}

#[test]
fn nobody_can_stand_on_a_platform_of_the_top_row() {
    let level = level_drawn_with(&("1".to_owned() + &"0".repeat(499))).unwrap();

    assert_eq!(level.tile_at(Cell { column: 0, row: 0 }), Tile::Wall);
}

#[test]
fn a_level_whose_rules_are_missing_is_refused_instead_of_being_played_wrong() {
    let ray_of_an_unknown_color = "A".to_owned() + &"0".repeat(499);

    assert_eq!(
        level_drawn_with(&ray_of_an_unknown_color).unwrap_err(),
        LevelError::NotSupported("ray A".to_owned())
    );
}

#[test]
fn a_level_cut_short_is_refused() {
    assert_eq!(level_drawn_with("0110").unwrap_err(), LevelError::WrongTileCount(4));
}

#[test]
fn the_rays_of_a_level_are_named_in_its_file() {
    let level = official_level(12).unwrap();

    assert_eq!(level.tile_at(Cell { column: 0, row: 17 }), Tile::Ray(Ray::Teleporter));
    assert_eq!(level.tile_at(Cell { column: 14, row: 15 }), Tile::Ray(Ray::Bombs(BombKind::Blue)));
}

#[test]
fn level_12_opens_its_floor_once_its_enemies_are_gone() {
    let level = official_level(12).unwrap();
    let plug = Cell { column: 9, row: 21 };

    assert_eq!(level.tile_at(plug), Tile::Ground);
    assert_eq!(level.once_cleared().tile_at(plug), Tile::Open);
}
