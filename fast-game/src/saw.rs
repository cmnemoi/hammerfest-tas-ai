use crate::bomb::{Bomb, BombKind, Contact};
use crate::dice::Dice;
use crate::enemy::{DEADLY_REACH, Enemy};
use crate::geometry::{Cell, Position, Size, Velocity};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::level::Level;
use crate::particle::{Splinters, scatter, scatter_towards};
use crate::stage::Stage;

const SPEED: f64 = 3.0;
const REACH_BELOW: f64 = 28.0;
/// Of its square picture, when it stands upright.
const SIDE: f64 = 37.27;
/// It turns its feet to the platform little by little: by this part of what is left, at each frame.
const PROMPTNESS: f64 = 0.3;
const PUSH_BACKWARDS: f64 = 3.0;
const PUSH_OFF_A_WALL: f64 = 4.0;
const PUSH_OFF_THE_GROUND: f64 = 13.0;
const LEAP_BESIDE_A_WALL: f64 = 8.0;
const SPARKS_WHEN_IT_PUSHES_A_BOMB: usize = 2;
const STUN: f64 = 96.0;
const SPLINTERS_WHEN_STUNNED: usize = 5;
const SPLINTERS_WHEN_AWAKE: usize = 3;
const FEWEST_SPARKS: usize = 3;
const MOST_EXTRA_SPARKS: i32 = 5;
const ROLLS_FOR_THE_SHAKING_PICTURE: usize = 4;

/// Goes round the platforms and kills Igor. The level can end without it.
#[derive(Clone, Copy, Debug)]
pub struct Saw {
    number: usize,
    /// It acts just after them.
    enemies_before_it: usize,
    pub position: Position,
    course: Course,
    /// The last place where a platform supported it: it goes back there when it recovers, and goes on as it did.
    last_supported: Supported,
    reach: f64,
    /// In degrees, none when it stands on the ground.
    tilt: f64,
    has_looked_for_igor: bool,
    /// In cycles.
    stun_left: f64,
}

#[derive(Clone, Copy, Debug)]
struct Course {
    way: Way,
    /// Where the platform is.
    support: Way,
}

#[derive(Clone, Copy, Debug)]
struct Supported {
    position: Position,
    course: Course,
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

    /// Of whoever has the feet there, in degrees.
    fn tilt(self) -> f64 {
        f64::from(self.rows).atan2(f64::from(self.columns)).to_degrees() - 90.0
    }
}

impl Saw {
    /// Nothing when there is no platform to go round.
    pub fn appear(
        cell: Cell,
        number: usize,
        enemies_before_it: usize,
        level: &Level,
        dice: &mut Dice,
    ) -> Option<Saw> {
        let is_possible = |(way, support): &(Way, Way)| {
            !level.is_solid(way.from(cell)) && level.is_solid(support.from(cell))
        };
        let starts: Vec<(Way, Way)> = POSSIBLE_STARTS.into_iter().filter(is_possible).collect();
        let &(way, support) = starts.get(dice.roll(starts.len() as i32) as usize)?;
        let position = cell.standing_position();
        let course = Course { way, support };
        Some(Saw {
            number,
            enemies_before_it,
            position,
            course,
            last_supported: Supported { position, course },
            reach: DEADLY_REACH,
            tilt: PROMPTNESS * support.tilt(),
            has_looked_for_igor: false,
            stun_left: 0.0,
        })
    }

    pub fn is_stunned(&self) -> bool {
        self.stun_left > 0.0
    }

    /// What kills the others only stops it for a while.
    fn stun(&mut self, stage: &mut Stage) {
        if !self.is_stunned() {
            let side = if self.course.way.columns < 0 { Direction::Left } else { Direction::Right };
            scatter_towards(Some(side), Splinters::Metal, self.position, SPLINTERS_WHEN_STUNNED, stage);
            let pebbles = stage.dice.roll(4) as usize;
            scatter_towards(Some(side), Splinters::Stone, self.position, pebbles, stage);
        }
        self.stun_left = STUN;
    }

    fn recover(&mut self, stage: &mut Stage) {
        if stage.dice.roll(10) == 0 {
            scatter(Splinters::Fire, self.position, 1, stage);
        }
        self.stun_left -= stage.clock.cycles_per_frame();
        if !self.is_stunned() {
            Supported { position: self.position, course: self.course } = self.last_supported;
            scatter(Splinters::Stone, self.position, SPLINTERS_WHEN_AWAKE, stage);
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        if self.is_stunned() {
            self.recover(stage);
        }
        let is_igor_below = stage.choose_igor().y > self.position.y;
        self.reach = if is_igor_below { REACH_BELOW } else { DEADLY_REACH };
        if !self.has_looked_for_igor {
            stage.choose_igor();
            self.has_looked_for_igor = true;
        }
        if !self.is_stunned() {
            self.advance(stage);
        }
        if !self.is_stunned() {
            self.turn_its_feet_to_the_platform();
        }
        if self.is_stunned() {
            stage.dice.skip(ROLLS_FOR_THE_SHAKING_PICTURE);
        }
    }

    fn turn_its_feet_to_the_platform(&mut self) {
        let left_to_turn = (self.course.support.tilt() - self.tilt + 180.0).rem_euclid(360.0) - 180.0;
        self.tilt += PROMPTNESS * left_to_turn;
    }

    fn size(&self) -> Size {
        let (height, width) = self.tilt.to_radians().sin_cos();
        let side = SIDE * (height.abs() + width.abs());
        Size { width: side, height: side }
    }

    /// The ice it runs into can stun it on its way.
    fn advance(&mut self, stage: &mut Stage) {
        let left = self.position.cell();
        let stride = SPEED * stage.clock.cycles_per_frame();
        self.position.x += f64::from(self.course.way.columns) * stride;
        self.position.y += f64::from(self.course.way.rows) * stride;
        let entered = self.position.cell();
        if entered != left {
            self.meet_everyone(entered, stage);
            if !self.is_stunned() {
                self.follow_the_platform(entered, stage.level);
            }
        }
        if stage.level.is_solid(self.course.support.from(entered)) {
            self.last_supported = Supported { position: self.position, course: self.course };
        }
    }

    fn meet_everyone(&mut self, cell: Cell, stage: &mut Stage) {
        let igor_arrived = stage.igor.body.last_arrival_in_a_cell;
        self.meet_bombs(cell, |bomb| bomb.body.last_arrival_in_a_cell < igor_arrived, stage);
        if stage.igor.occupies(cell) {
            let mut igor = stage.igor;
            self.meet_igor(&mut igor, stage);
            stage.igor = igor;
        }
        self.meet_bombs(cell, |bomb| bomb.body.last_arrival_in_a_cell >= igor_arrived, stage);
        for index in 0..stage.enemies.len() {
            let enemy = stage.enemies[index];
            if enemy.occupies(cell) {
                self.meet_enemy(&enemy, stage);
            }
        }
    }

    fn meet_bombs(&mut self, cell: Cell, are_met_now: impl Fn(&Bomb) -> bool, stage: &mut Stage) {
        for index in 0..stage.bombs.len() {
            let mut bomb = stage.bombs[index];
            if bomb.occupies(cell) && are_met_now(&bomb) {
                self.meet_bomb(&mut bomb, stage);
                stage.saws[self.number] = *self;
                if bomb.contact_with(self.position, self.size()) == Contact::Certain {
                    bomb.feel_a_touch(stage);
                }
                *self = stage.saws[self.number];
                stage.bombs[index] = bomb;
            }
        }
    }

    fn meet_igor(&self, igor: &mut Igor, stage: &mut Stage) {
        self.throw_sparks_on(igor, stage);
        if self.is_deadly_at(igor.body.position) {
            igor.die();
        }
    }

    /// Even when his shield protects him.
    fn throw_sparks_on(&self, igor: &Igor, stage: &mut Stage) {
        if !self.is_stunned() && igor.overlaps(self.position, self.size()) {
            let sparks = stage.dice.roll(MOST_EXTRA_SPARKS) as usize + FEWEST_SPARKS;
            scatter(Splinters::Bomb, self.position, sparks, stage);
        }
    }

    fn meet_bomb(&self, bomb: &mut Bomb, stage: &mut Stage) {
        if self.is_stunned() || !bomb.is_from_igor() {
            return;
        }
        match bomb.contact_with(self.position, self.size()) {
            Contact::Certain => {
                let push = self.push();
                bomb.be_pushed_by_a_saw(push);
                let side = if push.x < 0.0 { Direction::Left } else { Direction::Right };
                scatter_towards(
                    Some(side),
                    Splinters::Fire,
                    bomb.position(),
                    SPARKS_WHEN_IT_PUSHES_A_BOMB,
                    stage,
                );
            }
            Contact::Possible => stage.breaks_an_unknown_rule = true,
            Contact::Impossible => {}
        }
    }

    /// Away from its platform, and where it comes from.
    fn push(&self) -> Velocity {
        let Course { way, support } = self.course;
        let goes_along_a_wall = way.columns == 0;
        if goes_along_a_wall {
            Velocity { x: -PUSH_OFF_A_WALL * f64::from(support.columns), y: -LEAP_BESIDE_A_WALL }
        } else {
            Velocity {
                x: -PUSH_BACKWARDS * f64::from(way.columns),
                y: -PUSH_OFF_THE_GROUND * f64::from(support.rows),
            }
        }
    }

    /// Only a block of ice with some speed disturbs it.
    fn meet_enemy(&mut self, enemy: &Enemy, stage: &mut Stage) {
        if !enemy.strikes() {
            return;
        }
        if self.position.overlaps(self.size(), enemy.body.position, enemy.size()) {
            self.stun(stage);
        }
    }

    fn follow_the_platform(&mut self, cell: Cell, level: &Level) {
        let Course { way, support } = self.course;
        if !level.stops_a_crawler(support.from(cell)) {
            self.turn(Course { way: support, support: way.opposite() }, cell);
        }
        for _ in 0..4 {
            let Course { way, support } = self.course;
            if !level.stops_a_crawler(way.from(cell)) {
                return;
            }
            self.turn(Course { way: support.opposite(), support: way }, cell);
        }
    }

    fn turn(&mut self, course: Course, cell: Cell) {
        self.course = course;
        self.position = cell.standing_position();
    }

    pub fn is_deadly_at(&self, position: Position) -> bool {
        !self.is_stunned() && self.position.is_within(self.reach, position)
    }

    pub fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen()
            && [center, center.left(), center.right(), center.above(), center.below()].contains(&cell)
    }
}

pub fn update_those_after(enemies: usize, stage: &mut Stage) {
    change_those(|saw| saw.enemies_before_it == enemies, stage, Saw::update);
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &mut Stage) {
    let cell = igor.body.position.cell();
    for index in 0..stage.saws.len() {
        let saw = stage.saws[index];
        if saw.occupies(cell) {
            saw.meet_igor(igor, stage);
        }
    }
}

pub fn meet_enemy(enemy: &Enemy, stage: &mut Stage) {
    let cell = enemy.body.position.cell();
    change_those(|saw| saw.occupies(cell), stage, |saw, stage| saw.meet_enemy(enemy, stage));
}

pub fn undergo_a_blast(bomb: &Bomb, kind: BombKind, stage: &mut Stage) {
    change_those(
        |saw| bomb.blows(saw.position),
        stage,
        |saw, stage| {
            saw.stun(stage);
            kind.roll_for_the_leap_of_someone_who_stays(&mut stage.dice);
        },
    );
}

fn change_those(are_chosen: impl Fn(&Saw) -> bool, stage: &mut Stage, change: impl Fn(&mut Saw, &mut Stage)) {
    for index in 0..stage.saws.len() {
        let mut saw = stage.saws[index];
        if are_chosen(&saw) {
            change(&mut saw, stage);
            stage.saws[index] = saw;
        }
    }
}

pub fn touches(bomb: &Bomb, stage: &Stage) -> bool {
    let cell = bomb.position().cell();
    stage
        .saws
        .iter()
        .any(|saw| saw.occupies(cell) && bomb.contact_with(saw.position, saw.size()) == Contact::Certain)
}

pub fn meet_bomb(bomb: &mut Bomb, stage: &mut Stage) {
    let cell = bomb.position().cell();
    for index in 0..stage.saws.len() {
        let saw = stage.saws[index];
        if saw.occupies(cell) {
            saw.meet_bomb(bomb, stage);
        }
    }
}
