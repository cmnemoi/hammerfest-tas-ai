//! How good a game looks before it is over. These guesses only guide the search: a route counts
//! only once it has left the level.

use std::iter;

use super::foresight::Foresight;
use super::heuristics::Heuristics;
use super::hunt::Hunt;
use super::paths::Paths;
use super::surf::Surf;
use crate::bat::{Bat, Guard};
use crate::bomb::BombKind;
use crate::dice::Dice;
use crate::enemy::{Condition, Enemy};
use crate::game::{Game, Outcome};
use crate::geometry::{CELL_SIZE, Cell, Position, ROWS};
use crate::keys::Keys;
use crate::tuberculoz::{BOMBS_PER_THROW, Tuberculoz};

/// The dying fall through the floors.
const FRAMES_PER_CELL_OF_FALL: f64 = 3.0;
/// Below the last cells nothing stops Igor: he leaves the level, or dies if it is too early.
const POINT_OF_NO_RETURN: f64 = ROWS as f64 * CELL_SIZE;
/// As long as the fuse of a classic bomb.
const FRAMES_FORESEEN: usize = 57;
const FRAMES_OF_A_FUSE: f64 = FRAMES_FORESEEN as f64;
/// The length of a walk is only an estimate.
const FRAMES_OF_A_LATE_RETURN: f64 = 10.0;
const OTHER_ROLLS: u32 = 0x5bd1_e995;
const ROLL_FOR_THE_RAYS: u32 = 0x1b56_c4e9;
const CYCLES_PER_FRAME: f64 = 0.8;
/// It falls, then lies there before the door opens.
const DEATH_OF_TUBERCULOZ: f64 = 400.0;
const FUSE_OF_THE_BOMBS_OF_TUBERCULOZ: f64 = 80.0;
/// The bat cannot be hurt again before that.
const FRAMES_BETWEEN_TWO_WOUNDS: f64 = 120.0;
/// More than any work: setting an ambush off is always progress.
const AFTER_AN_AMBUSH: f64 = 5000.0;
const FATAL: f64 = 1000.0;

/// How many frames each thing left to do seems to take.
#[derive(Clone, Copy, Debug)]
pub struct Taste {
    pub frames_between_choices: usize,
    frames_to_freeze: f64,
    frames_to_push: f64,
    part_of_the_walk: f64,
    part_of_the_descent: f64,
    /// Whether to go to the enemies rather than to wait for them near a bomb.
    counts_bombs_as_threats: bool,
    /// What a bomb that touches nobody costs, besides the time it takes.
    frames_per_bomb_for_nothing: f64,
    /// How much the near future counts, from 0 to 1.
    weight_of_the_future: f64,
    /// Whether a frozen enemy is a weapon against the others.
    surfs: bool,
    /// How long it takes to throw a block of ice in the right direction.
    frames_to_aim_the_ice: f64,
    /// Whether the enemies are as far as they are from the ray that gives the right bombs.
    starts_from_the_rays: bool,
}

/// These rolls are apart, so that the tastes measured before this guess was written stay the same.
fn weight_of_the_future(heuristics: Heuristics, mut dice: Dice) -> f64 {
    let is_followed = heuristics.foresight.includes(dice.roll(100) + 1);
    let weight = f64::from(20 + dice.roll(81)) / 100.0;
    if is_followed { weight } else { 0.0 }
}

fn starts_from_the_rays(heuristics: Heuristics, mut dice: Dice) -> bool {
    heuristics.start_from_the_rays.includes(dice.roll(100) + 1)
}

/// A place from which ice can go on to other enemies.
#[derive(Clone, Copy, Debug)]
struct Block {
    cell: Cell,
    /// Nothing for a block that is already on its way through an enemy.
    frames_to_aim: f64,
}

impl Taste {
    /// Each guess takes as many rolls whether it is on or off: the other ones stay the same.
    pub fn pick(heuristics: Heuristics, dice: &mut Dice) -> Taste {
        let later_dice = Dice::with_state(dice.state() ^ OTHER_ROLLS);
        let dice_for_the_rays = Dice::with_state(dice.state() ^ ROLL_FOR_THE_RAYS);
        let mut between = |least: i32, most: i32| least + dice.roll(most - least + 1);
        Taste {
            frames_between_choices: between(3, 8) as usize,
            frames_to_freeze: f64::from(between(20, 120)),
            frames_to_push: f64::from(between(5, 60)),
            part_of_the_walk: f64::from(between(10, 100)) / 100.0,
            part_of_the_descent: f64::from(between(20, 100)) / 100.0,
            counts_bombs_as_threats: between(0, 1) == 1,
            frames_per_bomb_for_nothing: {
                let is_followed = heuristics.bombs_for_nothing.includes(between(1, 100));
                let frames = f64::from(between(5, 40));
                if is_followed { frames } else { 0.0 }
            },
            surfs: heuristics.surf.includes(between(1, 100)),
            frames_to_aim_the_ice: f64::from(between(10, 150)),
            weight_of_the_future: weight_of_the_future(heuristics, later_dice),
            starts_from_the_rays: starts_from_the_rays(heuristics, dice_for_the_rays),
        }
    }

    pub fn choosing_every(self, frames_between_choices: usize) -> Taste {
        Taste { frames_between_choices, ..self }
    }

    pub fn looks_ahead(&self) -> bool {
        self.weight_of_the_future > 0.0
    }

    /// An estimate of the frames to go, corrected by what is about to happen.
    pub fn foreseen(&self, game: &Game, frames_to_go: impl Fn(&Game) -> f64) -> f64 {
        let Foresight { later, enemies_that_come_to_igor } = Foresight::of(game, FRAMES_FORESEEN);
        let now = frames_to_go(game);
        let frames_saved_by_the_burning_bombs = now - frames_to_go(&later);
        let frames_saved_by_a_bomb_dropped_now = enemies_that_come_to_igor as f64 * self.frames_to_freeze;
        let frames_saved = frames_saved_by_the_burning_bombs + frames_saved_by_a_bomb_dropped_now;
        now - self.weight_of_the_future * frames_saved
    }

    pub fn frames_to_go(&self, game: &Game, paths: &Paths) -> f64 {
        let igor = game.igor_position();
        let paths = paths.as_it_is_now(game.level());
        if let Some(way) = paths.frames_to_the_ambush(igor.cell(), game.level()) {
            return AFTER_AN_AMBUSH + way;
        }
        if let Some(boss) = game.tuberculoz() {
            return self.frames_to_defeat(boss, game, paths);
        }
        if let Some(way) = paths.frames_to_the_prison(igor.cell()) {
            return self.frames_to_free_the_fruits(way, game, paths);
        }
        let work = self.frames_of_work(game, paths) + self.frames_to_open_the_portal(game, paths);
        let enemies = game.enemies().iter().filter_map(|enemy| Some((enemy.condition(), enemy.position()?)));
        let last_fall = enemies
            .map(|(condition, place)| match condition {
                Condition::Dying => f64::from(ROWS as i32 - place.cell().row) * FRAMES_PER_CELL_OF_FALL,
                _ => paths.frames_to_fall_out(place.cell()),
            })
            .chain(game.bat().map(|bat| bat.frames_to_disappear(CYCLES_PER_FRAME)))
            .fold(0.0, f64::max);
        let mistakes = game.bombs_for_nothing() as f64 * self.frames_per_bomb_for_nothing;
        let work = if work == 0.0 { work } else { work + paths.frames_to_get_ready(game) };
        if work == 0.0 {
            last_fall.max(paths.frames_to_leave(igor.cell()))
        } else if igor.y > POINT_OF_NO_RETURN {
            FATAL + work + last_fall + mistakes
        } else {
            work + last_fall + mistakes
        }
    }

    /// The enemies have to be frozen at the same time, so each of them counts.
    pub fn frames_to_freeze_together(&self, wanted: usize, game: &Game, paths: &Paths) -> f64 {
        let igor = game.igor_position().cell();
        if let Some(way) = paths.frames_to_the_ambush(igor, game.level()) {
            return AFTER_AN_AMBUSH + way;
        }
        let paths = paths.as_it_is_now(game.level());
        let left = wanted.saturating_sub(game.frozen_enemies());
        let standing = game
            .enemies()
            .iter()
            .filter(|enemy| matches!(enemy.condition(), Condition::Healthy | Condition::Knocked { .. }));
        let mut frames: Vec<f64> = standing
            .filter_map(Enemy::position)
            .map(|place| {
                self.frames_to_freeze + self.nearest_threat(place, igor, game, paths) * self.part_of_the_walk
            })
            .chain(iter::repeat_n(FATAL, left))
            .collect();
        frames.sort_by(f64::total_cmp);
        let work: f64 = frames.iter().take(left).sum();
        if left == 0 || game.igor_bombs().freezes() {
            return work;
        }
        let detours = paths.detours(igor).filter(|detour| detour.bombs.freezes());
        work + detours.map(|detour| detour.frames).fold(FATAL, f64::min)
    }

    /// The walk counts in full, or else Igor would first go to the enemies.
    fn frames_to_open_the_portal(&self, game: &Game, paths: &Paths) -> f64 {
        if game.is_portal_open() {
            return 0.0;
        }
        let igor = game.igor_position().cell();
        paths.frames_to_open_the_portal(igor).map_or(0.0, |way| self.frames_to_freeze + way)
    }

    /// The ray of other bombs is worth a detour when they make up for it.
    fn frames_of_work(&self, game: &Game, paths: &Paths) -> f64 {
        let igor = game.igor_position().cell();
        let detours = paths.detours(igor).filter(|detour| detour.bombs != game.igor_bombs()).map(|detour| {
            let start = if self.starts_from_the_rays { detour.ray } else { igor };
            let work = self.frames_of_work_with(detour.bombs, start, game, paths);
            if work == 0.0 { 0.0 } else { detour.frames * self.part_of_the_walk + work }
        });
        detours.fold(self.frames_of_work_with(game.igor_bombs(), igor, game, paths), f64::min)
    }

    /// The enemies are taken from the easiest one. Each block of ice makes the next ones easier:
    /// it can surf to them, and those that are aligned die of the same push.
    fn frames_of_work_with(&self, bombs: BombKind, igor: Cell, game: &Game, paths: &Paths) -> f64 {
        let mut work = 0.0;
        let mut blocks: Vec<Block> = Vec::new();
        let mut surfs: Vec<Surf> = Vec::new();
        let mut standing: Vec<(Position, f64)> = Vec::new();
        for enemy in game.enemies() {
            let Some(place) = enemy.position() else { continue };
            let descent = paths.frames_to_be_blown_out(place.cell(), bombs) * self.part_of_the_descent;
            let walk = || self.nearest_threat(place, igor, game, paths) * self.part_of_the_walk;
            let blast =
                || if bombs == BombKind::Black { self.frames_to_freeze + walk() } else { f64::INFINITY };
            match enemy.condition() {
                Condition::Dying => {}
                Condition::Frozen { .. } => {
                    work += blast().min(self.frames_to_push + descent);
                    if self.surfs {
                        blocks.push(Block { cell: place.cell(), frames_to_aim: self.frames_to_aim_the_ice });
                        surfs.push(Surf::of(place, enemy.body.velocity, game.level()));
                    }
                }
                Condition::Knocked { .. } => {
                    let push = self.frames_to_push + self.frames_to_freeze / 2.0 + descent;
                    standing.push((place, blast().min(push)));
                }
                Condition::Healthy => {
                    let push = self.frames_to_push + self.frames_to_freeze + walk() + descent;
                    standing.push((place, blast().min(push)));
                }
            }
        }
        standing.retain(|(place, _)| {
            let frames = surfs.iter().filter_map(|surf| surf.frames_to_kill(place.cell())).min();
            work += frames.map_or(0.0, |frames| frames as f64 * self.part_of_the_walk);
            frames.is_none()
        });
        while !standing.is_empty() {
            let (next, frames, block) = self.easiest_of(&standing, &blocks, paths);
            standing.swap_remove(next);
            if self.surfs {
                blocks.push(block);
            }
            work += frames;
        }
        work + game.bat().map_or(0.0, |bat| self.frames_to_kill_the_bat(bat, igor, game, paths))
    }

    /// The bomb has to explode over there while Igor is already in front of the elevator.
    fn frames_to_free_the_fruits(&self, way: f64, game: &Game, paths: &Paths) -> f64 {
        let return_trip = paths.frames_to_leave(game.igor_position().cell());
        match frames_before_the_fruits_are_free(game) {
            Some(frames) if return_trip <= frames + FRAMES_OF_A_LATE_RETURN => {
                frames + return_trip * self.part_of_the_walk
            }
            _ => FRAMES_OF_A_FUSE + self.frames_to_freeze + self.frames_to_push + way + return_trip,
        }
    }

    /// Only the oranges can hurt it, once frozen. Igor then has to wait in front of the door.
    fn frames_to_defeat(&self, boss: &Tuberculoz, game: &Game, paths: &Paths) -> f64 {
        let igor = game.igor_position().cell();
        let wait = boss.cycles_before_the_door_opens() / CYCLES_PER_FRAME;
        if let Some(cycles) = boss.cycles_before_its_end() {
            return paths.frames_to_leave(igor).max(cycles / CYCLES_PER_FRAME) + wait;
        }
        let hunt = Hunt {
            wounds_left: boss.wounds_left(),
            frames_out_of_reach: boss.cycles_out_of_reach() / CYCLES_PER_FRAME,
        };
        let oranges = game.enemies().iter().filter_map(|orange| {
            let place = orange.position()?;
            let slide =
                paths.frames_to_slide(place.cell(), boss.position().cell()) * self.part_of_the_descent;
            let walk = || self.nearest_threat(place, igor, game, paths) * self.part_of_the_walk;
            match orange.condition() {
                Condition::Dying => None,
                Condition::Frozen { .. } if orange.is_a_fast_block_of_ice() => Some(slide),
                Condition::Frozen { .. } => Some(walk() + self.frames_to_push + slide),
                Condition::Healthy | Condition::Knocked { .. } => {
                    Some(walk() + self.frames_to_freeze + self.frames_to_push + slide)
                }
            }
        });
        let attack = self.frames_to_freeze + self.frames_to_push;
        let bombs = game.bombs().iter().filter(|bomb| !bomb.is_from_igor() && !bomb.is_exploding());
        let hatching = bombs.map(|bomb| bomb.fuse_left() / CYCLES_PER_FRAME + attack);
        let thrown_soon = boss
            .cycles_before_its_bombs_fly()
            .map(|cycles| cycles / CYCLES_PER_FRAME + FUSE_OF_THE_BOMBS_OF_TUBERCULOZ + attack)
            .into_iter()
            .flat_map(|frames| [frames; BOMBS_PER_THROW]);
        let oranges = oranges.chain(hatching).chain(thrown_soon);
        hunt.frames_left(oranges.collect()) + DEATH_OF_TUBERCULOZ + wait
    }

    /// Each life costs two blasts, one for the shield and one for the bat.
    fn frames_to_kill_the_bat(&self, bat: &Bat, igor: Cell, game: &Game, paths: &Paths) -> f64 {
        let frames_per_attack = self.frames_to_freeze + self.frames_to_push;
        let walk = self.nearest_threat(bat.next_place(), igor, game, paths) * self.part_of_the_walk;
        let first_attack = match bat.guard() {
            Guard::Dying => return 0.0,
            Guard::Bare => walk + self.frames_to_freeze,
            Guard::Shielded => walk + frames_per_attack,
            Guard::Untouchable => walk.max(bat.cycles_out_of_reach() / CYCLES_PER_FRAME) + frames_per_attack,
        };
        let other_lives = bat.lives() as f64 - 1.0;
        first_attack + other_lives * (FRAMES_BETWEEN_TWO_WOUNDS + frames_per_attack)
    }

    /// Which enemy is the easiest to kill, in how many frames, and where the ice is after that.
    fn easiest_of(
        &self,
        standing: &[(Position, f64)],
        blocks: &[Block],
        paths: &Paths,
    ) -> (usize, f64, Block) {
        let mut easiest = (0, f64::INFINITY, Block { cell: standing[0].0.cell(), frames_to_aim: 0.0 });
        for (index, (place, frames_with_a_bomb)) in standing.iter().enumerate() {
            let cell = place.cell();
            if *frames_with_a_bomb < easiest.1 {
                let block = Block { cell, frames_to_aim: self.frames_to_aim_the_ice };
                easiest = (index, *frames_with_a_bomb, block);
            }
            for from in blocks {
                let surf =
                    from.frames_to_aim + paths.frames_to_slide(from.cell, cell) * self.part_of_the_walk;
                if surf < easiest.1 {
                    let is_aligned = from.cell.row == cell.row;
                    let frames_to_aim = if is_aligned { 0.0 } else { self.frames_to_aim_the_ice };
                    easiest = (index, surf, Block { cell, frames_to_aim });
                }
            }
        }
        easiest
    }

    fn nearest_threat(&self, enemy: Position, igor: Cell, game: &Game, paths: &Paths) -> f64 {
        let bombs = game.bombs().iter().filter(|_| self.counts_bombs_as_threats);
        let frames = bombs
            .map(|bomb| bomb.position().cell())
            .chain([igor])
            .map(|threat| paths.frames_to_threaten(threat, enemy.cell()));
        frames.fold(f64::INFINITY, f64::min)
    }
}

/// Whatever Igor does from now on.
fn frames_before_the_fruits_are_free(game: &Game) -> Option<f64> {
    let mut later = game.clone();
    let mut frames = 0;
    while !later.has_called_the_elevator() {
        if later.bombs().is_empty() || later.outcome() != Outcome::Playing {
            return None;
        }
        later.play(Keys::default());
        frames += 1;
    }
    Some(f64::from(frames))
}

/// Games in which Igor is at the same place and the enemies are in the same state.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Resemblance {
    igor: Cell,
    pub enemies: Vec<(Option<Cell>, u8)>,
    bombs: usize,
    igor_bombs: BombKind,
    bat: Option<(Cell, usize, Guard)>,
    tuberculoz: Option<(Cell, usize, bool)>,
}

pub fn resemblance(game: &Game) -> Resemblance {
    let state = |condition: Condition| match condition {
        Condition::Healthy => 0,
        Condition::Frozen { .. } => 1,
        Condition::Knocked { .. } => 2,
        Condition::Dying => 3,
    };
    Resemblance {
        igor: game.igor_position().cell(),
        enemies: game
            .enemies()
            .iter()
            .map(|enemy| (enemy.position().map(Position::cell), state(enemy.condition())))
            .collect(),
        bombs: game.bombs().len(),
        igor_bombs: game.igor_bombs(),
        bat: game.bat().map(|bat| (bat.next_place().cell(), bat.lives(), bat.guard())),
        tuberculoz: game
            .tuberculoz()
            .map(|boss| (boss.position().cell(), boss.wounds_left(), boss.is_out_of_reach())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::Entrance;
    use crate::geometry::COLUMNS;
    use crate::level::Level;
    use crate::portal::WayOut;
    use crate::search::heuristics::Share;

    /// Three oranges are in a pit without a bottom way out, far from the ray that gives black bombs.
    const PIT: (i32, i32) = (2, 6);
    const FLOOR: i32 = 20;
    const RAY: i32 = 18;

    fn level_with_a_pit_and_a_ray() -> Level {
        let symbol = |column: i32, row: i32| match (column, row) {
            (_, FLOOR) => '1',
            (column, 17..FLOOR) if column == PIT.0 || column == PIT.1 => '1',
            (RAY, 18..FLOOR) => 'A',
            _ => '0',
        };
        let tiles: String =
            (0..20).flat_map(|column| (0..ROWS as i32).map(move |row| symbol(column, row))).collect();
        let oranges: String =
            [3, 4, 5].map(|column| format!("<bad id=\"bad_orange\" x=\"{column}\" y=\"19\"/>")).concat();
        let level = format!("<rayons><r name=\"noir\"/></rayons><plateformes>{tiles}</plateformes>{oranges}");
        Level::parse(&level).unwrap()
    }

    fn frames_to_go_with_igor_at(column: i32) -> f64 {
        frames_to_go_in(&level_with_a_pit_and_a_ray(), WayOut::Bottom, column)
    }

    fn frames_to_go_in(level: &Level, way_out: WayOut, column: i32) -> f64 {
        let place = Cell { column, row: FLOOR - 1 }.standing_position();
        let entrance = format!(
            "level 10 options nightmare,boost,noeffect igor {} {} speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 1 rolls 0 shake 0 0 0",
            place.x, place.y
        );
        let entrance = Entrance { way_out, ..entrance.parse().unwrap() };
        let game = Game::start(level, entrance);
        let heuristics = Heuristics { start_from_the_rays: Share::ALL, ..Heuristics::NONE };
        let taste = Taste::pick(heuristics, &mut Dice::with_state(1));
        taste.frames_to_go(&game, &Paths::of(level, way_out, true))
    }

    #[test]
    fn going_away_from_the_enemies_to_get_the_right_bombs_is_progress() {
        let frames: Vec<f64> = (8..RAY).map(frames_to_go_with_igor_at).collect();

        assert!(frames.is_sorted_by(|farther, nearer| nearer < farther), "{frames:?}");
    }

    /// The portal is on the left, and Igor opens it on the right.
    fn level_with_a_portal() -> Level {
        let symbol = |row: usize| if row == FLOOR as usize { '1' } else { '0' };
        let tiles: String = (0..COLUMNS).flat_map(|_| (0..ROWS).map(symbol)).collect();
        let script = r#"<$t_pos $x="16" $y="19" $d="1"><$e_openPortal $x="3" $y="19" $pid="0"/></$t_pos>"#;
        Level::parse(&format!("<plateformes>{tiles}</plateformes><script><![CDATA[{script}]]></script>"))
            .unwrap()
    }

    fn level_without_way_out() -> Level {
        let symbol = |row: usize| if row == 5 { '1' } else { '0' };
        let tiles: String = (0..COLUMNS).flat_map(|_| (0..ROWS).map(symbol)).collect();
        Level::parse(&format!("<plateformes>{tiles}</plateformes>")).unwrap()
    }

    /// Igor loses patience if he does not move.
    fn watch_for_one_frame(game: &mut Game, frame: usize) {
        let keys = if frame % 20 < 10 { "R" } else { "L" };
        game.play(keys.parse().unwrap());
        assert_eq!(game.outcome(), Outcome::Playing);
    }

    #[test]
    fn tuberculoz_throwing_its_bombs_is_progress_before_their_oranges_come_out() {
        let level = level_without_way_out();
        let entrance = "level 101 options nightmare,boost,noeffect igor 130.0 99.0 speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 0 rolls 0 shake 0 0 0";
        let taste = Taste::pick(Heuristics::NONE, &mut Dice::with_state(1));
        let paths = Paths::of(&level, WayOut::Bottom, true);
        let mut game = Game::start(&level, entrance.parse().unwrap());
        let is_throwing = |game: &Game| game.tuberculoz().unwrap().cycles_before_its_bombs_fly().is_some();
        let mut frames = 0..;
        let mut frames_before = f64::INFINITY;
        while !is_throwing(&game) {
            frames_before = taste.frames_to_go(&game, &paths);
            watch_for_one_frame(&mut game, frames.next().unwrap());
        }

        let frames_while_throwing = taste.frames_to_go(&game, &paths);

        while is_throwing(&game) {
            watch_for_one_frame(&mut game, frames.next().unwrap());
        }
        let frames_with_the_bombs = taste.frames_to_go(&game, &paths);
        assert!(frames_while_throwing < frames_before, "{frames_while_throwing} {frames_before}");
        assert!(frames_with_the_bombs < frames_before, "{frames_with_the_bombs} {frames_before}");
    }

    fn frames_to_freeze_one_with(bombs: &str) -> f64 {
        let level = level_with_a_pit_and_a_ray();
        let place = Cell { column: 9, row: FLOOR - 1 }.standing_position();
        let entrance = format!(
            "level 10 options nightmare,boost,noeffect igor {} {} speed 0.0 0.0 facing 1.0 falling_from - shield 0.0 cycles 0.8 friction 0.8 dice 1 letters 1 rolls 0 shake 0 0 0 {bombs}",
            place.x, place.y
        );
        let game = Game::start(&level, entrance.trim().parse().unwrap());
        let taste = Taste::pick(Heuristics::NONE, &mut Dice::with_state(1));
        taste.frames_to_freeze_together(1, &game, &Paths::of(&level, WayOut::Bottom, true))
    }

    #[test]
    fn igor_keeps_the_bombs_that_freeze() {
        assert!(frames_to_freeze_one_with("bombs black") > frames_to_freeze_one_with(""));
    }

    #[test]
    fn igor_goes_and_opens_the_portal_first() {
        let level = level_with_a_portal();
        let frames: Vec<f64> =
            (5..15).map(|column| frames_to_go_in(&level, WayOut::Portal, column)).collect();

        assert!(frames.is_sorted_by(|farther, nearer| nearer < farther), "{frames:?}");
    }
}
