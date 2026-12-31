//! The boss of level 100. A blast breaks its shield, and another one hurts it before the shield comes back.

pub mod fireball;

use crate::bomb::BLAST_RADIUS;
use crate::clock::CYCLES_PER_SECOND;
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Position, Velocity};
use crate::hurry_up::HurryUps;
use crate::keys::Direction;
use crate::particle::{Splinters, scatter};
use crate::shaking::Shaking;
use crate::stage::{Birth, Stage};
use fireball::Ring;

pub const LEVEL: u32 = 100;
const LIVES: usize = 3;
const PLACE_AT_THE_START: Position = Position { x: 200.0, y: 29.0 };
const REACH: f64 = 30.0;
const HEIGHT_OF_ITS_HEART: f64 = -10.0;
const SPEED: f64 = 6.5;
const CLOSE_TO_ITS_DESTINATION: f64 = 10.0;
const SHORTEST_FLIGHT: f64 = 140.0;
const SHORTEST_FLIGHT_ACROSS: f64 = 60.0;
const CYCLES_TO_ARRIVE: f64 = 38.0;
const CYCLES_TO_TURN: f64 = 7.0;
const CYCLES_OF_REST: f64 = 3.5 * CYCLES_PER_SECOND;
const CYCLES_OF_ANGER: f64 = 15.0 * CYCLES_PER_SECOND;
const CYCLES_TO_CALM_DOWN: f64 = CYCLES_PER_SECOND;
const CYCLES_OUT_OF_REACH: f64 = 3.0 * CYCLES_PER_SECOND;
const FLUTTER_PER_FRAME: f64 = 0.1;
const FLUTTER: Velocity = Velocity { x: 5.0, y: 10.0 };
const PAIN_SHAKING: (f64, f64) = (CYCLES_PER_SECOND, 2.0);
const DEATH_SHAKING: (f64, f64) = (5.0 * CYCLES_PER_SECOND, 3.0);
const LAST_SHAKING: (f64, f64) = (1.5 * CYCLES_PER_SECOND, 5.0);
const CONVULSION_SHAKING: (f64, f64) = (CYCLES_PER_SECOND, 1.0);
const RISE_OF_THE_DEAD: f64 = 1.5;
const RISE_OF_THE_DEAD_FROM_THE_BOTTOM: f64 = 3.0;
const MIDDLE_OF_THE_SCREEN: f64 = 250.0;
const TOP_OF_THE_RISE: f64 = -50.0;
const SPEED_OF_THE_DIVE: f64 = 5.0;
const GRAVITY_OF_THE_DIVE: f64 = 0.1;
const END_OF_THE_DIVE: f64 = 1300.0;
const ROLLS_OF_THE_BLOOD_WHILE_RISING: usize = 5;
const ROLLS_OF_THE_BLOOD_WHILE_DIVING: usize = 5;
/// What the hurry up counts for each cycle, besides that cycle, once the bat is dying.
const EXTRA_HASTE_AFTER_ITS_DEATH: f64 = 3.0;

/// What a blast would do to the bat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Guard {
    /// Break its shield.
    Shielded,
    /// Hurt it.
    Bare,
    /// Nothing: it has just been hurt.
    Untouchable,
    Dying,
}

#[derive(Clone, Copy, Debug)]
enum Doing {
    Arriving { left: f64 },
    Turning { left: f64, destination: Position },
    Flying { destination: Position },
    Resting,
    Hovering,
    Rising,
    Diving,
}

#[derive(Clone, Debug)]
pub struct Bat {
    position: Position,
    /// When it rests its picture flutters around its place, and it leaves from its picture.
    picture: Position,
    velocity: Velocity,
    facing: Direction,
    lives: usize,
    has_shield: bool,
    doing: Doing,
    cycles_before_its_next_move: Option<f64>,
    cycles_out_of_reach: f64,
    flutter: f64,
    has_just_stopped: bool,
    pub ring: Option<Ring>,
    pub is_gone: bool,
}

impl Bat {
    pub fn arriving() -> Bat {
        Bat {
            position: PLACE_AT_THE_START,
            picture: PLACE_AT_THE_START,
            velocity: Velocity::NONE,
            facing: Direction::Right,
            lives: LIVES,
            has_shield: false,
            doing: Doing::Arriving { left: CYCLES_TO_ARRIVE },
            cycles_before_its_next_move: None,
            cycles_out_of_reach: 0.0,
            flutter: 0.0,
            has_just_stopped: false,
            ring: None,
            is_gone: false,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn lives(&self) -> usize {
        self.lives
    }

    pub fn guard(&self) -> Guard {
        if self.lives == 0 {
            Guard::Dying
        } else if self.cycles_out_of_reach > 0.0 {
            Guard::Untouchable
        } else if self.has_shield {
            Guard::Shielded
        } else {
            Guard::Bare
        }
    }

    /// Where it will be soon, for some time.
    pub fn next_place(&self) -> Position {
        match self.doing {
            Doing::Turning { destination, .. } | Doing::Flying { destination } => destination,
            _ => self.position,
        }
    }

    fn is_dying(&self) -> bool {
        self.guard() == Guard::Dying
    }

    pub fn cycles_out_of_reach(&self) -> f64 {
        self.cycles_out_of_reach
    }

    pub fn can_be_hurt(&self) -> bool {
        matches!(self.guard(), Guard::Shielded | Guard::Bare)
    }

    /// The balls of fire appear at that moment, if they do.
    pub fn undergo_a_blast(&mut self, birth: Birth, shaking: &mut Shaking) {
        if !self.can_be_hurt() {
            return;
        }
        if self.has_shield {
            self.has_shield = false;
            self.leave_from_its_picture();
            self.get_angry(birth);
        } else {
            self.leave_from_its_picture();
            self.cycles_out_of_reach = CYCLES_OUT_OF_REACH;
            self.has_shield = true;
            self.calm_down();
            self.lose_a_life(shaking);
        }
    }

    fn get_angry(&mut self, birth: Birth) {
        self.stop(Doing::Hovering);
        self.ring = Some(Ring::around(self.position, birth));
        self.cycles_before_its_next_move = Some(CYCLES_OF_ANGER);
    }

    fn calm_down(&mut self) {
        self.ring = None;
        self.cycles_before_its_next_move = Some(CYCLES_TO_CALM_DOWN);
    }

    fn lose_a_life(&mut self, shaking: &mut Shaking) {
        self.lives -= 1;
        if self.lives > 0 {
            self.doing = Doing::Hovering;
            let (cycles, power) = PAIN_SHAKING;
            shaking.start(cycles, power);
            return;
        }
        let (cycles, power) = DEATH_SHAKING;
        shaking.start(cycles, power);
        self.stop(Doing::Rising);
        self.has_shield = false;
        self.cycles_before_its_next_move = None;
        self.velocity.y = -rise_from(self.position.y);
    }

    fn stop(&mut self, doing: Doing) {
        self.velocity = Velocity::NONE;
        self.has_just_stopped = true;
        self.doing = doing;
    }

    fn leave_from_its_picture(&mut self) {
        self.position = self.picture;
    }

    fn choose_a_destination(&mut self, dice: &mut Dice) {
        let destination = loop {
            let place = Position { x: 40.0 + f64::from(dice.roll(320)), y: 50.0 + f64::from(dice.roll(400)) };
            if place.distance_to(self.position) >= SHORTEST_FLIGHT
                && (place.x - self.position.x).abs() >= SHORTEST_FLIGHT_ACROSS
            {
                break place;
            }
        };
        let direction = if destination.x < self.position.x { Direction::Left } else { Direction::Right };
        if direction == self.facing {
            self.doing = Doing::Flying { destination };
        } else {
            self.facing = direction;
            self.stop(Doing::Turning { left: CYCLES_TO_TURN, destination });
        }
    }

    fn follow_its_plan(&mut self, cycles: f64, dice: &mut Dice) {
        let Some(left) = self.cycles_before_its_next_move else { return };
        self.cycles_before_its_next_move = Some(left - cycles);
        if left > cycles {
            return;
        }
        if self.ring.is_some() {
            self.calm_down();
            self.has_shield = true;
            return;
        }
        self.cycles_before_its_next_move = None;
        self.choose_a_destination(dice);
        self.leave_from_its_picture();
    }

    fn finish_its_gesture(&mut self, cycles: f64, dice: &mut Dice) {
        match &mut self.doing {
            Doing::Arriving { left } => {
                *left -= cycles;
                if *left <= 0.0 {
                    self.has_shield = true;
                    self.choose_a_destination(dice);
                }
            }
            Doing::Turning { left, destination } => {
                *left -= cycles;
                if *left <= 0.0 {
                    self.doing = Doing::Flying { destination: *destination };
                }
            }
            _ => {}
        }
    }

    fn touches(&self, victim: Position) -> bool {
        self.can_be_hurt() && self.position.lowered(-HEIGHT_OF_ITS_HEART).distance_to(victim) <= REACH
    }

    fn travel(&mut self, cycles: f64) {
        if !self.has_just_stopped {
            self.position.x += self.velocity.x * cycles;
            self.position.y += self.velocity.y * cycles;
        }
        self.has_just_stopped = false;
    }

    fn steer(&mut self) {
        let Doing::Flying { destination } = self.doing else { return };
        let angle = (destination.y - self.position.y).atan2(destination.x - self.position.x);
        self.velocity = Velocity { x: angle.cos() * SPEED, y: angle.sin() * SPEED };
        if destination.distance_to(self.position) <= CLOSE_TO_ITS_DESTINATION {
            self.stop(Doing::Resting);
            self.flutter = 0.0;
            self.cycles_before_its_next_move = Some(CYCLES_OF_REST);
        }
    }

    fn agonize(&mut self, stage: &mut Stage) {
        match self.doing {
            Doing::Rising => {
                Bat::bleed_while_rising(stage);
                if self.position.y <= TOP_OF_THE_RISE {
                    self.doing = Doing::Diving;
                    self.velocity.y = SPEED_OF_THE_DIVE;
                    self.dive(stage);
                }
            }
            Doing::Diving => {
                if stage.dice.roll(2) == 0 {
                    stage.dice.skip(ROLLS_OF_THE_BLOOD_WHILE_DIVING);
                }
                self.dive(stage);
            }
            _ => {}
        }
    }

    fn bleed_while_rising(stage: &mut Stage) {
        if stage.dice.roll(6) != 0 {
            return;
        }
        let count = stage.dice.roll(3) as usize + 1;
        let origin = Position { x: f64::from(stage.dice.roll(400)), y: 0.0 };
        scatter(Splinters::Stone, origin, count, stage);
        let (cycles, power) = CONVULSION_SHAKING;
        stage.shaking.start(cycles, power);
        stage.dice.skip(ROLLS_OF_THE_BLOOD_WHILE_RISING);
    }

    fn dive(&mut self, stage: &mut Stage) {
        self.velocity.y += GRAVITY_OF_THE_DIVE * stage.clock.cycles_per_frame();
        if stage.dice.roll(2) == 0 {
            let count = stage.dice.roll(2) as usize + 1;
            scatter(Splinters::Fire, self.position, count, stage);
        }
        if self.position.y >= END_OF_THE_DIVE {
            let (cycles, power) = LAST_SHAKING;
            stage.shaking.start(cycles, power);
            self.is_gone = true;
        }
    }

    fn draw(&mut self) {
        self.picture = self.position;
        if matches!(self.doing, Doing::Resting) {
            self.flutter -= FLUTTER_PER_FRAME * self.facing.sign();
            self.picture.x += self.flutter.sin() * FLUTTER.x;
            self.picture.y += self.flutter.cos() * FLUTTER.y;
        }
        self.picture = Position { x: to_the_twentieth(self.picture.x), y: to_the_twentieth(self.picture.y) };
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        if self.is_dying() {
            stage.hurry_ups.come_closer(EXTRA_HASTE_AFTER_ITS_DEATH * cycles);
        } else {
            stage.hurry_ups = HurryUps::starting(stage.options, stage.lives);
        }
        self.follow_its_plan(cycles, &mut stage.dice);
        self.finish_its_gesture(cycles, &mut stage.dice);
        if self.touches(stage.igor.body.position) {
            stage.igor.die();
        }
        self.travel(cycles);
        self.cycles_out_of_reach -= cycles;
        self.steer();
        self.agonize(stage);
        self.draw();
    }

    /// How long its body takes to fall out of the screen: it goes up first.
    pub fn frames_to_disappear(&self, cycles_per_frame: f64) -> f64 {
        let Position { y, .. } = self.position;
        let whole_dive = cycles_to_dive(TOP_OF_THE_RISE, SPEED_OF_THE_DIVE);
        let cycles = match self.doing {
            Doing::Diving => cycles_to_dive(y, self.velocity.y),
            _ => whole_dive + (y - TOP_OF_THE_RISE) / rise_from(y),
        };
        cycles / cycles_per_frame
    }

    /// A bomb on the ground spares those who are under its platform.
    pub fn is_within_the_blast(&self, bomb: Position, bomb_is_on_the_ground: bool) -> bool {
        let is_under_the_platform = bomb_is_on_the_ground && self.position.y > bomb.y + CELL_SIZE;
        !self.is_gone && !is_under_the_platform && self.position.distance_to(bomb) <= BLAST_RADIUS
    }
}

pub fn update(stage: &mut Stage) {
    let Some(mut bat) = stage.bat.take() else { return };
    if !bat.is_gone {
        bat.update(stage);
    }
    stage.bat = Some(bat);
}

/// The speed of a dying bat, before it dives.
fn rise_from(height: f64) -> f64 {
    if height >= MIDDLE_OF_THE_SCREEN { RISE_OF_THE_DEAD_FROM_THE_BOTTOM } else { RISE_OF_THE_DEAD }
}

fn cycles_to_dive(from: f64, speed: f64) -> f64 {
    let fall = END_OF_THE_DIVE - from;
    ((speed * speed + 2.0 * GRAVITY_OF_THE_DIVE * fall).sqrt() - speed) / GRAVITY_OF_THE_DIVE
}

/// The Flash player puts pictures on twentieths of a pixel.
fn to_the_twentieth(coordinate: f64) -> f64 {
    (coordinate * 20.0).trunc() / 20.0
}
