use crate::dice::Dice;
use crate::enemy::DEADLY_REACH;
use crate::geometry::{Cell, Position, Size};
use crate::igor::Igor;
use crate::level::Level;
use crate::stage::Stage;

const SPEED: f64 = 3.0;
const REACH_BELOW: f64 = 28.0;
/// It turns on itself, so its size keeps changing: this is the largest.
const LARGEST_SIZE: Size = Size { width: 54.0, height: 54.0 };

/// Goes round the platforms and kills Igor. The level can end without it.
#[derive(Clone, Copy, Debug)]
pub struct Saw {
    pub position: Position,
    way: Way,
    /// Where the platform is.
    support: Way,
    reach: f64,
    has_looked_for_igor: bool,
}

/// One cell further, in one of the four directions.
#[derive(Clone, Copy, Debug)]
struct Way {
    columns: i32,
    rows: i32,
}

const UP: Way = Way { columns: 0, rows: -1 };
const DOWN: Way = Way { columns: 0, rows: 1 };
const LEFT: Way = Way { columns: -1, rows: 0 };
const RIGHT: Way = Way { columns: 1, rows: 0 };

/// The way and the support, in the order in which the game considers them.
const POSSIBLE_STARTS: [(Way, Way); 8] = [
    (RIGHT, DOWN),
    (LEFT, DOWN),
    (RIGHT, UP),
    (LEFT, UP),
    (DOWN, RIGHT),
    (UP, RIGHT),
    (DOWN, LEFT),
    (UP, LEFT),
];

impl Way {
    fn from(self, cell: Cell) -> Cell {
        cell.shifted(self.columns, self.rows)
    }

    fn opposite(self) -> Way {
        Way { columns: -self.columns, rows: -self.rows }
    }
}

impl Saw {
    /// Nothing when there is no platform to go round.
    pub fn appear(cell: Cell, level: &Level, dice: &mut Dice) -> Option<Saw> {
        let is_possible = |(way, support): &(Way, Way)| {
            !level.is_solid(way.from(cell)) && level.is_solid(support.from(cell))
        };
        let starts: Vec<(Way, Way)> = POSSIBLE_STARTS.into_iter().filter(is_possible).collect();
        let &(way, support) = starts.get(dice.roll(starts.len() as i32) as usize)?;
        Some(Saw {
            position: cell.standing_position(),
            way,
            support,
            reach: DEADLY_REACH,
            has_looked_for_igor: false,
        })
    }

    fn update(&mut self, stage: &mut Stage) {
        let is_igor_below = stage.choose_igor().y > self.position.y;
        self.reach = if is_igor_below { REACH_BELOW } else { DEADLY_REACH };
        if !self.has_looked_for_igor {
            stage.choose_igor();
            self.has_looked_for_igor = true;
        }
        let left = self.position.cell();
        let stride = SPEED * stage.clock.cycles_per_frame();
        self.position.x += f64::from(self.way.columns) * stride;
        self.position.y += f64::from(self.way.rows) * stride;
        let entered = self.position.cell();
        if entered != left {
            self.meet_everyone(entered, stage);
            self.follow_the_platform(entered, stage.level);
        }
    }

    fn meet_everyone(&self, cell: Cell, stage: &mut Stage) {
        if stage.igor.occupies(cell) && self.is_deadly_at(stage.igor.body.position) {
            stage.igor.die();
        }
        let disturbs_a_bomb =
            stage.bombs.iter().any(|bomb| bomb.occupies(cell) && self.may_touch(bomb.position()));
        let is_disturbed = stage.enemies.iter().any(|enemy| {
            enemy.disturbs_saws() && enemy.occupies(cell) && self.may_touch(enemy.body.position)
        });
        stage.breaks_an_unknown_rule |= disturbs_a_bomb || is_disturbed;
    }

    fn follow_the_platform(&mut self, cell: Cell, level: &Level) {
        if !level.is_solid(self.support.from(cell)) {
            let around_the_corner = self.support;
            self.support = self.way.opposite();
            self.turn(around_the_corner, cell);
        }
        for _ in 0..4 {
            if !level.is_solid(self.way.from(cell)) {
                return;
            }
            let away_from_the_platform = self.support.opposite();
            self.support = self.way;
            self.turn(away_from_the_platform, cell);
        }
    }

    fn turn(&mut self, way: Way, cell: Cell) {
        self.way = way;
        self.position = cell.standing_position();
    }

    pub fn is_deadly_at(&self, position: Position) -> bool {
        self.position.distance_to(position) <= self.reach
    }

    pub fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen()
            && [center, center.left(), center.right(), center.above(), center.below()].contains(&cell)
    }

    fn may_touch(&self, position: Position) -> bool {
        self.position.overlaps(LARGEST_SIZE, position, LARGEST_SIZE)
    }
}

pub fn update(index: usize, stage: &mut Stage) {
    let mut saw = stage.saws[index];
    saw.update(stage);
    stage.saws[index] = saw;
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    if stage.saws.iter().any(|saw| saw.occupies(cell) && saw.is_deadly_at(igor.body.position)) {
        igor.die();
    }
}

/// A saw throws bombs away, and stops when ice hits it: these rules have not been written yet.
pub fn may_be_disturbed_from(position: Position, stage: &Stage) -> bool {
    stage.saws.iter().any(|saw| saw.occupies(position.cell()) && saw.may_touch(position))
}

pub fn is_any_within(radius: f64, center: Position, stage: &Stage) -> bool {
    stage.saws.iter().any(|saw| saw.position.distance_to(center) <= radius)
}
