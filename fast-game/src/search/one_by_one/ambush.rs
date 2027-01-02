//! Kills a fruit that Igor cannot reach, thanks to another one that comes near it: a block of ice kills those
//! it falls on.
//!
//! Igor must come back at the right time, and the hunt does not know that the other fruits are of any use. Here
//! he wanders instead: he plays at random, mostly from the situations that were the least tried. First until
//! the prey has company, then, close to it, until it dies.

use std::collections::HashMap;

use super::scouting::{Purpose, Scouting};
use super::survivors_of;
use crate::dice::Dice;
use crate::enemy::Condition;
use crate::game::{Game, Outcome};
use crate::geometry::{CELL_SIZE, Position};
use crate::keys::Keys;
use crate::search::{FIRST_DICE, in_parallel};

const AMBUSHES: u32 = 4;
const DEATHS_KEPT_FROM_AN_AMBUSH: usize = 6;

const WALKS: [&str; 9] = ["L", "R", "-", "-", "L", "R", "LU", "RU", "U"];
const BOMBS: [&str; 3] = ["S", "LS", "RS"];
const LONGEST_MOVE: usize = 20;
/// The least tried of these situations is the next to be tried.
const SITUATIONS_COMPARED: usize = 6;
/// Igor must survive without any key, for that long.
const FRAMES_TO_SURVIVE: usize = 30;
/// Someone who explodes may have killed the prey.
const FRAMES_TO_SURVIVE_A_DEATH: usize = 60;
const CYCLES_BETWEEN_TWO_FUSES_ALIKE: f64 = 12.0;

/// In pixels.
const COMPANY: f64 = 60.0;
const REACH_OF_A_BOMB: f64 = 66.0;
const REACH_OF_AN_AMBUSH: f64 = 160.0;

const MEETINGS: Outing = Outing { tries: 60_000, longest: 700, reach: f64::INFINITY };
const AMBUSH: Outing = Outing { tries: 300_000, longest: 500, reach: REACH_OF_AN_AMBUSH };
const MEETINGS_TO_GO_TO: usize = 30;
const LANDINGS_FROM_A_MEETING: usize = 2;

type Beginning<'level> = (Game<'level>, Vec<Keys>);

#[derive(Clone, Copy)]
struct Outing {
    tries: usize,
    /// In frames, from the quickest start.
    longest: usize,
    /// How far from the prey Igor may go.
    reach: f64,
}

/// Each way to kill the prey, which is given by its rank among the enemies of the level.
pub fn lie_in_wait_for<'level>(
    prey: usize,
    start: &Game<'level>,
    scouting: &Scouting,
    seed: u32,
) -> Vec<Beginning<'level>> {
    let seeds: Vec<u32> = (0..AMBUSHES).map(|rank| FIRST_DICE + seed * AMBUSHES + rank).collect();
    in_parallel(&seeds, |&seed| {
        let meetings = Wander::from(prey, vec![(start.clone(), Vec::new())], seed).go_on(MEETINGS).meetings();
        let places = come_closer(prey, &meetings, scouting);
        let mut deaths = Wander::from(prey, places, seed).go_on(AMBUSH).deaths;
        deaths.sort_by_key(|(_, keys)| keys.len());
        deaths.into_iter().take(DEATHS_KEPT_FROM_AN_AMBUSH)
    })
}

/// The prey may have lost its company in the meantime.
fn come_closer<'level>(
    prey: usize,
    meetings: &[Beginning<'level>],
    scouting: &Scouting,
) -> Vec<Beginning<'level>> {
    let far_ledges: Vec<Purpose> =
        scouting.errands().filter(|purpose| matches!(purpose, Purpose::FarLedge(_))).collect();
    if far_ledges.is_empty() {
        return meetings.to_vec();
    }
    let landings = meetings.iter().flat_map(|(game, keys)| {
        far_ledges.iter().flat_map(move |&ledge| {
            scouting.run(ledge, game.clone(), keys).into_iter().take(LANDINGS_FROM_A_MEETING)
        })
    });
    landings.filter(|(game, _)| has_company(prey, game)).collect()
}

fn has_company(prey: usize, game: &Game) -> bool {
    company_of(prey, game).next().is_some()
}

/// Those that are at the same height, a few steps away.
fn company_of(prey: usize, game: &Game) -> impl Iterator<Item = (usize, Position)> {
    let place = game.enemies()[prey].position();
    survivors_of(game).filter(move |&(rank, other)| {
        rank != prey
            && place.is_some_and(|place| {
                (place.x - other.x).abs() < COMPANY && (place.y - other.y).abs() < 2.0 * CELL_SIZE
            })
    })
}

/// Those that Igor takes for the same are tried once.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Situation {
    igor: (i32, i32),
    fuses: Vec<i32>,
    highest_bomb: Option<(i32, i32)>,
    company: Vec<(usize, i32)>,
}

impl Situation {
    fn of(prey: usize, game: &Game) -> Situation {
        let igor = game.igor_position().cell();
        let bombs = game.bombs_of_igor();
        Situation {
            igor: (igor.column / 2, igor.row),
            fuses: bombs.map(|bomb| (bomb.fuse_left() / CYCLES_BETWEEN_TWO_FUSES_ALIKE) as i32).collect(),
            highest_bomb: game
                .bombs_of_igor()
                .map(|bomb| bomb.position().cell())
                .map(|cell| (cell.row, cell.column))
                .min(),
            company: company_of(prey, game).map(|(rank, place)| (rank, place.cell().column)).collect(),
        }
    }
}

struct Moment<'level> {
    game: Game<'level>,
    keys: Vec<Keys>,
    tries: usize,
}

struct Wander<'level> {
    prey: usize,
    dice: Dice,
    moments: Vec<Moment<'level>>,
    known: HashMap<Situation, usize>,
    /// Among the moments, those when the prey has company.
    with_company: Vec<usize>,
    /// Those when a bomb of Igor is about to freeze this company.
    with_a_bomb: Vec<usize>,
    deaths: Vec<Beginning<'level>>,
}

impl<'level> Wander<'level> {
    fn from(prey: usize, starts: Vec<Beginning<'level>>, seed: u32) -> Wander<'level> {
        let mut wander = Wander {
            prey,
            dice: Dice::with_state(seed),
            moments: Vec::new(),
            known: HashMap::new(),
            with_company: Vec::new(),
            with_a_bomb: Vec::new(),
            deaths: Vec::new(),
        };
        for (game, keys) in starts {
            wander.remember(game, keys);
        }
        wander
    }

    fn go_on(mut self, outing: Outing) -> Wander<'level> {
        let Some(first) = self.moments.iter().map(|moment| moment.keys.len()).min() else { return self };
        for _ in 0..outing.tries {
            let place = self.choose();
            self.moments[place].tries += 1;
            if self.moments[place].keys.len() > first + outing.longest {
                continue;
            }
            let (keys, frames) = self.draw_a_move();
            let moment = &self.moments[place];
            let mut game = moment.game.clone();
            for _ in 0..frames {
                game.play(keys);
            }
            let all_keys = [&moment.keys[..], &vec![keys; frames]].concat();
            self.judge(game, all_keys, outing.reach);
        }
        self
    }

    fn judge(&mut self, game: Game<'level>, keys: Vec<Keys>, reach: f64) {
        let prey = game.enemies()[self.prey];
        let is_dead = prey.condition() == Condition::Dying || prey.position().is_none();
        if !survives(&game, if is_dead { FRAMES_TO_SURVIVE_A_DEATH } else { FRAMES_TO_SURVIVE }) {
            return;
        }
        if is_dead {
            self.deaths.push((game, keys));
        } else if prey.position().is_some_and(|place| game.igor_position().is_within(reach, place)) {
            self.remember(game, keys);
        }
    }

    fn remember(&mut self, game: Game<'level>, keys: Vec<Keys>) {
        let situation = Situation::of(self.prey, &game);
        let is_slower = |&place: &usize| self.moments[place].keys.len() <= keys.len();
        if self.known.get(&situation).is_some_and(is_slower) {
            return;
        }
        let place = self.moments.len();
        if has_company(self.prey, &game) {
            self.with_company.push(place);
        }
        let is_near_a_bomb = |(_, other): (usize, Position)| {
            game.bombs_of_igor().any(|bomb| bomb.position().is_within(REACH_OF_A_BOMB, other))
        };
        if company_of(self.prey, &game).any(is_near_a_bomb) {
            self.with_a_bomb.push(place);
        }
        self.known.insert(situation, place);
        self.moments.push(Moment { game, keys, tries: 0 });
    }

    /// The most promising moments are tried as often as all the others.
    fn choose(&mut self) -> usize {
        let preference = self.dice.roll(3);
        let all = self.moments.len();
        let promising = match preference {
            2 if !self.with_a_bomb.is_empty() => Some(&self.with_a_bomb),
            1 | 2 if !self.with_company.is_empty() => Some(&self.with_company),
            _ => None,
        };
        let count = promising.map_or(all, Vec::len) as i32;
        let dice = &mut self.dice;
        let compared = (0..SITUATIONS_COMPARED).map(|_| {
            let rank = dice.roll(count) as usize;
            promising.map_or(rank, |places| places[rank])
        });
        compared.min_by_key(|&place| self.moments[place].tries).unwrap_or_default()
    }

    /// With the number of frames.
    fn draw_a_move(&mut self) -> (Keys, usize) {
        let rank = self.dice.roll((WALKS.len() + BOMBS.len()) as i32) as usize;
        let (text, frames) = match WALKS.get(rank) {
            Some(walk) => (*walk, 1 + self.dice.roll(LONGEST_MOVE as i32) as usize),
            None => (BOMBS[rank - WALKS.len()], 1),
        };
        (text.parse().unwrap_or_default(), frames)
    }

    /// Some of the moments when the prey has company, spread from the first to the last one.
    fn meetings(self) -> Vec<Beginning<'level>> {
        let is_calm = |place: &&usize| self.moments[**place].game.igor_stands();
        let mut places: Vec<usize> = self.with_company.iter().filter(is_calm).copied().collect();
        places.sort_by_key(|&place| self.moments[place].keys.len());
        let step = places.len().div_ceil(MEETINGS_TO_GO_TO).max(1);
        let chosen = places.into_iter().step_by(step).map(|place| &self.moments[place]);
        chosen.map(|moment| (moment.game.clone(), moment.keys.clone())).collect()
    }
}

fn survives(game: &Game, frames: usize) -> bool {
    let mut later = game.clone();
    for _ in 0..frames {
        later.play(Keys::default());
    }
    later.outcome() == Outcome::Playing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{COLUMNS, ROWS};
    use crate::level::Level;
    use crate::search::Tricks;

    const ENTRANCE: &str = "level 1 options - igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 0 rolls 0 shake 0.0 0.0 0.0 bombs_at_once 3";

    /// Igor walks on a long floor, with a cherry on each of the given columns.
    fn floor_with_cherries(columns: &[u32]) -> Level {
        let tiles: String = (0..COLUMNS as i32)
            .flat_map(|_| (0..ROWS as i32).map(|row| if row < 10 { '0' } else { '1' }))
            .collect();
        let cherry = |column: &u32| format!("<bad id=\"fruit_cerise\" x=\"{column}.00\" y=\"9.00\" />");
        let cherries: String = columns.iter().map(cherry).collect();
        Level::parse(&format!("<badlist>{cherries}</badlist><plateformes>{tiles}</plateformes>")).unwrap()
    }

    fn ambushes_against_the_first_cherry(level: &Level) -> Vec<Vec<Keys>> {
        let entrance = ENTRANCE.parse().unwrap();
        let scouting = Scouting::of(level, entrance, Tricks::NONE);
        let ways = lie_in_wait_for(0, &Game::start(level, entrance), &scouting, 0);
        ways.into_iter().map(|(_, keys)| keys).collect()
    }

    #[test]
    fn the_block_of_ice_of_another_cherry_kills_the_prey() {
        let level = floor_with_cherries(&[15, 14]);

        let ambushes = ambushes_against_the_first_cherry(&level);

        assert_ne!(ambushes, Vec::<Vec<Keys>>::new());
        for keys in ambushes {
            let mut game = Game::start(&level, ENTRANCE.parse().unwrap());
            for keys in keys {
                game.play(keys);
            }
            assert_eq!(game.outcome(), Outcome::Playing);
            assert_eq!(game.enemies()[0].condition(), Condition::Dying);
        }
    }

    #[test]
    fn nobody_waits_for_a_prey_that_is_always_alone() {
        let level = floor_with_cherries(&[15]);

        assert_eq!(ambushes_against_the_first_cherry(&level), Vec::<Vec<Keys>>::new());
    }
}
