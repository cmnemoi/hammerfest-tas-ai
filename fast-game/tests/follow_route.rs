//! The program that tells what happens along a route, for the check of the plans.

use std::io::Write;
use std::process::{Command, Stdio};

const LEVEL_10: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 \
    cycles 0.800328458614617 friction 0.800746282009275 dice 1662076203 letters 1 rolls 5 \
    shake 2.3892508140906 1.5 11.2";

#[test]
fn it_tells_where_igor_is_at_each_frame() {
    let told = follow("R*2");
    let one_step_further = "igor 75.5";

    assert!(told[0].starts_with("igor 70 "), "{told:?}");
    assert!(told[1].starts_with(one_step_further), "{told:?}");
}

#[test]
fn it_tells_what_is_left_to_do() {
    let told = follow("S*4");

    assert!(told[3].ends_with(" classic bombs 1 frozen 0 enemies 4"), "{told:?}");
}

#[test]
fn it_ends_with_the_outcome() {
    assert_eq!(follow("R*2").last().unwrap(), "playing");
    assert_eq!(follow("R*90 -*300").last().unwrap(), "died");
}

fn follow(keys: &str) -> Vec<String> {
    let mut program = Command::new(env!("CARGO_BIN_EXE_follow_route"))
        .arg(LEVEL_10)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    write!(program.stdin.take().unwrap(), "{ENTRANCE}\n{keys}\n").unwrap();
    let told = String::from_utf8(program.wait_with_output().unwrap().stdout).unwrap();
    told.lines().map(str::to_owned).collect()
}
