//! The game compares pictures to know whether two enemies touch each other, so their size at
//! each step of their animations matters. All the sizes were measured in the real game.

use crate::geometry::Size;
use crate::level::EnemyKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Walking,
    InTheAir,
    Frozen,
    Knocked,
    Thinking,
    TakingAim,
    Aiming,
    Spitting,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    kind: EnemyKind,
    gesture: Gesture,
    picture: usize,
    /// How far the current picture is from the next one, or nothing once the animation is over.
    progress: Option<f64>,
}

type Sizes = &'static [(f64, f64)];

const CHERRY_WALKING: Sizes = &[
    (25.5, 19.55),
    (19.45, 24.8),
    (20.25, 29.9),
    (28.0, 23.3),
    (40.4, 18.4),
    (39.3, 21.35),
    (36.05, 23.1),
    (32.5, 25.15),
    (29.1, 27.3),
    (25.6, 29.2),
    (23.95, 28.65),
    (29.1, 29.5),
    (23.9, 31.35),
];
const ORANGE_WALKING: Sizes = &[
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.7),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
];
const ORANGE_IN_THE_AIR: Sizes = &[
    (27.55, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 26.8),
    (26.4, 27.45),
    (26.4, 26.05),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (28.05, 25.6),
];
const APPLE_WALKING: Sizes = &[
    (31.8, 21.9),
    (29.2, 24.8),
    (27.25, 27.45),
    (25.25, 29.95),
    (25.05, 28.5),
    (25.1, 27.1),
    (24.8, 25.55),
    (24.95, 25.55),
    (25.05, 25.65),
    (24.95, 25.55),
    (26.9, 24.15),
    (29.3, 22.85),
    (31.6, 21.8),
];
const APPLE_TAKING_AIM: Sizes = &[
    (24.75, 25.95),
    (24.75, 25.95),
    (26.2, 25.25),
    (26.2, 25.25),
    (25.7, 25.1),
    (25.7, 25.1),
    (26.1, 26.65),
    (26.1, 26.65),
    (26.35, 25.9),
    (26.35, 25.9),
    (26.35, 25.9),
    (28.65, 25.3),
    (28.65, 25.3),
    (28.65, 25.3),
    (28.65, 25.3),
    (32.75, 32.2),
    (32.75, 32.2),
    (32.75, 32.2),
    (32.75, 32.2),
];
const APPLE_SPITTING: Sizes = &[
    (26.2, 25.45),
    (26.2, 25.45),
    (37.95, 24.25),
    (37.95, 24.25),
    (43.4, 24.4),
    (43.4, 24.4),
    (54.8, 28.95),
    (54.8, 28.95),
    (60.4, 29.1),
    (60.4, 29.1),
    (70.55, 29.95),
    (70.55, 29.95),
    (32.85, 24.3),
];
/// Knocked enemies shiver, and nobody has seen when: this is their most common size.
const KNOCKED: Sizes = &[(27.1, 20.9)];

impl Look {
    pub fn of(kind: EnemyKind) -> Look {
        Look { kind, gesture: Gesture::InTheAir, picture: 0, progress: Some(0.0) }
    }

    pub fn gesture(&self) -> Gesture {
        self.gesture
    }

    pub fn size(&self) -> Size {
        let (width, height) = self.sizes()[self.picture];
        Size { width, height }
    }

    pub fn change_to(&mut self, gesture: Gesture) {
        if self.gesture != gesture {
            *self = Look { kind: self.kind, gesture, picture: 0, progress: Some(0.0) };
        }
    }

    pub fn animate(&mut self, cycles: f64) {
        let Some(mut progress) = self.progress else { return };
        progress += cycles * self.pictures_per_cycle();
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

    fn pictures_per_cycle(&self) -> f64 {
        if self.kind == EnemyKind::Cherry { 0.65 } else { 1.0 }
    }

    fn repeats(&self) -> bool {
        matches!(self.gesture, Gesture::Walking | Gesture::InTheAir | Gesture::Knocked | Gesture::Aiming)
    }

    fn sizes(&self) -> Sizes {
        match (self.kind, self.gesture) {
            (_, Gesture::Knocked) => KNOCKED,
            (EnemyKind::Cherry, Gesture::Walking) => CHERRY_WALKING,
            (EnemyKind::Cherry, Gesture::Frozen) => &[(25.4, 28.2)],
            (EnemyKind::Cherry, _) => &[(21.6, 22.0)],
            (EnemyKind::Orange, Gesture::Walking) => ORANGE_WALKING,
            (EnemyKind::Orange, Gesture::Frozen) => &[(28.8, 30.05)],
            (EnemyKind::Orange, _) => ORANGE_IN_THE_AIR,
            (EnemyKind::Apple, Gesture::Walking) => APPLE_WALKING,
            (EnemyKind::Apple, Gesture::Frozen) => &[(24.95, 26.6)],
            (EnemyKind::Apple, Gesture::TakingAim) => APPLE_TAKING_AIM,
            (EnemyKind::Apple, Gesture::Aiming) => &[(28.65, 25.3)],
            (EnemyKind::Apple, Gesture::Spitting) => APPLE_SPITTING,
            (EnemyKind::Apple, Gesture::Thinking) => &[(26.4, 25.8), (26.4, 25.8), (27.0, 25.0)],
            (EnemyKind::Apple, _) => &[(26.6, 25.2), (26.6, 25.2), (27.0, 22.45), (27.0, 22.45)],
        }
    }
}
