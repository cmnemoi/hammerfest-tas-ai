use fast_game::{BombKind, Cell, EnemyKind, EnemySpawn, Level, LevelError, Ray, Tile};
use std::path::Path;

const LEVELS: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure";

fn official_level(number: u32) -> Result<Level, LevelError> {
    Level::load(&Path::new(LEVELS).join(format!("level{number:03}.lvl")))
}

fn level_drawn_with(symbols: &str) -> Result<Level, LevelError> {
    level_drawn_with_script(symbols, "")
}

fn level_drawn_with_script(symbols: &str, script: &str) -> Result<Level, LevelError> {
    Level::parse(&format!("{script}</script><plateformes>{symbols}</plateformes>"))
}

/// Its other parts may need rules that have not been written yet.
fn level_with_the_script_of(number: u32) -> Level {
    let text = std::fs::read_to_string(Path::new(LEVELS).join(format!("level{number:03}.lvl"))).unwrap();
    let script = &text[text.find("<script").unwrap()..text.find("</script>").unwrap()];
    level_drawn_with_script(&"0".repeat(500), script).unwrap()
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

#[test]
fn level_33_keeps_its_floor_for_those_who_do_not_have_its_key() {
    let level = official_level(33).unwrap();

    assert_eq!(level.once_cleared().tile_at(Cell { column: 12, row: 20 }), Tile::Ground);
}

#[test]
fn level_53_opens_its_floor_and_walls_the_hole_once_its_enemies_are_gone() {
    let level = level_with_the_script_of(53);

    assert_eq!(level.once_cleared().tile_at(Cell { column: 9, row: 21 }), Tile::Open);
    assert_eq!(level.once_cleared().tile_at(Cell { column: 7, row: 23 }), Tile::Ground);
    assert_eq!(level.tile_at(Cell { column: 7, row: 23 }), Tile::Open);
}

#[test]
fn level_75_builds_a_platform_as_soon_as_it_begins() {
    let level = level_with_the_script_of(75);

    assert_eq!(level.tile_at(Cell { column: 9, row: 7 }), Tile::Ground);
    assert!(level.spot(Cell { column: 9, row: 7 }).is_top_of_a_platform);
}

#[test]
fn level_75_opens_the_floor_under_igor_as_soon_as_he_arrives_then_closes_it_above_him() {
    let level = level_with_the_script_of(75);
    let (floor, ceiling) = (Cell { column: 9, row: 7 }, Cell { column: 9, row: 6 });
    let under_the_floor = Cell { column: 9, row: 8 };

    let open = level.once_igor_is_in(ceiling);
    let closed = open.once_igor_is_in(under_the_floor);

    assert_eq!(open.tile_at(floor), Tile::Open);
    assert_eq!(open.tile_at(ceiling), Tile::Open);
    assert_eq!(closed.tile_at(ceiling), Tile::Ground);
}

#[test]
fn a_floor_that_igor_has_opened_does_not_open_again() {
    let level = level_with_the_script_of(75);
    let ceiling = Cell { column: 9, row: 6 };
    let under_the_floor = Cell { column: 9, row: 8 };

    let closed = level.once_igor_is_in(ceiling).once_igor_is_in(under_the_floor);

    assert_eq!(closed.once_igor_is_in(ceiling).tile_at(ceiling), Tile::Ground);
}

#[test]
fn what_igor_has_moved_stays_moved_once_the_enemies_are_gone() {
    let level = level_with_the_script_of(75);

    let end = level.once_igor_is_in(Cell { column: 9, row: 6 }).once_cleared();

    assert_eq!(end.tile_at(Cell { column: 9, row: 7 }), Tile::Open);
    assert_eq!(end.tile_at(Cell { column: 9, row: 17 }), Tile::Open);
}

#[test]
fn a_place_that_moves_platforms_is_not_a_secret() {
    let level = level_with_the_script_of(75);

    assert!(!level.has_a_secret_near(Cell { column: 9, row: 6 }));
}

#[test]
fn places_that_only_show_a_message_or_an_item_are_not_secrets() {
    let level_35 = level_with_the_script_of(35);
    let level_57 = level_with_the_script_of(57);

    assert!(!level_35.has_a_secret_near(Cell { column: 0, row: 20 }));
    assert!(!level_57.has_a_secret_near(Cell { column: 13, row: 0 }));
}

#[test]
fn a_place_that_gives_a_known_object_is_not_a_secret() {
    let level_84 = level_with_the_script_of(84);

    assert!(!level_84.has_a_secret_near(Cell { column: 1, row: 6 }));
}

#[test]
fn a_place_that_gives_an_object_with_unknown_effects_is_a_secret() {
    let script = r#"<![CDATA[<$t_pos $x="1" $y="6" $d="1"><$e_spec $i="64" $x="1" $y="1"/></$t_pos>]]>"#;
    let level = level_drawn_with_script(&"0".repeat(500), script).unwrap();

    assert!(level.has_a_secret_near(Cell { column: 1, row: 6 }));
}

#[test]
fn a_place_that_only_opens_a_portal_is_not_a_secret() {
    let level_97 = level_with_the_script_of(97);

    assert!(!level_97.has_a_secret_near(Cell { column: 16, row: 3 }));
}

#[test]
fn a_platform_added_without_a_kind_is_made_of_ground() {
    let script =
        r#"<![CDATA[<$t_option $n="deluxe"><$e_add $x1="19" $x2="19" $y1="11" $y2="12"/></$t_option>]]>"#;
    let level = level_drawn_with_script(&"0".repeat(500), script).unwrap();

    assert_eq!(level.tile_at(Cell { column: 19, row: 11 }), Tile::Ground);
}

#[test]
fn the_three_levels_after_the_bat_can_be_played() {
    for number in 101..=103 {
        assert!(official_level(number).is_ok(), "level {number}");
    }
}

#[test]
fn a_level_without_enemies_has_an_ambush_to_set_off() {
    let ambush_left = |level: u32, cell: Cell| {
        level_with_the_script_of(level).once_igor_is_in(cell).ambush_to_set_off().is_some()
    };

    assert!(ambush_left(86, Cell { column: 18, row: 19 }));
    assert!(!ambush_left(86, Cell { column: 7, row: 11 }));
}
