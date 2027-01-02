use crate::bat::Bat;
use crate::bomb::BombKind;
use crate::clock::Clock;
use crate::combos::Combos;
use crate::crowd::{self, Crowd};
use crate::dice::Dice;
use crate::elevator::{self, Elevator};
use crate::enemy::{Condition, Enemy, ball_game};
use crate::entrance::Entrance;
use crate::geometry::Position;
use crate::gifts::{self, Gifts};
use crate::glasses::Glasses;
use crate::glint::Glint;
use crate::hurry_up::{self, HurryUps};
use crate::igor::{Igor, UsefulKeys};
use crate::keys::Keys;
use crate::letters::{Bag, Letter, Letters};
use crate::level::Level;
use crate::particle::Particles;
use crate::portal::{self, WayOut};
use crate::scripted_objects::{self, ScriptedObjects};
use crate::special_object::{self, SpecialObject};
use crate::stage::{Arrival, Birth, Stage};
use crate::torch::Torch;
use crate::treasure::{self, Treasure};
use crate::tuberculoz::Tuberculoz;
use crate::tuberculoz::trophies::{self, Trophies};
use crate::{bomb, piece, shot, tuberculoz};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    /// Igor fell out of the level after its last enemy, or took its door or an umbrella.
    Left,
    Died,
    /// Igor left without the letter that he came for, or took the one that he had to spare.
    MissedTheErrand,
    /// The real game goes on, but this one does not know the rules of what has just happened.
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Game<'level> {
    stage: Stage<'level>,
    outcome: Outcome,
}

impl<'level> Game<'level> {
    pub fn start(level: &'level Level, entrance: Entrance) -> Game<'level> {
        let clock =
            Clock::entering_a_level(entrance.cycles_per_frame, entrance.cycles_per_frame_before_transition);
        let mut dice = Dice::with_state(entrance.dice);
        let letters = Bag::draw(entrance.letters_to_draw, &mut dice);
        let gives_items = entrance.rolls_for_the_items > 0;
        let treasure = gives_items.then(|| Treasure::draw(level, &mut dice)).flatten();
        dice.skip(entrance.rolls_for_the_items - treasure.map_or(0, |_| treasure::ROLLS));
        let Crowd { enemies, saws, spears_that_have_not_looked_for_igor } =
            crowd::appear(level, entrance.options.anger_of_the_enemies_at_first(), &mut dice);
        let tuberculoz = entrance.has_tuberculoz.then(|| Tuberculoz::arriving(&mut dice));
        let stage = Stage {
            level,
            options: entrance.options,
            lives: entrance.lives,
            hurry_ups: HurryUps::starting(entrance.options, entrance.lives),
            clock,
            dice,
            rolls_of_the_contree: entrance.rolls_of_the_contree,
            last_birth: Birth::AT_THE_START,
            last_arrival: Arrival::AT_THE_START,
            shaking: entrance.shaking,
            igor: Igor::entering(&entrance),
            enemies,
            bat: entrance.has_the_bat.then(Bat::arriving),
            tuberculoz,
            trophies: Trophies::default(),
            glasses: level
                .glasses()
                .iter()
                .map(|&(number, cell)| Glasses::lying_at(level.landing_place(cell), number))
                .collect(),
            special_objects: Vec::new(),
            scripted_objects: ScriptedObjects::default(),
            elevator: Elevator::default(),
            spears_that_have_not_looked_for_igor,
            saws,
            bombs: Vec::new(),
            bombs_for_nothing: 0,
            combos: Combos::default(),
            particles: Particles::default(),
            shots: Vec::new(),
            pieces: Vec::new(),
            ball_of_fire: None,
            gifts: (entrance.rolls_for_the_items > 0).then(|| Gifts::hiding(treasure, letters)),
            letters: entrance.letters_collected,
            lacks_a_letter: entrance.fetches_a_letter,
            spares_the_last_letter: entrance.spares_the_last_letter,
            has_wasted_the_last_letter: false,
            glint: level.has_a_glint().then_some(Glint::ToHang),
            is_portal_open: false,
            most_bombs_of_igor: entrance.most_bombs,
            levels_skipped: None,
            way_out: entrance.way_out,
            torches: vec![Torch::JUST_HUNG; level.torches()],
            breaks_an_unknown_rule: false,
        };
        Game { stage, outcome: Outcome::Playing }
    }

    /// Plays one frame.
    pub fn play(&mut self, keys: Keys) {
        let stage = &mut self.stage;
        stage.clock.tick();
        if let Some(glint) = &mut stage.glint {
            glint.burn(&mut stage.dice);
        }
        for torch in &mut stage.torches {
            torch.burn(&mut stage.dice);
        }
        stage.move_the_platforms();
        if tuberculoz::lets_igor_out(stage) || elevator::takes_igor(stage) || portal::takes_igor(stage) {
            self.outcome = Outcome::Left;
            return;
        }
        let keys = if stage.elevator == Elevator::Open { Keys::default() } else { keys };
        scripted_objects::update(stage);
        gifts::update(stage);
        portal::sparkle(stage.level.portals() + usize::from(stage.is_portal_open), &mut stage.dice);
        hurry_up::update(stage);
        stage.breaks_an_unknown_rule |= stage.level.has_a_secret_near(stage.igor.body.position.cell());
        bomb::forget_old_kicks(&mut stage.bombs, stage.clock.cycles_per_frame());
        let mut igor = stage.igor;
        igor.update(keys, stage);
        stage.igor = igor;
        trophies::count_the_dead(stage);
        if stage.levels_skipped.is_some() {
            self.outcome = Outcome::Left;
            ball_game::pass_the_ball_around_while_igor_leaves(stage);
            stage.shaking.shake(stage.clock.cycles_per_frame(), &mut stage.dice);
            return;
        }
        if igor.body.is_below_the_screen() {
            let is_on_the_left = igor.body.position.column() == 0;
            self.outcome = match (stage.is_clear(), stage.way_out) {
                (true, WayOut::Bottom) => Outcome::Left,
                (true, WayOut::LeftOfTheBottom) if is_on_the_left => Outcome::Left,
                (true, WayOut::LeftOfTheBottom | WayOut::Portal | WayOut::Umbrella) => Outcome::Unknown,
                (false, _) => Outcome::Died,
            };
            stage.shaking.shake(stage.clock.cycles_per_frame(), &mut stage.dice);
            return;
        }
        stage.update_everyone_from_the_eldest();
        piece::update_all(stage);
        special_object::clean_up(&mut stage.special_objects);
        stage.particles.wait_one_frame();
        bomb::clean_up(&mut stage.bombs);
        shot::clean_up(&mut stage.shots);
        stage.shaking.shake(stage.clock.cycles_per_frame(), &mut stage.dice);
        stage.particles.draw_the_new_drops(&mut stage.dice);
        if let Some(glint) = &mut stage.glint {
            glint.wait_in_the_dark(&mut stage.dice);
        }
        stage.dice.skip(stage.rolls_of_the_contree);
        if stage.igor.is_dead {
            self.outcome = Outcome::Died;
        } else if stage.breaks_an_unknown_rule {
            self.outcome = Outcome::Unknown;
        }
    }

    pub fn outcome(&self) -> Outcome {
        match self.outcome {
            Outcome::Left if self.stage.lacks_a_letter => Outcome::MissedTheErrand,
            Outcome::Left | Outcome::Playing if self.stage.has_wasted_the_last_letter => {
                Outcome::MissedTheErrand
            }
            outcome => outcome,
        }
    }

    pub fn level(&self) -> &Level {
        self.stage.level
    }

    pub fn igor_position(&self) -> Position {
        self.stage.igor.body.position
    }

    pub fn igor_stands(&self) -> bool {
        self.stage.igor.body.is_stable
    }

    pub fn useful_keys(&self) -> Option<UsefulKeys> {
        self.stage.igor.useful_keys(&self.stage.bombs, self.stage.most_bombs_of_igor)
    }

    /// If the level hides one, and Igor wants to leave with it.
    pub fn place_of_the_umbrella(&self) -> Option<Position> {
        self.stage.gifts.and_then(|gifts| gifts.place_of_the_umbrella(&self.stage))
    }

    /// Once Igor has taken an umbrella.
    pub fn levels_skipped(&self) -> Option<u32> {
        self.stage.levels_skipped
    }

    pub fn is_portal_open(&self) -> bool {
        self.stage.is_portal_open
    }

    /// Some rays take all his bombs from him.
    pub fn igor_is_disarmed(&self) -> bool {
        self.stage.igor.is_disarmed()
    }

    pub fn igor_bombs(&self) -> BombKind {
        self.stage.igor.bombs()
    }

    pub fn dice(&self) -> u32 {
        self.stage.dice.state()
    }

    /// Whether the last enemy has died, and left the screen.
    pub fn is_clear(&self) -> bool {
        self.stage.is_clear()
    }

    pub fn enemies(&self) -> &[Enemy] {
        &self.stage.enemies
    }

    /// Until it has left the screen.
    pub fn bat(&self) -> Option<&Bat> {
        self.stage.bat.as_ref().filter(|bat| !bat.is_gone)
    }

    /// Once the game has lost its patience.
    pub fn ball_of_fire(&self) -> Option<Position> {
        self.stage.ball_of_fire.map(|ball| ball.position())
    }

    pub fn tuberculoz(&self) -> Option<&Tuberculoz> {
        self.stage.tuberculoz.as_ref()
    }

    pub fn has_called_the_elevator(&self) -> bool {
        self.stage.elevator != Elevator::Away
    }

    /// How many bombs have exploded without touching any enemy.
    pub fn bombs_for_nothing(&self) -> usize {
        self.stage.bombs_for_nothing
    }

    /// How many different letters of CRISTAL the next level draws, if it has a place for its objects.
    pub fn letters_of_the_next_level(&self) -> usize {
        self.stage.combos.best().max(1)
    }

    /// The letters that Igor has. He has none again once he has had them all.
    pub fn letters_collected(&self) -> Letters {
        self.stage.letters
    }

    /// Until he has the one that he came for.
    pub fn igor_lacks_a_letter(&self) -> bool {
        self.stage.lacks_a_letter
    }

    /// Those that the level has given, and that Igor does not have.
    pub fn places_of_the_new_letters(&self) -> impl Iterator<Item = Position> {
        let is_new =
            |object: &&SpecialObject| object.letter().is_some_and(|letter| !self.stage.letters.has(letter));
        self.stage.special_objects.iter().filter(is_new).map(SpecialObject::position)
    }

    /// Nothing if the level can no longer give a letter that Igor does not have.
    pub fn cycles_before_a_new_letter(&self) -> Option<f64> {
        let is_new = |letter: &Letter| !self.stage.letters.has(*letter);
        let gifts = self.stage.gifts.filter(|gifts| gifts.letters().letters().iter().any(is_new))?;
        self.stage.can_have_objects().then(|| gifts.cycles_before_the_next_letter())
    }

    pub fn bombs(&self) -> &[bomb::Bomb] {
        &self.stage.bombs
    }
}

impl Enemy {
    /// Where the enemy is, unless it has left the screen.
    pub fn position(&self) -> Option<Position> {
        (!self.is_gone).then_some(self.body.position)
    }

    pub fn condition(&self) -> Condition {
        self.condition
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Cell;
    use crate::particle::{Splinters, scatter, where_they_are};
    use std::path::Path;

    const LEVEL_53: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level053.lvl";
    const ENTRANCE: &str = "level 53 options nightmare,boost,noeffect igor 70.0 139.0 speed 0.0 0.0 facing 1.0 falling_from 380.0 shield 208.0 cycles 0.8 friction 0.8 dice 1662076203 letters 1 rolls 5 shake 0.0 0.0 0.0";
    const ABOVE_THE_FLOOR_THAT_OPENS_AT_THE_END: Cell = Cell { column: 9, row: 20 };

    fn splinters_left_after(frames: usize, stage: &mut Stage) -> usize {
        for _ in 0..frames {
            stage.clock.tick();
            stage.move_the_platforms();
            stage.particles.wait_one_frame();
        }
        where_they_are(stage).len()
    }

    #[test]
    fn splinters_fall_out_of_the_level_through_a_floor_that_opens() {
        let level = Level::load(Path::new(LEVEL_53)).unwrap();
        let mut closed = Game::start(&level, ENTRANCE.parse().unwrap()).stage;
        closed.clock.tick();
        let origin = ABOVE_THE_FLOOR_THAT_OPENS_AT_THE_END.standing_position();
        scatter(Splinters::Enemy, origin, 10, &mut closed);
        closed.particles.wait_one_frame();
        splinters_left_after(30, &mut closed);

        let mut open = closed.clone();
        open.enemies.clear();

        assert!(splinters_left_after(40, &mut open) < splinters_left_after(40, &mut closed));
    }
}
