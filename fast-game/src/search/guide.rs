//! What a plan says of a game: how many frames are left, if Igor goes on as planned.

use super::paths::Paths;
use crate::game::Game;
use crate::geometry::{COLUMNS, Cell, Position, ROWS};
use crate::plan::{Plan, Step};

pub struct Guide<'plan> {
    plan: &'plan Plan,
    /// For each step, how long Igor walks to it from each cell.
    walks: Vec<Vec<f64>>,
}

impl<'plan> Guide<'plan> {
    pub fn of(plan: &'plan Plan, paths: &Paths) -> Guide<'plan> {
        Guide { plan, walks: plan.steps.iter().map(|step| walks_to(step, paths)).collect() }
    }

    pub fn steps_reached(&self, already: usize, game: &Game) -> usize {
        self.plan.steps_reached(already, game)
    }

    /// The plan tells how long the steps after the next one take. A long walk to the next one never
    /// costs more than the plan gives it: a step reached is always worth it.
    pub fn frames_to_go(&self, steps_reached: usize, igor: Position) -> f64 {
        let Some(next) = self.plan.steps.get(steps_reached) else { return 0.0 };
        let previous_end = steps_reached.checked_sub(1).map_or(0, |last| self.plan.steps[last].before_frame);
        let time_for_the_step = next.before_frame.saturating_sub(previous_end) as f64;
        let after_the_step = self.plan.target_frame.saturating_sub(next.before_frame) as f64;
        after_the_step + self.walks[steps_reached][Paths::index_of(igor.cell())].min(time_for_the_step)
    }
}

fn walks_to(step: &Step, paths: &Paths) -> Vec<f64> {
    let goals: Vec<Cell> = step
        .columns
        .clone()
        .flat_map(|column| step.rows.clone().map(move |row| Cell { column, row: row - 1 }))
        .collect();
    let from_every_cell = (0..ROWS * COLUMNS)
        .map(|index| Cell { column: (index % COLUMNS) as i32, row: (index / COLUMNS) as i32 });
    from_every_cell
        .map(|cell| goals.iter().map(|&goal| paths.frames_to_walk(cell, goal)).fold(f64::INFINITY, f64::min))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;

    const TARGET: f64 = 100.0;
    const PLAN: &str = r#"
        target_frame = 100
        [[steps]]
        when = "bombs == 1"
        columns = [2, 3]
        rows = [20, 20]
        before_frame = 40
        [[steps]]
        when = "enemies == 0"
        columns = [10, 12]
        rows = [20, 20]
        before_frame = 100
    "#;

    fn frames_to_go(steps_reached: usize, column: i32) -> f64 {
        let level = Level::parse(&format!("<plateformes>{}</plateformes>", "0".repeat(500))).unwrap();
        let plan: Plan = PLAN.parse().unwrap();
        let igor = Cell { column, row: 19 }.standing_position();
        Guide::of(&plan, &Paths::of(&level, false)).frames_to_go(steps_reached, igor)
    }

    #[test]
    fn igor_is_closer_to_the_end_when_he_walks_to_the_next_step() {
        assert!(frames_to_go(0, 5) < frames_to_go(0, 8));
    }

    #[test]
    fn a_step_reached_is_worth_more_than_any_walk() {
        assert!(frames_to_go(1, 19) <= frames_to_go(0, 2));
    }

    #[test]
    fn far_from_every_step_the_whole_plan_is_left() {
        assert!(frames_to_go(0, 19) <= TARGET);
        assert!(frames_to_go(0, 19) > TARGET - 1.0);
    }

    #[test]
    fn nothing_is_left_after_the_last_step() {
        assert!(frames_to_go(2, 0) <= 0.0);
    }
}
