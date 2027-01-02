use fast_game::{BombKind, Cell, EnemyKind, EnemySpawn, Level, LevelError, Position, Ray, Tile};
use std::path::Path;

const BLAST_RADIUS: f64 = 60.0;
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
fn the_first_levels_can_be_played() {
    for number in 0..=6 {
        assert!(official_level(number).is_ok(), "level {number}");
    }
}

/// Further than the edge of a blast, nothing happens.
#[test]
fn a_bomb_opens_the_portal_of_level_6() {
    let portal = official_level(6).unwrap().floating_portal().unwrap();
    let close = Cell { column: 11, row: 7 }.standing_position();
    let far = Cell { column: 11, row: 9 }.standing_position();

    assert!(portal.is_opened_by_a_blast(close, BLAST_RADIUS));
    assert!(!portal.is_opened_by_a_blast(far, BLAST_RADIUS));
}

#[test]
fn a_level_without_enemies_has_an_ambush_to_set_off() {
    let ambush_left = |level: u32, cell: Cell| {
        level_with_the_script_of(level).once_igor_is_in(cell).ambush_to_set_off().is_some()
    };

    assert!(ambush_left(86, Cell { column: 18, row: 19 }));
    assert!(!ambush_left(86, Cell { column: 7, row: 11 }));
}

/// Of the contrée « Le Cénotaphe de Byakuren », whose levels are written for a more recent editor.
fn load_level_of_the_cenotaph(name: &str) -> Result<Level, LevelError> {
    Level::load(
        &Path::new("../games/cenotaphe/src/levels/deepnight")
            .join(format!("Dimension 10 - Le Cénotaphe de Byakuren/{name}.lvl")),
    )
}

fn level_of_the_cenotaph(name: &str) -> Level {
    load_level_of_the_cenotaph(name).unwrap()
}

#[test]
fn the_players_name_the_fruits_in_their_own_levels() {
    let level = level_of_the_cenotaph("01 - Défi de la cerise");

    let fruits: Vec<&EnemySpawn> =
        level.enemies().iter().filter(|spawn| spawn.kind != EnemyKind::Spear).collect();
    assert_eq!(fruits, [&EnemySpawn { kind: EnemyKind::Cherry, cell: Cell { column: 9, row: 23 } }]);
    assert_eq!(level.enemies().len(), 13);
}

#[test]
fn some_rays_disarm_igor_and_others_throw_everybody() {
    let cherry = level_of_the_cenotaph("01 - Défi de la cerise");
    let strawberry = level_of_the_cenotaph("02 - Défi de la fraise");

    assert_eq!(cherry.tile_at(Cell { column: 9, row: 7 }), Tile::Ray(Ray::Disarmament));
    assert_eq!(strawberry.tile_at(Cell { column: 4, row: 4 }), Tile::Ray(Ray::Bumper));
    assert_eq!(strawberry.tile_at(Cell { column: 5, row: 4 }), Tile::Ray(Ray::Teleporter));
}

/// Seen in the real game, which usually joins the teleporters of the same shape.
#[test]
fn the_script_of_a_room_says_where_its_teleporters_lead() {
    let strawberry = level_of_the_cenotaph("02 - Défi de la fraise");

    let exit_after = |column: i32, row: i32| {
        let cell = Cell { column, row };
        let entrance = strawberry.teleporter_at(cell).unwrap();
        strawberry.possible_exits(entrance, cell).iter().map(|exit| exit.place).collect::<Vec<Position>>()
    };
    assert_eq!(exit_after(5, 4), [Position { x: 170.0, y: 159.0 }]);
    assert_eq!(exit_after(8, 7), [Position { x: 110.0, y: 119.0 }]);
    assert_eq!(exit_after(19, 24), [Position { x: 230.0, y: 439.0 }]);
}

#[test]
fn a_room_that_swaps_the_keys_or_lets_igor_float_is_refused() {
    let refusal_of = |name: &str| load_level_of_the_cenotaph(name).unwrap_err();

    assert_eq!(refusal_of("05 - Défi final"), LevelError::NotSupported("script invertControls".into()));
    assert_eq!(refusal_of("06 - Chute libre"), LevelError::NotSupported("script invertControls".into()));
}

/// Of the contrée « La Grotte des Héros », which gives other names to some fruits.
fn level_of_the_grotte(number: u32) -> Level {
    Level::load(Path::new(&format!("../games/grotte-des-heros/src/levels/adv_puits/{number:02}.lvl")))
        .unwrap()
}

#[test]
fn some_fruits_have_two_names() {
    let fruits_of_level_12: Vec<EnemyKind> =
        level_of_the_grotte(12).enemies().iter().map(|spawn| spawn.kind).collect();

    assert!(fruits_of_level_12.contains(&EnemyKind::Crawler));
    assert!(fruits_of_level_12.contains(&EnemyKind::WalkingBomb));
    assert!(fruits_of_level_12.contains(&EnemyKind::Saw));
    assert!(level_of_the_grotte(4).enemies().iter().any(|spawn| spawn.kind == EnemyKind::Whale));
}

#[test]
fn nobody_knows_what_happens_where_the_script_hides_an_enemy() {
    let level = level_of_the_grotte(3);

    assert!(level.has_a_secret_near(Cell { column: 3, row: 14 }));
    assert!(!level.has_a_secret_near(Cell { column: 4, row: 14 }));
}

/// Of the contrée « La Citadelle du Jugement ».
fn level_of_the_citadelle(number: u32) -> Level {
    Level::load(Path::new(&format!("../games/citadelle-du-jugement/src/levels/adv_puits/{number:02}.lvl")))
        .unwrap()
}

#[test]
fn every_level_of_the_citadelle_can_be_played() {
    assert_eq!((0..=20).map(|number| level_of_the_citadelle(number).enemies().len()).min(), Some(7));
}

/// It only closes the bottom of the level with the option Ninjutsu, which the contrée does not offer.
#[test]
fn the_script_for_ninjutsu_changes_nothing_without_the_option() {
    assert_eq!(level_of_the_citadelle(0).tile_at(Cell { column: 8, row: 24 }), Tile::Open);
}

#[test]
fn the_script_of_a_contree_opens_a_portal_once_the_enemies_are_dead() {
    let portal = level_of_the_citadelle(20).floating_portal().unwrap();

    assert_eq!(portal.place, Cell { column: 1, row: 14 });
    assert!(!portal.is_opened_by(Cell { column: 1, row: 14 }, false));
    assert!(portal.is_opened_by(Cell { column: 9, row: 2 }, true));
}

/// The scripts of the contrées can do anything: what nobody has compared with the real game is not played.
#[test]
fn a_level_whose_script_does_something_unknown_is_refused() {
    let with_the_script = |script: &str| {
        let level = std::fs::read_to_string("../games/grotte-des-heros/src/levels/adv_puits/01.lvl").unwrap();
        let (before, rest) = level.split_once("<script type=\"new\">").unwrap();
        let (_, after) = rest.split_once("</script>").unwrap();
        Level::parse(&format!("{before}<script type=\"new\">{script}</script>{after}")).map(|_| ())
    };

    assert_eq!(with_the_script("birth() { mc(x=1, y=2, n=\"$torch\"); }"), Ok(()));
    assert_eq!(
        with_the_script("timer(t=5) { add(x=1, y=2, type=0); }"),
        Err(LevelError::NotSupported("script add".into()))
    );
}

#[test]
fn the_official_game_does_not_know_the_actions_of_a_contree() {
    let level = std::fs::read_to_string("../games/grotte-des-heros/src/levels/adv_puits/01.lvl").unwrap();

    assert_eq!(Level::parse(&level).unwrap_err(), LevelError::NotSupported("script darkness".into()));
}

/// The temple keeps the ball of fire away, then a portal takes Igor.
#[test]
fn the_last_level_of_the_grotte_is_refused() {
    let temple = Path::new("../games/grotte-des-heros/src/levels/adv_puits/21.lvl");

    assert_eq!(Level::load(temple).unwrap_err(), LevelError::NotSupported("script ctrigger".into()));
}

#[test]
fn the_script_of_an_order_digs_a_way_out_once_the_enemies_are_dead() {
    let orders = Path::new("../hammerfest-tas/games/derniers-ordres/src/levels/deepnight");
    let level = Level::load(&orders.join("82.3/01.lvl")).unwrap();
    let plug = Cell { column: 17, row: 15 };

    assert_eq!(level.tile_at(plug), Tile::Wall);
    assert_eq!(level.once_cleared().tile_at(plug), Tile::Open);
}
