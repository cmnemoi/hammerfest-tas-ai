//! Glasses that turn the picture around for whoever plays. Nothing else changes for Igor, but their
//! stars roll dice until he picks them up.

use crate::geometry::{Position, Size};
use crate::special_object;
use crate::stage::Stage;

const SIZE: Size = Size { width: 33.5, height: 13.1 };

#[derive(Clone, Copy, Debug)]
pub struct Glasses {
    place: Position,
    is_taken: bool,
}

impl Glasses {
    pub fn lying_at(place: Position) -> Glasses {
        Glasses { place, is_taken: false }
    }

    fn is_within_reach(&self, stage: &Stage) -> bool {
        stage.igor.touches_an_object(self.place, SIZE)
    }
}

pub fn let_igor_take_them(stage: &mut Stage) {
    let mut glasses = std::mem::take(&mut stage.glasses);
    for one in &mut glasses {
        one.is_taken |= one.is_within_reach(stage);
    }
    stage.glasses = glasses;
}

/// Those that Igor has just taken shine once more.
pub fn sparkle(stage: &mut Stage) {
    for _ in &stage.glasses {
        special_object::sparkle(&mut stage.dice);
    }
    stage.glasses.retain(|glasses| !glasses.is_taken);
}
