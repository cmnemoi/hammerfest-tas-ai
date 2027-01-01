//! The game compares pictures to know whether two enemies touch each other, so their size at
//! each step of their animations matters. All the sizes were measured in the real game.

mod sizes;

use crate::geometry::Size;
use crate::level::EnemyKind;
use sizes::Sizes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Walking,
    InTheAir,
    Frozen,
    Knocked,
    Thinking,
    TakingAim,
    Aiming,
    Shooting,
    /// About to explode, whatever happens.
    Overheating,
    /// Only a raspberry does it.
    InPieces,
    WholeAgain,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    animations: &'static [Sizes],
    /// Nothing when the pictures follow the frames on their own, whatever the enemy does.
    pictures_per_cycle: Option<f64>,
    /// Where the enemy goes back when it takes aim for longer than its pictures, if it does.
    loop_of_the_aim: Option<usize>,
    /// Its pictures in the air follow the frames too.
    spins_in_the_air: bool,
    is_angry: bool,
    /// Angry enemies walk in another way.
    walks_angrily: bool,
    gesture: Gesture,
    picture: usize,
    /// How far the current picture is from the next one, or nothing once the animation is over.
    progress: Option<f64>,
}

/// Knocked enemies shiver, and nobody has seen when: this is their most common size.
const KNOCKED: Sizes = &[(27.1, 20.9)];

/// A raspberry that takes aim swells, then trembles.
const FIRST_PICTURE_OF_THE_LOOP: usize = 11;

impl Look {
    pub fn of(kind: EnemyKind) -> Look {
        Look {
            animations: animations_of(kind),
            pictures_per_cycle: pictures_per_cycle(kind),
            loop_of_the_aim: (kind == EnemyKind::Raspberry).then_some(FIRST_PICTURE_OF_THE_LOOP),
            spins_in_the_air: matches!(kind, EnemyKind::Kiwi | EnemyKind::PeeledLychee),
            is_angry: false,
            walks_angrily: false,
            gesture: Gesture::InTheAir,
            picture: 0,
            progress: Some(0.0),
        }
    }

    /// The way of walking changes with the next step.
    pub fn get_angry(&mut self) {
        self.is_angry = true;
    }

    /// Animations that do not repeat stop on their last picture.
    pub fn has_finished(&self) -> bool {
        self.progress.is_none()
    }

    pub fn gesture(&self) -> Gesture {
        self.gesture
    }

    pub fn size(&self) -> Size {
        let (width, height) = self.sizes()[self.picture];
        Size { width, height }
    }

    pub fn change_to(&mut self, gesture: Gesture) {
        let has_just_become_angry = gesture == Gesture::Walking && self.is_angry && !self.walks_angrily;
        if self.gesture == gesture && !has_just_become_angry || self.gesture == Gesture::Overheating {
            return;
        }
        let keeps_its_animation = self.follows_the_frames()
            && number_of_a_lychee_animation(self.gesture) == number_of_a_lychee_animation(gesture);
        if keeps_its_animation {
            self.gesture = gesture;
        } else {
            let walks_angrily = self.is_angry;
            *self = Look { gesture, walks_angrily, picture: 0, progress: Some(0.0), ..*self };
        }
    }

    pub fn show_the_next_picture(&mut self) {
        self.picture = (self.picture + 1).min(self.sizes().len() - 1);
    }

    /// With the same pictures, from the current one.
    pub fn go_on_as(&mut self, gesture: Gesture) {
        self.gesture = gesture;
    }

    fn follows_the_frames(&self) -> bool {
        self.pictures_per_cycle.is_none()
    }

    fn spins(&self) -> bool {
        self.spins_in_the_air && self.gesture == Gesture::InTheAir
    }

    /// Called before anyone moves.
    pub fn start_a_frame(&mut self) {
        if self.follows_the_frames() || self.spins() {
            self.picture = (self.picture + 1) % self.sizes().len();
        }
    }

    pub fn animate(&mut self, cycles: f64) {
        if self.gesture == Gesture::InPieces || self.spins() {
            return;
        }
        let (Some(mut progress), Some(pictures_per_cycle)) = (self.progress, self.pictures_per_cycle) else {
            return;
        };
        progress += cycles * pictures_per_cycle;
        while progress >= 1.0 {
            if self.picture + 1 == self.sizes().len() {
                if self.gesture == Gesture::TakingAim {
                    if let Some(first) = self.loop_of_the_aim {
                        self.picture = first;
                        self.progress = Some(progress - 1.0);
                        return;
                    }
                    self.change_to(Gesture::Aiming);
                    return;
                }
                if !self.repeats() {
                    self.progress = None;
                    return;
                }
                self.picture = 0;
            }
            // The first picture of a loop is shown only once.
            self.picture = (self.picture + 1).min(self.sizes().len() - 1);
            progress -= 1.0;
        }
        self.progress = Some(progress);
    }

    fn repeats(&self) -> bool {
        matches!(self.gesture, Gesture::Walking | Gesture::InTheAir | Gesture::Knocked | Gesture::Aiming)
    }

    fn sizes(&self) -> Sizes {
        let number = match self.gesture {
            gesture if self.follows_the_frames() => number_of_a_lychee_animation(gesture),
            Gesture::Walking if self.walks_angrily => 1,
            Gesture::Walking => 0,
            Gesture::Frozen => 2,
            Gesture::Knocked => return KNOCKED,
            Gesture::Overheating => 4,
            Gesture::TakingAim => 5,
            Gesture::Shooting => 6,
            Gesture::Thinking => 7,
            Gesture::InTheAir => 8,
            Gesture::Aiming => 9,
            Gesture::InPieces | Gesture::WholeAgain => 14,
        };
        // Flash stops at the last animation when an enemy has fewer of them.
        self.animations[number.min(self.animations.len() - 1)]
    }
}

fn number_of_a_lychee_animation(gesture: Gesture) -> usize {
    match gesture {
        Gesture::Walking => 0,
        Gesture::Knocked => 2,
        _ => 1,
    }
}

fn pictures_per_cycle(kind: EnemyKind) -> Option<f64> {
    match kind {
        EnemyKind::Lychee => None,
        EnemyKind::Cherry | EnemyKind::Apricot | EnemyKind::SmallApricot => Some(0.65),
        _ => Some(1.0),
    }
}

fn animations_of(kind: EnemyKind) -> &'static [Sizes] {
    match kind {
        EnemyKind::Cherry | EnemyKind::Spear | EnemyKind::Saw => &sizes::CHERRY,
        EnemyKind::Orange => &sizes::ORANGE,
        EnemyKind::Apple => &sizes::APPLE,
        EnemyKind::Banana => &sizes::BANANA,
        EnemyKind::Lemon => &sizes::LEMON,
        EnemyKind::Pear => &sizes::PEAR,
        EnemyKind::Apricot => &sizes::APRICOT,
        EnemyKind::SmallApricot => &sizes::SMALL_APRICOT,
        EnemyKind::Lychee => &sizes::LYCHEE,
        EnemyKind::PeeledLychee => &sizes::PEELED_LYCHEE,
        EnemyKind::WalkingBomb => &sizes::WALKING_BOMB,
        EnemyKind::Strawberry => &sizes::STRAWBERRY,
        EnemyKind::Kiwi => &sizes::KIWI,
        EnemyKind::Whale => &sizes::WHALE,
        EnemyKind::Pineapple => &sizes::PINEAPPLE,
        EnemyKind::Crawler => &sizes::CRAWLER,
        EnemyKind::Raspberry => &sizes::RASPBERRY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_enemy_that_becomes_angry_begins_another_walk_at_its_next_step() {
        let mut look = Look::of(EnemyKind::Raspberry);
        look.change_to(Gesture::Walking);
        look.animate(15.0);
        let before = look.size();

        look.get_angry();
        assert_eq!(look.size(), before);

        look.change_to(Gesture::Walking);
        let (width, height) = sizes::RASPBERRY[1][0];
        assert_eq!(look.size(), Size { width, height });
    }
}
