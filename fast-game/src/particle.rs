use std::sync::Arc;

use crate::body::{Body, Traveller, advance};
use crate::clock::{Clock, Friction};
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Position, Velocity};
use crate::keys::Direction;
use crate::stage::{Birth, Stage};

const MOST_PARTICLES: usize = 16;
const SHORTEST_LIFE: f64 = 64.0;
const EXTRA_LIFE: f64 = 64.0;
const LIFE_OF_A_SPARK: f64 = 32.0;
const LIFE_OF_A_BLOB: f64 = 96.0;
const GRAVITY_OF_A_BLOB: f64 = 0.6;
const SLOW_SPEED: f64 = 0.5;
const WALL_BOUNCE: f64 = 0.5;
const LOWEST_BOUNCE: f64 = 1.5;
const SCREEN_WIDTH: f64 = 400.0;
const DUST_GRAINS: usize = 7;
const ROLLS_PER_DUST_GRAIN: usize = 6;

/// A splinter. It harms nobody, but rolls dice when it appears, and more of them when the
/// screen is full of splinters.
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    birth: Birth,
    body: Body,
    sticks: bool,
    plan: Option<Velocity>,
    bounce: f64,
    life_left: f64,
    ignores_walls_above: f64,
    is_gone: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Splinters {
    Bomb,
    Enemy,
    Metal,
    Fire,
    Peel,
    Stone,
    Dust,
    /// Sticks to the ground.
    Blob,
}

impl Splinters {
    fn bounce(self) -> f64 {
        match self {
            Splinters::Bomb | Splinters::Fire | Splinters::Stone | Splinters::Dust | Splinters::Blob => 0.6,
            Splinters::Enemy => 0.5,
            Splinters::Peel => 0.4,
            Splinters::Metal => 0.3,
        }
    }

    fn spread(self) -> f64 {
        match self {
            Splinters::Enemy => 0.3,
            _ => 1.0,
        }
    }

    fn extra_rolls_for_their_look(self) -> usize {
        match self {
            Splinters::Metal => 2,
            Splinters::Peel => 1,
            _ => 0,
        }
    }

    fn life(self, dice: &mut Dice) -> f64 {
        let life = SHORTEST_LIFE + EXTRA_LIFE * f64::from(dice.roll(100)) / 100.0;
        match self {
            Splinters::Fire => LIFE_OF_A_SPARK,
            Splinters::Blob => LIFE_OF_A_BLOB,
            _ => life,
        }
    }
}

/// The splinters on the screen. They change nothing until new ones appear, so they only move then:
/// most games are given up before that.
#[derive(Clone, Debug, Default)]
pub struct Particles {
    when_last_moved: Arc<Vec<Particle>>,
    delay: Option<Delay>,
}

#[derive(Clone, Copy, Debug)]
struct Delay {
    first_clock: Clock,
    frames: usize,
}

impl Particles {
    /// Where they are only counts once they have caught up.
    pub fn bodies(&mut self) -> impl Iterator<Item = (Birth, &mut Body)> {
        let particles = Arc::make_mut(&mut self.when_last_moved).iter_mut();
        particles.filter(|particle| !particle.is_gone).map(|particle| (particle.birth, &mut particle.body))
    }

    pub fn wait_one_frame(&mut self, clock: Clock) {
        if !self.when_last_moved.is_empty() {
            self.delay.get_or_insert(Delay { first_clock: clock, frames: 0 }).frames += 1;
        }
    }
}

/// Makes the frames that the particles have waited for happen, in the level as it is.
pub fn catch_up(stage: &mut Stage) {
    let Some(Delay { first_clock, frames }) = stage.particles.delay.take() else { return };
    let mut particles = std::mem::take(&mut stage.particles.when_last_moved);
    let now = std::mem::replace(&mut stage.clock, first_clock);
    let moving = Arc::make_mut(&mut particles);
    for _ in 0..frames {
        for particle in moving.iter_mut() {
            particle.update(stage);
        }
        moving.retain(|particle| !particle.is_gone);
        stage.clock.tick();
    }
    stage.clock = now;
    stage.particles.when_last_moved = particles;
}

pub fn scatter(splinters: Splinters, origin: Position, count: usize, stage: &mut Stage) {
    scatter_towards(None, splinters, origin, count, stage);
}

/// All the splinters go to the same side when it is given.
pub fn scatter_towards(
    side: Option<Direction>,
    splinters: Splinters,
    origin: Position,
    mut count: usize,
    stage: &mut Stage,
) {
    catch_up(stage);
    let mut particles = std::mem::take(&mut stage.particles.when_last_moved);
    let on_the_screen = Arc::make_mut(&mut particles);
    if on_the_screen.len() + count > MOST_PARTICLES {
        count = count.div_ceil(2);
        remove_some(on_the_screen, count, &mut stage.dice);
    }
    let mut goes_left = stage.dice.roll(2) == 0;
    for _ in 0..count {
        let birth = stage.next_birth();
        let mut particle = Particle::appear(splinters, origin, birth, &mut stage.dice);
        if origin.x <= CELL_SIZE {
            goes_left = false;
        }
        if origin.x >= SCREEN_WIDTH - CELL_SIZE {
            goes_left = true;
        }
        if let Some(side) = side {
            goes_left = side == Direction::Left;
        }
        if let Some(plan) = &mut particle.plan {
            plan.x = if goes_left { -plan.x.abs() } else { plan.x.abs() };
        }
        goes_left = !goes_left;
        on_the_screen.push(particle);
    }
    stage.particles.when_last_moved = particles;
}

fn remove_some(particles: &mut [Particle], arriving: usize, dice: &mut Dice) {
    let excess = (particles.len() + arriving).saturating_sub(MOST_PARTICLES);
    let mut candidates: Vec<usize> = (0..particles.len()).collect();
    for _ in 0..excess {
        if candidates.is_empty() {
            break;
        }
        let chosen = dice.roll(candidates.len() as i32) as usize;
        particles[candidates.remove(chosen)].is_gone = true;
    }
}

/// Dust falls from a platform when something heavy lands on it.
pub fn raise_dust(dice: &mut Dice) {
    dice.skip(DUST_GRAINS * ROLLS_PER_DUST_GRAIN);
}

impl Particle {
    fn appear(splinters: Splinters, origin: Position, birth: Birth, dice: &mut Dice) -> Particle {
        let life_left = splinters.life(dice);
        let rise = f64::from(dice.roll(65)) / 10.0 + 1.5;
        let drift = (1.0 + f64::from(dice.roll(50)) / 10.0) * dice.roll_a_side();
        let _scale = dice.roll(50);
        let _rotation = dice.roll(360);
        dice.skip(splinters.extra_rolls_for_their_look());
        let sticks = splinters == Splinters::Blob;
        let weight = if sticks { GRAVITY_OF_A_BLOB } else { 1.0 };
        let mut body = Body::at(origin.lowered(-1.0));
        body.ignores_friction = true;
        body.rise_factor = weight;
        body.fall_factor = weight;
        Particle {
            birth,
            body,
            sticks,
            plan: Some(Velocity { x: drift * splinters.spread(), y: -rise }),
            bounce: splinters.bounce(),
            life_left,
            ignores_walls_above: origin.y,
            is_gone: false,
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        if self.body.velocity.x.abs() <= SLOW_SPEED && !self.sticks {
            self.age(cycles);
        }
        if let Some(velocity) = self.plan.take() {
            self.body.velocity = velocity;
            if velocity.y != 0.0 {
                self.body.is_stable = false;
            }
        }
        self.age(cycles);
        self.body.ignores_walls = self.body.position.y <= self.ignores_walls_above;
        advance(self, stage);
        if self.body.is_below_the_screen() {
            self.is_gone = true;
        }
        self.body.stay_inside_the_borders();
    }

    fn age(&mut self, cycles: f64) {
        if self.life_left > 0.0 {
            self.life_left -= cycles;
            if self.life_left <= 0.0 {
                self.is_gone = true;
            }
        }
    }
}

impl Traveller for Particle {
    fn body(&mut self) -> &mut Body {
        &mut self.body
    }

    fn hit_a_wall(&mut self, _stage: &mut Stage) {
        if !self.body.ignores_walls {
            self.body.velocity.x *= if self.sticks { 0.0 } else { -WALL_BOUNCE };
        }
    }

    fn land(&mut self, _fallen_height: f64, stage: &mut Stage) {
        self.ignores_walls_above = 0.0;
        self.body.ignores_walls = false;
        if self.sticks {
            self.body.velocity = Velocity::NONE;
            self.body.floats = true;
        }
        let mut plan = Velocity { x: self.body.velocity.x, y: -self.body.velocity.y * self.bounce };
        if plan.y.abs() <= LOWEST_BOUNCE {
            plan.x *= stage.clock.friction(Friction::Braking);
        }
        self.plan = Some(plan);
        self.body.ignores_next_gravity = true;
        self.body.settle_on_the_ground(stage);
    }
}
