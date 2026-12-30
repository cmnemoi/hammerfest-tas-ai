use crate::body::{Body, Traveller, advance};
use crate::dice::Dice;
use crate::geometry::{CELL_SIZE, Position, Velocity};
use crate::stage::Stage;

const MOST_PARTICLES: usize = 16;
const SHORTEST_LIFE: f64 = 64.0;
const EXTRA_LIFE: f64 = 64.0;
const SLOW_SPEED: f64 = 0.5;
const WALL_BOUNCE: f64 = 0.5;
const LOWEST_BOUNCE: f64 = 1.5;
const GROUND_BRAKING: f64 = 0.7;
const SCREEN_WIDTH: f64 = 400.0;
const DUST_GRAINS: usize = 7;
const ROLLS_PER_DUST_GRAIN: usize = 6;

/// A splinter of ice. It harms nobody, but rolls dice when it appears, and more of them when the
/// screen is full of splinters.
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    body: Body,
    plan: Option<Velocity>,
    bounce: f64,
    life_left: f64,
    ignores_walls_above: f64,
    is_gone: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Splinters {
    OfABomb,
    OfAnEnemy,
}

impl Splinters {
    fn bounce(self) -> f64 {
        match self {
            Splinters::OfABomb => 0.6,
            Splinters::OfAnEnemy => 0.5,
        }
    }

    fn spread(self) -> f64 {
        match self {
            Splinters::OfABomb => 1.0,
            Splinters::OfAnEnemy => 0.3,
        }
    }
}

pub fn scatter(splinters: Splinters, origin: Position, mut count: usize, stage: &mut Stage) {
    if stage.particles.len() + count > MOST_PARTICLES {
        count = count.div_ceil(2);
        remove_some(&mut stage.particles, count, &mut stage.dice);
    }
    let mut goes_left = stage.dice.roll(2) == 0;
    for _ in 0..count {
        let mut particle = Particle::appear(splinters, origin, &mut stage.dice);
        if origin.x <= CELL_SIZE {
            goes_left = false;
        }
        if origin.x >= SCREEN_WIDTH - CELL_SIZE {
            goes_left = true;
        }
        if let Some(plan) = &mut particle.plan {
            plan.x = if goes_left { -plan.x.abs() } else { plan.x.abs() };
        }
        goes_left = !goes_left;
        stage.particles.push(particle);
    }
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

pub fn update_all(stage: &mut Stage) {
    for index in 0..stage.particles.len() {
        let mut particle = stage.particles[index];
        particle.update(stage);
        stage.particles[index] = particle;
    }
}

pub fn clean_up(particles: &mut Vec<Particle>) {
    particles.retain(|particle| !particle.is_gone);
}

impl Particle {
    fn appear(splinters: Splinters, origin: Position, dice: &mut Dice) -> Particle {
        let life_left = SHORTEST_LIFE + EXTRA_LIFE * f64::from(dice.roll(100)) / 100.0;
        let rise = f64::from(dice.roll(65)) / 10.0 + 1.5;
        let drift = (1.0 + f64::from(dice.roll(50)) / 10.0) * dice.roll_a_side();
        let _scale = dice.roll(50);
        let _rotation = dice.roll(360);
        Particle {
            body: Body { ignores_friction: true, ..Body::at(origin.lowered(-1.0)) },
            plan: Some(Velocity { x: drift * splinters.spread(), y: -rise }),
            bounce: splinters.bounce(),
            life_left,
            ignores_walls_above: origin.y,
            is_gone: false,
        }
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        if self.body.velocity.x.abs() <= SLOW_SPEED {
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
            self.body.velocity.x *= -WALL_BOUNCE;
        }
    }

    fn land(&mut self, _fallen_height: f64, stage: &mut Stage) {
        self.ignores_walls_above = 0.0;
        self.body.ignores_walls = false;
        let mut plan = Velocity { x: self.body.velocity.x, y: -self.body.velocity.y * self.bounce };
        if plan.y.abs() <= LOWEST_BOUNCE {
            plan.x *= stage.clock.friction(GROUND_BRAKING);
        }
        self.plan = Some(plan);
        self.body.ignores_next_gravity = true;
        self.body.settle_on_the_ground(stage);
    }
}
