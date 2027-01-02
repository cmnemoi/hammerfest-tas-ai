use crate::ball_of_fire::{self, BallOfFire};
use crate::bat::{self, Bat, fireball};
use crate::bomb::{self, Bomb};
use crate::clock::Clock;
use crate::combos::Combos;
use crate::crowd::{self, LoneLook};
use crate::crystal::{self, Crystal};
use crate::dice::Dice;
use crate::elevator::Elevator;
use crate::enemy::{self, Enemy, ball_game};
use crate::geometry::Position;
use crate::gifts::{self, Gifts};
use crate::glasses::{self, Glasses};
use crate::glint::Glint;
use crate::hurry_up::{self, HurryUps};
use crate::igor::Igor;
use crate::letters::{Letter, Letters};
use crate::level::Level;
use crate::ninjutsu::{self, Ninjutsu};
use crate::options::Options;
use crate::particle::{self, Particles};
use crate::piece::{self, Piece};
use crate::portal::{self, Gateway, WayOut};
use crate::saw::Saw;
use crate::scripted_objects::{self, ScriptedObjects};
use crate::shaking::Shaking;
use crate::shot::{self, Shot};
use crate::special_object::{self, SpecialObject};
use crate::torch::Torch;
use crate::tuberculoz::trophies::{self, Trophies};
use crate::tuberculoz::{self, Tuberculoz};

/// The game moves enemies and bombs in the order of their birth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Birth(u32);

impl Birth {
    pub const AT_THE_START: Birth = Birth(0);
}

/// Things in the same cell meet someone in the order in which they entered their own cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Arrival(u32);

impl Arrival {
    pub const AT_THE_START: Arrival = Arrival(0);
}

/// Everything there is in a level being played.
///
/// Whoever is being updated is taken out of the stage, changed, then put back: until then the
/// stage shows them as they were.
#[derive(Clone, Debug)]
pub struct Stage<'level> {
    pub level: &'level Level,
    pub options: Options,
    /// How many Igor had when he entered: the more he has, the less time the game leaves him.
    pub lives: u32,
    pub clock: Clock,
    pub dice: Dice,
    pub rolls_of_the_contree: usize,
    pub last_birth: Birth,
    pub last_arrival: Arrival,
    pub hurry_ups: HurryUps,
    pub shaking: Shaking,
    pub igor: Igor,
    pub enemies: Vec<Enemy>,
    pub spears_that_have_not_looked_for_igor: Vec<LoneLook>,
    pub saws: Vec<Saw>,
    pub bat: Option<Bat>,
    pub tuberculoz: Option<Tuberculoz>,
    pub trophies: Trophies,
    pub crystal: Crystal,
    /// The script gives them before the enemies appear.
    pub glasses: Vec<Glasses>,
    pub special_objects: Vec<SpecialObject>,
    pub scripted_objects: ScriptedObjects,
    pub elevator: Elevator,
    pub bombs: Vec<Bomb>,
    pub bombs_for_nothing: usize,
    pub combos: Combos,
    pub particles: Particles,
    pub shots: Vec<Shot>,
    /// Of the raspberries that go somewhere else.
    pub pieces: Vec<Piece>,
    /// Once the game has lost its patience.
    pub ball_of_fire: Option<BallOfFire>,
    /// Some levels have none.
    pub gifts: Option<Gifts>,
    /// Those that Igor has.
    pub letters: Letters,
    /// Until Igor has the letter that he came for.
    pub lacks_a_letter: bool,
    /// Whether the word must wait for a longer level.
    pub spares_the_last_letter: bool,
    pub has_wasted_the_last_letter: bool,
    pub glint: Option<Glint>,
    pub torches: Vec<Torch>,
    pub gateway: Gateway,
    pub most_bombs_of_igor: usize,
    pub ninjutsu: Option<Ninjutsu>,
    /// Once Igor has taken an umbrella.
    pub levels_skipped: Option<u32>,
    pub way_out: WayOut,
    /// Something happened whose effects have not been written yet: what follows would be wrong.
    pub breaks_an_unknown_rule: bool,
}

/// The level that Igor leaves by the bottom stays on the screen until the next one pushes it away.
const FRAMES_BEFORE_THE_LEVEL_GOES_AWAY: usize = 16;

/// After the one where it takes him.
const FRAMES_WHILE_A_PORTAL_KEEPS_IGOR: usize = 24;

/// Whoever appeared first moves first.
#[derive(Clone, Copy)]
enum Turn {
    Enemy,
    Bomb,
    Shot,
    SpecialObject,
    Fire,
    BallOfFire,
}

impl<'level> Stage<'level> {
    pub fn begin_the_frame(&mut self) {
        self.clock.tick();
        self.burn_the_lights();
        self.move_the_platforms();
    }

    pub fn prepare_the_turn_of_igor(&mut self) {
        scripted_objects::update(self);
        gifts::update(self);
        ninjutsu::mark_the_enemies(self);
        portal::sparkle(self.level.portals() + usize::from(self.gateway == Gateway::Open), &mut self.dice);
        hurry_up::update(self);
        bomb::forget_old_kicks(&mut self.bombs, self.clock.cycles_per_frame());
    }

    /// Once Igor has moved.
    pub fn finish_the_frame(&mut self) {
        self.update_everyone_from_the_eldest();
        crystal::update(self);
        piece::update_all(self);
        ball_game::forget_those_who_left(&mut self.enemies);
        special_object::clean_up(&mut self.special_objects);
        self.particles.wait_one_frame();
        bomb::clean_up(&mut self.bombs);
        shot::clean_up(&mut self.shots);
        self.shaking.shake(self.clock.cycles_per_frame(), &mut self.dice);
        self.particles.draw_the_new_drops(&mut self.dice);
        self.wait_in_the_dark();
        self.dice.skip(self.rolls_of_the_contree);
    }

    /// Igor floats in the portal, and nothing else has stopped yet.
    pub fn go_on_while_the_portal_keeps_igor(&mut self) {
        self.go_on_while_igor_floats();
        for _ in 0..FRAMES_WHILE_A_PORTAL_KEEPS_IGOR {
            self.begin_the_frame();
            self.go_on_while_igor_floats();
        }
    }

    fn go_on_while_igor_floats(&mut self) {
        self.prepare_the_turn_of_igor();
        self.igor.body.float(self.clock.cycles_per_frame());
        self.finish_the_frame();
    }

    /// Nobody touches the pictures of the walls, but they roll dice.
    pub fn burn_the_lights(&mut self) {
        if let Some(glint) = &mut self.glint {
            glint.burn(&mut self.dice);
        }
        for torch in &mut self.torches {
            torch.burn(&mut self.dice);
        }
    }

    pub fn wait_in_the_dark(&mut self) {
        if let Some(glint) = &mut self.glint {
            glint.wait_in_the_dark(&mut self.dice);
        }
    }

    /// Igor has left by the bottom, and nobody moves any more. A portal that a script has opened stops too.
    pub fn animate_the_pictures_while_the_level_goes_away(&mut self) {
        self.wait_in_the_dark();
        for _ in 0..FRAMES_BEFORE_THE_LEVEL_GOES_AWAY {
            self.burn_the_lights();
            portal::sparkle(self.level.portals(), &mut self.dice);
            self.wait_in_the_dark();
        }
        // The Flash player shows the next picture of each light before the game takes them away.
        self.burn_the_lights();
    }

    /// Enemies choose their target among the players at random, even when Igor is alone.
    pub fn choose_igor(&mut self) -> Position {
        let _only_player = self.dice.roll(1);
        self.igor.body.position
    }

    pub fn next_birth(&mut self) -> Birth {
        self.last_birth = Birth(self.last_birth.0 + 1);
        self.last_birth
    }

    pub fn next_arrival(&mut self) -> Arrival {
        self.last_arrival = Arrival(self.last_arrival.0 + 1);
        self.last_arrival
    }

    pub fn update_everyone_from_the_eldest(&mut self) {
        glasses::sparkle(self);
        let objects_before_the_enemies = special_object::update_those_before_the_enemies(self);
        crowd::start_a_frame(self);
        crowd::update_those_after(0, self);
        bat::update(self);
        tuberculoz::update(self);
        self.take_note_of_the_dead();
        let (mut has_the_fire_burnt, mut has_the_ball_of_fire_flown) = (false, false);
        let (mut next_enemy, mut next_bomb, mut next_shot, mut next_object) =
            (0, 0, 0, objects_before_the_enemies);
        loop {
            let mut eldest: Option<(Birth, Turn)> = None;
            let mut consider = |candidate: Option<Birth>, turn: Turn| {
                if let Some(birth) = candidate
                    && eldest.is_none_or(|(oldest_so_far, _)| birth < oldest_so_far)
                {
                    eldest = Some((birth, turn));
                }
            };
            consider(self.enemies.get(next_enemy).map(|enemy| enemy.birth), Turn::Enemy);
            consider(self.bombs.get(next_bomb).map(|bomb| bomb.birth), Turn::Bomb);
            consider(self.shots.get(next_shot).map(|shot| shot.birth), Turn::Shot);
            consider(self.special_objects.get(next_object).map(|object| object.birth), Turn::SpecialObject);
            if !has_the_fire_burnt {
                consider(fireball::birth(self), Turn::Fire);
            }
            if !has_the_ball_of_fire_flown {
                consider(self.ball_of_fire.map(|ball| ball.birth), Turn::BallOfFire);
            }
            let Some((_, turn)) = eldest else { break };
            match turn {
                Turn::Enemy => {
                    enemy::update(next_enemy, self);
                    next_enemy += 1;
                    crowd::update_those_after(next_enemy, self);
                }
                Turn::Bomb => {
                    bomb::update(next_bomb, self);
                    next_bomb += 1;
                }
                Turn::Shot => {
                    shot::update(next_shot, self);
                    next_shot += 1;
                }
                Turn::SpecialObject => {
                    special_object::update(next_object, self);
                    next_object += 1;
                    continue;
                }
                Turn::Fire => {
                    fireball::update(self);
                    has_the_fire_burnt = true;
                    continue;
                }
                Turn::BallOfFire => {
                    ball_of_fire::update(self);
                    has_the_ball_of_fire_flown = true;
                }
            }
            self.take_note_of_the_dead();
        }
    }

    pub fn take_note_of_the_dead(&mut self) {
        trophies::count_the_dead(self);
        ninjutsu::react_to_the_dead(self);
    }

    pub fn collect(&mut self, letter: Letter) {
        self.lacks_a_letter &= self.letters.has(letter);
        self.letters.add(letter);
        if self.letters.are_complete() {
            self.has_wasted_the_last_letter = self.spares_the_last_letter;
            self.letters = Letters::default();
            self.make_the_enemies_disappear();
        }
    }

    /// Tuberculoz and the bat stay. Nobody has recorded what the saws and the spears do.
    /// The enemies do not die: the level gives no big crystal for them.
    fn make_the_enemies_disappear(&mut self) {
        if !self.is_clear() {
            self.crystal = Crystal::Lost;
        }
        self.breaks_an_unknown_rule |= !self.saws.is_empty() || !self.level.spears().is_empty();
        self.enemies.iter_mut().for_each(|enemy| enemy.is_gone = true);
        self.bombs.retain(Bomb::is_from_igor);
        self.shots.clear();
    }

    pub fn is_clear(&self) -> bool {
        self.enemies.iter().all(|enemy| enemy.is_gone)
            && self.bat.as_ref().is_none_or(|bat| bat.is_gone)
            && self.tuberculoz.as_ref().is_none_or(|boss| boss.is_defeated)
    }

    /// The game gives no more of them once the enemies of the level are dead. It does when none has come yet.
    pub fn can_have_objects(&self) -> bool {
        !self.has_had_enemies() || !self.is_clear()
    }

    /// From the start, or brought later by a script.
    fn has_had_enemies(&self) -> bool {
        !self.level.enemies().is_empty() || !self.enemies.is_empty()
    }

    /// The platforms may move once the enemies are gone, or because of where Igor is.
    pub fn move_the_platforms(&mut self) {
        let level = if self.is_clear() { self.level.once_cleared() } else { self.level };
        self.change_level(level);
        while let Some((passage, level)) = self.level.passage_near(self.igor.body.position.cell()) {
            self.change_level(level);
            crowd::ambush(&passage.ambush, self);
            for object in &passage.objects {
                scripted_objects::give(*object, self);
            }
        }
    }

    fn change_level(&mut self, level: &'level Level) {
        if !std::ptr::eq(self.level, level) {
            particle::fall_anew(self);
            self.level = level;
        }
    }
}
