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
    /// Angry enemies walk in another way.
    is_angry: bool,
    gesture: Gesture,
    picture: usize,
    /// How far the current picture is from the next one, or nothing once the animation is over.
    progress: Option<f64>,
}

type Sizes = &'static [(f64, f64)];

const APPLE_CALM: Sizes = &[
    (28.7, 24.1),
    (27.65, 26.35),
    (26.4, 28.65),
    (25.4, 30.9),
    (25.25, 29.7),
    (25.25, 28.8),
    (25.25, 27.55),
    (25.25, 26.45),
    (25.25, 26.45),
    (25.25, 26.45),
    (25.25, 26.15),
    (26.4, 25.2),
    (27.65, 24.8),
    (27.65, 24.8),
];
const ORANGE_CALM: Sizes = &[
    (27.3, 25.6),
    (27.1, 25.6),
    (27.95, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 26.1),
    (26.4, 26.25),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.6),
    (26.4, 25.7),
    (26.4, 26.3),
    (26.8, 25.6),
];
const CHERRY_CALM: Sizes = &[
    (21.35, 22.1),
    (18.8, 21.45),
    (15.45, 21.1),
    (12.6, 21.05),
    (13.3, 20.65),
    (14.75, 20.7),
    (16.45, 20.3),
    (17.35, 21.3),
    (19.15, 23.5),
    (20.35, 25.05),
    (18.25, 24.35),
    (15.95, 23.35),
    (14.6, 21.75),
    (15.8, 21.5),
    (18.4, 21.2),
    (19.05, 20.9),
    (19.85, 20.9),
    (20.75, 20.6),
    (21.65, 21.1),
    (21.75, 22.65),
];
const BANANA_CALM: Sizes = &[
    (17.6, 32.75),
    (16.9, 34.95),
    (12.4, 37.1),
    (15.6, 35.5),
    (17.65, 32.75),
    (17.65, 33.65),
    (16.8, 37.2),
    (13.15, 37.9),
    (17.6, 33.95),
    (19.2, 27.5),
    (19.4, 24.85),
    (18.9, 27.65),
    (18.45, 30.4),
    (17.6, 32.75),
];
const CHERRY_ANGRY: Sizes = &[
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
const ORANGE_ANGRY: Sizes = &[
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
const BANANA_ANGRY: Sizes = &[
    (17.25, 32.2),
    (16.35, 34.45),
    (12.15, 36.45),
    (15.3, 35.55),
    (17.3, 32.2),
    (17.3, 33.8),
    (16.45, 37.35),
    (12.8, 38.05),
    (19.0, 32.15),
    (22.3, 23.75),
    (24.25, 19.3),
    (22.1, 24.0),
    (19.75, 28.7),
    (17.25, 32.2),
];
const BANANA_THINKING: Sizes = &[
    (13.05, 35.3),
    (11.15, 28.7),
    (11.15, 28.7),
    (11.25, 32.3),
    (11.25, 32.3),
    (13.15, 35.2),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (15.9, 36.6),
    (13.15, 35.15),
    (11.15, 32.2),
    (11.15, 29.05),
    (11.15, 29.05),
    (13.05, 35.3),
    (13.05, 35.3),
    (15.95, 36.4),
    (15.95, 36.4),
    (15.95, 36.4),
    (15.95, 36.4),
    (15.95, 36.4),
    (15.95, 36.4),
    (15.95, 36.4),
    (15.95, 36.4),
];
const APPLE_ANGRY: Sizes = &[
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
    pub fn of(kind: EnemyKind, is_angry: bool) -> Look {
        Look { kind, is_angry, gesture: Gesture::InTheAir, picture: 0, progress: Some(0.0) }
    }

    /// The way of walking changes with the next gesture.
    pub fn get_angry(&mut self) {
        self.is_angry = true;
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
            *self = Look { gesture, picture: 0, progress: Some(0.0), ..*self };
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
            (EnemyKind::Cherry, Gesture::Walking) if self.is_angry => CHERRY_ANGRY,
            (EnemyKind::Cherry, Gesture::Walking) => CHERRY_CALM,
            (EnemyKind::Cherry, Gesture::Frozen) => &[(25.4, 28.2)],
            (EnemyKind::Cherry, _) => &[(21.6, 22.0)],
            (EnemyKind::Orange, Gesture::Walking) if self.is_angry => ORANGE_ANGRY,
            (EnemyKind::Orange, Gesture::Walking) => ORANGE_CALM,
            (EnemyKind::Orange, Gesture::Frozen) => &[(28.8, 30.05)],
            (EnemyKind::Orange, _) => ORANGE_IN_THE_AIR,
            (EnemyKind::Apple, Gesture::Walking) if self.is_angry => APPLE_ANGRY,
            (EnemyKind::Apple, Gesture::Walking) => APPLE_CALM,
            (EnemyKind::Apple, Gesture::Frozen) => &[(24.95, 26.6)],
            (EnemyKind::Apple, Gesture::TakingAim) => APPLE_TAKING_AIM,
            (EnemyKind::Apple, Gesture::Aiming) => &[(28.65, 25.3)],
            (EnemyKind::Apple, Gesture::Spitting) => APPLE_SPITTING,
            (EnemyKind::Apple, Gesture::Thinking) => &[(26.4, 25.8), (26.4, 25.8), (27.0, 25.0)],
            (EnemyKind::Banana, Gesture::Walking) if self.is_angry => BANANA_ANGRY,
            (EnemyKind::Banana, Gesture::Walking) => BANANA_CALM,
            (EnemyKind::Banana, Gesture::Frozen) => &[(25.4, 29.75)],
            (EnemyKind::Banana, Gesture::Thinking) => BANANA_THINKING,
            (EnemyKind::Banana, _) => {
                &[(15.15, 39.0), (15.15, 39.0), (17.8, 37.3), (17.8, 37.3), (15.15, 39.0)]
            }
            (EnemyKind::Apple, _) => &[(26.6, 25.2), (26.6, 25.2), (27.0, 22.45), (27.0, 22.45)],
        }
    }
}
