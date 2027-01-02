use super::pursuit::{Goal, Pursuit};
use crate::entrance::Entrance;
use crate::game::Game;
use crate::inheritance::Inheritance;
use crate::keys::Keys;
use crate::level::Level;

/// The real game writes fewer digits than it uses.
const ROUNDING: f64 = 1e-6;

/// A level of a run, as the real game played it.
#[derive(Clone, Debug)]
pub struct RecordedLevel<'level> {
    pub level: &'level Level,
    pub entrance: Entrance,
    pub keys: Vec<Keys>,
}

/// A recorded level that the fast game also finishes with the same keys.
pub struct KnownLevel<'level> {
    pub start: Pursuit<'level>,
    /// Until its goal.
    pub keys: Vec<Keys>,
    pub inheritance: Inheritance,
    goal: Goal,
    recorded: RecordedLevel<'level>,
}

impl<'level> KnownLevel<'level> {
    fn of(recorded: RecordedLevel<'level>, goal: Goal) -> Option<KnownLevel<'level>> {
        let start = Pursuit::starting(Game::start(recorded.level, recorded.entrance), goal);
        let (keys, end) = start.follow(&recorded.keys, usize::MAX)?;
        Some(KnownLevel { start, keys, inheritance: end.game().inheritance(), goal, recorded })
    }

    pub fn entrance(&self) -> Entrance {
        self.recorded.entrance
    }

    pub fn level(&self) -> &'level Level {
        self.recorded.level
    }

    fn played_again(&self, entrance: Entrance, keys: Vec<Keys>) -> Option<KnownLevel<'level>> {
        KnownLevel::of(RecordedLevel { level: self.recorded.level, entrance, keys }, self.goal)
    }

    /// Nothing if the recorded keys no longer lead out of the level on their last frame.
    fn inheritance_from(&self, entrance: Entrance) -> Option<Inheritance> {
        let start = Pursuit::starting(Game::start(self.recorded.level, entrance), Goal::LeaveTheLastLevel);
        let (keys, end) = start.follow(&self.keys, self.keys.len())?;
        (keys.len() == self.keys.len()).then(|| end.game().inheritance())
    }
}

pub struct RecordedRun<'level> {
    /// Nothing for those that the fast game does not play like the real one.
    pub levels: Vec<Option<KnownLevel<'level>>>,
}

impl<'level> RecordedRun<'level> {
    pub fn of(levels: Vec<Option<RecordedLevel<'level>>>, goal: Goal) -> RecordedRun<'level> {
        let last = levels.len().saturating_sub(1);
        let goal_of = |place| if place == last { goal } else { Goal::LeaveTheLastLevel };
        let know = |(place, recorded): (usize, Option<_>)| KnownLevel::of(recorded?, goal_of(place));
        RecordedRun { levels: levels.into_iter().enumerate().map(know).collect() }
    }

    pub fn known_places(&self) -> Vec<usize> {
        (0..self.levels.len()).filter(|&place| self.levels[place].is_some()).collect()
    }

    /// Where the run is again exactly as it was recorded, when a level is left with this inheritance and all
    /// the keys of the next ones stay the same. Nothing if it never is.
    pub fn level_that_joins(&self, left: usize, inheritance: Inheritance) -> Option<usize> {
        let (mut left, mut inheritance) = (left, inheritance);
        loop {
            let usual = self.levels[left].as_ref()?.inheritance;
            let place = left + 1;
            if place == self.levels.len() {
                return Some(place);
            }
            let Some(next) = &self.levels[place] else { return (inheritance == usual).then_some(place) };
            let entrance = inheritance.entrance_instead_of(usual, next.entrance(), next.level());
            if are_alike(&entrance, &next.entrance()) {
                return Some(place);
            }
            inheritance = next.inheritance_from(entrance)?;
            left = place;
        }
    }

    /// Changes the keys of a level, and the entrances of the next ones until the run is as it was recorded again.
    pub fn take(&mut self, place: usize, keys: Vec<Keys>) {
        let Some(left) = &self.levels[place] else { return };
        let (mut place, mut usual) = (place, left.inheritance);
        self.levels[place] = left.played_again(left.entrance(), keys);
        while let Some(Some(left)) = self.levels.get(place)
            && let Some(Some(next)) = self.levels.get(place + 1)
        {
            let entrance = left.inheritance.entrance_instead_of(usual, next.entrance(), next.level());
            if are_alike(&entrance, &next.entrance()) {
                return;
            }
            usual = next.inheritance;
            self.levels[place + 1] = next.played_again(entrance, next.keys.clone());
            place += 1;
        }
    }
}

fn are_alike(one: &Entrance, other: &Entrance) -> bool {
    let are_close = |one: f64, other: f64| (one - other).abs() < ROUNDING;
    let fall_alike = match (one.falling_from, other.falling_from) {
        (Some(one), Some(other)) => are_close(one, other),
        (one, other) => one.is_none() && other.is_none(),
    };
    fall_alike
        && are_close(one.position.x, other.position.x)
        && are_close(one.velocity.y, other.velocity.y)
        && are_close(one.shaking.left, other.shaking.left)
        && are_close(one.shaking.power, other.shaking.power)
        && are_close(one.shield_left, other.shield_left)
        && one.facing == other.facing
        && one.locked_keys == other.locked_keys
        && one.letters_collected == other.letters_collected
        && one.dice_after_the_letters() == other.dice_after_the_letters()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRANCE: &str = "level 10 options nightmare,boost,noeffect igor 200.0 -201.0 speed 0.0 0.0 facing 1.0 \
        falling_from 380.0 shield 0.0 cycles 0.8 friction 0.8 dice 1662076203 letters 0 rolls 0 shake 0 0 0";

    #[test]
    fn the_rest_of_a_run_needs_the_same_letters() {
        let without_letters: Entrance = ENTRANCE.parse().unwrap();
        let with_letters: Entrance = format!("{ENTRANCE} collected CI").parse().unwrap();

        assert!(are_alike(&with_letters, &with_letters));
        assert!(!are_alike(&without_letters, &with_letters));
    }
}
