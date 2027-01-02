//! The language of the tests.

mod recording;

use fast_game::{
    BombKind, Condition, Direction, Enemy, Entrance, Game, Guard, Keys, Level, LockedKeys, Options, Outcome,
    Position, Shaking, Tuberculoz, Velocity, WayOut,
};
use recording::{Frame, Recording, Sighting};
use std::fmt::Debug;
use std::path::PathBuf;

/// The game keeps 15 digits, and the recordings 9 decimals.
const TOLERANCE: f64 = 1e-6;
const GAMES: &str = "../hammerfest-tas/games";
const CENOTAPH: &str = "../games/cenotaphe/src/levels/deepnight/Dimension 10 - Le Cénotaphe de Byakuren";
const GROTTE: &str = "../games/grotte-des-heros/src/levels";
const CITADELLE: &str = "../games/citadelle-du-jugement/src/levels";
const LONGEST_FALL_IN_FRAMES: usize = 200;

/// A scene of the real game, played again by the fast game with the same keys.
pub struct Replay {
    real: Recording,
    frames: Vec<Frame>,
    outcome: Outcome,
    levels_skipped: Option<u32>,
}

pub fn replay_of(name: &str) -> Replay {
    let real = Recording::load(name);
    let level = level(&real.level);
    let mut game = Game::start(&level, real.entrance);
    let mut frames = Vec::new();
    for &keys in &real.keys {
        game.play(keys);
        if game.outcome() != Outcome::Playing {
            break;
        }
        frames.push(look_at(&game));
    }
    Replay { real, frames, outcome: game.outcome(), levels_skipped: game.levels_skipped() }
}

/// The levels of the official game have a number, the orders have a name like `15.11.1`, and the rooms of the
/// cenotaph are `cenotaphe-1` to `cenotaphe-5`.
fn level(name: &str) -> Level {
    let path = PathBuf::from(match name.parse::<u32>() {
        Ok(number) => format!("{GAMES}/hammerfest-deluxe/src/levels/adventure/level{number:03}.lvl"),
        Err(_) if name == "97.0" => format!(
            "{GAMES}/hammerfest-deluxe/src/levels/deepnight/Dimension 97 - Caverne de la nausee/level125.lvl"
        ),
        Err(_) if name == "6.0" => {
            format!(
                "{GAMES}/hammerfest-deluxe/src/levels/deepnight/Dimension 06 - Petite salle bonus/level033.lvl"
            )
        }
        Err(_) if name.starts_with("diffiland-") => {
            let number: u32 = name.trim_start_matches("diffiland-").parse().expect("no such level");
            format!(
                "{GAMES}/hammerfest-deluxe/src/levels/deepnight/Dimension 82 - Diffiland/level{number:03}.lvl"
            )
        }
        Err(_) if name.starts_with("cenotaphe-") => {
            room_of_the_cenotaph(name.trim_start_matches("cenotaphe-"))
        }
        Err(_) if name.starts_with("grotte-") => {
            let number: u32 = name.trim_start_matches("grotte-").parse().expect("no such level");
            format!("{GROTTE}/adv_puits/{number:02}.lvl")
        }
        Err(_) if name.starts_with("citadelle-") => {
            let number: u32 = name.trim_start_matches("citadelle-").parse().expect("no such level");
            format!("{CITADELLE}/adv_puits/{number:02}.lvl")
        }
        Err(_) => format!("{GAMES}/derniers-ordres/src/levels/deepnight/{name}/01.lvl"),
    });
    Level::load(&path).unwrap_or_else(|error| panic!("{error}: run git submodule update --init --recursive"))
}

fn room_of_the_cenotaph(number: &str) -> String {
    let rooms = std::fs::read_dir(CENOTAPH).unwrap_or_else(|error| panic!("{CENOTAPH}: {error}"));
    let paths = rooms.map(|room| room.unwrap().path().display().to_string());
    paths.into_iter().find(|path| path.contains(&format!("/0{number} - "))).expect("no such room")
}

fn look_at(game: &Game) -> Frame {
    Frame {
        dice: game.dice(),
        igor: Some(game.igor_position()),
        enemies: enemies_out_of_their_peels(game)
            .map(|enemy| Sighting {
                position: enemy.position(),
                state: name_of(enemy.condition(), enemy.position()),
            })
            .collect(),
        boss: look_at_the_boss(game).into_iter().collect(),
        bombs: game
            .bombs()
            .iter()
            .map(|bomb| Sighting {
                position: Some(bomb.position()),
                state: if bomb.is_exploding() { "exploding" } else { "burning" }.to_owned(),
            })
            .collect(),
    }
}

fn look_at_the_boss(game: &Game) -> Option<Sighting> {
    let bat = game.bat().map(|bat| (bat.position(), describe(bat.guard())));
    let tuberculoz = game
        .tuberculoz()
        .filter(|boss| !boss.is_defeated)
        .map(|boss| (boss.position(), describe_tuberculoz(boss)));
    let (position, state) = bat.or(tuberculoz)?;
    Some(Sighting { position: Some(position), state: state.to_owned() })
}

fn describe_tuberculoz(boss: &Tuberculoz) -> &'static str {
    if boss.is_dying() {
        "dying"
    } else if boss.is_out_of_reach() {
        "untouchable"
    } else {
        "bare"
    }
}

/// In the real game, who gets out of a peel takes the number of the peel.
fn enemies_out_of_their_peels<'game>(game: &'game Game<'_>) -> impl Iterator<Item = &'game Enemy> {
    let enemies = game.enemies();
    let children: Vec<usize> = enemies.iter().filter_map(Enemy::child).collect();
    let own_numbers = (0..enemies.len()).filter(move |number| !children.contains(number));
    own_numbers.map(|number| &enemies[enemies[number].child().unwrap_or(number)])
}

fn describe(guard: Guard) -> &'static str {
    match guard {
        Guard::Shielded => "shielded",
        Guard::Bare => "bare",
        Guard::Untouchable => "untouchable",
        Guard::Dying => "dying",
    }
}

fn name_of(condition: Condition, position: Option<Position>) -> String {
    let name = match condition {
        _ if position.is_none() => "gone",
        Condition::Healthy => "healthy",
        Condition::Frozen { .. } => "frozen",
        Condition::Knocked { .. } => "knocked",
        Condition::Dying => "dying",
    };
    name.to_owned()
}

impl Replay {
    pub fn is_exactly_like_the_real_game(&self) {
        self.frames_are_the_same();
        assert_eq!(self.outcome, self.real.outcome, "outcome after {} frames", self.frames.len());
        assert_eq!(self.frames.len(), self.real.frames.len(), "frames played");
    }

    /// The fast game stops when it does not know the rules of what happens: that is not a mistake.
    /// Nor does it know that the level of an order goes back to its beginning once somebody dies out of order.
    pub fn is_exactly_like_the_real_game_until_an_unknown_rule(&self) {
        let goes_back_to_its_beginning = self.real.outcome == Outcome::Left;
        if self.outcome == Outcome::Unknown || goes_back_to_its_beginning {
            self.frames_are_the_same();
        } else {
            self.is_exactly_like_the_real_game();
        }
    }

    fn frames_are_the_same(&self) {
        for (number, (real, fast)) in self.real.frames.iter().zip(&self.frames).enumerate() {
            compare(number, "Igor", &real.igor(), &fast.igor());
            compare(number, "enemies", &real.enemies, &fast.enemies);
            compare(number, "boss", &real.boss, &fast.boss);
            compare(number, "bombs", &real.bombs, &fast.bombs);
            assert_eq!(real.dice, fast.dice, "frame {number}, dice");
        }
    }

    pub fn igor_skips_levels(&self, levels: u32) {
        assert_eq!(self.levels_skipped, Some(levels));
    }

    pub fn igor_dies(&self) {
        assert_eq!(self.outcome, Outcome::Died);
    }
}

fn compare(number: usize, who: &str, real: &[Sighting], fast: &[Sighting]) {
    let is_same = real.len() == fast.len() && real.iter().zip(fast).all(|(a, b)| a.is_like(b));
    assert!(is_same, "frame {number}, {who}: {}", difference(&real, &fast));
}

impl Frame {
    fn igor(&self) -> [Sighting; 1] {
        [Sighting { position: self.igor, state: "healthy".to_owned() }]
    }
}

fn difference(real: &impl Debug, fast: &impl Debug) -> String {
    format!("the real game has\n  {real:?}\nand the fast game has\n  {fast:?}")
}

impl Sighting {
    fn is_like(&self, other: &Sighting) -> bool {
        let is_at_the_same_place = match (self.position, other.position) {
            (Some(here), Some(there)) => here.distance_to(there) < TOLERANCE,
            (here, there) => here == there,
        };
        is_at_the_same_place && self.state == other.state
    }
}

pub struct EmptyLevel {
    outcome: Outcome,
}

pub fn level_without_enemies() -> EmptyLevel {
    EmptyLevel { outcome: Outcome::Playing }
}

impl EmptyLevel {
    pub fn igor_falls_until_the_end(&mut self) {
        let level = Level::parse(&format!("<plateformes>{}</plateformes>", "0".repeat(500))).unwrap();
        let mut game = Game::start(&level, some_entrance());
        for _ in 0..LONGEST_FALL_IN_FRAMES {
            game.play(Keys::default());
            self.outcome = game.outcome();
            if self.outcome != Outcome::Playing {
                return;
            }
        }
    }

    pub fn igor_has_left(&self) {
        assert_eq!(self.outcome, Outcome::Left);
    }
}

fn some_entrance() -> Entrance {
    Entrance {
        options: Options::default(),
        lives: 6,
        position: Position { x: 70.0, y: 139.0 },
        velocity: Velocity { x: 0.0, y: 0.0 },
        falling_from: Some(380.0),
        shield_left: 0.0,
        cycles_per_frame: 0.8,
        cycles_per_frame_before_transition: 0.8,
        facing: Direction::Right,
        dice: 1,
        letters_to_draw: 0,
        rolls_for_the_items: 0,
        shaking: Shaking { left: 0.0, power: 0.0, total: 0.0 },
        bombs: BombKind::Classic,
        most_bombs: 2,
        rolls_of_the_contree: 0,
        starts_the_game: false,
        level_of_the_main_dimension: 0,
        locked_keys: LockedKeys { bomb: false, down: false },
        cycles_before_igor_recovers: 0.0,
        way_out: WayOut::Bottom,
        has_the_bat: false,
        has_tuberculoz: false,
    }
}

pub fn recordings_of_the_build_folder() -> Vec<String> {
    let folder = std::fs::read_dir("../build/recordings").expect("no recordings: run tas/record_scenes.py");
    let mut names: Vec<String> = folder
        .map(|file| file.unwrap().path().file_stem().unwrap().to_string_lossy().into_owned())
        .map(|name| format!("../../../build/recordings/{name}"))
        .collect();
    names.sort();
    names
}
