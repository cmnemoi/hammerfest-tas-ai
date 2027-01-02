use crate::clock::Friction;
use crate::geometry::{Cell, Position, Velocity};
use crate::level::{Level, Ray, Teleporter, Tile};
use crate::stage::{Arrival, Stage};

const RISING_GRAVITY: f64 = 1.0;
const FALLING_GRAVITY: f64 = 0.9;
const SLOWEST_SPEED: f64 = 0.2;
const BLAST_ON_THE_GROUND: f64 = -5.0;
const FASTEST_BLAST: f64 = -10.0;
const LONGEST_STRIDE: f64 = 20.0;
const LEFT_BORDER: f64 = 10.0;
const RIGHT_BORDER: f64 = 390.0;
const FASTEST_BEFORE_A_BUMPER: f64 = 20.0;
const BUMP_DOWN: f64 = 5.0;
const BUMP_ACROSS: f64 = 7.0;
pub const BOTTOM_OF_THE_SCREEN: f64 = 550.0;

/// What moves in a level, whoever it is.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub position: Position,
    pub previous_position: Position,
    pub last_arrival_in_a_cell: Arrival,
    pub velocity: Velocity,
    pub fall_factor: f64,
    pub rise_factor: f64,
    pub is_stable: bool,
    /// Whether the ground slows the body less than the air does.
    pub slides: bool,
    pub ground_friction: Friction,
    /// Divides the power of the blasts.
    pub resistance_to_blasts: f64,
    pub ignores_friction: bool,
    /// Nothing pulls it down, and ceilings stop it.
    pub floats: bool,
    /// Blasts push it further, but only across.
    pub is_caught_in_flight: bool,
    /// Without substance, the body falls through platforms and walls.
    pub has_substance: bool,
    pub ignores_walls: bool,
    pub ignores_borders: bool,
    pub lands_on_platforms: bool,
    pub ignores_next_gravity: bool,
    pub ignores_next_platform: bool,
    /// Whether the sides of a platform stop the body when it crosses them.
    pub bumps_into_platform_sides: bool,
    pub ends_its_travel: bool,
    /// The teleporter that the body has just come out of: it must leave it before entering again.
    pub last_teleporter: Option<Teleporter>,
    /// The cells around the exit of a teleporter hold the body twice, until it enters another one: what comes
    /// there meets it twice.
    pub is_there_twice: bool,
    pub has_gone_through_a_bumper: bool,
    pub fall_start: Option<f64>,
}

/// Reacts to what its body meets.
pub trait Traveller {
    fn body(&mut self) -> &mut Body;

    fn hit_a_wall(&mut self, _stage: &mut Stage) {
        self.body().velocity.x = 0.0;
    }

    /// Once at most in a stride: whoever hits two walls at once in a corner bounces twice first.
    fn leave_a_wall(&mut self, _stage: &mut Stage) {}

    fn land(&mut self, _fallen_height: f64, stage: &mut Stage) {
        self.body().settle_on_the_ground(stage);
    }

    fn hit_a_ceiling(&mut self) {}

    /// Called before each travel.
    fn think(&mut self, _stage: &mut Stage) {}

    fn enter_a_cell(&mut self, _stage: &mut Stage) {}

    fn end_the_travel(&mut self) {}
}

struct Stride {
    x: f64,
    y: f64,
}

/// Finding the cells of a position is slow, and each stride needs them many times.
#[derive(Clone, Copy)]
struct Footing {
    position: Position,
    cell: Cell,
    cell_under_feet: Cell,
}

impl Footing {
    fn at(position: Position) -> Footing {
        Footing { position, cell: position.cell(), cell_under_feet: position.cell_under_feet() }
    }
}

/// Moves a body during one frame.
pub fn advance(traveller: &mut impl Traveller, stage: &mut Stage) {
    traveller.body().undergo_gravity(stage);
    if traveller.body().is_moving() {
        traveller.body().ignores_next_gravity = false;
        traveller.think(stage);
        travel(traveller, stage);
    }
    traveller.body().ends_its_travel = false;
    traveller.end_the_travel();
    traveller.body().undergo_friction(stage);
}

fn travel(traveller: &mut impl Traveller, stage: &mut Stage) {
    let cycles = stage.clock.cycles_per_frame();
    let Velocity { x, y } = traveller.body().velocity;
    let (x, y) = (x * cycles, y * cycles);
    let strides = (x.abs() / LONGEST_STRIDE).ceil().max((y.abs() / LONGEST_STRIDE).ceil());
    let mut stride = Stride { x: x / strides, y: y / strides };
    let mut origin = Footing::at(traveller.body().position);
    for _ in 0..strides as u32 {
        if traveller.body().ends_its_travel {
            break;
        }
        origin = take_a_stride(traveller, origin, &mut stride, stage);
    }
}

/// Returns where the next stride starts from.
fn take_a_stride(
    traveller: &mut impl Traveller,
    origin: Footing,
    stride: &mut Stride,
    stage: &mut Stage,
) -> Footing {
    let Position { x, y } = origin.position;
    traveller.body().previous_position = origin.position;
    traveller.body().position = Position { x: x + stride.x, y: y + stride.y };
    let mut arrival = Footing::at(traveller.body().position);
    let mut has_hit_a_wall = false;
    for is_blocked in [Body::pushes_against_a_wall, Body::is_inside_a_wall, Body::falls_on_a_wall] {
        if is_blocked(traveller.body(), origin, arrival, stride, stage) {
            traveller.body().position.x = x;
            stride.x = 0.0;
            traveller.hit_a_wall(stage);
            has_hit_a_wall = true;
            arrival = Footing::at(traveller.body().position);
        }
    }
    if has_hit_a_wall {
        traveller.leave_a_wall(stage);
    }
    if traveller.body().reaches_a_platform(origin, arrival, stride, stage) {
        if traveller.body().ignores_next_platform {
            traveller.body().ignores_next_platform = false;
        } else {
            stride.y = 0.0;
            land(traveller, stage);
            arrival = Footing::at(traveller.body().position);
        }
    }
    if traveller.body().reaches_a_ceiling(origin.position, stride, stage) {
        stride.y = 0.0;
        traveller.hit_a_ceiling();
    }
    if origin.cell == arrival.cell {
        return arrival;
    }
    change_cell(traveller, origin.cell, arrival.cell, stride, stage);
    Footing::at(traveller.body().position)
}

fn change_cell(
    traveller: &mut impl Traveller,
    left: Cell,
    entered: Cell,
    stride: &mut Stride,
    stage: &mut Stage,
) {
    traveller.body().last_arrival_in_a_cell = stage.next_arrival();
    if traveller.body().falls_into_the_side_of_a_platform(left, entered, stage) {
        traveller.body().position = left.standing_position();
        stride.y = 0.0;
        let fallen_height = traveller.body().fallen_height();
        traveller.land(fallen_height, stage);
    } else if traveller.body().falls_through_the_corner_of_a_platform(left, entered, stage) {
        traveller.body().position = left.standing_position();
        stride.x = 0.0;
        traveller.hit_a_wall(stage);
    } else {
        traveller.body().is_there_twice = false;
        traveller.enter_a_cell(stage);
    }
}

fn land(traveller: &mut impl Traveller, stage: &mut Stage) {
    let fallen_height = traveller.body().fallen_height();
    traveller.land(fallen_height, stage);
    traveller.body().fall_start = None;
}

impl Body {
    pub fn at(position: Position) -> Body {
        Body {
            position,
            previous_position: position,
            last_arrival_in_a_cell: Arrival::AT_THE_START,
            velocity: Velocity::NONE,
            fall_factor: 1.0,
            rise_factor: 1.0,
            is_stable: false,
            slides: true,
            ground_friction: Friction::Ground,
            resistance_to_blasts: 1.0,
            ignores_friction: false,
            floats: false,
            is_caught_in_flight: false,
            has_substance: true,
            ignores_walls: false,
            ignores_borders: false,
            lands_on_platforms: true,
            ignores_next_gravity: true,
            ignores_next_platform: false,
            bumps_into_platform_sides: false,
            ends_its_travel: false,
            last_teleporter: None,
            is_there_twice: false,
            has_gone_through_a_bumper: false,
            fall_start: None,
        }
    }

    pub fn is_below_the_screen(&self) -> bool {
        self.position.y >= BOTTOM_OF_THE_SCREEN
    }

    pub fn stay_inside_the_borders(&mut self) {
        if self.position.x < LEFT_BORDER {
            self.position.x = LEFT_BORDER;
        }
        if self.position.x >= RIGHT_BORDER {
            self.position.x = RIGHT_BORDER - 1.0;
        }
    }

    /// Nothing stops it, and nothing slows it down.
    pub fn float(&mut self, cycles: f64) {
        self.position.x += self.velocity.x * cycles;
        self.position.y += self.velocity.y * cycles;
    }

    /// Tells whether the body has just been teleported.
    pub fn go_through_teleporters(&mut self, stage: &mut Stage) -> bool {
        let cell = self.position.cell();
        let Some(entrance) = stage.level.teleporter_at(cell) else {
            self.last_teleporter = None;
            return false;
        };
        if self.last_teleporter == Some(entrance) {
            return false;
        }
        let Some(exit) = stage.level.exit_of(entrance, cell, &mut stage.dice) else { return false };
        self.position = exit.place;
        self.last_teleporter = Some(exit.teleporter);
        self.is_there_twice = true;
        self.ends_its_travel = true;
        true
    }

    /// A bumper lying flat throws up or down, and a standing one throws aside. Tells whether the
    /// body is in one.
    pub fn go_through_bumpers(&mut self, level: &Level) -> bool {
        let is_bumper = |cell: Cell| level.tile_at(cell) == Tile::Ray(Ray::Bumper);
        let cell = self.position.cell();
        if !is_bumper(cell) {
            return false;
        }
        self.has_gone_through_a_bumper = true;
        let lies_flat = is_bumper(cell.left()) || is_bumper(cell.right());
        if lies_flat && self.velocity.y.abs() < FASTEST_BEFORE_A_BUMPER {
            self.velocity = Velocity { x: 0.0, y: self.velocity.y * BUMP_DOWN };
        } else if !lies_flat && self.velocity.x.abs() < FASTEST_BEFORE_A_BUMPER {
            self.velocity = Velocity { x: self.velocity.x * BUMP_ACROSS, y: 0.0 };
        }
        true
    }

    pub fn undergo_a_blast(&mut self, origin: Position, radius: f64, power: f64) {
        let strength =
            (1.0 - self.position.distance_to(origin) / radius) * (power / self.resistance_to_blasts);
        let angle = (self.position.y - origin.y).atan2(self.position.x - origin.x);
        self.velocity.x = angle.cos() * strength;
        self.velocity.y = if self.is_stable {
            BLAST_ON_THE_GROUND
        } else if self.is_caught_in_flight {
            self.velocity.x *= 2.0;
            0.0
        } else {
            (self.velocity.y + angle.sin() * strength).max(FASTEST_BLAST)
        };
        self.is_stable = false;
    }

    pub fn settle_on_the_ground(&mut self, stage: &Stage) {
        self.is_stable = true;
        self.velocity.y = 0.0;
        self.position.y = stage.level.first_free_cell_from(self.position.cell()).standing_position().y;
    }

    /// How many times whoever enters a cell around it meets it.
    pub fn meetings(&self) -> usize {
        if self.is_there_twice { 2 } else { 1 }
    }

    fn is_moving(&self) -> bool {
        self.velocity.x != 0.0 || self.velocity.y != 0.0 || !self.is_stable
    }

    fn undergo_gravity(&mut self, stage: &Stage) {
        if self.velocity.y != 0.0 || !stage.level.is_ground(self.position.cell_under_feet()) {
            self.is_stable = false;
        }
        if self.is_stable || self.ignores_next_gravity || self.floats {
            return;
        }
        let gravity = if self.velocity.y < 0.0 {
            self.rise_factor * RISING_GRAVITY
        } else {
            self.fall_start.get_or_insert(self.position.y);
            self.fall_factor * FALLING_GRAVITY
        };
        self.velocity.y += gravity * stage.clock.cycles_per_frame();
    }

    pub fn undergo_friction(&mut self, stage: &Stage) {
        if !self.ignores_friction {
            if self.slides && self.is_stable {
                self.velocity.x *= stage.clock.friction(self.ground_friction);
            } else {
                self.velocity.x *= stage.clock.friction(Friction::AirAcross);
                self.velocity.y *= stage.clock.friction(Friction::AirDown);
            }
        }
        self.velocity.x = stop_if_slow(self.velocity.x);
        self.velocity.y = stop_if_slow(self.velocity.y);
    }

    fn fallen_height(&self) -> f64 {
        self.fall_start.map_or(0.0, |start| self.position.y - start)
    }

    fn has_walls_to_hit(&self) -> bool {
        self.has_substance && !self.ignores_walls
    }

    fn pushes_against_a_wall(&self, origin: Footing, _: Footing, _: &Stride, stage: &Stage) -> bool {
        if self.velocity.x == 0.0 || !self.has_walls_to_hit() {
            return false;
        }
        let half_a_body = LONGEST_STRIDE / 2.0;
        let front = origin.position.shifted(half_a_body.copysign(self.velocity.x));
        stage.level.is_solid(Cell { column: front.column(), ..origin.cell })
    }

    fn is_inside_a_wall(&self, origin: Footing, arrival: Footing, _: &Stride, stage: &Stage) -> bool {
        let is_leaving_the_screen =
            !self.ignores_borders && !(LEFT_BORDER..RIGHT_BORDER).contains(&self.position.x);
        let same_height = Cell { column: arrival.cell.column, ..origin.cell };
        is_leaving_the_screen || self.has_walls_to_hit() && stage.level.is_solid(same_height)
    }

    fn falls_on_a_wall(&self, origin: Footing, arrival: Footing, stride: &Stride, stage: &Stage) -> bool {
        self.has_walls_to_hit()
            && stride.y > 0.0
            && stage.level.tile_at(origin.cell_under_feet) != Tile::Wall
            && stage.level.tile_at(arrival.cell_under_feet) == Tile::Wall
    }

    fn can_land(&self) -> bool {
        self.has_substance && self.lands_on_platforms
    }

    fn reaches_a_platform(&self, origin: Footing, arrival: Footing, stride: &Stride, stage: &Stage) -> bool {
        self.can_land()
            && stride.y >= 0.0
            && !stage.level.is_ground(origin.cell_under_feet)
            && stage.level.spot(arrival.cell_under_feet).is_top_of_a_platform
    }

    fn reaches_a_ceiling(&self, origin: Position, stride: &Stride, stage: &Stage) -> bool {
        let head = |feet: Position| feet.lowered(-LONGEST_STRIDE / 2.0).cell();
        self.floats
            && stride.y <= 0.0
            && !stage.level.is_solid(head(origin))
            && stage.level.is_solid(head(self.position))
    }

    fn falls_into_the_side_of_a_platform(&self, left: Cell, entered: Cell, stage: &Stage) -> bool {
        self.can_land()
            && self.bumps_into_platform_sides
            && left.row < entered.row
            && self.velocity.y > 0.0
            && !stage.level.is_solid(left)
            && stage.level.is_solid(entered)
            && stage.level.tile_at(entered) != Tile::Outside
    }

    fn falls_through_the_corner_of_a_platform(&self, left: Cell, entered: Cell, stage: &Stage) -> bool {
        self.can_land()
            && self.velocity.y >= 0.0
            && left.column != entered.column
            && left.row != entered.row
            && !stage.level.is_solid(left)
            && stage.level.is_ground(entered)
    }
}

pub fn stop_if_slow(speed: f64) -> f64 {
    if speed.abs() <= SLOWEST_SPEED { 0.0 } else { speed }
}
