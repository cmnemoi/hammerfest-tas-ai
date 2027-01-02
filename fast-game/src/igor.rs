mod look;
pub mod sizes;

use crate::ball_of_fire;
use crate::bat::fireball;
use crate::body::{Body, Traveller, advance};
use crate::bomb::{Bomb, BombKind, Kick};
use crate::clock::Friction;
use crate::enemy;
use crate::entrance::{Entrance, LockedKeys};
use crate::geometry::{Cell, Position, Size, Velocity};
use crate::glasses;
use crate::keys::{Direction, Keys};
use crate::level::{Ray, Tile};
use crate::particle::{Splinters, raise_dust, scatter_towards};
use crate::piece;
use crate::saw;
use crate::shot;
use crate::special_object;
use crate::stage::Stage;
use look::{Gesture, Look};
use sizes::Pictures;

const JUMP_SPEED: f64 = 18.7;
const LIFT_OF_A_DROPPED_BOMB: f64 = 7.0;
const BRAKING_FACTOR: f64 = 0.8;
const FALL_FACTOR: f64 = 1.1;
const DUSTY_FALL: f64 = 80.0;
const REACH_ON_THE_GROUND: f64 = 20.0;
const REACH_IN_THE_AIR: f64 = 30.0;
pub const MOST_BOMBS_AT_FIRST: usize = 2;
const LEAP_OF_A_SHIELDED_IGOR: f64 = 8.0;
const TIME_TO_GET_UP: f64 = 11.0;
const BOUNCE_OF_A_KNOCKED_IGOR: f64 = 0.5;
const SPEED_THAT_BREAKS_WALLS: f64 = 10.0;
const CYCLES_OF_A_BIG_SHOCK: f64 = 22.4;
const POWER_OF_A_BIG_SHOCK: f64 = 5.0;
/// The fewest of them, and how many extra ones the dice choose from.
const PEBBLES_OF_A_BIG_SHOCK: (usize, i32) = (1, 3);
const SPLINTERS_OF_A_BIG_SHOCK: (usize, i32) = (3, 5);
const PATIENCE: f64 = 256.0;
const HIGHEST_STEP: i32 = 1;
const CYCLES_TO_RECOVER_FROM_A_BUMPER: f64 = 22.4;
const ROLLS_OF_THE_SHINE_AROUND_NEW_BOMBS: usize = 1;

/// Which keys would change something if they were held during the next frame.
#[derive(Clone, Copy, Debug)]
pub struct UsefulKeys {
    pub jump: bool,
    pub bomb: bool,
    pub down: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Igor {
    pub body: Body,
    look: Look,
    facing: Direction,
    shield_left: f64,
    pub is_dead: bool,
    bombs: BombKind,
    is_disarmed: bool,
    /// Igor does not obey until he is in the screen.
    is_above_the_screen: bool,
    has_yet_to_come: bool,
    is_bomb_key_released: bool,
    is_down_key_released: bool,
    dizziness: Option<Dizziness>,
    cycles_without_moving: f64,
}

/// A knocked Igor does not obey.
#[derive(Clone, Copy, Debug)]
enum Dizziness {
    Knocked { left: f64 },
    GettingUp { left: f64 },
}

impl Igor {
    pub fn entering(entrance: &Entrance, pictures: &'static Pictures) -> Igor {
        let body = Body {
            velocity: entrance.velocity,
            fall_factor: FALL_FACTOR,
            ignores_next_gravity: false,
            bumps_into_platform_sides: true,
            fall_start: entrance.falling_from,
            ..Body::at(entrance.position)
        };
        let is_knocked = entrance.cycles_before_igor_recovers > 0.0;
        Igor {
            body,
            look: Look::entering(pictures),
            facing: entrance.facing,
            shield_left: entrance.shield_left,
            is_dead: false,
            bombs: entrance.bombs,
            is_disarmed: false,
            is_above_the_screen: !entrance.starts_the_game,
            has_yet_to_come: entrance.starts_the_game,
            is_bomb_key_released: !entrance.locked_keys.bomb,
            is_down_key_released: !entrance.locked_keys.down,
            dizziness: is_knocked
                .then_some(Dizziness::Knocked { left: entrance.cycles_before_igor_recovers }),
            cycles_without_moving: 0.0,
        }
    }

    pub fn update(&mut self, keys: Keys, stage: &mut Stage) {
        if self.has_yet_to_come {
            self.has_yet_to_come = false;
            return;
        }
        if self.is_above_the_screen {
            self.is_above_the_screen = self.body.position.cell().row < 0;
        } else if self.dizziness.is_none() {
            self.obey(keys, stage);
        }
        self.recover(stage.clock.cycles_per_frame());
        self.look.animate(stage.clock.cycles_per_frame(), self.body.is_stable);
        self.wear_out_the_shield(stage);
        advance(self, stage);
        self.look_as_if_falling();
        self.body.stay_inside_the_borders();
        self.get_bored(stage);
    }

    fn look_as_if_falling(&mut self) {
        if !self.body.is_stable && self.body.velocity.y >= 0.0 {
            self.look.fall();
        }
    }

    /// A motionless Igor ends up playing with his bombs, which rolls dice.
    fn get_bored(&mut self, stage: &mut Stage) {
        if self.body.velocity == Velocity::NONE {
            self.cycles_without_moving += stage.clock.cycles_per_frame();
        } else {
            self.cycles_without_moving = 0.0;
        }
        stage.breaks_an_unknown_rule |= self.cycles_without_moving >= PATIENCE;
    }

    pub fn is_knocked(&self) -> bool {
        matches!(self.dizziness, Some(Dizziness::Knocked { .. }))
    }

    pub fn knock(&mut self, cycles: f64) {
        if !self.is_knocked() {
            self.dizziness = Some(Dizziness::Knocked { left: cycles });
            self.look.begin(if self.body.is_stable {
                Gesture::KnockedOnTheGround
            } else {
                Gesture::KnockedInTheAir
            });
        }
    }

    pub fn feel_the_ground_shake(&mut self, cycles: f64) {
        if !self.body.is_stable {
            return;
        }
        if self.shield_left > 0.0 {
            self.body.velocity.y = -LEAP_OF_A_SHIELDED_IGOR;
        } else {
            self.knock(cycles);
        }
    }

    fn recover(&mut self, cycles: f64) {
        if let Some(Dizziness::Knocked { left }) = self.dizziness
            && left <= cycles
        {
            self.dizziness = self.body.is_stable.then_some(Dizziness::GettingUp { left: TIME_TO_GET_UP });
            if self.body.is_stable {
                self.look.begin(Gesture::GettingUp);
                self.body.velocity.x = 0.0;
            } else {
                self.look.begin(Gesture::Falling);
            }
        }
        self.dizziness = match self.dizziness {
            Some(Dizziness::Knocked { left }) => Some(Dizziness::Knocked { left: left - cycles }),
            Some(Dizziness::GettingUp { left }) if left > cycles => {
                Some(Dizziness::GettingUp { left: left - cycles })
            }
            Some(Dizziness::GettingUp { .. }) | None => None,
        };
    }

    fn wear_out_the_shield(&mut self, stage: &mut Stage) {
        let was_shielded = self.shield_left > 0.0;
        self.shield_left -= stage.clock.cycles_per_frame();
        if was_shielded && self.shield_left <= 0.0 {
            self.meet_everyone(stage);
        }
    }

    fn meet_everyone(&mut self, stage: &mut Stage) {
        enemy::meet_igor(self, stage);
        saw::meet_igor(self, stage);
        shot::meet_igor(self, stage);
        piece::meet_igor(self, stage);
        fireball::meet_igor(self, stage);
        ball_of_fire::meet_igor(self, stage);
        special_object::meet_igor(self, stage);
        glasses::meet_igor(self, stage);
    }

    /// Nothing while no key at all has any effect, not even to walk.
    pub fn useful_keys(&self, bombs: &[Bomb], most_bombs: usize) -> Option<UsefulKeys> {
        let mut within_reach = bombs.iter().filter(|bomb| self.reaches(bomb)).peekable();
        let can_drop_one =
            within_reach.peek().is_none() && !self.is_disarmed && can_have_one_more(bombs, most_bombs);
        let has_a_bomb_to_kick = within_reach.any(Bomb::can_be_kicked_during_the_next_frame);
        (!self.is_above_the_screen && self.dizziness.is_none()).then_some(UsefulKeys {
            jump: self.body.is_stable,
            bomb: self.is_bomb_key_released && (has_a_bomb_to_kick || can_drop_one),
            down: self.is_down_key_released && has_a_bomb_to_kick,
        })
    }

    pub fn facing(&self) -> Direction {
        self.facing
    }

    pub fn is_shielded(&self) -> bool {
        self.shield_left > 0.0
    }

    pub fn locked_keys(&self) -> LockedKeys {
        LockedKeys { bomb: !self.is_bomb_key_released, down: !self.is_down_key_released }
    }

    pub fn die(&mut self) {
        if self.shield_left <= 0.0 {
            self.is_dead = true;
        }
    }

    pub fn die_in_spite_of_his_shield(&mut self) {
        self.shield_left = 0.0;
        self.die();
    }

    pub fn is_disarmed(&self) -> bool {
        self.is_disarmed
    }

    pub fn bombs(&self) -> BombKind {
        self.bombs
    }

    /// Characters are in the cell of their feet, but also occupy the ones around.
    pub fn occupies(&self, cell: Cell) -> bool {
        let feet = self.body.position.cell();
        cell.is_on_the_screen() && [feet, feet.left(), feet.right(), feet.above()].contains(&cell)
    }

    pub fn overlaps(&self, position: Position, size: Size) -> bool {
        self.body.position.overlaps(self.look.size(), position, size)
    }

    pub fn touches_an_object(&self, place: Position, size: Size) -> bool {
        let feet = place.cell();
        [feet, feet.left(), feet.right(), feet.above(), feet.below()].contains(&self.body.position.cell())
            && self.overlaps(place, size)
    }

    fn obey(&mut self, keys: Keys, stage: &mut Stage) {
        if let Some(direction) = keys.direction {
            self.body.velocity.x = direction.sign() * stage.options.igor_speed();
            self.facing = direction;
            if self.body.is_stable {
                self.look.walk(stage.options.makes_igor_run());
            }
        } else {
            self.body.velocity.x *= stage.clock.friction(Friction::Braking) * BRAKING_FACTOR;
            self.look.stop_walking();
        }
        if self.body.is_stable && keys.jump {
            self.body.velocity.y = -JUMP_SPEED;
            self.look.begin(Gesture::Jumping);
        }
        self.is_bomb_key_released |= !keys.bomb;
        self.is_down_key_released |= !keys.down;
        if keys.bomb && self.is_bomb_key_released {
            self.is_bomb_key_released = false;
            self.drop_or_kick_a_bomb(stage);
        } else if keys.down && self.is_down_key_released {
            self.is_down_key_released = false;
            let mut has_kicked = false;
            let mut dice = stage.dice;
            for bomb in self.bombs_within_reach(stage) {
                has_kicked |= bomb.can_be_kicked();
                bomb.kick_upwards(self.facing, &mut dice);
            }
            stage.dice = dice;
            if has_kicked {
                self.look.begin(Gesture::Kicking);
            }
        }
    }

    fn drop_or_kick_a_bomb(&mut self, stage: &mut Stage) {
        let kick = self.next_kick(stage);
        let mut is_near_a_bomb = false;
        let mut has_kicked = false;
        let mut dice = stage.dice;
        for bomb in self.bombs_within_reach(stage) {
            is_near_a_bomb = true;
            has_kicked |= bomb.can_be_kicked();
            bomb.kick(kick, &mut dice);
        }
        stage.dice = dice;
        if has_kicked {
            self.look.begin(Gesture::Kicking);
        }
        if !is_near_a_bomb && !self.is_disarmed && can_have_one_more(&stage.bombs, stage.most_bombs_of_igor) {
            self.look.begin(if self.body.is_stable { Gesture::DroppingABomb } else { Gesture::Kicking });
            let bomb = self.drop_a_bomb(kick, stage);
            stage.bombs.push(bomb);
        }
    }

    fn next_kick(&self, stage: &Stage) -> Kick {
        let goes_forward = self.body.velocity.x * self.facing.sign() > 0.0;
        Kick {
            direction: self.facing,
            climbs_a_step: self.faces_a_step(stage),
            has_an_unstable_run_up: stage.options.unstable_explosives && goes_forward,
        }
    }

    /// In the air, dropping a bomb lifts Igor and throws the bomb.
    fn drop_a_bomb(&mut self, kick: Kick, stage: &mut Stage) -> Bomb {
        let mut bomb = Bomb::dropped_by_igor(self.body.position, self.bombs, stage.next_birth());
        bomb.body.last_arrival_in_a_cell = stage.next_arrival();
        if !self.body.is_stable {
            let vertical_speed = self.body.velocity.y;
            if vertical_speed > -LIFT_OF_A_DROPPED_BOMB {
                self.body.velocity.y = -LIFT_OF_A_DROPPED_BOMB;
            }
            bomb.kick(kick, &mut stage.dice);
        }
        bomb
    }

    fn bombs_within_reach<'stage>(&self, stage: &'stage mut Stage) -> impl Iterator<Item = &'stage mut Bomb> {
        let igor = *self;
        stage.bombs.iter_mut().filter(move |bomb| igor.reaches(bomb))
    }

    fn reaches(&self, bomb: &Bomb) -> bool {
        let reach = if self.body.is_stable { REACH_ON_THE_GROUND } else { REACH_IN_THE_AIR };
        bomb.body.position.is_within(reach, self.body.position)
    }

    fn faces_a_step(&self, stage: &Stage) -> bool {
        let spot = stage.level.spot(self.body.position.cell());
        let cell = self.body.position.cell();
        let (climb, wall) = match self.facing {
            Direction::Left => (spot.climb_on_the_left, cell.left()),
            Direction::Right => (spot.climb_on_the_right, cell.right()),
        };
        climb.is_some() && stage.level.wall_height(wall).is_none_or(|height| height <= HIGHEST_STEP)
    }
}

fn can_have_one_more(bombs: &[Bomb], most_bombs: usize) -> bool {
    bombs.iter().filter(|bomb| bomb.is_from_igor() && !bomb.is_exploding()).count() < most_bombs
}

impl Igor {
    fn break_the_wall(&self, stage: &mut Stage) {
        let away = if self.body.velocity.x < 0.0 { Direction::Left } else { Direction::Right };
        stage.shaking.start(CYCLES_OF_A_BIG_SHOCK, POWER_OF_A_BIG_SHOCK);
        for (least, extra) in [PEBBLES_OF_A_BIG_SHOCK, SPLINTERS_OF_A_BIG_SHOCK] {
            let count = least + stage.dice.roll(extra) as usize;
            scatter_towards(Some(away), Splinters::Stone, self.body.position, count, stage);
        }
    }
}

impl Traveller for Igor {
    fn body(&mut self) -> &mut Body {
        &mut self.body
    }

    /// Whoever he meets on his way already sees him fall.
    fn think(&mut self, _: &mut Stage) {
        self.look_as_if_falling();
    }

    fn land(&mut self, fallen_height: f64, stage: &mut Stage) {
        self.body.settle_on_the_ground(stage);
        self.look.land();
        if fallen_height >= DUSTY_FALL {
            raise_dust(&mut stage.dice);
        }
        stage.level.light_teleporters_up(self.body.position, &mut stage.dice);
    }

    fn hit_a_wall(&mut self, _: &mut Stage) {
        if !self.is_knocked() {
            self.body.velocity.x = 0.0;
            return;
        }
        self.body.velocity.x *= -BOUNCE_OF_A_KNOCKED_IGOR;
    }

    fn leave_a_wall(&mut self, stage: &mut Stage) {
        if self.is_knocked() && self.body.velocity.x.abs() >= SPEED_THAT_BREAKS_WALLS {
            self.break_the_wall(stage);
        }
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        self.meet_everyone(stage);
        if self.body.go_through_teleporters(stage) {
            self.body.velocity = Velocity::NONE;
        }
        if self.body.go_through_bumpers(stage.level) {
            self.dizziness = None;
            self.knock(CYCLES_TO_RECOVER_FROM_A_BUMPER);
        }
        let cell = self.body.position.cell();
        match stage.level.tile_at(cell) {
            Tile::Ray(Ray::Disarmament) => {
                self.is_disarmed = true;
                self.look.start_again();
                stage.dice.skip(ROLLS_OF_THE_SHINE_AROUND_NEW_BOMBS);
            }
            Tile::Ray(Ray::Bombs(kind)) => {
                if kind != self.bombs || self.is_disarmed {
                    stage.dice.skip(ROLLS_OF_THE_SHINE_AROUND_NEW_BOMBS);
                }
                self.bombs = kind;
                self.is_disarmed = false;
                self.look.start_again();
            }
            Tile::Ray(Ray::Portal) => stage.breaks_an_unknown_rule = true,
            _ => {}
        }
        stage.level.light_teleporters_up(self.body.position, &mut stage.dice);
    }
}

#[cfg(test)]
mod tests {
    use super::sizes::WITH_HEAD_7;
    use super::*;
    use crate::stage::Birth;

    const ENTRANCE: &str = "level 33 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 0.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 4 shake 0.0 0.0 0.0";

    fn igor() -> Igor {
        Igor { is_above_the_screen: false, ..Igor::entering(&ENTRANCE.parse().unwrap(), &WITH_HEAD_7) }
    }

    #[test]
    fn no_key_is_useful_while_igor_is_knocked() {
        let mut igor = igor();
        assert!(igor.useful_keys(&[], MOST_BOMBS_AT_FIRST).is_some());

        igor.knock(10.0);

        assert!(igor.useful_keys(&[], MOST_BOMBS_AT_FIRST).is_none());
    }

    #[test]
    fn the_mines_of_the_kiwis_do_not_keep_igor_from_dropping_his_bombs() {
        let far_away = Position { x: 390.0, y: 500.0 };
        let mines = [Bomb::left_by_a_kiwi(far_away, Birth::AT_THE_START); 5];

        assert!(igor().useful_keys(&mines, MOST_BOMBS_AT_FIRST).unwrap().bomb);
    }
}
