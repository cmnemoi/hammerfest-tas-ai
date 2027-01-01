//! Search from an entrance, without a movie. Each stage has its own beam so that
//! reaching a milestone early cannot evict every other way of reaching it.

use super::{Attempt, Deadline, Exploration, Game, History, Outcome, Paths, Route, Taste, from_the_least};
use crate::dice::Dice;
use crate::enemy::Condition;
use crate::geometry::Cell;
use crate::search::{FIRST_DICE, Heuristics, in_parallel};

#[derive(Clone, Copy, Debug)]
pub enum Goal {
    Visit(Cell),
    Frozen(usize),
    PortalOpen,
    Exit,
}

impl Goal {
    fn reached(self, game: &Game) -> bool {
        match self {
            Self::Visit(cell) => game.igor_position().cell() == cell,
            Self::Frozen(count) => frozen(game) >= count,
            Self::PortalOpen => game.is_portal_open(),
            Self::Exit => game.outcome() == Outcome::Left,
        }
    }

    fn estimate(self, game: &Game, exploration: &Exploration) -> f64 {
        let paths = exploration.paths.as_it_is_now(game.level());
        let from = game.igor_position().cell();
        match self {
            Self::Visit(target) => paths.frames_to_walk(from, target),
            Self::Frozen(count) => {
                let nearest = game
                    .enemies()
                    .iter()
                    .filter(|enemy| enemy.condition() == Condition::Healthy)
                    .filter_map(|enemy| enemy.position())
                    .map(|place| paths.frames_to_walk(from, place.cell()))
                    .fold(f64::INFINITY, f64::min);
                count.saturating_sub(frozen(game)) as f64 * 100.0 + nearest
            }
            Self::PortalOpen => paths.frames_to_open_the_portal(from).unwrap_or(f64::INFINITY),
            Self::Exit => exploration.taste.frames_to_go(game, paths),
        }
    }
}

fn frozen(game: &Game) -> usize {
    game.enemies().iter().filter(|enemy| matches!(enemy.condition(), Condition::Frozen { .. })).count()
}

/// One independent search per seed. The caller chooses when to widen the beam.
pub fn mission_routes(
    start: &Game,
    paths: &Paths,
    goals: &[Goal],
    width: usize,
    horizon: usize,
    seeds: &[u32],
) -> Vec<Route> {
    let mut routes = in_parallel(seeds, |&seed| search(start, paths, goals, width, horizon, seed));
    for route in &routes {
        assert!(replays(start, goals, route), "mission replay failed");
    }
    routes.sort_by_key(Route::frames);
    routes
}

fn replays(start: &Game, goals: &[Goal], route: &Route) -> bool {
    let mut game = start.clone();
    let mut stage = 0;
    for frame in 0..=route.frames() {
        if matches!(game.outcome(), Outcome::Unknown | Outcome::Died) {
            return false;
        }
        while stage < goals.len() && goals[stage].reached(&game) {
            stage += 1;
        }
        if stage == goals.len() {
            return frame == route.frames();
        }
        if frame == route.frames() || game.outcome() != Outcome::Playing {
            return false;
        }
        game.play(route.keys[frame]);
    }
    false
}

fn search(
    start: &Game,
    paths: &Paths,
    goals: &[Goal],
    width: usize,
    horizon: usize,
    seed: u32,
) -> Option<Route> {
    let mut dice = Dice::with_state(FIRST_DICE.wrapping_add(seed));
    let exploration = Exploration {
        paths,
        taste: Taste::pick(Heuristics::PROVEN, &mut dice),
        games_kept: width,
        longest_route: horizon,
        first_keys: Vec::new(),
        deadline: Deadline::NEVER,
        fills_the_archive: false,
    };
    let mut beams = vec![Vec::new(); goals.len()];
    let mut best = None;
    let first = Attempt { game: start.clone(), history: History::default() };
    advance(first, 0, goals, &mut beams, &mut best);
    let mut depth = 0;
    while beams.iter().any(|beam| !beam.is_empty()) {
        let mut next = vec![Vec::new(); goals.len()];
        for (stage, beam) in beams.into_iter().enumerate() {
            let goal = goals[stage];
            for parent in beam {
                let limit = best.as_ref().map_or(horizon, |route| route.frames().saturating_sub(1));
                if parent.history.frames() >= limit {
                    continue;
                }
                for child in exploration.continuations(&parent, &|game| goal.reached(game)) {
                    if child.history.frames() <= limit {
                        advance(child, stage, goals, &mut next, &mut best);
                    }
                }
            }
        }
        beams = next
            .into_iter()
            .zip(goals)
            .map(|(beam, &goal)| {
                if matches!(goal, Goal::Exit) {
                    return exploration.keep_the_most_promising(beam, depth);
                }
                from_the_least(beam, |attempt| {
                    attempt.history.frames() as f64 + goal.estimate(&attempt.game, &exploration)
                })
                .take(width)
                .collect()
            })
            .collect();
        depth += 1;
    }
    best
}

fn advance<'game>(
    attempt: Attempt<'game>,
    mut stage: usize,
    goals: &[Goal],
    beams: &mut [Vec<Attempt<'game>>],
    best: &mut Option<Route>,
) {
    while stage < goals.len() && goals[stage].reached(&attempt.game) {
        stage += 1;
    }
    if stage == goals.len() {
        if best.as_ref().is_none_or(|route| attempt.history.frames() < route.frames()) {
            *best = Some(Route::ending_like(&attempt.game, attempt.history.to_keys()));
        }
    } else if attempt.game.outcome() == Outcome::Playing {
        beams[stage].push(attempt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::WayOut;
    use std::path::Path;

    const LEVEL: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl";
    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 \
        falling_from 380.0 shield 208.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 5 shake 0 0 0";

    #[test]
    fn stops_on_the_first_frame_that_meets_the_goal() {
        let level = Level::load(Path::new(LEVEL)).unwrap();
        let start = Game::start(&level, ENTRANCE.parse().unwrap());
        let paths = Paths::of(&level, WayOut::Bottom, true);
        let mut after = start.clone();
        let first = start.igor_position().cell();
        for _ in 0..30 {
            after.play(Keys::default());
            if after.igor_position().cell() != first {
                break;
            }
        }
        let target = after.igor_position().cell();
        assert_ne!(target, first);
        let goals = [Goal::Visit(first), Goal::Visit(target)];
        let routes = mission_routes(&start, &paths, &goals, 16, 30, &[1, 2]);
        assert!(!routes.is_empty());
        assert!(routes[0].frames() > 0);
        assert!(!replays(&start, &[Goal::Exit], &routes[0]));
        assert!(search(&start, &paths, &[Goal::Exit], 4, 1, 1).is_none());
    }
}
