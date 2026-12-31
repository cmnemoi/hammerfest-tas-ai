//! Improves keys by changing them at random among a small population.

use std::iter::repeat_n;

use crate::dice::Dice;
use crate::keys::Keys;
use crate::search::CHOICES;

const FRAMES_BETWEEN_MILESTONES: usize = 24;
/// Mostly short ones, and a few long ones.
const FRAMES_OF_A_CHANGE: [usize; 12] = [1, 1, 2, 2, 3, 4, 5, 7, 9, 12, 17, 25];
const MOST_CHANGES_AT_ONCE: i32 = 4;
const FEWEST_KEYS_TO_CHANGE: usize = 2;
const PERCENT_WITHOUT_KEYS: i32 = 20;
const PERCENT_CHANGED_NEAR_THE_PEAK: i32 = 75;
const FRAMES_BEFORE_THE_PEAK: [usize; 6] = [20, 40, 60, 100, 150, 220];

/// A game that tells how close it has come to its goal.
pub trait Attempt: Clone {
    fn play(&mut self, keys: Keys);
    fn is_over(&self) -> bool;
    fn peak(&self) -> Peak;

    /// How many times longer than usual this attempt is worth improving.
    fn promise(&self) -> usize {
        1
    }
}

/// The best moment of an attempt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub merit: f64,
    pub frames: usize,
}

impl Peak {
    pub const NONE: Peak = Peak { merit: f64::MIN, frames: 0 };

    pub fn rise_to(&mut self, merit: f64, frames: usize) {
        if merit > self.merit {
            *self = Peak { merit, frames };
        }
    }
}

/// Keys and what they lead to. The milestones save playing the beginning again when only the end changes.
#[derive(Clone, Debug)]
pub struct Candidate<A> {
    pub keys: Vec<Keys>,
    pub end: A,
    milestones: Vec<A>,
}

impl<A: Attempt> Candidate<A> {
    pub fn starting(start: &A, keys: Vec<Keys>, longest: usize) -> Candidate<A> {
        Candidate::going_on(vec![start.clone()], keys, longest)
    }

    /// These keys must be the same as before until the first change.
    pub fn changed(&self, keys: Vec<Keys>, first_change: usize, longest: usize) -> Candidate<A> {
        let milestones_kept = first_change / FRAMES_BETWEEN_MILESTONES + 1;
        let milestones = self.milestones.iter().take(milestones_kept).cloned().collect();
        Candidate::going_on(milestones, keys, longest)
    }

    pub fn keys_until_the_peak(&self) -> &[Keys] {
        &self.keys[..self.end.peak().frames.min(self.keys.len())]
    }

    fn going_on(mut milestones: Vec<A>, keys: Vec<Keys>, longest: usize) -> Candidate<A> {
        let last_milestone = milestones.len() - 1;
        let mut end = milestones[last_milestone].clone();
        for frame in last_milestone * FRAMES_BETWEEN_MILESTONES + 1..=longest {
            if end.is_over() {
                break;
            }
            end.play(keys.get(frame - 1).copied().unwrap_or_default());
            if frame.is_multiple_of(FRAMES_BETWEEN_MILESTONES) {
                milestones.push(end.clone());
            }
        }
        Candidate { keys, end, milestones }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Evolution {
    pub population: usize,
    /// How many changes in a row may bring nothing before it stops.
    pub patience: usize,
    pub longest: usize,
    /// How long a changed attempt can take to do better than the one it comes from.
    pub frames_after_the_peak: usize,
}

impl Evolution {
    /// Half of the population comes from the keys already known to be good, if any.
    pub fn run<A: Attempt>(&self, start: &A, known: &[Vec<Keys>], dice: &mut Dice) -> Candidate<A> {
        let mut population: Vec<Candidate<A>> = (0..self.population)
            .map(|number| {
                let known_keys = if number % 2 == 0 { pick(known, dice) } else { None };
                let beginning = known_keys.map_or_else(Vec::new, |keys| change_after(0, keys, dice));
                Candidate::starting(start, complete_at_random(beginning, self.longest, dice), self.longest)
            })
            .collect();
        let mut best = best_of(&population);
        let mut changes_for_nothing = 0;
        while changes_for_nothing <= self.patience * population[best].end.promise() {
            let changed = self.change_one_of(&population, dice);
            let replaced = roll_below(population.len(), dice);
            changes_for_nothing += 1;
            if changed.end.peak().merit >= population[replaced].end.peak().merit {
                let is_a_record = changed.end.peak().merit > population[best].end.peak().merit;
                population[replaced] = changed;
                if is_a_record {
                    changes_for_nothing = 0;
                }
                best = best_of(&population);
            }
        }
        population.swap_remove(best)
    }

    fn change_one_of<A: Attempt>(&self, population: &[Candidate<A>], dice: &mut Dice) -> Candidate<A> {
        let changed = &population[roll_below(population.len(), dice)];
        let peak = changed.end.peak().frames;
        let first_change = if dice.roll(100) < PERCENT_CHANGED_NEAR_THE_PEAK {
            peak.saturating_sub(FRAMES_BEFORE_THE_PEAK[roll_below(FRAMES_BEFORE_THE_PEAK.len(), dice)])
        } else {
            0
        };
        let keys = change_after(first_change, &changed.keys, dice);
        changed.changed(keys, first_change, self.longest.min(peak + self.frames_after_the_peak))
    }
}

fn best_of<A: Attempt>(population: &[Candidate<A>]) -> usize {
    let merit = |&number: &usize| population[number].end.peak().merit;
    (0..population.len()).max_by(|one, other| merit(one).total_cmp(&merit(other))).unwrap_or_default()
}

pub fn change_after(first_change: usize, keys: &[Keys], dice: &mut Dice) -> Vec<Keys> {
    let (beginning, end) = keys.split_at(first_change.min(keys.len()));
    let mut end = end.to_vec();
    for _ in 0..=dice.roll(MOST_CHANGES_AT_ONCE) {
        if end.len() < FEWEST_KEYS_TO_CHANGE {
            break;
        }
        change(&mut end, dice);
    }
    [beginning, &end].concat()
}

fn change(keys: &mut Vec<Keys>, dice: &mut Dice) {
    let place = roll_below(keys.len(), dice);
    let frames = frames_of_a_change(dice);
    let end = (place + frames).min(keys.len());
    match dice.roll(5) {
        0 => keys[place..end].fill(random_keys(dice)),
        1 => {
            keys.splice(place..place, repeat_n(keys[place], frames));
        }
        2 => {
            keys.drain(place..end);
        }
        3 => {
            keys.splice(place..place, repeat_n(random_keys(dice), frames));
        }
        _ => {
            let copied = roll_below(keys.len(), dice);
            let end_of_the_copied = (copied + end - place).min(keys.len());
            keys.copy_within(copied..end_of_the_copied, place);
        }
    }
}

fn frames_of_a_change(dice: &mut Dice) -> usize {
    FRAMES_OF_A_CHANGE[roll_below(FRAMES_OF_A_CHANGE.len(), dice)]
}

fn complete_at_random(mut keys: Vec<Keys>, frames: usize, dice: &mut Dice) -> Vec<Keys> {
    while keys.len() < frames {
        let choice = random_keys(dice);
        keys.extend(repeat_n(choice, frames_of_a_change(dice)));
    }
    keys.truncate(frames);
    keys
}

pub fn random_keys(dice: &mut Dice) -> Keys {
    if dice.roll(100) < PERCENT_WITHOUT_KEYS {
        return Keys::default();
    }
    CHOICES[roll_below(CHOICES.len(), dice)].parse().unwrap_or_default()
}

pub fn pick<'items, Item>(items: &'items [Item], dice: &mut Dice) -> Option<&'items Item> {
    items.get(roll_below(items.len(), dice))
}

pub fn roll_below(end: usize, dice: &mut Dice) -> usize {
    dice.roll(end as i32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Direction;

    const EVOLUTION: Evolution =
        Evolution { population: 8, patience: 500, longest: 60, frames_after_the_peak: 60 };

    /// Goes right as far as possible. Going left ends it.
    #[derive(Clone, Debug)]
    struct Walk {
        frames: usize,
        place: f64,
        has_fallen: bool,
        peak: Peak,
    }

    const START: Walk = Walk { frames: 0, place: 0.0, has_fallen: false, peak: Peak::NONE };

    impl Attempt for Walk {
        fn play(&mut self, keys: Keys) {
            self.frames += 1;
            self.place += f64::from(u8::from(keys.direction == Some(Direction::Right)));
            self.has_fallen = keys.direction == Some(Direction::Left);
            self.peak.rise_to(self.place, self.frames);
        }

        fn is_over(&self) -> bool {
            self.has_fallen
        }

        fn peak(&self) -> Peak {
            self.peak
        }
    }

    fn keys(text: &str) -> Vec<Keys> {
        text.chars().map(|symbol| symbol.to_string().parse().unwrap()).collect()
    }

    #[test]
    fn the_keys_get_better() {
        let best = EVOLUTION.run(&START, &[], &mut Dice::with_state(7));

        assert!(best.end.place > 50.0, "only {} steps out of 60", best.end.place);
    }

    #[test]
    fn the_same_dice_give_the_same_keys() {
        let run = || EVOLUTION.run(&START, &[], &mut Dice::with_state(7)).keys;

        assert_eq!(run(), run());
    }

    #[test]
    fn an_attempt_stops_when_it_is_over_and_remembers_its_best_moment() {
        let candidate = Candidate::starting(&START, keys("RR-L-RRR"), 8);

        assert_eq!(candidate.end.frames, 4);
        assert_eq!(candidate.end.peak, Peak { merit: 2.0, frames: 2 });
        assert_eq!(candidate.keys_until_the_peak(), keys("RR"));
    }

    #[test]
    fn changing_the_end_gives_the_same_as_playing_everything_again() {
        let candidate = Candidate::starting(&START, keys(&"R-".repeat(40)), 80);
        let new_keys = [keys(&"R-".repeat(25)), keys(&"R".repeat(30))].concat();

        let changed = candidate.changed(new_keys.clone(), 50, 80);

        let replayed = Candidate::starting(&START, new_keys, 80);
        assert_eq!((changed.end.frames, changed.end.peak), (replayed.end.frames, replayed.end.peak));
    }

    #[test]
    fn the_keys_before_the_first_change_stay() {
        let before = keys(&"R".repeat(40));
        let mut dice = Dice::with_state(3);

        for _ in 0..200 {
            assert_eq!(change_after(30, &before, &mut dice)[..30], before[..30]);
        }
    }
}
