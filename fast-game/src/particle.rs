use std::sync::{Arc, Mutex, PoisonError};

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
const ROLLS_TO_DRAW_A_DROP: usize = 3;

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
    /// Of a raspberry.
    Juice,
}

impl Splinters {
    fn bounce(self) -> f64 {
        match self {
            Splinters::Bomb
            | Splinters::Fire
            | Splinters::Stone
            | Splinters::Dust
            | Splinters::Blob
            | Splinters::Juice => 0.6,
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

/// The splinters on the screen. Only their number changes the game, and only once there are too many:
/// nobody looks at them until then, and most games are given up before that.
#[derive(Clone, Debug, Default)]
pub struct Particles {
    bursts: Arc<Vec<Burst>>,
    frame: usize,
    drops_not_drawn_yet: usize,
}

/// Splinters that have appeared together.
#[derive(Clone, Debug)]
struct Burst {
    first_frame: usize,
    fall: Arc<Fall>,
    removals: Vec<Removal>,
}

/// To make room for new splinters. The removed one still counts until the end of the frame.
#[derive(Clone, Copy, Debug)]
struct Removal {
    particle: usize,
    frame: usize,
}

/// How splinters fall. Games that begin alike share it, so that it is computed once for all of them.
#[derive(Debug)]
struct Fall {
    at_first: Vec<Particle>,
    first_clock: Clock,
    seen: Mutex<FallSeen>,
}

#[derive(Clone, Debug)]
struct FallSeen {
    particles: Vec<Particle>,
    next_clock: Clock,
    frames: usize,
    lifetimes: Vec<Option<usize>>,
}

impl Particles {
    /// The picture of a drop of juice rolls dice too, but only once everybody has moved.
    pub fn draw_the_new_drops(&mut self, dice: &mut Dice) {
        dice.skip(ROLLS_TO_DRAW_A_DROP * std::mem::take(&mut self.drops_not_drawn_yet));
    }

    pub fn wait_one_frame(&mut self) {
        self.frame += 1;
    }

    fn may_be_too_many_with(&self, arriving: usize) -> bool {
        let most_on_the_screen: usize = self.bursts.iter().map(|burst| burst.fall.at_first.len()).sum();
        most_on_the_screen + arriving > MOST_PARTICLES
    }

    fn add(&mut self, particles: Vec<Particle>, clock: Clock) {
        if particles.is_empty() {
            return;
        }
        let burst = Burst {
            first_frame: self.frame,
            fall: Arc::new(Fall::of(particles, clock)),
            removals: Vec::new(),
        };
        Arc::make_mut(&mut self.bursts).push(burst);
    }
}

impl Burst {
    fn particles_left(&self, frame: usize, stage: &mut Stage) -> Vec<usize> {
        let is_removed = |particle: usize| {
            self.removals.iter().any(|removal| removal.particle == particle && removal.frame < frame)
        };
        let mut particles = self.fall.particles_left_after(frame - self.first_frame, stage);
        particles.retain(|&particle| !is_removed(particle));
        particles
    }

    fn where_they_are(&self, frame: usize, stage: &mut Stage) -> Vec<Particle> {
        let particles = self.fall.after(frame - self.first_frame, stage);
        let particles_left = self.particles_left(frame, stage).into_iter();
        particles_left
            .map(|index| {
                let has_just_been_removed = self.removals.iter().any(|removal| removal.particle == index);
                Particle { is_gone: particles[index].is_gone || has_just_been_removed, ..particles[index] }
            })
            .collect()
    }
}

impl Fall {
    fn of(particles: Vec<Particle>, first_clock: Clock) -> Fall {
        let seen = FallSeen {
            particles: particles.clone(),
            next_clock: first_clock,
            frames: 0,
            lifetimes: vec![None; particles.len()],
        };
        Fall { at_first: particles, first_clock, seen: Mutex::new(seen) }
    }

    fn particles_left_after(&self, frames: usize, stage: &mut Stage) -> Vec<usize> {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        seen.watch_until(frames, stage);
        let is_left = |lifetime: &Option<usize>| lifetime.is_none_or(|lifetime| lifetime > frames);
        (0..).zip(&seen.lifetimes).filter(|(_, lifetime)| is_left(lifetime)).map(|(index, _)| index).collect()
    }

    fn after(&self, frames: usize, stage: &mut Stage) -> Vec<Particle> {
        let mut seen = Fall::of(self.at_first.clone(), self.first_clock)
            .seen
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        seen.watch_until(frames, stage);
        seen.particles
    }
}

impl FallSeen {
    fn watch_until(&mut self, frames: usize, stage: &mut Stage) {
        let now = std::mem::replace(&mut stage.clock, self.next_clock);
        while self.frames < frames {
            self.frames += 1;
            for (particle, lifetime) in self.particles.iter_mut().zip(&mut self.lifetimes) {
                if lifetime.is_none() {
                    particle.update(stage);
                    *lifetime = particle.is_gone.then_some(self.frames);
                }
            }
            stage.clock.tick();
        }
        self.next_clock = std::mem::replace(&mut stage.clock, now);
    }
}

/// To call when something changes how the splinters will fall from now on.
pub fn fall_anew(stage: &mut Stage) {
    fall_anew_after(stage, |_| {});
}

/// Something moves the splinters that are still on the screen, in the order of their birth.
pub fn fall_anew_after(stage: &mut Stage, moves: impl FnOnce(&mut [Particle])) {
    let mut particles = where_they_are(stage);
    moves(&mut particles);
    stage.particles.bursts = Arc::default();
    stage.particles.add(particles, stage.clock);
}

pub fn where_they_are(stage: &mut Stage) -> Vec<Particle> {
    let frame = stage.particles.frame;
    let bursts = Arc::clone(&stage.particles.bursts);
    bursts.iter().flat_map(|burst| burst.where_they_are(frame, stage)).collect()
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
    if stage.particles.may_be_too_many_with(count) {
        count = make_room_for(count, stage);
    }
    let mut particles = Vec::with_capacity(count);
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
        particles.push(particle);
    }
    stage.particles.add(particles, stage.clock);
    if splinters == Splinters::Juice {
        stage.particles.drops_not_drawn_yet += count;
    }
}

/// Returns how many splinters may appear.
fn make_room_for(arriving: usize, stage: &mut Stage) -> usize {
    let mut bursts = std::mem::take(&mut stage.particles.bursts);
    let frame = stage.particles.frame;
    let mut candidates: Vec<(usize, usize)> = Vec::new();
    for (index, burst) in bursts.iter().enumerate() {
        candidates.extend(burst.particles_left(frame, stage).into_iter().map(|particle| (index, particle)));
    }
    let is_full = candidates.len() + arriving > MOST_PARTICLES;
    let arriving = if is_full { arriving.div_ceil(2) } else { arriving };
    let excess = (candidates.len() + arriving).saturating_sub(MOST_PARTICLES);
    for _ in 0..excess.min(candidates.len()) {
        let chosen = stage.dice.roll(candidates.len() as i32) as usize;
        let (burst, particle) = candidates.remove(chosen);
        Arc::make_mut(&mut bursts)[burst].removals.push(Removal { particle, frame });
    }
    stage.particles.bursts = bursts;
    arriving
}

/// Dust falls from a platform when something heavy lands on it.
pub fn raise_dust(dice: &mut Dice) {
    dice.skip(DUST_GRAINS * ROLLS_PER_DUST_GRAIN);
}

impl Particle {
    pub fn body_on_the_screen(&mut self) -> Option<(Birth, &mut Body)> {
        (!self.is_gone).then_some((self.birth, &mut self.body))
    }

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
