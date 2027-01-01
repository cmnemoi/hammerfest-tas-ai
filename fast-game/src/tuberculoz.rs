//! The boss of level 101. The oranges that come out of its bombs hurt it once they slide, frozen, into it.

mod gesture;
pub mod trophies;
mod wind;

use crate::body::{Body, Traveller, advance};
use crate::bomb::Bomb;
use crate::clock::CYCLES_PER_SECOND;
use crate::dice::Dice;
use crate::geometry::{Position, Velocity};
use crate::hurry_up::HurryUps;
use crate::keys::Direction;
use crate::particle::{self, Splinters, scatter};
use crate::shot;
use crate::stage::Stage;
use gesture::{Gesture, Playing};

pub const LEVEL: u32 = 101;
const LIVES: i32 = 100;
const LIVES_TAKEN_BY_ICE: i32 = 10;
/// Its oranges are born angrier when it has this many lives left, or fewer.
const LIVES_THAT_ANGER_ITS_ORANGES: [i32; 2] = [70, 50];
const LIVES_THAT_MAKE_IT_SPIT_FIRE: i32 = 50;
const SCREEN_WIDTH: f64 = 400.0;
const GROUND: f64 = 446.0;
const HEIGHT_OF_ITS_HEART: f64 = 28.0;
const BODY_RADIUS: f64 = 34.0;
const HEAD: Velocity = Velocity { x: 10.0, y: -54.0 };
const HEAD_RADIUS: f64 = 18.0;
const WALKING_SPEED: f64 = 3.0;
const JUMPING_SPEED: f64 = WALKING_SPEED * 1.6;
const JUMP: f64 = 15.0;
const JUMP_AFTER_THE_CHARGES: f64 = JUMP * 0.6;
const LEAP_OF_PAIN: f64 = 9.0;
const LEAP_OF_DEATH: f64 = 13.0;
/// Where it jumps to, compared with its feet.
const AIM_OF_A_JUMP: Velocity = Velocity { x: 80.0, y: -145.0 };
const CHARGING_SPEED: f64 = 16.0;
const CHARGES: usize = 3;
const PLACE_AFTER_THE_CHARGES: f64 = 80.0;
const HEIGHT_OF_THE_STONES: f64 = 30.0;
const STONES: usize = 6;
const DISTANCE_OF_THE_STONES_FROM_THE_SIDE: f64 = 10.0;
const CHANCE_TO_JUMP_AT_IGOR: i32 = 22;
const CHANCE_TO_JUMP_AT_A_BOMB: i32 = 15;
const CHANCE_TO_THROW_BOMBS: i32 = 25;
const CHANCE_TO_SPIT_FIRE: i32 = 36;
const MOST_ORANGES_BEFORE_NEW_BOMBS: usize = 3;
const CYCLES_BETWEEN_ATTACKS: f64 = 9.0 * CYCLES_PER_SECOND;
const CYCLES_OF_THE_EMBERS: f64 = 3.5 * CYCLES_PER_SECOND;
const CYCLES_BEFORE_THE_WIND: f64 = 2.0 * CYCLES_PER_SECOND;
const CYCLES_OF_THE_WIND: f64 = 7.0 * CYCLES_PER_SECOND;
const CYCLES_BEFORE_THE_CHARGE: f64 = 2.0 * CYCLES_PER_SECOND;
const CYCLES_BEFORE_THE_END: f64 = 3.0 * CYCLES_PER_SECOND;
const CYCLES_OUT_OF_REACH: f64 = 3.0 * CYCLES_PER_SECOND;
const CYCLES_BETWEEN_TWO_FIREBALLS: f64 = 0.5 * CYCLES_PER_SECOND;
const MOST_FIREBALLS: usize = 2;
const FLAMES: usize = 10;
const DISTANCE_BETWEEN_FLAMES: f64 = 40.0;
const FIRST_FLAME: f64 = 20.0;
const SHELTER_FROM_THE_FLAMES: f64 = 60.0;
pub const BOMBS_PER_THROW: usize = 2;
const SHORTEST_DISTANCE_BETWEEN_BOMBS: f64 = 120.0;
const PUSH_OF_A_BOMB: Velocity = Velocity { x: 15.0, y: -7.0 };
const PUSH_PER_SPEED: f64 = 5.0;
const FUSE_OF_A_PUSHED_BOMB: f64 = 0.7 * CYCLES_PER_SECOND;
const SPLINTERS_OF_THE_ICE: usize = 4;
const TOUCH_SHAKING: (f64, f64) = (CYCLES_PER_SECOND, 3.0);
const PAIN_SHAKING: (f64, f64) = (CYCLES_PER_SECOND, 4.0);
const DIZZINESS_OF_IGOR: f64 = CYCLES_PER_SECOND;
const CYCLES_OF_SLOW_TIME: f64 = 2.0 * CYCLES_PER_SECOND;
const CYCLES_BEFORE_THE_DOOR_OPENS: f64 = 1.2 * CYCLES_PER_SECOND;
/// It takes place in the middle of the screen before the end.
const DRIFT_OF_DEATH: f64 = 0.025;
const HASTE_AFTER_ITS_DEATH: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Doing {
    /// Between two actions, or dying.
    Nothing,
    Walking,
    Jumping,
    Charging,
    ThrowingBombs,
    Suffering,
    Burning,
    Blowing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attack {
    Flames,
    Wind,
    Charge,
}

impl Attack {
    fn next(self) -> Attack {
        match self {
            Attack::Flames => Attack::Wind,
            Attack::Wind => Attack::Charge,
            Attack::Charge => Attack::Flames,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    FlamesRise,
    WindRises,
    WindDrops,
    ChargeStarts,
    LifeEnds,
}

#[derive(Clone, Copy, Debug)]
struct Plan {
    event: Event,
    delay: f64,
}

#[derive(Clone, Debug)]
pub struct Tuberculoz {
    body: Body,
    facing: Direction,
    /// It turns its picture before it walks the other way.
    is_picture_turned: bool,
    lives: i32,
    doing: Doing,
    gesture: Playing,
    plan: Option<Plan>,
    next_attack: Attack,
    cycles_before_the_next_attack: f64,
    cycles_out_of_reach: f64,
    cycles_before_the_next_fireball: f64,
    charges: usize,
    does_the_wind_blow: bool,
    cycles_before_the_door_opens: f64,
    is_dying: bool,
    pub is_defeated: bool,
}

impl Tuberculoz {
    pub fn arriving(dice: &mut Dice) -> Tuberculoz {
        let facing = if dice.roll_a_side() < 0.0 { Direction::Left } else { Direction::Right };
        let body = Body {
            ignores_friction: true,
            floats: true,
            ignores_walls: true,
            lands_on_platforms: false,
            ..Body::at(Position { x: SCREEN_WIDTH / 2.0, y: GROUND })
        };
        Tuberculoz {
            body,
            facing,
            is_picture_turned: true,
            lives: LIVES,
            doing: Doing::Nothing,
            gesture: Playing::from_the_start(Gesture::Arriving),
            plan: None,
            next_attack: Attack::Flames,
            cycles_before_the_next_attack: CYCLES_BETWEEN_ATTACKS,
            cycles_out_of_reach: 0.0,
            cycles_before_the_next_fireball: 0.0,
            charges: 0,
            does_the_wind_blow: false,
            cycles_before_the_door_opens: CYCLES_BEFORE_THE_DOOR_OPENS,
            is_dying: false,
            is_defeated: false,
        }
    }

    pub fn position(&self) -> Position {
        self.body.position
    }

    /// By the ice of its oranges.
    pub fn wounds_left(&self) -> usize {
        self.lives.max(0).unsigned_abs().div_ceil(LIVES_TAKEN_BY_ICE.unsigned_abs()) as usize
    }

    /// Once it is dying.
    pub fn cycles_before_its_end(&self) -> Option<f64> {
        match self.plan {
            _ if self.is_defeated => Some(0.0),
            Some(Plan { event: Event::LifeEnds, delay }) => Some(delay),
            _ => self.is_dying.then_some(CYCLES_OF_SLOW_TIME + CYCLES_BEFORE_THE_END),
        }
    }

    pub fn cycles_before_the_door_opens(&self) -> f64 {
        self.cycles_before_the_door_opens
    }

    /// While it throws them.
    pub fn cycles_before_its_bombs_fly(&self) -> Option<f64> {
        (self.doing == Doing::ThrowingBombs).then(|| self.gesture.cycles_left())?
    }

    pub fn is_dying(&self) -> bool {
        self.is_dying
    }

    pub fn is_out_of_reach(&self) -> bool {
        self.cycles_out_of_reach > 0.0
    }

    pub fn cycles_out_of_reach(&self) -> f64 {
        self.cycles_out_of_reach
    }

    pub fn anger_of_its_oranges(&self) -> u32 {
        LIVES_THAT_ANGER_ITS_ORANGES.iter().map(|&lives| u32::from(self.lives <= lives)).sum()
    }

    fn update(&mut self, stage: &mut Stage) {
        let cycles = stage.clock.cycles_per_frame();
        if self.is_dying {
            stage.hurry_ups.come_closer(HASTE_AFTER_ITS_DEATH * cycles);
        } else {
            stage.hurry_ups = HurryUps::starting(stage.options, stage.lives);
        }
        self.choose_what_to_do(stage);
        self.cycles_out_of_reach = (self.cycles_out_of_reach - cycles).max(0.0);
        if self.doing == Doing::Jumping {
            self.land_if_low_enough(GROUND);
        }
        self.spit_fire_if_wanted(stage);
        if self.doing == Doing::Suffering {
            self.land_if_low_enough(GROUND);
        }
        if self.is_dying {
            self.agonize();
        }
        self.follow_the_plan(cycles, stage);
        self.finish_the_gesture(cycles, stage);
        advance(self, stage);
        if self.doing == Doing::Charging {
            self.pass_and_turn_back(stage);
        }
        self.touch_everyone(stage);
        if !self.body.ignores_borders {
            self.body.stay_inside_the_borders();
        }
        self.is_picture_turned = true;
        if self.doing == Doing::Blowing {
            wind::blow(self.does_the_wind_blow, stage);
        }
    }

    fn choose_what_to_do(&mut self, stage: &mut Stage) {
        if self.doing != Doing::Walking {
            return;
        }
        self.cycles_before_the_next_attack -= stage.clock.cycles_per_frame();
        if self.reaches_the_side() {
            self.facing = self.facing.opposite();
            self.is_picture_turned = false;
            self.walk();
            return;
        }
        let aim = Position {
            x: self.body.position.x + AIM_OF_A_JUMP.x * self.facing.sign(),
            y: self.body.position.y + AIM_OF_A_JUMP.y,
        };
        let is_aimed_at = |place: Position| place.distance_to(aim) <= BODY_RADIUS;
        if stage.dice.roll(1000) < CHANCE_TO_JUMP_AT_IGOR && is_aimed_at(stage.igor.body.position) {
            self.jump(JUMP);
            return;
        }
        let mut bombs = stage.bombs.iter().filter(|bomb| bomb.is_from_igor());
        if stage.dice.roll(1000) < CHANCE_TO_JUMP_AT_A_BOMB && bombs.any(|bomb| is_aimed_at(bomb.position()))
        {
            self.jump(JUMP);
            return;
        }
        if self.cycles_before_the_next_attack <= 0.0 && !self.is_dying {
            self.attack();
        }
        if stage.dice.roll(1000) < CHANCE_TO_THROW_BOMBS
            && oranges_and_their_bombs(stage) < MOST_ORANGES_BEFORE_NEW_BOMBS
        {
            self.halt();
            self.doing = Doing::ThrowingBombs;
            self.gesture.change_to(Gesture::ThrowingBombs);
        }
    }

    fn reaches_the_side(&self) -> bool {
        match self.facing {
            Direction::Left => self.body.position.x <= BODY_RADIUS,
            Direction::Right => self.body.position.x >= SCREEN_WIDTH - BODY_RADIUS,
        }
    }

    fn attack(&mut self) {
        self.halt();
        self.cycles_before_the_next_attack = CYCLES_BETWEEN_ATTACKS;
        match self.next_attack {
            Attack::Flames => {
                self.doing = Doing::Burning;
                self.gesture.change_to(Gesture::Other);
                self.plan = Some(Plan { event: Event::FlamesRise, delay: CYCLES_OF_THE_EMBERS });
            }
            Attack::Wind => {
                self.doing = Doing::Blowing;
                self.does_the_wind_blow = false;
                self.gesture.change_to(Gesture::Other);
                self.plan = Some(Plan { event: Event::WindRises, delay: CYCLES_BEFORE_THE_WIND });
            }
            Attack::Charge => {
                self.doing = Doing::Charging;
                self.charges = 0;
                self.gesture.change_to(Gesture::PreparingTheCharge);
            }
        }
        self.next_attack = self.next_attack.next();
    }

    fn halt(&mut self) {
        self.body.velocity.x = 0.0;
    }

    fn walk(&mut self) {
        if self.is_dying {
            self.gesture.change_to(Gesture::Other);
            self.plan = Some(Plan { event: Event::LifeEnds, delay: CYCLES_BEFORE_THE_END });
        } else if self.is_picture_turned {
            self.gesture.change_to(Gesture::Other);
            self.body.velocity.x = self.facing.sign() * WALKING_SPEED;
            self.doing = Doing::Walking;
        } else {
            self.gesture.change_to(Gesture::Turning);
            self.halt();
        }
    }

    fn jump(&mut self, speed: f64) {
        self.doing = Doing::Jumping;
        self.body.floats = false;
        self.body.velocity = Velocity { x: self.facing.sign() * JUMPING_SPEED, y: -speed };
        self.gesture.change_to(Gesture::Other);
    }

    fn land_if_low_enough(&mut self, height: f64) {
        if self.body.velocity.y > 0.0 && self.body.position.y >= height {
            self.doing = Doing::Nothing;
            self.body.floats = true;
            self.body.position.y = height;
            self.body.velocity.y = 0.0;
            self.gesture.change_to(Gesture::Landing);
        }
    }

    fn spit_fire_if_wanted(&mut self, stage: &mut Stage) {
        if self.is_dying || self.lives > LIVES_THAT_MAKE_IT_SPIT_FIRE {
            return;
        }
        self.cycles_before_the_next_fireball -= stage.clock.cycles_per_frame();
        if self.doing == Doing::Walking
            && self.cycles_before_the_next_fireball <= 0.0
            && stage.shots.len() < MOST_FIREBALLS
            && stage.dice.roll(1000) < CHANCE_TO_SPIT_FIRE
        {
            self.cycles_before_the_next_fireball = CYCLES_BETWEEN_TWO_FIREBALLS;
            shot::spit_a_fireball(self.body.position, stage);
        }
    }

    fn follow_the_plan(&mut self, cycles: f64, stage: &mut Stage) {
        let Some(plan) = &mut self.plan else { return };
        plan.delay -= cycles;
        if plan.delay > 0.0 {
            return;
        }
        let event = plan.event;
        self.plan = None;
        match event {
            Event::FlamesRise => {
                self.gesture.change_to(Gesture::Recovering);
                self.raise_the_flames(stage);
            }
            Event::WindRises => {
                self.does_the_wind_blow = true;
                self.plan = Some(Plan { event: Event::WindDrops, delay: CYCLES_OF_THE_WIND });
            }
            Event::WindDrops => self.gesture.change_to(Gesture::Recovering),
            Event::ChargeStarts => {
                self.gesture.change_to(Gesture::Other);
                self.body.velocity.x = self.facing.sign() * CHARGING_SPEED;
                self.body.ignores_borders = true;
            }
            Event::LifeEnds => {
                self.halt();
                self.is_defeated = true;
            }
        }
    }

    fn raise_the_flames(&self, stage: &mut Stage) {
        let places = (0..FLAMES).map(|number| number as f64 * DISTANCE_BETWEEN_FLAMES + FIRST_FLAME);
        for place in places.filter(|place| (place - self.body.position.x).abs() > SHELTER_FROM_THE_FLAMES) {
            shot::raise_a_flame(place, stage);
        }
    }

    fn finish_the_gesture(&mut self, cycles: f64, stage: &mut Stage) {
        match self.gesture.animate(cycles) {
            Some(Gesture::Arriving | Gesture::Turning | Gesture::Landing | Gesture::Recovering) => {
                self.walk();
            }
            Some(Gesture::ThrowingBombs) => {
                throw_bombs(stage);
                self.walk();
            }
            Some(Gesture::PreparingTheCharge) => {
                self.gesture.change_to(Gesture::Other);
                self.plan = Some(Plan { event: Event::ChargeStarts, delay: CYCLES_BEFORE_THE_CHARGE });
            }
            Some(Gesture::Other) | None => {}
        }
    }

    fn pass_and_turn_back(&mut self, stage: &mut Stage) {
        let (from, to) = (self.body.previous_position.x, self.body.position.x);
        let height = self.body.position.y - HEIGHT_OF_THE_STONES;
        if from < 0.0 && to >= 0.0 || from > 0.0 && to <= 0.0 {
            let place = Position { x: DISTANCE_OF_THE_STONES_FROM_THE_SIDE, y: height };
            scatter(Splinters::Stone, place, STONES, stage);
        }
        if from > SCREEN_WIDTH && to <= SCREEN_WIDTH || from < SCREEN_WIDTH && to >= SCREEN_WIDTH {
            let place = Position { x: SCREEN_WIDTH - DISTANCE_OF_THE_STONES_FROM_THE_SIDE, y: height };
            scatter(Splinters::Stone, place, STONES, stage);
        }
        let speed = self.body.velocity.x;
        let is_far_enough = speed < 0.0 && to <= -SCREEN_WIDTH || speed > 0.0 && to >= SCREEN_WIDTH * 2.0;
        if !is_far_enough {
            return;
        }
        self.body.velocity.x = -speed;
        self.body.position.y = stage.choose_igor().y;
        self.facing = self.facing.opposite();
        self.charges += 1;
        if self.charges == CHARGES {
            self.body.position = Position {
                x: match self.facing {
                    Direction::Left => SCREEN_WIDTH + PLACE_AFTER_THE_CHARGES,
                    Direction::Right => -PLACE_AFTER_THE_CHARGES,
                },
                y: GROUND,
            };
            self.body.ignores_borders = false;
            self.jump(JUMP_AFTER_THE_CHARGES);
        }
    }

    fn is_passing(&self) -> bool {
        self.doing == Doing::Charging && self.body.velocity.x != 0.0
    }

    fn heart(&self) -> Position {
        self.body.position.lowered(-HEIGHT_OF_ITS_HEART)
    }

    fn touches_with_its_body(&self, place: Position) -> bool {
        place.distance_to(self.heart()) <= BODY_RADIUS
    }

    fn touches_with_its_head(&self, place: Position) -> bool {
        let feet = self.body.position;
        let head = Position { x: feet.x + HEAD.x * self.facing.sign(), y: feet.y + HEAD.y };
        self.doing == Doing::Walking && place.distance_to(head) <= HEAD_RADIUS
    }

    fn touches(&self, place: Position) -> bool {
        self.touches_with_its_body(place) || self.touches_with_its_head(place)
    }

    /// Things near its body come before those near its head.
    fn those_touched(&self, places: impl Iterator<Item = Option<Position>> + Clone) -> Vec<usize> {
        let by_its_body =
            |place: &Option<Position>| place.is_some_and(|place| self.touches_with_its_body(place));
        let by_its_head = |place: &Option<Position>| {
            place.is_some_and(|place| self.touches_with_its_head(place) && !self.touches_with_its_body(place))
        };
        let numbered = places.enumerate();
        let near_its_body = numbered.clone().filter(|(_, place)| by_its_body(place));
        near_its_body
            .chain(numbered.filter(|(_, place)| by_its_head(place)))
            .map(|(number, _)| number)
            .collect()
    }

    fn touch_everyone(&mut self, stage: &mut Stage) {
        if self.is_dying {
            return;
        }
        self.touch_the_bombs(stage);
        if !self.is_out_of_reach() && self.touches(stage.igor.body.position) {
            stage.igor.die();
            let (cycles, power) = TOUCH_SHAKING;
            stage.shaking.start(cycles, power);
        }
        self.touch_the_oranges(stage);
    }

    fn touch_the_bombs(&mut self, stage: &mut Stage) {
        let is_burning = |bomb: &Bomb| bomb.is_from_igor() && !bomb.is_exploding();
        let places = stage.bombs.iter().map(|bomb| is_burning(bomb).then(|| bomb.position()));
        for number in self.those_touched(places) {
            let mut bomb = stage.bombs[number];
            if self.is_passing() {
                bomb.be_blown_up_by_the_boss(stage);
            } else {
                self.push(&mut bomb);
            }
            stage.bombs[number] = bomb;
        }
    }

    fn push(&self, bomb: &mut Bomb) {
        let speed = self.body.velocity.x;
        let push = if speed == 0.0 { self.facing.sign() * PUSH_OF_A_BOMB.x } else { speed * PUSH_PER_SPEED };
        let distance = bomb.position().x - self.body.position.x;
        let is_behind = distance * self.facing.sign() < 0.0;
        let velocity = Velocity { x: if is_behind { -push } else { push }, y: PUSH_OF_A_BOMB.y };
        bomb.be_pushed_by_the_boss(velocity, FUSE_OF_A_PUSHED_BOMB);
    }

    fn touch_the_oranges(&mut self, stage: &mut Stage) {
        let places = stage.enemies.iter().map(|enemy| enemy.position().filter(|_| !enemy.is_dying()));
        for number in self.those_touched(places) {
            let orange = stage.enemies[number];
            if self.is_out_of_reach() || !orange.is_a_fast_block_of_ice() {
                let mut orange = orange;
                orange.be_run_over(self.body.velocity.x, stage);
                stage.enemies[number] = orange;
                continue;
            }
            scatter(Splinters::Bomb, self.body.position, SPLINTERS_OF_THE_ICE, stage);
            self.lose_lives(LIVES_TAKEN_BY_ICE, stage);
            stage.enemies[number].is_gone = true;
        }
    }

    fn lose_lives(&mut self, lives: i32, stage: &mut Stage) {
        self.lives -= lives;
        if self.lives <= 0 {
            self.die(stage);
            return;
        }
        self.cycles_out_of_reach = CYCLES_OUT_OF_REACH;
        if lives == 1 {
            return;
        }
        self.body.floats = false;
        self.body.ignores_borders = false;
        self.body.velocity.y = -LEAP_OF_PAIN;
        self.plan = None;
        self.doing = Doing::Suffering;
        self.gesture.change_to(Gesture::Other);
        let (cycles, power) = PAIN_SHAKING;
        stage.shaking.start(cycles, power);
        stage.shots.clear();
        stage.igor.knock(DIZZINESS_OF_IGOR);
        for enemy in stage.enemies.iter_mut().filter(|enemy| !enemy.is_gone) {
            enemy.be_shaken_by_the_boss();
        }
    }

    /// From then on nothing can happen to Igor, so the dice do not matter any more.
    fn die(&mut self, stage: &mut Stage) {
        self.is_dying = true;
        self.doing = Doing::Nothing;
        self.gesture.change_to(Gesture::Other);
        self.body.floats = false;
        self.body.velocity =
            Velocity { x: (SCREEN_WIDTH / 2.0 - self.body.position.x) * DRIFT_OF_DEATH, y: -LEAP_OF_DEATH };
        stage.clock.slow_down(CYCLES_OF_SLOW_TIME);
        particle::fall_anew(stage);
        stage.enemies.iter_mut().for_each(|enemy| enemy.is_gone = true);
        stage.bombs.clear();
        stage.shots.clear();
    }

    fn agonize(&mut self) {
        self.land_if_low_enough(GROUND - 8.0);
    }
}

impl Traveller for Tuberculoz {
    fn body(&mut self) -> &mut Body {
        &mut self.body
    }

    fn enter_a_cell(&mut self, stage: &mut Stage) {
        self.touch_everyone(stage);
    }
}

/// Those that have not left the screen yet count, even dying.
fn oranges_and_their_bombs(stage: &Stage) -> usize {
    let oranges = stage.enemies.iter().filter(|enemy| !enemy.is_gone).count();
    oranges + stage.bombs.iter().filter(|bomb| !bomb.is_from_igor()).count()
}

fn throw_bombs(stage: &mut Stage) {
    let mut thrown: Vec<Position> = Vec::new();
    for _ in 0..BOMBS_PER_THROW {
        let birth = stage.next_birth();
        let extra_fuse = f64::from(stage.dice.roll(50)) / 10.0 * stage.dice.roll_a_side();
        let place = loop {
            let y = f64::from(stage.dice.roll(150)) + 100.0;
            let place = Position { x: f64::from(stage.dice.roll(320)) + 40.0, y };
            if thrown.iter().all(|other| other.distance_to(place) > SHORTEST_DISTANCE_BETWEEN_BOMBS) {
                break place;
            }
        };
        thrown.push(place);
        stage.bombs.push(Bomb::thrown_by_tuberculoz(place, extra_fuse, birth));
    }
}

/// The more the boss has been hurt, the angrier its oranges are.
pub fn anger_of_the_oranges(stage: &mut Stage) -> u32 {
    let _only_boss = stage.dice.roll(1);
    stage.tuberculoz.as_ref().map_or(0, Tuberculoz::anger_of_its_oranges)
}

/// Igor leaves once he has stayed long enough in front of the door that the defeated boss leaves open.
pub fn lets_igor_out(stage: &mut Stage) -> bool {
    if !stage.level.is_near_the_door_of_the_boss(stage.igor.body.position.cell()) {
        return false;
    }
    let _only_boss = stage.dice.roll(1);
    let Some(boss) = stage.tuberculoz.as_mut().filter(|boss| boss.is_defeated) else { return false };
    boss.cycles_before_the_door_opens -= stage.clock.cycles_per_frame();
    boss.cycles_before_the_door_opens <= 0.0
}

pub fn update(stage: &mut Stage) {
    let Some(mut boss) = stage.tuberculoz.take() else { return };
    boss.update(stage);
    stage.tuberculoz = Some(boss);
}

/// Tells whether the boss feels the blast of a bomb of Igor. It protects it from the ice for a while.
pub fn undergo_a_blast(center: Position, radius: f64, stage: &mut Stage) -> bool {
    let Some(mut boss) = stage.tuberculoz.take() else { return false };
    let _only_boss = stage.dice.roll(1);
    let is_hurt = !boss.is_dying
        && !boss.is_out_of_reach()
        && boss.doing != Doing::Charging
        && boss.heart().distance_to(center) <= radius;
    if is_hurt {
        boss.lose_lives(1, stage);
    }
    stage.tuberculoz = Some(boss);
    is_hurt
}
