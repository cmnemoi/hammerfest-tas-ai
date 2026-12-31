//! The fast game reads the plans of analysis/plans, and knows how far a game has followed one.

use std::fs;
use std::path::Path;

use fast_game::{Entrance, Game, Keys, Level, Plan};

const PLANS: &str = "../analysis/plans";
const FRAMES_TO_LAND: usize = 60;

fn plan(steps: &str) -> Plan {
    let beginning = "level = 10\nidea = \"-\"\nrecord_frame = 200\ntarget_frame = 100\n";
    format!("{beginning}{steps}").parse().unwrap()
}

fn step(when: &str, columns: &str, rows: &str, before_frame: usize) -> String {
    format!(
        "[[steps]]\nname = \"{when}\"\nwhen = \"{when}\"\ncolumns = {columns}\nrows = {rows}\nbefore_frame = {before_frame}\n"
    )
}

/// Igor stands on the floor, whose top is the bottom of the row 20.
fn standing_igor(level: &Level) -> Game<'_> {
    let entrance: Entrance =
        "level 10 options nightmare,boost,noeffect igor 70.0 300.0 speed 0.0 0.0 facing 1.0 falling_from 300.0 \
        shield 208.0 cycles 0.8 friction 0.8 dice 1 letters 1 rolls 5 shake 0 0 0"
            .parse()
            .unwrap();
    let mut game = Game::start(level, entrance);
    (0..FRAMES_TO_LAND).for_each(|_| game.play(Keys::default()));
    game
}

fn level_with_a_floor() -> Level {
    let column = "0000000000000000000010000";
    Level::parse(&format!("<plateformes>{}</plateformes>", column.repeat(20))).unwrap()
}

#[test]
fn every_plan_can_be_read() {
    let files = fs::read_dir(Path::new(PLANS)).unwrap().map(|file| file.unwrap().path());
    let plans: Vec<_> = files.filter(|file| file.extension().is_some_and(|kind| kind == "toml")).collect();

    assert!(plans.len() >= 10);
    for file in plans {
        let read = fs::read_to_string(&file).unwrap().parse::<Plan>();
        assert!(read.is_ok(), "{}: {:?}", file.display(), read.err());
    }
}

#[test]
fn a_condition_that_makes_no_sense_is_refused() {
    let text = "level = 10\nidea = \"-\"\nrecord_frame = 2\ntarget_frame = 1\n".to_owned()
        + &step("bombs = 1", "[0, 1]", "[0, 1]", 1);

    assert!(text.parse::<Plan>().is_err());
}

#[test]
fn a_step_is_reached_when_igor_is_there_and_its_conditions_are_met() {
    let level = level_with_a_floor();
    let game = standing_igor(&level);

    assert_eq!(
        plan(&step("enemies == 0 and bombs == 0", "[3, 3]", "[20, 20]", 50)).steps_reached(0, &game),
        1
    );
    assert_eq!(plan(&step("enemies == 0", "[4, 9]", "[20, 20]", 50)).steps_reached(0, &game), 0);
    assert_eq!(plan(&step("enemies == 0", "[3, 3]", "[19, 19]", 50)).steps_reached(0, &game), 0);
    assert_eq!(plan(&step("bombs >= 1", "[3, 3]", "[20, 20]", 50)).steps_reached(0, &game), 0);
}

#[test]
fn a_step_done_otherwise_does_not_prevent_the_next_ones() {
    let level = level_with_a_floor();
    let game = standing_igor(&level);
    let never = step("bombs == 2", "[0, 19]", "[0, 27]", 50);
    let now = step("bomb_kind == classic", "[0, 19]", "[0, 27]", 80);

    assert_eq!(plan(&(never + &now)).steps_reached(0, &game), 2);
}

#[test]
fn a_step_reached_stays_reached() {
    let level = level_with_a_floor();
    let game = standing_igor(&level);

    assert_eq!(plan(&step("bombs == 2", "[0, 19]", "[0, 27]", 50)).steps_reached(1, &game), 1);
}
