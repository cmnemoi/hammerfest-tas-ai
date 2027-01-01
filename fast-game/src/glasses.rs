//! Glasses that turn the picture around for whoever plays. Nothing else changes for Igor, but their
//! stars roll dice until he picks them up.

use crate::geometry::{Position, Size};
use crate::igor::Igor;
use crate::special_object;
use crate::stage::Stage;

#[derive(Clone, Copy, Debug)]
pub struct Glasses {
    place: Position,
    size: Size,
    is_taken: bool,
}

impl Glasses {
    pub fn lying_at(place: Position, number: u32) -> Glasses {
        Glasses { place, size: special_object::size_of(number), is_taken: false }
    }
}

pub fn meet_igor(igor: &Igor, stage: &mut Stage) {
    for glasses in &mut stage.glasses {
        glasses.is_taken |= igor.touches_an_object(glasses.place, glasses.size);
    }
}

/// Those that Igor has just taken shine once more.
pub fn sparkle(stage: &mut Stage) {
    for _ in &stage.glasses {
        special_object::sparkle(&mut stage.dice);
    }
    stage.glasses.retain(|glasses| !glasses.is_taken);
}
