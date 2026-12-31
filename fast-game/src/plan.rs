//! The plan of a level: which steps lead out of it, where Igor stands at each of them, and by when.
//!
//! The files of analysis/plans hold them. `tas/check_plans.py` tells whether they make sense.

use std::ops::RangeInclusive;
use std::{fmt, str::FromStr};

use serde::Deserialize;

use crate::bomb::BombKind;
use crate::enemy::Condition;
use crate::game::Game;
use crate::geometry::{CELL_SIZE, Position};

#[derive(Clone, Debug)]
pub struct Plan {
    pub(crate) target_frame: usize,
    pub(crate) steps: Vec<Step>,
}

#[derive(Clone, Debug)]
pub struct Step {
    requirements: Vec<Requirement>,
    pub(crate) columns: RangeInclusive<i32>,
    pub(crate) rows: RangeInclusive<i32>,
    pub(crate) before_frame: usize,
}

#[derive(Clone, Copy, Debug)]
enum Requirement {
    Count { counted: Counted, comparison: Comparison, expected: usize },
    Bombs { kind: BombKind, is_wanted: bool },
}

#[derive(Clone, Copy, Debug)]
enum Counted {
    Bombs,
    Frozen,
    Enemies,
}

#[derive(Clone, Copy, Debug)]
enum Comparison {
    Equal,
    Different,
    AtLeast,
    AtMost,
    More,
    Less,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadablePlan(String);

impl fmt::Display for UnreadablePlan {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "this is not a plan: {}", self.0)
    }
}

impl std::error::Error for UnreadablePlan {}

/// What the search needs of the file. The rest is for people.
#[derive(Deserialize)]
struct PlanFile {
    target_frame: usize,
    steps: Vec<StepFile>,
}

#[derive(Deserialize)]
struct StepFile {
    when: String,
    columns: [i32; 2],
    rows: [i32; 2],
    before_frame: usize,
}

impl Plan {
    /// How many steps are behind once the game is there. A step done otherwise is skipped by the next one.
    pub fn steps_reached(&self, already: usize, game: &Game) -> usize {
        let last = self.steps.iter().skip(already).rposition(|step| step.is_reached_in(game));
        last.map_or(already, |place| already + place + 1)
    }
}

impl Step {
    fn is_reached_in(&self, game: &Game) -> bool {
        let (column, row) = place_in_a_plan(game.igor_position());
        self.columns.contains(&column)
            && self.rows.contains(&row)
            && self.requirements.iter().all(|requirement| requirement.is_met_in(game))
    }
}

/// The plans count the rows from the feet of Igor: when he stands, one more than his cell.
fn place_in_a_plan(position: Position) -> (i32, i32) {
    ((position.x / CELL_SIZE).floor() as i32, (position.y / CELL_SIZE).floor() as i32)
}

impl Requirement {
    fn is_met_in(self, game: &Game) -> bool {
        match self {
            Requirement::Count { counted, comparison, expected } => {
                comparison.is_right(counted.count_in(game), expected)
            }
            Requirement::Bombs { kind, is_wanted } => (game.igor_bombs() == kind) == is_wanted,
        }
    }
}

impl Counted {
    fn count_in(self, game: &Game) -> usize {
        let on_the_screen = game.enemies().iter().filter(|enemy| enemy.position().is_some());
        match self {
            Counted::Bombs => game.bombs().len(),
            Counted::Frozen => {
                on_the_screen.filter(|enemy| matches!(enemy.condition(), Condition::Frozen { .. })).count()
            }
            Counted::Enemies => on_the_screen.count(),
        }
    }
}

impl Comparison {
    fn is_right(self, seen: usize, expected: usize) -> bool {
        match self {
            Comparison::Equal => seen == expected,
            Comparison::Different => seen != expected,
            Comparison::AtLeast => seen >= expected,
            Comparison::AtMost => seen <= expected,
            Comparison::More => seen > expected,
            Comparison::Less => seen < expected,
        }
    }
}

impl FromStr for Plan {
    type Err = UnreadablePlan;

    fn from_str(text: &str) -> Result<Plan, UnreadablePlan> {
        let file: PlanFile = toml::from_str(text).map_err(|error| UnreadablePlan(error.to_string()))?;
        let steps = file.steps.into_iter().map(Step::try_from).collect::<Result<_, _>>()?;
        Ok(Plan { target_frame: file.target_frame, steps })
    }
}

impl TryFrom<StepFile> for Step {
    type Error = UnreadablePlan;

    fn try_from(file: StepFile) -> Result<Step, UnreadablePlan> {
        let [first_column, last_column] = file.columns;
        let [first_row, last_row] = file.rows;
        Ok(Step {
            requirements: file.when.split(" and ").map(str::parse).collect::<Result<_, _>>()?,
            columns: first_column..=last_column,
            rows: first_row..=last_row,
            before_frame: file.before_frame,
        })
    }
}

impl FromStr for Requirement {
    type Err = UnreadablePlan;

    /// Reads `bombs >= 1` or `bomb_kind == blue`.
    fn from_str(text: &str) -> Result<Requirement, UnreadablePlan> {
        let unreadable = || UnreadablePlan(format!("cannot read the condition {text:?}"));
        let words: Vec<&str> = text.split(' ').collect();
        let &[measure, comparison, value] = &words[..] else { return Err(unreadable()) };
        let comparison = match comparison {
            "==" => Comparison::Equal,
            "!=" => Comparison::Different,
            ">=" => Comparison::AtLeast,
            "<=" => Comparison::AtMost,
            ">" => Comparison::More,
            "<" => Comparison::Less,
            _ => return Err(unreadable()),
        };
        let counted = match measure {
            "bombs" => Counted::Bombs,
            "frozen" => Counted::Frozen,
            "enemies" => Counted::Enemies,
            "bomb_kind" => {
                let kind = match value {
                    "classic" => BombKind::Classic,
                    "black" => BombKind::Black,
                    "blue" => BombKind::Blue,
                    "green" => BombKind::Green,
                    _ => return Err(unreadable()),
                };
                return match comparison {
                    Comparison::Equal => Ok(Requirement::Bombs { kind, is_wanted: true }),
                    Comparison::Different => Ok(Requirement::Bombs { kind, is_wanted: false }),
                    _ => Err(unreadable()),
                };
            }
            _ => return Err(unreadable()),
        };
        let expected = value.parse().map_err(|_| unreadable())?;
        Ok(Requirement::Count { counted, comparison, expected })
    }
}
