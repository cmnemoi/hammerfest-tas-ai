//! A shortcut makes a level shorter, and the rest of the run goes on as if nothing had changed.

use fast_game::{
    Entrance, Game, Goal, Keys, Level, Outcome, RecordedLevel, Route, Shortcut, ShortcutEffort,
    find_more_shortcuts, find_shortcuts, read_holds,
};

const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 200.0 -201.0 speed 0.0 0.0 facing 1.0 \
    falling_from 380.0 shield 0.0 cycles 0.8 friction 0.8 dice 1662076203 letters 0 rolls 0 shake 0 0 0";
const EFFORT: ShortcutEffort = ShortcutEffort { passes: 1, searches: 2, changes_in_a_search: 2000, seed: 0 };
const ONLY_THE_KNOWN: ShortcutEffort = ShortcutEffort { passes: 0, ..EFFORT };
/// Igor waits on the floor, for nothing, before he walks to the hole. He then falls against the border.
const SLOW: &str = "-*90 R*200";
const FASTER: &str = "-*60 R*200";

#[test]
fn a_shortcut_leads_to_the_same_place_with_the_same_dice() {
    let level = a_floor_with_a_hole_on_the_right();
    let (slow, next) = two_levels(&level, SLOW);

    let shortcuts = find_shortcuts(vec![Some(slow.clone()), Some(next)], Goal::LeaveTheLastLevel, EFFORT);

    let of_the_first_level = shortcuts.iter().find(|shortcut| shortcut.place == 0).unwrap();
    assert!(of_the_first_level.route.frames() < slow.keys.len());
    let usual = leave(&level, slow.entrance, &slow.keys).inheritance();
    let quicker = leave(&level, slow.entrance, &of_the_first_level.route.keys).inheritance();
    assert_eq!(quicker.dice, usual.dice);
}

#[test]
fn another_pass_starts_from_the_shorter_run() {
    let level = a_floor_with_a_hole_on_the_right();
    let frames_after = |passes| -> usize {
        let (slow, next) = two_levels(&level, SLOW);
        let hurried = ShortcutEffort { passes, searches: 1, changes_in_a_search: 20, seed: 0 };
        let mut frames = [slow.keys.len(), next.keys.len()];
        for shortcut in find_shortcuts(vec![Some(slow), Some(next)], Goal::LeaveTheLastLevel, hurried) {
            frames[shortcut.place] = shortcut.route.frames();
        }
        frames.iter().sum()
    };

    assert!(frames_after(10) < frames_after(1));
}

#[test]
fn a_run_ends_in_any_way() {
    let level = a_floor_with_a_hole_on_the_right();
    let entrance = ENTRANCE.parse().unwrap();
    let only_level = RecordedLevel { level: &level, entrance, keys: until_the_exit(&level, entrance, SLOW) };
    let faster = until_the_exit(&level, entrance, FASTER).len();

    let shortcuts = find_shortcuts(vec![Some(only_level)], Goal::LeaveTheLastLevel, EFFORT);

    assert!(shortcuts[0].route.frames() < faster);
}

#[test]
fn a_level_that_the_fast_game_does_not_know_keeps_its_keys() {
    let level = a_floor_with_a_hole_on_the_right();
    let (slow, _) = two_levels(&level, SLOW);

    let shortcuts = find_shortcuts(vec![None, Some(slow), None], Goal::LeaveTheLastLevel, EFFORT);

    assert!(shortcuts.iter().all(|shortcut| shortcut.place == 1));
}

#[test]
fn a_level_that_the_fast_game_plays_otherwise_keeps_its_keys() {
    let level = a_floor_with_a_hole_on_the_right();
    let entrance = ENTRANCE.parse().unwrap();
    let never_left = RecordedLevel { level: &level, entrance, keys: read_holds("-*300").unwrap() };

    assert_eq!(find_shortcuts(vec![Some(never_left)], Goal::LeaveTheLastLevel, EFFORT), []);
}

#[test]
fn the_same_effort_finds_the_same_shortcuts() {
    let level = a_floor_with_a_hole_on_the_right();
    let find = || -> Vec<Shortcut> {
        let (slow, next) = two_levels(&level, SLOW);
        find_shortcuts(vec![Some(slow), Some(next)], Goal::LeaveTheLastLevel, EFFORT)
    };

    assert_eq!(find(), find());
}

#[test]
fn the_quickest_shortcuts_of_several_machines_are_taken_together() {
    let level = a_floor_with_a_hole_on_the_right();
    let (slow, next) = two_levels(&level, SLOW);
    let run = || vec![Some(slow.clone()), Some(next.clone())];
    let found_by = |seed| find_shortcuts(run(), Goal::LeaveTheLastLevel, ShortcutEffort { seed, ..EFFORT });
    let machines = [found_by(1), found_by(2), found_by(3)];

    let together = find_more_shortcuts(run(), Goal::LeaveTheLastLevel, &machines.concat(), ONLY_THE_KNOWN);

    assert!(machines.iter().all(|alone| frames_after(&run(), &together) <= frames_after(&run(), alone)));
}

#[test]
fn the_shortcuts_of_several_passes_are_all_taken_again() {
    let level = a_floor_with_a_hole_on_the_right();
    let (slow, next) = two_levels(&level, SLOW);
    let run = || vec![Some(slow.clone()), Some(next.clone())];
    let many_passes = ShortcutEffort { passes: 10, searches: 1, changes_in_a_search: 20, seed: 0 };
    let known = find_shortcuts(run(), Goal::LeaveTheLastLevel, many_passes);

    let again = find_more_shortcuts(run(), Goal::LeaveTheLastLevel, &known, ONLY_THE_KNOWN);

    assert_eq!(again, known);
}

#[test]
fn a_search_goes_on_from_the_known_shortcuts() {
    let level = a_floor_with_a_hole_on_the_right();
    let (slow, next) = two_levels(&level, SLOW);
    let run = || vec![Some(slow.clone()), Some(next.clone())];
    let hurried = ShortcutEffort { passes: 1, searches: 1, changes_in_a_search: 20, seed: 0 };
    let known = find_shortcuts(run(), Goal::LeaveTheLastLevel, hurried);

    let more = find_more_shortcuts(run(), Goal::LeaveTheLastLevel, &known, EFFORT);

    assert!(frames_after(&run(), &more) < frames_after(&run(), &known));
}

#[test]
fn a_shortcut_that_does_not_work_in_this_run_is_left_out() {
    let level = a_floor_with_a_hole_on_the_right();
    let (slow, next) = two_levels(&level, SLOW);
    let shortcut = |place, holds| Shortcut {
        place,
        route: Route { keys: read_holds(holds).unwrap(), bombs_for_nothing: 0 },
    };
    let never_left = shortcut(0, "-*50");
    let slower = Shortcut { place: 0, route: Route { keys: slow.keys.clone(), bombs_for_nothing: 0 } };
    let in_no_level = shortcut(7, FASTER);

    let taken = find_more_shortcuts(
        vec![Some(slow), Some(next)],
        Goal::LeaveTheLastLevel,
        &[never_left, slower, in_no_level],
        ONLY_THE_KNOWN,
    );

    assert_eq!(taken, []);
}

fn frames_after(run: &[Option<RecordedLevel>], shortcuts: &[Shortcut]) -> usize {
    let mut frames: Vec<usize> = run.iter().flatten().map(|recorded| recorded.keys.len()).collect();
    for shortcut in shortcuts {
        frames[shortcut.place] = shortcut.route.frames();
    }
    frames.iter().sum()
}

fn a_floor_with_a_hole_on_the_right() -> Level {
    let column_with_floor = format!("{}1{}", "0".repeat(5), "0".repeat(19));
    let columns = [column_with_floor.repeat(15), "0".repeat(5 * 25)].concat();
    Level::parse(&format!("<plateformes>{columns}</plateformes>")).unwrap()
}

/// Igor plays the same level twice.
fn two_levels<'level>(level: &'level Level, keys: &str) -> (RecordedLevel<'level>, RecordedLevel<'level>) {
    let entrance: Entrance = ENTRANCE.parse().unwrap();
    let first = RecordedLevel { level, entrance, keys: until_the_exit(level, entrance, keys) };
    let left = leave(level, entrance, &first.keys).inheritance();
    let mut next_entrance = entrance;
    next_entrance.position.x = left.x;
    next_entrance.dice = left.dice;
    next_entrance.facing = left.facing;
    next_entrance.falling_from = left.falling_from;
    let next = RecordedLevel {
        level,
        entrance: next_entrance,
        keys: until_the_exit(level, next_entrance, "-*60 L*40 R*200"),
    };
    (first, next)
}

fn until_the_exit(level: &Level, entrance: Entrance, holds: &str) -> Vec<Keys> {
    let mut keys = read_holds(holds).unwrap();
    let mut game = Game::start(level, entrance);
    let frames = keys.iter().take_while(|&&keys| {
        game.play(keys);
        game.outcome() == Outcome::Playing
    });
    let frames = frames.count() + 1;
    keys.truncate(frames);
    keys
}

fn leave<'level>(level: &'level Level, entrance: Entrance, keys: &[Keys]) -> Game<'level> {
    let mut game = Game::start(level, entrance);
    for &keys in keys {
        game.play(keys);
    }
    assert_eq!(game.outcome(), Outcome::Left);
    game
}
