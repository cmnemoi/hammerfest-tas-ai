//! Igor reaches milestones that no recorded route shows.

#[path = "support/speedrun.rs"]
mod speedrun;

use fast_game::{Entrance, Game, Level, Milestone, Mission, MissionEffort, Outcome, Route};
use speedrun::level;

const LITTLE_EFFORT: MissionEffort =
    MissionEffort { games_kept: 16, longest_route: 600, searches: 4, seed: 1 };
const MORE_EFFORT: MissionEffort = MissionEffort { games_kept: 64, ..LITTLE_EFFORT };
const LEVEL_10: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.800328458614617 friction 0.800746282009275 dice 1662076203 letters 1 rolls 5 shake 2.3892508140906 1.5 11.2";
const A_PORTAL_OPENS_NEAR_A_CELL: &str = "level 11 options nightmare,boost,noeffect igor 54.9904874164994 -201.0 speed 0.0 0.0 facing -1.0 falling_from 400.0 shield 1.0 cycles 0.800000014879341 friction 0.800000439365285 dice 630718433 letters 4 rolls 4 shake 8.39999909814494 3.0 10.0";
const A_PORTAL_OPENS_AFTER_THE_LAST_ENEMY: &str = "level 74 options nightmare,boost,noeffect igor 386.745384856213 -201.0 speed 0.0 0.0 facing 1.0 falling_from 53.3030191176994 shield 0.0 cycles 0.800000000000001 friction 0.800000000000001 dice 244768183 letters 2 rolls 4 shake 8.4 3.0 10.0 locked_keys D";
const THE_ENEMIES_ARE_FAR_APART: &str = "level 99 options nightmare,boost,noeffect igor 370.0 19.0 speed 0.0 -0.425297837082362 facing -1.0 falling_from - shield 0.0 cycles 0.800000000000001 friction 0.800000000000001 dice 1289743088 letters 2 rolls 4 shake 0.0 0.0 10.0 knocked 19.2 lives 7";

#[test]
fn igor_freezes_enemies_together_then_leaves() {
    let (level, entrance) = entering(LEVEL_10);
    let milestones = [Milestone::Frozen(2), Milestone::Exit];

    let route = quickest_route(&level, entrance, &milestones, LITTLE_EFFORT);

    let games = games_along(&route, &level, entrance);
    assert!(games.iter().any(|game| game.frozen_enemies() >= 2));
    assert_eq!(games.last().unwrap().outcome(), Outcome::Left);
}

#[test]
fn igor_stops_as_soon_as_he_reaches_the_last_milestone() {
    let (level, entrance) = entering(LEVEL_10);

    let route = quickest_route(&level, entrance, &[Milestone::Frozen(2)], LITTLE_EFFORT);

    let games = games_along(&route, &level, entrance);
    let first = games.iter().position(|game| game.frozen_enemies() >= 2).unwrap();
    assert_eq!(first + 1, route.frames());
}

#[test]
fn igor_freezes_enemies_that_are_far_apart() {
    let (level, entrance) = entering(THE_ENEMIES_ARE_FAR_APART);

    let route = quickest_route(&level, entrance, &[Milestone::Frozen(2)], MORE_EFFORT);

    let games = games_along(&route, &level, entrance);
    assert!(games.last().unwrap().frozen_enemies() >= 2);
}

#[test]
fn igor_opens_a_portal_even_when_he_does_not_leave_through_it() {
    for entrance in [A_PORTAL_OPENS_NEAR_A_CELL, A_PORTAL_OPENS_AFTER_THE_LAST_ENEMY] {
        let (level, entrance) = entering(entrance);

        let route = quickest_route(&level, entrance, &[Milestone::PortalOpen], MORE_EFFORT);

        let games = games_along(&route, &level, entrance);
        assert!(games.last().unwrap().is_portal_open());
    }
}

#[test]
fn a_portal_that_does_not_exist_is_refused() {
    let (level, entrance) = entering(LEVEL_10);

    let mission = Mission::new(&level, entrance, vec![Milestone::PortalOpen]);

    assert_eq!(mission.err().unwrap().to_string(), "no portal opens in this level");
}

#[test]
fn igor_goes_through_a_cell_on_his_way() {
    let (level, entrance) = entering(LEVEL_10);
    let start = Game::start(&level, entrance);
    let landing = waiting_from(&start, 60).igor_position().cell();
    let milestones = [Milestone::Visit(landing), Milestone::Exit];

    let route = quickest_route(&level, entrance, &milestones, LITTLE_EFFORT);

    let games = games_along(&route, &level, entrance);
    assert!(games.iter().any(|game| game.igor_position().cell() == landing));
    assert_eq!(games.last().unwrap().outcome(), Outcome::Left);
}

fn entering(entrance: &str) -> (Level, Entrance) {
    let number = entrance.split(' ').nth(1).unwrap();
    (level(number), entrance.parse().unwrap())
}

fn quickest_route(
    level: &Level,
    entrance: Entrance,
    milestones: &[Milestone],
    effort: MissionEffort,
) -> Route {
    let mission = Mission::new(level, entrance, milestones.to_vec()).unwrap();
    mission.find_routes(effort).into_iter().next().expect("no route reaches every milestone")
}

fn waiting_from<'level>(start: &Game<'level>, frames: usize) -> Game<'level> {
    let mut game = start.clone();
    (0..frames).for_each(|_| game.play("-".parse().unwrap()));
    game
}

fn games_along<'level>(route: &Route, level: &'level Level, entrance: Entrance) -> Vec<Game<'level>> {
    let mut game = Game::start(level, entrance);
    let play = |&keys| {
        game.play(keys);
        game.clone()
    };
    route.keys.iter().map(play).collect()
}
