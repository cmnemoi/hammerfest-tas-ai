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
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    animations: &'static [Sizes],
    pictures_per_cycle: f64,
    /// Angry enemies walk in another way.
    is_angry: bool,
    gesture: Gesture,
    picture: usize,
    /// How far the current picture is from the next one, or nothing once the animation is over.
    progress: Option<f64>,
}

/// Knocked enemies shiver, and nobody has seen when: this is their most common size.
const KNOCKED: Sizes = &[(27.1, 20.9)];

impl Look {
    pub fn of(kind: EnemyKind, is_angry: bool) -> Look {
        Look {
            animations: animations_of(kind),
            pictures_per_cycle: pictures_per_cycle(kind),
            is_angry,
            gesture: Gesture::InTheAir,
            picture: 0,
            progress: Some(0.0),
        }
    }

    /// The way of walking changes with the next gesture.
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
        if self.gesture != gesture && self.gesture != Gesture::Overheating {
            *self = Look { gesture, picture: 0, progress: Some(0.0), ..*self };
        }
    }

    pub fn animate(&mut self, cycles: f64) {
        let Some(mut progress) = self.progress else { return };
        progress += cycles * self.pictures_per_cycle;
        while progress >= 1.0 {
            if self.picture + 1 == self.sizes().len() {
                if self.gesture == Gesture::TakingAim {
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
            Gesture::Walking if self.is_angry => 1,
            Gesture::Walking => 0,
            Gesture::Frozen => 2,
            Gesture::Knocked => return KNOCKED,
            Gesture::Overheating => 4,
            Gesture::TakingAim => 5,
            Gesture::Shooting => 6,
            Gesture::Thinking => 7,
            Gesture::InTheAir => 8,
            Gesture::Aiming => 9,
        };
        // Flash stops at the last animation when an enemy has fewer of them.
        self.animations[number.min(self.animations.len() - 1)]
    }
}

fn pictures_per_cycle(kind: EnemyKind) -> f64 {
    match kind {
        EnemyKind::Cherry | EnemyKind::Apricot | EnemyKind::SmallApricot => 0.65,
        _ => 1.0,
    }
}

fn animations_of(kind: EnemyKind) -> &'static [Sizes] {
    match kind {
        EnemyKind::Cherry | EnemyKind::Spear => &sizes::CHERRY,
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
    }
}
