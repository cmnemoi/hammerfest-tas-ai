use crate::bat::Bat;
use crate::bomb::BombKind;
use crate::clock::Clock;
use crate::combos::Combos;
use crate::crowd::{self, Crowd};
use crate::crystal::Crystal;
use crate::dice::Dice;
use crate::elevator::{self, Elevator};
use crate::enemy::{Condition, Enemy, ball_game};
use crate::entrance::Entrance;
use crate::geometry::{Position, Velocity};
use crate::gifts::Gifts;
use crate::glasses::Glasses;
use crate::glint::Glint;
use crate::hurry_up::HurryUps;
use crate::igor::{Igor, UsefulKeys};
use crate::inheritance::Inheritance;
use crate::keys::Keys;
use crate::letters::{Bag, Letter, Letters};
use crate::level::Level;
use crate::ninjutsu::Ninjutsu;
use crate::particle::Particles;
use crate::portal::{self, Gateway, WayOut};
use crate::scripted_objects::{self, ScriptedObjects};
use crate::special_object::SpecialObject;
use crate::stage::{Arrival, Birth, Stage};
use crate::torch::Torch;
use crate::treasure::{self, Treasure};
use crate::tuberculoz::Tuberculoz;
use crate::tuberculoz::trophies::Trophies;
use crate::{bomb, tuberculoz};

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
        let mut stage = Stage {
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
            crystal: Crystal::Deserved,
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
            gateway: Gateway::default(),
            most_bombs_of_igor: entrance.most_bombs,
            ninjutsu: entrance
                .options
                .ninjutsu
                .then(|| Ninjutsu::in_level(entrance.level_of_the_main_dimension)),
            levels_skipped: None,
            way_out: entrance.way_out,
            torches: vec![Torch::JUST_HUNG; level.torches()],
            breaks_an_unknown_rule: false,
        };
        scripted_objects::give_those_of_the_start(&mut stage);
        Game { stage, outcome: Outcome::Playing }
    }

    /// Plays one frame.
    pub fn play(&mut self, keys: Keys) {
        let stage = &mut self.stage;
        stage.begin_the_frame();
        if tuberculoz::lets_igor_out(stage) || elevator::takes_igor(stage) {
            self.outcome = Outcome::Left;
            return;
        }
        if portal::takes_igor(stage) {
            stage.go_on_while_the_portal_keeps_igor();
            self.outcome = if stage.breaks_an_unknown_rule { Outcome::Unknown } else { Outcome::Left };
            return;
        }
        let keys = if stage.elevator == Elevator::Open { Keys::default() } else { keys };
        stage.breaks_an_unknown_rule |= stage.level.has_a_secret_near(stage.igor.body.position.cell());
        stage.prepare_the_turn_of_igor();
        let mut igor = stage.igor;
        igor.update(keys, stage);
        stage.igor = igor;
        stage.take_note_of_the_dead();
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
            stage.animate_the_pictures_while_the_level_goes_away();
            return;
        }
        stage.finish_the_frame();
        if stage.igor.is_dead {
            self.outcome = Outcome::Died;
        } else if stage.breaks_an_unknown_rule {
            self.outcome = Outcome::Unknown;
        }
    }

    /// The same game if Igor were alone.
    pub fn without_enemies(&self) -> Game<'level> {
        let stage = Stage {
            enemies: Vec::new(),
            saws: Vec::new(),
            spears_that_have_not_looked_for_igor: Vec::new(),
            ball_of_fire: None,
            shots: Vec::new(),
            bombs: self.bombs_of_igor().copied().collect(),
            ..self.stage.clone()
        };
        Game { stage, outcome: self.outcome }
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

    /// What the next level receives, if Igor leaves this one now.
    pub fn inheritance(&self) -> Inheritance {
        let igor = &self.stage.igor;
        Inheritance {
            x: igor.body.position.x,
            facing: igor.facing(),
            falling_from: igor.body.fall_start,
            is_shielded: igor.is_shielded(),
            locked_keys: igor.locked_keys(),
            dice: self.dice(),
            letters: self.letters_of_the_next_level(),
            letters_collected: self.letters_collected(),
            shaking: self.stage.shaking,
            pull_of_the_portal: self.takes_a_portal().then_some(igor.body.velocity.y),
        }
    }

    fn takes_a_portal(&self) -> bool {
        self.outcome == Outcome::Left && self.stage.way_out == WayOut::Portal
    }

    pub fn level(&self) -> &Level {
        self.stage.level
    }

    pub fn igor_position(&self) -> Position {
        self.stage.igor.body.position
    }

    pub(crate) fn igor_velocity(&self) -> Velocity {
        self.stage.igor.body.velocity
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
        self.stage.gateway == Gateway::Open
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

    /// The level is over without them. With ninjutsu, one is enough.
    pub fn enemies_to_kill(&self) -> impl Iterator<Item = &Enemy> {
        let has_a_skull = self.stage.enemies.iter().any(Enemy::has_the_skull);
        self.stage.enemies.iter().filter(move |enemy| !has_a_skull || enemy.has_the_skull())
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

    /// Even if Igor has already touched it.
    pub fn has_given_a_crystal(&self) -> bool {
        matches!(self.stage.crystal, Crystal::Falling(_) | Crystal::Taken)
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

    pub fn bombs_of_igor(&self) -> impl Iterator<Item = &bomb::Bomb> {
        self.stage.bombs.iter().filter(|bomb| bomb.is_from_igor())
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
    const LEVEL_83: &str = "../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level083.lvl";
    const ENTRANCE_OF_LEVEL_83: &str = "level 83 options nightmare,boost,noeffect igor 300.0 -201.0 speed 0.0 0.0 facing -1.0 falling_from - shield 0.0 cycles 0.800049232745189 friction 0.801453771341922 dice 821939099 letters 1 rolls 4 shake 0.0 0.0 0.0";
    const FRAMES_BEFORE_THEY_LEAVE: usize = 26;
    const DICE_BEFORE_THEY_LEAVE: u32 = 1_331_983_423;
    const DICE_ONCE_THEY_LEFT: u32 = 473_916_532;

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

    /// Measured in the real game, where two strawberries were moved below the screen in the same frame. The first one
    /// gives its ball to the second one, which gives it back. Another strawberry only takes it in the next frame.
    #[test]
    fn nobody_takes_the_ball_in_the_frame_where_it_leaves_with_a_strawberry() {
        let level = Level::load(Path::new(LEVEL_83)).unwrap();
        let mut game = Game::start(&level, ENTRANCE_OF_LEVEL_83.parse().unwrap());
        (0..FRAMES_BEFORE_THEY_LEAVE).for_each(|_| game.play(Keys::default()));
        for strawberry in &mut game.stage.enemies[..2] {
            strawberry.body.position.y = 559.0;
        }
        game.stage.dice = Dice::with_state(DICE_BEFORE_THEY_LEAVE);

        game.play(Keys::default());
        assert_eq!(game.dice(), DICE_ONCE_THEY_LEFT);
        assert!(!game.enemies()[2..].iter().any(Enemy::has_the_ball));

        game.play(Keys::default());
        assert!(game.enemies()[2].has_the_ball());
    }
}
