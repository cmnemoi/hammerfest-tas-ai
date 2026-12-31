//! The boss makes everything fly. Each thing takes its own gust, in the order of the births.

use crate::body::Body;
use crate::dice::Dice;
use crate::geometry::Position;
use crate::particle::{self, Splinters, scatter};
use crate::stage::Stage;

const WEAKEST_GUST: f64 = 0.5;
const GUST_THAT_LIFTS_WHOEVER_STANDS: f64 = 1.0;
const EXTRA_LIFT_FROM_THE_GROUND: f64 = 3.0;
const HIGHEST_GUST: f64 = 30.0;

/// Until the wind really blows, it only moves the splinters.
pub fn blow(is_strong: bool, stage: &mut Stage) {
    if stage.dice.roll(3) == 0 {
        return;
    }
    if is_strong || stage.dice.roll(5) == 0 {
        let count = stage.dice.roll(3) as usize;
        let y = f64::from(stage.dice.roll(500));
        let x = f64::from(stage.dice.roll(400));
        scatter(Splinters::Dust, Position { x, y }, count, stage);
    }
    particle::catch_up(stage);
    let mut dice = stage.dice;
    if is_strong {
        push(&mut stage.igor.body, &mut dice);
    }
    let oranges = stage.enemies.iter_mut().filter(|orange| is_strong && orange.takes_the_wind());
    let bombs = stage.bombs.iter_mut().filter(|_| is_strong);
    let mut things: Vec<_> = oranges
        .map(|orange| (orange.birth, &mut orange.body))
        .chain(bombs.map(|bomb| (bomb.birth, &mut bomb.body)))
        .chain(stage.particles.bodies())
        .collect();
    things.sort_by_key(|(birth, _)| *birth);
    for (_, body) in things {
        push(body, &mut dice);
    }
    stage.dice = dice;
}

fn push(body: &mut Body, dice: &mut Dice) {
    if body.position.y < HIGHEST_GUST {
        return;
    }
    let gust = f64::from(dice.roll(22)) / 10.0 + WEAKEST_GUST;
    if !body.is_stable {
        body.velocity.y -= gust;
    } else if gust > GUST_THAT_LIFTS_WHOEVER_STANDS {
        body.velocity.y -= gust + EXTRA_LIFT_FROM_THE_GROUND;
    } else {
        return;
    }
    body.velocity.x += f64::from(dice.roll(2)) * dice.roll_a_side();
}
