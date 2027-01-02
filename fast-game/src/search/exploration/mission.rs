//! Routes to milestones, one after the other, for a level that nobody has played yet.
//!
//! The games that go to the same milestone only compete with each other. Otherwise the first ones
//! to reach it would take the place of all those that reach it in another way.

use std::error::Error;
use std::fmt;
use std::mem;

use super::{Attempt, Exploration};
use crate::dice::Dice;
use crate::entrance::Entrance;
use crate::game::{Game, Outcome};
use crate::geometry::Cell;
use crate::level::Level;
use crate::portal::WayOut;
use crate::search::deadline::Deadline;
use crate::search::history::History;
use crate::search::paths::Paths;
use crate::search::taste::{Taste, resemblance};
use crate::search::{FIRST_DICE, Heuristics, LONGEST_HOLD, Route, SHORTEST_HOLD, in_parallel};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Milestone {
    Visit(Cell),
    /// So many enemies are frozen at the same time.
    Frozen(usize),
    PortalOpen,
    Exit,
}

#[derive(Clone, Copy, Debug)]
pub struct MissionEffort {
    /// For each milestone.
    pub games_kept: usize,
    pub longest_route: usize,
    pub searches: u32,
    pub seed: u32,
}

/// The milestones have to be reached in their order. None of them has to last.
pub struct Mission<'level> {
    start: Game<'level>,
    legs: Vec<Leg>,
}

struct Leg {
    milestone: Milestone,
    paths: Paths,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoPortalOpens;

struct Crowds<'level> {
    on_each_leg: Vec<Vec<Attempt<'level>>>,
    quickest: Option<Route>,
}

impl<'level> Mission<'level> {
    pub fn new(
        level: &'level Level,
        entrance: Entrance,
        milestones: Vec<Milestone>,
    ) -> Result<Mission<'level>, NoPortalOpens> {
        if milestones.contains(&Milestone::PortalOpen) && level.floating_portal().is_none() {
            return Err(NoPortalOpens);
        }
        let way_out = entrance.way_out;
        let leg = |milestone: Milestone| Leg {
            milestone,
            paths: Paths::of(level, milestone.way_to_look_for(way_out), true),
        };
        Ok(Mission { legs: milestones.into_iter().map(leg).collect(), start: Game::start(level, entrance) })
    }

    /// At most one route for each search, from the quickest one.
    pub fn find_routes(&self, effort: MissionEffort) -> Vec<Route> {
        let seeds: Vec<u32> = (0..effort.searches).map(|search| effort.seed + search).collect();
        let mut routes = in_parallel(&seeds, |&seed| self.find_route(effort, seed));
        routes.sort_by_key(Route::rank);
        routes
    }

    fn find_route(&self, effort: MissionEffort, seed: u32) -> Option<Route> {
        let mut dice = Dice::with_state(FIRST_DICE + seed);
        let frames_between_choices = SHORTEST_HOLD + dice.roll(LONGEST_HOLD - SHORTEST_HOLD + 1);
        let taste =
            Taste::pick(Heuristics::PROVEN, &mut dice).choosing_every(frames_between_choices as usize);
        let mut coin = Some(dice);
        let explorations: Vec<Exploration> =
            self.legs.iter().map(|leg| leg.exploration(taste, effort)).collect();
        let mut crowds = self.nobody_yet(None);
        self.sort_in(Attempt { game: self.start.clone(), history: History::default() }, 0, &mut crowds);
        let mut choices_made = 0;
        while crowds.on_each_leg.iter().any(|crowd| !crowd.is_empty()) {
            crowds = self.go_on(crowds, &explorations, &mut coin);
            for ((crowd, leg), exploration) in
                crowds.on_each_leg.iter_mut().zip(&self.legs).zip(&explorations)
            {
                *crowd = leg.keep_the_closest(mem::take(crowd), choices_made, exploration);
            }
            choices_made += 1;
        }
        crowds.quickest
    }

    /// A game that can no longer be the quickest one stops.
    fn go_on(
        &self,
        crowds: Crowds<'level>,
        explorations: &[Exploration],
        coin: &mut Option<Dice>,
    ) -> Crowds<'level> {
        let Crowds { on_each_leg, quickest } = crowds;
        let mut next = self.nobody_yet(quickest);
        for (place, (crowd, exploration)) in on_each_leg.into_iter().zip(explorations).enumerate() {
            let milestone = self.legs[place].milestone;
            let longest_route = exploration.longest_route;
            for attempt in crowd {
                if attempt.history.frames() >= next.frames_to_beat().unwrap_or(longest_route) {
                    continue;
                }
                for longer in exploration.continuations(&attempt, &|game| milestone.is_reached(game), coin) {
                    self.sort_in(longer, place, &mut next);
                }
            }
        }
        next
    }

    /// One frame may reach several milestones.
    fn sort_in(&self, attempt: Attempt<'level>, place: usize, crowds: &mut Crowds<'level>) {
        let legs_done = self.legs[place..].iter().position(|leg| !leg.milestone.is_reached(&attempt.game));
        match legs_done {
            None => crowds.take_if_quicker(&attempt),
            Some(legs_done) if attempt.game.outcome() == Outcome::Playing => {
                crowds.on_each_leg[place + legs_done].push(attempt);
            }
            Some(_) => {}
        }
    }

    fn nobody_yet(&self, quickest: Option<Route>) -> Crowds<'level> {
        Crowds { on_each_leg: vec![Vec::new(); self.legs.len()], quickest }
    }
}

impl Crowds<'_> {
    fn take_if_quicker(&mut self, attempt: &Attempt) {
        let route = Route::ending_like(&attempt.game, attempt.history.to_keys());
        if self.quickest.as_ref().is_none_or(|quickest| route.rank() < quickest.rank()) {
            self.quickest = Some(route);
        }
    }

    fn frames_to_beat(&self) -> Option<usize> {
        self.quickest.as_ref().map(|route| route.frames() - 1)
    }
}

impl Leg {
    fn exploration(&self, taste: Taste, effort: MissionEffort) -> Exploration<'_> {
        Exploration {
            paths: &self.paths,
            taste,
            games_kept: effort.games_kept,
            longest_route: effort.longest_route,
            first_keys: Vec::new(),
            deadline: Deadline::NEVER,
            fills_the_archive: false,
            // The legs share one.
            coin: None,
            resemblance,
        }
    }

    fn keep_the_closest<'level>(
        &self,
        attempts: Vec<Attempt<'level>>,
        choices_made: usize,
        exploration: &Exploration,
    ) -> Vec<Attempt<'level>> {
        let looks_ahead = self.depends_on_bombs() && exploration.looks_ahead_after(choices_made);
        exploration
            .keep_the_closest(attempts, looks_ahead, |game| self.frames_to_go(game, &exploration.taste))
    }

    fn frames_to_go(&self, game: &Game, taste: &Taste) -> f64 {
        let igor = game.igor_position().cell();
        let paths = self.paths.as_it_is_now(game.level());
        match self.milestone {
            Milestone::Visit(cell) => paths.frames_to_walk(igor, cell),
            Milestone::Frozen(wanted) => taste.frames_to_freeze_together(wanted, game, &self.paths),
            Milestone::PortalOpen => {
                let way = paths.frames_to_open_the_portal(igor);
                way.unwrap_or_else(|| taste.frames_to_go(game, &self.paths))
            }
            Milestone::Exit => taste.frames_to_go(game, &self.paths),
        }
    }

    /// A burning bomb does not bring Igor closer to a cell.
    fn depends_on_bombs(&self) -> bool {
        !matches!(self.milestone, Milestone::Visit(_))
    }
}

impl Milestone {
    fn is_reached(self, game: &Game) -> bool {
        match self {
            Milestone::Visit(cell) => game.igor_position().cell() == cell,
            Milestone::Frozen(wanted) => game.frozen_enemies() >= wanted,
            Milestone::PortalOpen => game.is_portal_open(),
            Milestone::Exit => game.outcome() == Outcome::Left,
        }
    }

    /// The paths only lead to the portal when Igor wants to leave through it.
    fn way_to_look_for(self, way_out: WayOut) -> WayOut {
        if self == Milestone::PortalOpen { WayOut::Portal } else { way_out }
    }
}

impl fmt::Display for NoPortalOpens {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "no portal opens in this level")
    }
}

impl Error for NoPortalOpens {}
