use std::{fmt, str::FromStr};

use crate::bat;
use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::geometry::{Position, Velocity};
use crate::igor::MOST_BOMBS_AT_FIRST;
use crate::keys::Direction;
use crate::letters::{Bag, Letters};
use crate::options::{Options, RefusedOptions};
use crate::portal::WayOut;
use crate::shaking::Shaking;
use crate::tuberculoz;

const LIVES_OF_THE_OFFICIAL_GAME: u32 = 6;

/// What a level inherits from the one before it. With the same entrance and the same keys, a
/// level is always played the same way.
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    pub options: Options,
    pub lives: u32,
    /// Igor enters where he left the previous level, above the screen.
    pub position: Position,
    pub velocity: Velocity,
    pub facing: Direction,
    /// Where his last fall started, in the previous level: only a landing makes the game forget it.
    pub falling_from: Option<f64>,
    /// When the game starts, Igor comes one frame after the enemies.
    pub starts_the_game: bool,
    pub shield_left: f64,
    pub cycles_per_frame: f64,
    pub cycles_per_frame_before_transition: f64,
    pub dice: u32,
    /// How many different letters of CRISTAL the level draws: one, and more after a combo.
    pub letters_to_draw: usize,
    pub letters_collected: Letters,
    /// Whether Igor must take one more before he leaves.
    pub fetches_a_letter: bool,
    /// Whether he keeps the last one for a longer level.
    pub spares_the_last_letter: bool,
    /// Then its other items roll dice too, before the enemies appear.
    pub rolls_for_the_items: usize,
    pub shaking: Shaking,
    pub bombs: BombKind,
    /// How many bombs Igor can have at the same time.
    pub most_bombs: usize,
    /// The programs that a contrée adds to the game may roll dice at each frame.
    pub rolls_of_the_contree: usize,
    pub locked_keys: LockedKeys,
    /// How long Igor does not obey yet: a portal knocks him.
    pub cycles_before_igor_recovers: f64,
    pub way_out: WayOut,
    /// The level itself, unless it is in another dimension.
    pub level_of_the_main_dimension: u32,
    pub has_the_bat: bool,
    pub has_tuberculoz: bool,
}

/// Keys that Igor was still holding when he left the previous level: they do nothing until he releases them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockedKeys {
    pub bomb: bool,
    pub down: bool,
}

impl Entrance {
    /// The level draws its letters first, and two draws may take as many rolls for different letters.
    pub fn dice_after_the_letters(&self) -> u32 {
        let mut dice = Dice::with_state(self.dice);
        Bag::draw(self.letters_to_draw, &mut dice);
        dice.state()
    }
}

/// The first line of the recordings:
/// `level NUMBER options NAMES igor X Y speed X Y facing SIGN falling_from Y shield CYCLES …`. A dash means nothing.
impl FromStr for Entrance {
    type Err = UnreadableEntrance;

    fn from_str(text: &str) -> Result<Entrance, UnreadableEntrance> {
        let [options] = words_after("options", text)?;
        let [x, y] = numbers_after("igor", text)?;
        let [speed_x, speed_y] = numbers_after("speed", text)?;
        let [facing] = numbers_after("facing", text)?;
        let [falling_from] = words_after("falling_from", text)?;
        let [shield_left] = numbers_after("shield", text)?;
        let [cycles_per_frame] = numbers_after("cycles", text)?;
        let [cycles_per_frame_before_transition] = numbers_after("friction", text)?;
        let [dice] = numbers_after("dice", text)?;
        let [letters] = numbers_after("letters", text)?;
        let [rolls] = numbers_after("rolls", text)?;
        let [left, power, total] = numbers_after("shake", text)?;
        Ok(Entrance {
            options: options.parse().map_err(UnreadableEntrance::RefusedOptions)?,
            lives: read_lives(text)?,
            position: Position { x, y },
            velocity: Velocity { x: speed_x, y: speed_y },
            facing: if facing < 0.0 { Direction::Left } else { Direction::Right },
            falling_from: if falling_from == "-" { None } else { Some(read("falling_from", falling_from)?) },
            starts_the_game: text.split_whitespace().any(|word| word == "starts_the_game"),
            shield_left,
            cycles_per_frame,
            cycles_per_frame_before_transition,
            dice: dice as u32,
            letters_to_draw: letters as usize,
            letters_collected: read_letters_collected(text)?,
            fetches_a_letter: has_an_errand("fetches", "letter", text)?,
            spares_the_last_letter: has_an_errand("spares", "last_letter", text)?,
            rolls_for_the_items: rolls as usize,
            shaking: Shaking { left, power, total },
            bombs: read_bombs(text)?,
            most_bombs: read_most_bombs(text)?,
            rolls_of_the_contree: read_rolls_of_the_contree(text)?,
            locked_keys: read_locked_keys(text),
            cycles_before_igor_recovers: numbers_after("knocked", text).map_or(0.0, |[cycles]| cycles),
            way_out: read_way_out(text)?,
            level_of_the_main_dimension: read_level_of_the_main_dimension(text),
            has_the_bat: numbers_after("level", text) == Ok([f64::from(bat::LEVEL)]),
            has_tuberculoz: numbers_after("level", text) == Ok([f64::from(tuberculoz::LEVEL)]),
        })
    }
}

/// Igor has all the lives of the official game unless the entrance says otherwise.
fn read_lives(text: &str) -> Result<u32, UnreadableEntrance> {
    let Ok([lives]) = words_after("lives", text) else { return Ok(LIVES_OF_THE_OFFICIAL_GAME) };
    lives.parse().map_err(|_| UnreadableEntrance::Unreadable("lives"))
}

/// Igor has two bombs unless the entrance says otherwise: an object may have given him more of them.
fn read_most_bombs(text: &str) -> Result<usize, UnreadableEntrance> {
    let Ok([most]) = words_after("bombs_at_once", text) else { return Ok(MOST_BOMBS_AT_FIRST) };
    most.parse().map_err(|_| UnreadableEntrance::Unreadable("bombs_at_once"))
}

/// Igor has none unless the entrance says otherwise.
fn read_letters_collected(text: &str) -> Result<Letters, UnreadableEntrance> {
    let Ok([names]) = words_after("collected", text) else { return Ok(Letters::default()) };
    names.parse().map_err(|_| UnreadableEntrance::Unreadable("collected"))
}

/// Igor has none unless the entrance says otherwise.
fn has_an_errand(name: &'static str, object: &str, text: &str) -> Result<bool, UnreadableEntrance> {
    match words_after(name, text) {
        Err(_) => Ok(false),
        Ok([word]) if word == object => Ok(true),
        Ok([_]) => Err(UnreadableEntrance::Unreadable(name)),
    }
}

fn read_rolls_of_the_contree(text: &str) -> Result<usize, UnreadableEntrance> {
    let Ok([rolls]) = words_after("rolls_at_each_frame", text) else { return Ok(0) };
    rolls.parse().map_err(|_| UnreadableEntrance::Unreadable("rolls_at_each_frame"))
}

/// Some levels have a name instead of a number: nothing that was played there depends on it.
fn read_level_of_the_main_dimension(text: &str) -> u32 {
    numbers_after("main_level", text)
        .or_else(|_| numbers_after("level", text))
        .map_or(0, |[level]| level as u32)
}

/// Igor has classic bombs unless the entrance says otherwise.
fn read_bombs(text: &str) -> Result<BombKind, UnreadableEntrance> {
    let Ok([name]) = words_after("bombs", text) else { return Ok(BombKind::Classic) };
    match name {
        "classic" => Ok(BombKind::Classic),
        "black" => Ok(BombKind::Black),
        "red" => Ok(BombKind::Red),
        "blue" => Ok(BombKind::Blue),
        "green" => Ok(BombKind::Green),
        _ => Err(UnreadableEntrance::Unreadable("bombs")),
    }
}

/// No key is locked unless the entrance says otherwise.
fn read_locked_keys(text: &str) -> LockedKeys {
    let symbols = words_after("locked_keys", text).map_or("", |[symbols]| symbols);
    LockedKeys { bomb: symbols.contains('S'), down: symbols.contains('D') }
}

/// Igor falls out of the level unless the entrance says otherwise.
fn read_way_out(text: &str) -> Result<WayOut, UnreadableEntrance> {
    match words_after("leaves_by", text) {
        Err(_) => Ok(WayOut::Bottom),
        Ok(["left"]) => Ok(WayOut::LeftOfTheBottom),
        Ok(["portal"]) => Ok(WayOut::Portal),
        Ok(["umbrella"]) => Ok(WayOut::Umbrella),
        Ok([_]) => Err(UnreadableEntrance::Unreadable("leaves_by")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnreadableEntrance {
    Unreadable(&'static str),
    RefusedOptions(RefusedOptions),
}

impl fmt::Display for UnreadableEntrance {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnreadableEntrance::Unreadable(label) => {
                write!(formatter, "the entrance has no readable {label}")
            }
            UnreadableEntrance::RefusedOptions(refusal) => refusal.fmt(formatter),
        }
    }
}

impl std::error::Error for UnreadableEntrance {}

fn numbers_after<const COUNT: usize>(
    label: &'static str,
    text: &str,
) -> Result<[f64; COUNT], UnreadableEntrance> {
    let mut numbers = [0.0; COUNT];
    for (number, word) in numbers.iter_mut().zip(words_after::<COUNT>(label, text)?) {
        *number = read(label, word)?;
    }
    Ok(numbers)
}

fn words_after<'text, const COUNT: usize>(
    label: &'static str,
    text: &'text str,
) -> Result<[&'text str; COUNT], UnreadableEntrance> {
    let words: Vec<&str> =
        text.split_whitespace().skip_while(|&word| word != label).skip(1).take(COUNT).collect();
    words.try_into().map_err(|_| UnreadableEntrance::Unreadable(label))
}

fn read(label: &'static str, word: &str) -> Result<f64, UnreadableEntrance> {
    word.parse().map_err(|_| UnreadableEntrance::Unreadable(label))
}
